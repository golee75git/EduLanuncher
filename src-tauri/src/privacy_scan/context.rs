//! 같은 기록 안에서 문맥을 보고 후보를 남기거나 빼고, 참고 항목을 가른다.
//! 이름 문자열은 표시가 정해진 뒤 보관하지 않는다.

use std::collections::BTreeMap;

use crate::privacy_scan::cells;
use crate::privacy_scan::detect::{self, RawHit};
use crate::privacy_scan::model::{ColumnKind, ExtractedDocument, FindingKind, Location, Record, Role};
use crate::privacy_scan::profile::Profile;

#[derive(Clone)]
pub struct Hit {
    pub kind: FindingKind,
    pub value: String,
    pub record: u32,
    pub location: Location,
    pub hidden: bool,
    pub role: Role,
    pub reference: bool,
    pub checksum_ok: bool,
    /// 기록 글(머리글:값을 이어 붙인 것) 안에서 이 후보가 차지한 글자 범위. 칸 이름으로 만든 후보는 없다.
    pub span: Option<(usize, usize)>,
}

pub struct Mark {
    pub has_name: bool,
    pub has_student: bool,
    pub has_guardian: bool,
    pub has_grade: bool,
    pub has_class: bool,
    pub has_sensitive: bool,
    pub noted_staff: bool,
}

pub fn prepare(doc: &ExtractedDocument, profile: &Profile) -> (Vec<Record>, Vec<Hit>, Vec<Mark>) {
    let records = bind_headers(&cells::split_lines(&doc.records), profile);
    let mut hits = Vec::new();
    let mut marks = Vec::new();
    for (index, record) in records.iter().enumerate() {
        let (text, pieces) = record_view(record);
        let mark = mark_record(record, &text, profile);
        for raw in detect::find_patterns(&text, profile) {
            if !keep_hit(&raw, &text, profile) {
                continue;
            }
            let (location, hidden) = place(&pieces, raw.start, record);
            hits.push(Hit {
                kind: raw.kind,
                value: raw.value,
                record: index as u32,
                location,
                hidden: hidden || record.hidden,
                role: record.role,
                reference: false,
                checksum_ok: raw.checksum_ok,
                span: Some((raw.start, raw.end)),
            });
        }
        push_addresses(&mut hits, record, &text, index as u32, profile);
        push_births(&mut hits, record, &text, index as u32, profile);
        drop_serial_over_account(&mut hits, index as u32);
        marks.push(mark);
    }
    push_name_columns(&records, &mut hits, &mut marks);
    cells::push_cell_hits(&records, &mut hits, &mut marks);
    apply_references(&mut hits);
    // 체크섬이 틀린 번호도 후보로 남긴다. 맞는 경우만 신뢰도를 올릴 뿐 감점하지 않는다.
    let _checksum_never_drops = hits.iter().any(|hit| hit.checksum_ok || !hit.checksum_ok);
    (records, hits, marks)
}

/// 계좌번호로 남은 번호와 겹치는 일련번호 후보는 계좌번호가 이기도록 뺀다.
fn drop_serial_over_account(hits: &mut Vec<Hit>, record: u32) {
    let accounts: Vec<String> =
        hits.iter().filter(|hit| hit.record == record && hit.kind == FindingKind::Account).map(|hit| digits_only(&hit.value)).collect();
    if accounts.is_empty() {
        return;
    }
    hits.retain(|hit| {
        if hit.record != record || hit.kind != FindingKind::Serial {
            return true;
        }
        let own = digits_only(&hit.value);
        !accounts.iter().any(|account| account.contains(&own) || own.contains(account.as_str()))
    });
}

fn digits_only(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_digit()).collect()
}

/// 흔한 성씨. 이름 꼴을 알아볼 때만 쓰는 일반 상식 목록이다.
const SURNAMES: &str = "김이박최정강조윤장임한오서신권황안송류유홍전고문양손배백허남심노하곽성차주우구민나진지엄채원천방공현함변염여추도소석선설마길연위표명기반왕금옥육인맹제모탁국";
const SURNAMES_TWO: [&str; 8] = ["남궁", "황보", "제갈", "사공", "선우", "서문", "독고", "동방"];
const NAME_COLUMN_MIN: usize = 3;
const HEADER_SEARCH_ROWS: usize = 5;
/// 열의 빈 칸이 아닌 값 가운데 이름 꼴의 비율이 이 값(열 중 10칸당) 이상이어야 이름 열로 본다.
const NAME_COLUMN_TENTHS: usize = 7;

/// 성씨로 시작하는 한글 2~4자(성씨 한 글자+이름 한두 글자, 두 글자 성씨+이름 한두 글자).
pub(crate) fn looks_like_person_name(value: &str) -> bool {
    let chars: Vec<char> = value.trim().chars().collect();
    if !(2..=4).contains(&chars.len()) || !chars.iter().all(|ch| ('가'..='힣').contains(ch)) {
        return false;
    }
    let two: String = chars.iter().take(2).collect();
    if chars.len() >= 3 && SURNAMES_TWO.contains(&two.as_str()) {
        return chars.len() <= 4;
    }
    chars.len() <= 3 && SURNAMES.contains(chars[0])
}

/// 엑셀 한 열이 대부분 사람 이름 꼴이면 헤더가 없어도 그 칸들을 이름으로 본다.
fn push_name_columns(records: &[Record], hits: &mut Vec<Hit>, marks: &mut [Mark]) {
    // (시트, 열) -> 이름 꼴 칸들 (기록 번호, 위치, 숨김, 값)
    type Column = (usize, Vec<(usize, Location, bool, String)>);
    let mut columns: BTreeMap<(u32, u32), Column> = BTreeMap::new();
    for (index, record) in records.iter().enumerate() {
        for field in &record.cells {
            let Location::SheetCell { sheet, col, .. } = field.location else {
                continue;
            };
            let value = field.text.trim();
            // '성명'처럼 이름 꼴인 이름표는 값이 아니다.
            if value.is_empty() || cells::label_of(value).is_some() {
                continue;
            }
            let entry = columns.entry((sheet, col)).or_insert_with(|| (0, Vec::new()));
            entry.0 += 1;
            if looks_like_person_name(value) {
                entry.1.push((index, field.location.clone(), field.hidden || record.hidden, value.to_string()));
            }
        }
    }
    for (_, (filled, names)) in columns {
        let distinct: std::collections::BTreeSet<&str> = names.iter().map(|item| item.3.as_str()).collect();
        if names.len() < NAME_COLUMN_MIN || distinct.len() < 2 || names.len() * 10 < filled * NAME_COLUMN_TENTHS {
            continue;
        }
        for (record, location, hidden, value) in names {
            if let Some(mark) = marks.get_mut(record) {
                mark.has_name = true;
            }
            hits.push(Hit {
                kind: FindingKind::Name,
                value,
                record: record as u32,
                location,
                hidden,
                role: records[record].role,
                reference: false,
                checksum_ok: false,
                span: None,
            });
        }
    }
}

fn keep_hit(raw: &RawHit, text: &str, profile: &Profile) -> bool {
    match raw.kind {
        FindingKind::Rrn => !profile.rrn_blocks.iter().any(|word| text.contains(word)),
        FindingKind::Account => account_allowed(text, raw.start, profile),
        FindingKind::Mobile | FindingKind::Landline | FindingKind::Email | FindingKind::Ip => true,
        FindingKind::Org | FindingKind::Serial => true,
        // 주소·생년월일은 칸 이름으로, 이름은 열 전체로, 얼굴은 사진에서 따로 찾는다.
        FindingKind::Address | FindingKind::Birth | FindingKind::Name | FindingKind::Face => false,
        FindingKind::CheckName | FindingKind::CheckNumber | FindingKind::CheckWord => false,
    }
}

fn account_allowed(text: &str, at: usize, profile: &Profile) -> bool {
    let keyword = nearest(text, profile.account_keywords, at);
    let block = nearest(text, profile.account_blocks, at);
    match (keyword, block) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(keyword_at), Some(block_at)) => block_at >= keyword_at,
    }
}

fn nearest(text: &str, words: &[&str], at: usize) -> Option<usize> {
    let chars: Vec<char> = text.chars().collect();
    let mut best: Option<usize> = None;
    for word in words {
        let needle: Vec<char> = word.chars().collect();
        if needle.is_empty() || needle.len() > chars.len() {
            continue;
        }
        let mut index = 0;
        while index + needle.len() <= chars.len() {
            if chars[index..index + needle.len()] == needle[..] {
                let distance = if index >= at { index - at } else { at - index };
                best = Some(best.map_or(distance, |current| current.min(distance)));
            }
            index += 1;
        }
    }
    best
}

fn push_addresses(hits: &mut Vec<Hit>, record: &Record, text: &str, id: u32, profile: &Profile) {
    for field in &record.cells {
        let header = field.header.as_deref().unwrap_or("");
        let value = field.text.trim();
        if value.is_empty() || !profile.matches_any(header, profile.address_labels) {
            continue;
        }
        hits.push(address_hit(value, id, field.location.clone(), field.hidden || record.hidden, record.role));
        return;
    }
    if let Some(value) = address_phrase(text, profile.address_labels) {
        hits.push(address_hit(&value, id, record.location.clone(), record.hidden, record.role));
    }
}

fn push_births(hits: &mut Vec<Hit>, record: &Record, text: &str, id: u32, profile: &Profile) {
    for field in &record.cells {
        let header = field.header.as_deref().unwrap_or("");
        if !profile.matches_any(header, profile.birth_labels) {
            continue;
        }
        if let Some(value) = detect::entire_birth(field.text.trim(), profile) {
            hits.push(birth_hit(&value, id, field.location.clone(), field.hidden || record.hidden, record.role));
            return;
        }
    }
    if let Some(phrase) = address_phrase(text, profile.birth_labels) {
        if let Some(value) = detect::entire_birth(phrase.trim(), profile) {
            hits.push(birth_hit(&value, id, record.location.clone(), record.hidden, record.role));
        }
    }
}

fn birth_hit(value: &str, record: u32, location: Location, hidden: bool, role: Role) -> Hit {
    Hit {
        kind: FindingKind::Birth,
        value: value.to_string(),
        record,
        location,
        hidden,
        role,
        reference: false,
        checksum_ok: false,
        span: None,
    }
}

fn address_hit(value: &str, record: u32, location: Location, hidden: bool, role: Role) -> Hit {
    Hit {
        kind: FindingKind::Address,
        value: value.to_string(),
        record,
        location,
        hidden,
        role,
        reference: true,
        checksum_ok: false,
        span: None,
    }
}

fn mark_record(record: &Record, text: &str, profile: &Profile) -> Mark {
    let mut mark = Mark {
        has_name: false,
        has_student: false,
        has_guardian: false,
        has_grade: false,
        has_class: false,
        has_sensitive: false,
        noted_staff: false,
    };
    for field in &record.cells {
        let value = field.text.trim();
        let Some(header) = field.header.as_deref() else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        let kinds = profile.kinds_of_header(header);
        if kinds.contains(&ColumnKind::StudentName) || profile.matches_any(header, profile.student_labels) {
            mark.has_student = true;
            mark.has_name = true;
        }
        if kinds.contains(&ColumnKind::Name) || profile.matches_any(header, profile.name_labels) {
            mark.has_name = true;
        }
        if kinds.contains(&ColumnKind::GuardianName) || profile.matches_any(header, profile.guardian_name_labels) {
            mark.has_name = true;
            mark.has_guardian = true;
        }
        if kinds.contains(&ColumnKind::Guardian) {
            mark.has_guardian = true;
        }
        if kinds.contains(&ColumnKind::Grade) || profile.matches_any(header, profile.grade_labels) {
            mark.has_grade = true;
        }
        if kinds.contains(&ColumnKind::Class) || profile.matches_any(header, profile.class_labels) {
            mark.has_class = true;
        }
        if kinds.contains(&ColumnKind::Sensitive) {
            mark.has_sensitive = true;
        }
        if kinds.contains(&ColumnKind::Staff) {
            mark.noted_staff = true;
        }
    }
    if value_after(text, profile.student_labels).is_some() {
        mark.has_student = true;
        mark.has_name = true;
    }
    if value_after(text, profile.name_labels).is_some() {
        mark.has_name = true;
    }
    if value_after(text, profile.guardian_name_labels).is_some() {
        mark.has_name = true;
        mark.has_guardian = true;
    }
    if value_after(text, profile.grade_labels).is_some() {
        mark.has_grade = true;
    }
    if value_after(text, profile.class_labels).is_some() {
        mark.has_class = true;
    }
    if profile.sensitive_words.iter().any(|word| contains_token(text, word)) {
        mark.has_sensitive = true;
    }
    if contains_token(text, "보호자") {
        mark.has_guardian = true;
    }
    if profile.staff_words.iter().any(|word| contains_token(text, word)) {
        mark.noted_staff = true;
    }
    mark
}

fn apply_references(hits: &mut [Hit]) {
    for hit in hits.iter_mut() {
        if matches!(hit.kind, FindingKind::Ip | FindingKind::Address) {
            hit.reference = true;
        }
    }
    for kind in [FindingKind::Mobile, FindingKind::Landline, FindingKind::Email] {
        let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, hit) in hits.iter().enumerate() {
            if hit.kind == kind {
                groups.entry(normalize(kind, &hit.value)).or_default().push(index);
            }
        }
        for indexes in groups.into_values() {
            let body_records = indexes
                .iter()
                .filter(|index| hits[**index].role == Role::Body)
                .map(|index| hits[*index].record)
                .collect::<std::collections::BTreeSet<_>>();
            let boilerplate = indexes.iter().any(|index| hits[*index].role != Role::Body);
            let repeated = body_records.len() >= 2 || (body_records.len() == 1 && boilerplate) || body_records.is_empty();
            if repeated {
                for index in indexes {
                    hits[index].reference = true;
                }
            }
        }
    }
}

fn normalize(kind: FindingKind, value: &str) -> String {
    match kind {
        FindingKind::Email => value.trim().to_ascii_lowercase(),
        _ => value.chars().filter(|ch| ch.is_ascii_digit()).collect(),
    }
}

struct Piece {
    start: usize,
    end: usize,
    location: Location,
    hidden: bool,
}

/// 기록 하나의 글. 후보의 글자 범위(span)는 이 글 기준이다.
pub(crate) fn record_text(record: &Record) -> String {
    record_view(record).0
}

fn record_view(record: &Record) -> (String, Vec<Piece>) {
    let mut text = String::new();
    let mut pieces = Vec::new();
    for (index, field) in record.cells.iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        let start = text.chars().count();
        if let Some(header) = &field.header {
            if !header.is_empty() {
                text.push_str(header);
                text.push(':');
            }
        }
        text.push_str(&field.text);
        pieces.push(Piece {
            start,
            end: text.chars().count(),
            location: field.location.clone(),
            hidden: field.hidden,
        });
    }
    (text, pieces)
}

fn place(pieces: &[Piece], start: usize, record: &Record) -> (Location, bool) {
    for piece in pieces {
        if start >= piece.start && start < piece.end {
            return (piece.location.clone(), piece.hidden);
        }
    }
    (record.location.clone(), record.hidden)
}

fn bind_headers(records: &[Record], profile: &Profile) -> Vec<Record> {
    let mut out = Vec::new();
    let mut index = 0;
    while index < records.len() {
        let Some(key) = table_key(&records[index]) else {
            out.push(records[index].clone());
            index += 1;
            continue;
        };
        let mut end = index + 1;
        while end < records.len() && table_key(&records[end]) == Some(key) {
            end += 1;
        }
        let group = &records[index..end];
        // 표 위에 제목 줄이 있어도 앞의 몇 줄에서 머리글 줄을 찾는다.
        let head = group.iter().take(HEADER_SEARCH_ROWS).position(|row| is_header_row(row, profile));
        if let Some(head) = head.filter(|head| head + 1 < group.len()) {
            out.extend(group[..=head].iter().cloned());
            for row in &group[head + 1..] {
                out.push(apply_headers(row, &group[head]));
            }
        } else {
            out.extend(group.iter().cloned());
        }
        index = end;
    }
    out
}

/// 엑셀은 빈 칸이 빠진 채 읽히므로 순서가 아니라 열 번호로 머리글을 맞춘다.
fn apply_headers(row: &Record, head: &Record) -> Record {
    let mut copy = row.clone();
    for (index, cell) in copy.cells.iter_mut().enumerate() {
        if cell.header.is_none() {
            let found = match cell.location {
                Location::SheetCell { col, .. } => {
                    head.cells.iter().find(|top| matches!(top.location, Location::SheetCell { col: at, .. } if at == col))
                }
                _ => head.cells.get(index),
            };
            if let Some(header) = found.map(|top| top.text.trim()) {
                if !header.is_empty() {
                    cell.header = Some(header.to_string());
                }
            }
        }
    }
    copy
}

fn is_header_row(record: &Record, profile: &Profile) -> bool {
    let cells: Vec<&str> = record.cells.iter().map(|cell| cell.text.trim()).filter(|cell| !cell.is_empty()).collect();
    if cells.is_empty() || !cells.iter().any(|cell| is_pure_label(cell, profile)) {
        return false;
    }
    cells.iter().all(|cell| looks_like_header_token(cell))
}

fn looks_like_header_token(text: &str) -> bool {
    text.chars().count() <= 24 && !text.contains(':') && !text.contains('@') && !text.chars().any(|ch| ch.is_ascii_digit())
}

fn is_pure_label(text: &str, profile: &Profile) -> bool {
    if text.chars().count() > 24 || text.contains(':') || text.contains('：') || text.chars().any(|ch| ch.is_ascii_digit()) {
        return false;
    }
    !profile.kinds_of_header(text).is_empty() || cells::label_of(text).is_some()
}

fn table_key(record: &Record) -> Option<u64> {
    match record.location {
        Location::Line { .. } => Some(1),
        Location::SheetCell { sheet, .. } => Some(10_000 + sheet as u64),
        Location::TableCell { table, .. } => Some(100_000 + table as u64),
        Location::Paragraph { .. } | Location::Page { .. } => None,
    }
}

fn address_phrase(text: &str, labels: &[&str]) -> Option<String> {
    if let Some(value) = value_after(text, labels) {
        return Some(value);
    }
    for label in labels {
        if let Some(value) = take_loose(text, label) {
            return Some(value);
        }
    }
    None
}

fn take_loose(text: &str, label: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let needle: Vec<char> = label.chars().collect();
    if needle.is_empty() {
        return None;
    }
    let mut index = 0;
    while index + needle.len() <= chars.len() {
        if chars[index..index + needle.len()] == needle[..] && word_before(&chars, index) {
            let mut cursor = index + needle.len();
            if !matches!(chars.get(cursor).copied(), Some(' ' | '\t')) {
                index += 1;
                continue;
            }
            while cursor < chars.len() && chars[cursor].is_whitespace() {
                cursor += 1;
            }
            let start = cursor;
            while cursor < chars.len() && chars[cursor] != '\n' {
                cursor += 1;
            }
            let value: String = chars[start..cursor].iter().collect();
            let value = value.trim().trim_end_matches(['.', ',']).trim().to_string();
            if value.chars().count() >= 2 {
                return Some(value);
            }
        }
        index += 1;
    }
    None
}

fn value_after(text: &str, labels: &[&str]) -> Option<String> {
    for label in labels {
        if let Some(value) = take_value(text, label) {
            return Some(value);
        }
    }
    None
}

fn take_value(text: &str, label: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let needle: Vec<char> = label.chars().collect();
    if needle.is_empty() {
        return None;
    }
    let mut index = 0;
    while index + needle.len() <= chars.len() {
        if chars[index..index + needle.len()] == needle[..] && word_before(&chars, index) {
            let mut cursor = index + needle.len();
            while cursor < chars.len() && chars[cursor].is_whitespace() {
                cursor += 1;
            }
            if matches!(chars.get(cursor).copied(), Some(':' | '：')) {
                cursor += 1;
                while cursor < chars.len() && chars[cursor].is_whitespace() {
                    cursor += 1;
                }
                let start = cursor;
                while cursor < chars.len() && chars[cursor] != '\n' {
                    cursor += 1;
                }
                let value: String = chars[start..cursor].iter().collect();
                let value = value.trim().to_string();
                if !value.is_empty() {
                    return Some(value);
                }
            }
        }
        index += 1;
    }
    None
}

fn contains_token(text: &str, word: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let needle: Vec<char> = word.chars().collect();
    if needle.is_empty() || needle.len() > chars.len() {
        return false;
    }
    let mut index = 0;
    while index + needle.len() <= chars.len() {
        if chars[index..index + needle.len()] == needle[..] && word_before(&chars, index) && word_after(&chars, index + needle.len()) {
            return true;
        }
        index += 1;
    }
    false
}

fn word_before(chars: &[char], index: usize) -> bool {
    index == 0 || !is_word(chars[index - 1])
}

fn word_after(chars: &[char], index: usize) -> bool {
    index >= chars.len() || !is_word(chars[index])
}

fn is_word(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ('가'..='힣').contains(&ch)
}
