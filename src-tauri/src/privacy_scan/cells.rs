//! 표와 칸의 이름표(성명·명단·번호·계좌 등)를 보고 그 아래 칸이나 옆 칸을 살핀다.
//! 값이 또렷하면 후보로, 애매하면 '확인 필요'로 둔다. 확인 필요는 점수를 더하지 않는다.

use crate::privacy_scan::context::{looks_like_person_name, Hit, Mark};
use crate::privacy_scan::model::{Field, FindingKind, Location, Record};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Name,
    Account,
    Number,
    Sensitive,
}

/// 이름표가 이 말로 끝나면 사람 이름 칸이다. '학생 성명', '신청 대상자'처럼 앞말이 붙어도 맞는다.
const NAME_ENDS: [&str; 14] = [
    "성명", "이름", "성함", "명단", "대상자", "신청인", "신청자", "참가자", "수령인", "예금주", "담당자", "학생명", "보호자명", "보호자",
];
/// 사람이 아닌 것의 이름 칸.
const NOT_PERSON: [&str; 9] = ["파일", "사업", "과목", "학교", "기관", "업체", "상품", "품목", "프로그램"];
/// '번호'로 끝나도 여기 말이 있으면 다른 규칙이 맡거나 개인 번호가 아니다.
const NOT_PERSONAL_NUMBER: [&str; 11] = ["전화", "연락", "휴대", "우편", "문서", "법인", "사업자", "주문", "계약", "제품", "거래"];
/// 민감한 말 뒤에 이 말이 와도 이름표로 본다. '상담 요청' 같은 값은 이름표가 아니다.
const LABEL_TAILS: [&str; 7] = ["", "내용", "내역", "사항", "번호", "여부", "액"];
const SENSITIVE_WORDS: [&str; 10] = ["주민", "상담", "성적", "장애", "건강", "질병", "병력", "급여", "수급", "징계"];
/// 값이 없다는 뜻으로 적는 말.
const BLANKS: [&str; 7] = ["-", "없음", "미정", "해당없음", "해당사항없음", "x", "o"];
const LABEL_MAX: usize = 12;

fn squeeze(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

/// 칸의 글이 이름표인지 본다. 띄어 쓴 '성 명'도 같게 본다.
pub fn label_of(text: &str) -> Option<Label> {
    let key = squeeze(text);
    let key = key.trim_end_matches([':', '：']);
    // 괄호 설명은 뺀다. 예: 성명(한글)
    let key = key.split(['(', '（']).next().unwrap_or_default();
    if key.is_empty() || key.chars().count() > LABEL_MAX || key.chars().any(|ch| ch.is_ascii_digit()) {
        return None;
    }
    if key.contains("계좌") {
        return Some(Label::Account);
    }
    let tail = LABEL_TAILS.iter().any(|tail| key.strip_suffix(tail).is_some_and(|head| SENSITIVE_WORDS.iter().any(|word| head.ends_with(word))));
    if tail || (key.contains("주민") && key.ends_with("번호")) {
        return Some(Label::Sensitive);
    }
    if NAME_ENDS.iter().any(|end| key.ends_with(end)) && !NOT_PERSON.iter().any(|word| key.contains(word)) {
        return Some(Label::Name);
    }
    let numbered = key.ends_with("번호") || key == "학번" || key == "사번";
    if numbered && !NOT_PERSONAL_NUMBER.iter().any(|word| key.contains(word)) {
        return Some(Label::Number);
    }
    None
}

/// PDF처럼 칸이 없는 글: 이름표만 늘어선 줄 다음에, 낱말 수가 같은 줄은 칸으로 나눠 이름표를 붙인다.
pub fn split_lines(records: &[Record]) -> Vec<Record> {
    let mut header: Option<(u32, Vec<String>)> = None;
    records
        .iter()
        .map(|record| {
            let (Location::Page { page, .. }, [line]) = (&record.location, record.cells.as_slice()) else {
                return record.clone();
            };
            let words: Vec<&str> = line.text.split_whitespace().collect();
            if words.len() >= 2 && words.iter().any(|word| label_of(word).is_some()) && !words.iter().any(|word| word.chars().any(|ch| ch.is_ascii_digit())) {
                header = Some((*page, words.iter().map(|word| word.to_string()).collect()));
                return record.clone();
            }
            match &header {
                Some((at, names)) if at == page && names.len() == words.len() => {
                    let mut copy = record.clone();
                    copy.cells = words
                        .iter()
                        .zip(names)
                        .map(|(word, name)| Field {
                            header: Some(name.clone()),
                            text: word.to_string(),
                            location: line.location.clone(),
                            hidden: line.hidden,
                        })
                        .collect();
                    copy
                }
                _ => record.clone(),
            }
        })
        .collect()
}

pub fn push_cell_hits(records: &[Record], hits: &mut Vec<Hit>, marks: &mut [Mark]) {
    for (index, record) in records.iter().enumerate() {
        let mut left: Option<Label> = None;
        let mut left_col: Option<u32> = None;
        for field in &record.cells {
            let value = field.text.trim();
            // 엑셀에서 빈 칸을 건너뛴 칸은 옆 칸이 아니다.
            if let Location::SheetCell { col, .. } = field.location {
                if left_col.is_some_and(|at| at + 1 != col) {
                    left = None;
                }
                left_col = Some(col);
            }
            let own = label_of(value);
            let label = field.header.as_deref().and_then(label_of).or(if own.is_none() { left } else { None });
            left = own;
            let in_table = matches!(field.location, Location::SheetCell { .. } | Location::TableCell { .. }) || field.header.is_some();
            if !in_table || own.is_some() || value.is_empty() || BLANKS.contains(&squeeze(value).to_lowercase().as_str()) {
                continue;
            }
            let Some(kind) = judge_cell(label, value, field, hits, index as u32) else {
                continue;
            };
            if kind == FindingKind::Name {
                if let Some(mark) = marks.get_mut(index) {
                    mark.has_name = true;
                }
            }
            hits.push(Hit {
                kind,
                value: value.to_string(),
                record: index as u32,
                location: field.location.clone(),
                hidden: field.hidden || record.hidden,
                role: record.role,
                reference: false,
                checksum_ok: false,
                span: None,
            });
        }
    }
}

fn judge_cell(label: Option<Label>, value: &str, field: &Field, hits: &[Hit], record: u32) -> Option<FindingKind> {
    let digits = value.chars().filter(|ch| ch.is_ascii_digit()).count();
    // 이 칸에서 이미 잡은 것이 있으면 겹쳐 세지 않는다.
    let taken = hits.iter().any(|hit| {
        hit.record == record && hit.location == field.location && !hit.value.is_empty() && value.contains(hit.value.as_str())
    });
    if taken {
        return None;
    }
    match label {
        Some(Label::Name) => {
            if value.split([',', '/', '·', '\n']).any(looks_like_person_name) {
                Some(FindingKind::Name)
            } else if value.chars().count() <= 20 && value.chars().any(char::is_alphabetic) {
                Some(FindingKind::CheckName)
            } else {
                None
            }
        }
        Some(Label::Account) if digits >= 6 => Some(FindingKind::CheckNumber),
        Some(Label::Number) if digits >= 4 => Some(FindingKind::CheckNumber),
        Some(Label::Sensitive) => Some(FindingKind::CheckWord),
        _ if SENSITIVE_WORDS.iter().any(|word| value.contains(word)) => Some(FindingKind::CheckWord),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{label_of, Label};
    use crate::privacy_scan::inspect;
    use crate::privacy_scan::model::{ExtractedDocument, Field, FindingKind, Grade, Location, Record, Role, ScanResult};

    fn table(rows: &[&[&str]]) -> ScanResult {
        let records = rows
            .iter()
            .enumerate()
            .map(|(row, cells)| Record {
                location: Location::TableCell { table: 1, row: row as u32 + 1, col: 1 },
                role: Role::Body,
                hidden: false,
                cells: cells
                    .iter()
                    .enumerate()
                    .map(|(col, text)| Field {
                        header: None,
                        text: text.to_string(),
                        location: Location::TableCell { table: 1, row: row as u32 + 1, col: col as u32 + 1 },
                        hidden: false,
                    })
                    .collect(),
            })
            .collect();
        inspect(&ExtractedDocument::complete(records))
    }

    fn lines(text: &[&str]) -> ScanResult {
        let records = text
            .iter()
            .enumerate()
            .map(|(at, line)| {
                let location = Location::Page { page: 1, line: at as u32 + 1 };
                Record {
                    location: location.clone(),
                    role: Role::Body,
                    hidden: false,
                    cells: vec![Field { header: None, text: line.to_string(), location, hidden: false }],
                }
            })
            .collect();
        inspect(&ExtractedDocument::complete(records))
    }

    fn count(result: &ScanResult, kind: FindingKind) -> u32 {
        result.types.iter().find(|item| item.kind == kind).map_or(0, |item| item.count)
    }

    #[test]
    fn reads_labels() {
        assert_eq!(label_of("성 명"), Some(Label::Name));
        assert_eq!(label_of("참가자 명단"), Some(Label::Name));
        assert_eq!(label_of("성명(한글)"), Some(Label::Name));
        assert_eq!(label_of("은행 / 계좌번호"), Some(Label::Account));
        assert_eq!(label_of("학번"), Some(Label::Number));
        assert_eq!(label_of("파일 이름"), None);
        assert_eq!(label_of("연번"), None);
        assert_eq!(label_of("문서번호"), None);
        assert_eq!(label_of("법인등록번호"), None);
        assert_eq!(label_of("주민등록번호"), Some(Label::Sensitive));
        assert_eq!(label_of("상담 요청"), None);
    }

    #[test]
    fn name_under_header_below_a_title_row() {
        let result = table(&[&["2026 방과후 신청"], &["연번", "성 명", "학번"], &["1", "김하늘", "20314"], &["2", "Tom", "-"]]);
        assert_eq!(count(&result, FindingKind::Name), 1);
        assert_eq!(count(&result, FindingKind::CheckName), 1);
        assert_eq!(count(&result, FindingKind::CheckNumber), 1);
    }

    #[test]
    fn value_beside_a_label() {
        let result = table(&[&["신청인", "박구름", "관리번호", "A-10293"]]);
        assert_eq!(count(&result, FindingKind::Name), 1);
        assert_eq!(count(&result, FindingKind::CheckNumber), 1);
    }

    #[test]
    fn suspects_alone_are_not_clear() {
        let result = table(&[&["비고"], &["상담 요청"]]);
        assert_eq!(count(&result, FindingKind::CheckWord), 1);
        assert_eq!(result.grade, Grade::Possible);
        assert_eq!(result.score, 0);
    }

    #[test]
    fn short_account_is_only_a_suspect() {
        let result = table(&[&["계좌번호"], &["12345678"]]);
        assert_eq!(count(&result, FindingKind::Account), 0);
        assert_eq!(count(&result, FindingKind::CheckNumber), 1);
    }

    #[test]
    fn pdf_lines_under_a_header_line() {
        let result = lines(&["지급 내역", "성명 은행 계좌번호", "박구름 국민 000000-00-000000"]);
        assert_eq!(count(&result, FindingKind::Name), 1);
        assert_eq!(count(&result, FindingKind::Account), 1);
    }

    #[test]
    fn plain_sentences_stay_clear() {
        let result = lines(&["상담 주간 안내", "성적 처리 일정"]);
        assert!(result.types.is_empty());
    }

    #[test]
    fn blank_cells_do_not_shift_headers() {
        let rows: [&[(u32, &str)]; 4] = [
            &[(1, "연번"), (2, "성명"), (3, "계좌번호")],
            &[(1, "1"), (2, "김하늘"), (3, "301-0000-1234-11")],
            &[(2, "이바다"), (3, "000-12-345678")],
            &[(2, "박구름")],
        ];
        let records = rows
            .iter()
            .enumerate()
            .map(|(at, cells)| {
                let row = at as u32 + 1;
                Record {
                    location: Location::SheetCell { sheet: 1, row, col: 1 },
                    role: Role::Body,
                    hidden: false,
                    cells: cells
                        .iter()
                        .map(|(col, text)| Field { header: None, text: text.to_string(), location: Location::SheetCell { sheet: 1, row, col: *col }, hidden: false })
                        .collect(),
                }
            })
            .collect();
        let result = inspect(&ExtractedDocument::complete(records));
        assert_eq!(count(&result, FindingKind::Name), 3);
        assert_eq!(count(&result, FindingKind::Account), 2);
        assert_eq!(count(&result, FindingKind::CheckNumber), 0);
    }
}
