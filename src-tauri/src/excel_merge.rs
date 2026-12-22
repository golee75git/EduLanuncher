//! 엑셀 통합용 표 읽기·저장.
//!
//! 읽기: `.xlsx`(첫 시트)와 `.csv`(UTF-8, 한글 엑셀의 CP949)를 표로 읽는다. 공개 표준 ECMA-376(Office Open XML)만 보고
//! `zip` + `quick-xml`로 직접 읽으며, 원본은 읽기 전용으로만 연다.
//! 수식은 계산하지 않고 저장된 캐시값(`<v>`)만 읽는다. 외부 링크·매크로는 따라가지 않는다.
//!
//! 저장: 표를 새 `.xlsx` 한 개로 쓴다(`write_xlsx_new`). 최소 OOXML만 만들고, 글자는 모두
//! 문자열 셀(`inlineStr`)로 두므로 `=`·`+`·`-`·`@`로 시작해도 수식이 되지 않는다.
//! 이미 있는 파일은 덮어쓰지 않는다. 매크로·외부 링크·문서 속성은 넣지 않는다.
//!
//! 통합: 첫 파일의 첫 줄을 제목 줄로 삼고, 다른 파일은 제목 이름(공백·대소문자 무시)으로 열을 맞춰
//! 세로로 잇는다(`merge_tables`). 커맨드는 `excel_merge_glance`(파일 하나 미리 보기)와
//! `excel_merge_run`(통합 실행)이며, 파일은 path_grant 번호로만 받고 결과는 첫 파일 옆에 새 파일로 만든다.
//!
//! 병합: 기준 파일의 키 열로 다른 파일의 줄을 찾고, 고른 열의 빈 칸에만 값을 넣는다(`join_tables`).
//! 미리보기는 `excel_join_look`, 저장은 `excel_join_save`다. 보여줄 값은 40줄까지만 돌려준다.
//!
//! 오류 문구에는 경로나 셀 내용을 넣지 않는다.
//! 설계: docs/excel-merge-design-2026-11-23.md

use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::path_grant;

pub const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;
const MAX_PART_BYTES: u64 = 64 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 96 * 1024 * 1024;
const MAX_ENTRIES: usize = 256;
pub const MAX_ROWS: usize = 50_000;
pub const MAX_COLUMNS: usize = 200;
const MAX_CELL_CHARS: usize = 32_767;
const READ_FAIL: &str = "엑셀 파일을 읽지 못했습니다.";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Cell {
    #[default]
    Empty,
    Text(String),
    Number(String),
}

impl Cell {
    pub fn is_blank(&self) -> bool {
        match self {
            Cell::Empty => true,
            Cell::Text(text) => text.trim().is_empty(),
            Cell::Number(_) => false,
        }
    }

    fn text(value: String) -> Cell {
        if value.is_empty() {
            Cell::Empty
        } else {
            Cell::Text(clip_chars(&value, MAX_CELL_CHARS))
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SheetTable {
    /// 완전히 빈 줄은 빼고, 줄 끝의 빈 칸도 뺀 표
    pub rows: Vec<Vec<Cell>>,
    /// 행·열 상한 때문에 일부를 잘랐으면 true
    pub limited: bool,
    /// `rows`의 각 줄이 원본 시트에서 몇 번째 줄이었는지(1부터). xlsx에서만 채운다
    pub lines: Vec<u32>,
    /// 시트에 있던 수식. 맞추기에는 쓰지 않는다.
    pub formulas: Vec<StoredFormula>,
}

/// 칸에 적힌 수식. 결과 파일에서 값을 넣지 않은 칸에만 다시 붙인다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFormula {
    pub line: u32,
    pub column: usize,
    /// 같은 묶음으로 이어진 수식이면 그 묶음 번호
    pub group: Option<u32>,
    pub markup: String,
}

pub fn read_table(path: &Path) -> Result<SheetTable, String> {
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "xlsx" => read_xlsx(path),
        "csv" => read_csv(path),
        _ => Err("xlsx 또는 csv 파일만 읽을 수 있습니다. 엑셀에서 xlsx로 저장해 주세요.".into()),
    }
}

/// xlsx는 `sheet` 이름의 시트를 읽고, 다른 형식은 시트 이름을 쓰지 않는다.
fn read_slot_sheet(path: &Path, sheet: Option<&str>) -> Result<SheetTable, String> {
    match path_ext(path).as_str() {
        "pdf" => {
            let parsed = crate::pdf_sheet::read_rows(path)?;
            Ok(labels_to_table(parsed.rows, parsed.limited))
        }
        "xlsx" => read_xlsx_sheet(path, sheet),
        _ => read_table(path),
    }
}

fn labels_to_table(rows: Vec<Vec<String>>, mut limited: bool) -> SheetTable {
    let mut out = Vec::new();
    for row in rows {
        if out.len() >= MAX_ROWS {
            limited = true;
            break;
        }
        let mut cells = Vec::new();
        for label in row {
            if cells.len() >= MAX_COLUMNS {
                limited = true;
                break;
            }
            cells.push(Cell::text(label));
        }
        if cells.iter().all(|cell| cell.is_blank()) {
            continue;
        }
        out.push(cells);
    }
    SheetTable { rows: out, limited, lines: Vec::new(), formulas: Vec::new() }
}

fn path_ext(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .unwrap_or_default()
}

fn spreadsheet_base(path: &Path) -> bool {
    matches!(path_ext(path).as_str(), "xlsx" | "csv")
}

// ---------------------------------------------------------------- xlsx

pub fn read_xlsx(path: &Path) -> Result<SheetTable, String> {
    read_xlsx_sheet(path, None)
}

/// 통합 문서에서 보이는 시트 이름을 차례대로 돌려준다. 숨긴 시트는 뺀다.
pub fn xlsx_sheet_names(path: &Path) -> Result<Vec<String>, String> {
    let meta = std::fs::metadata(path).map_err(|_| READ_FAIL.to_string())?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return Err(READ_FAIL.into());
    }
    let file = File::open(path).map_err(|_| READ_FAIL.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|_| READ_FAIL.to_string())?;
    if archive.len() > MAX_ENTRIES {
        return Err(READ_FAIL.into());
    }
    let mut budget = 0u64;
    let workbook = read_part(&mut archive, "xl/workbook.xml", &mut budget)?.unwrap_or_default();
    Ok(workbook_sheets(&workbook)
        .into_iter()
        .filter(|sheet| !sheet.hidden)
        .map(|sheet| sheet.name)
        .collect())
}

/// `sheet`가 있으면 그 이름의 시트를, 없거나 못 찾으면 첫 시트를 읽는다.
pub fn read_xlsx_sheet(path: &Path, sheet: Option<&str>) -> Result<SheetTable, String> {
    let meta = std::fs::metadata(path).map_err(|_| READ_FAIL.to_string())?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return Err(READ_FAIL.into());
    }
    let file = File::open(path).map_err(|_| READ_FAIL.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|_| READ_FAIL.to_string())?;
    if archive.len() > MAX_ENTRIES {
        return Err(READ_FAIL.into());
    }
    let mut names = Vec::new();
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|_| READ_FAIL.to_string())?;
        let name = entry.name().map_err(|_| READ_FAIL.to_string())?.replace('\\', "/");
        if name.contains("..") {
            return Err(READ_FAIL.into());
        }
        if entry.is_file() {
            names.push(name);
        }
    }
    let mut budget = 0u64;
    let workbook = read_part(&mut archive, "xl/workbook.xml", &mut budget)?.unwrap_or_default();
    let rels = read_part(&mut archive, "xl/_rels/workbook.xml.rels", &mut budget)?.unwrap_or_default();
    let sheet_name = match sheet.map(str::trim).filter(|wanted| !wanted.is_empty()) {
        Some(wanted) => named_sheet_path(&workbook, &rels, wanted).ok_or_else(|| READ_FAIL.to_string())?,
        None => first_sheet_path(&names, &workbook, &rels)?,
    };
    let shared_xml = read_part(&mut archive, "xl/sharedStrings.xml", &mut budget)?.unwrap_or_default();
    let styles_xml = read_part(&mut archive, "xl/styles.xml", &mut budget)?.unwrap_or_default();
    let sheet_xml = read_part(&mut archive, &sheet_name, &mut budget)?.ok_or_else(|| READ_FAIL.to_string())?;
    let shared = shared_strings(&shared_xml);
    let date_styles = date_style_flags(&styles_xml);
    let date1904 = uses_1904_dates(&workbook);
    Ok(parse_sheet(&sheet_xml, &shared, &date_styles, date1904))
}

fn read_part(archive: &mut ZipArchive<File>, name: &str, budget: &mut u64) -> Result<Option<String>, String> {
    if name.contains("..") || name.contains('\\') {
        return Err(READ_FAIL.into());
    }
    let entry = match archive.by_name(name) {
        Ok(entry) => entry,
        Err(_) => return Ok(None),
    };
    if entry.size() > MAX_PART_BYTES {
        return Err(READ_FAIL.into());
    }
    *budget = budget.saturating_add(entry.size());
    if *budget > MAX_TOTAL_BYTES {
        return Err(READ_FAIL.into());
    }
    let mut bytes = Vec::new();
    entry
        .take(MAX_PART_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| READ_FAIL.to_string())?;
    if bytes.len() as u64 > MAX_PART_BYTES {
        return Err(READ_FAIL.into());
    }
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

fn first_sheet_path(names: &[String], workbook: &str, rels: &str) -> Result<String, String> {
    if let Some(id) = first_sheet_rel_id(workbook) {
        if let Some(target) = rel_target(rels, &id) {
            return safe_sheet_path(&target).ok_or_else(|| READ_FAIL.to_string());
        }
    }
    names
        .iter()
        .filter(|name| {
            let lower = name.to_ascii_lowercase();
            lower.starts_with("xl/worksheets/sheet") && lower.ends_with(".xml")
        })
        .min()
        .cloned()
        .ok_or_else(|| READ_FAIL.to_string())
}

struct SheetRef {
    name: String,
    rel_id: String,
    hidden: bool,
    sheet_id: u32,
}

fn workbook_sheets(xml: &str) -> Vec<SheetRef> {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    let mut sheets = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(element) | Event::Empty(element)) if local_name(element.name().as_ref()) == "sheet" => {
                let mut sheet = SheetRef { name: String::new(), rel_id: String::new(), hidden: false, sheet_id: 0 };
                for attr in element.attributes().flatten() {
                    let value = attr.value.as_ref();
                    match local_name(attr.key.as_ref()) {
                        "name" => sheet.name = unescape_attr(value),
                        "id" => sheet.rel_id = value.trim().to_string(),
                        "sheetId" => sheet.sheet_id = value.trim().parse().unwrap_or(0),
                        "state" => sheet.hidden = value != "visible",
                        _ => {}
                    }
                }
                if !sheet.name.trim().is_empty() && !sheet.rel_id.is_empty() {
                    sheets.push(sheet);
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    sheets
}

fn named_sheet_path(workbook: &str, rels: &str, wanted: &str) -> Option<String> {
    let sheet = workbook_sheets(workbook).into_iter().find(|sheet| sheet.name.trim() == wanted)?;
    let target = rel_target(rels, &sheet.rel_id)?;
    safe_sheet_path(&target)
}

fn first_sheet_rel_id(xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(element) | Event::Empty(element)) if local_name(element.name().as_ref()) == "sheet" => {
                for attr in element.attributes().flatten() {
                    if local_name(attr.key.as_ref()) == "id" {
                        let id = attr.value.as_ref().trim().to_string();
                        if !id.is_empty() {
                            return Some(id);
                        }
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    None
}

fn uses_1904_dates(workbook: &str) -> bool {
    let mut reader = Reader::from_str(workbook);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(element) | Event::Empty(element)) if local_name(element.name().as_ref()) == "workbookPr" => {
                for attr in element.attributes().flatten() {
                    if local_name(attr.key.as_ref()) == "date1904" {
                        let value = attr.value.as_ref().to_ascii_lowercase();
                        return value == "1" || value == "true";
                    }
                }
                return false;
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    false
}

fn rel_target(xml: &str, id: &str) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(element) | Event::Empty(element)) if local_name(element.name().as_ref()) == "Relationship" => {
                let mut found = false;
                let mut target = String::new();
                for attr in element.attributes().flatten() {
                    match local_name(attr.key.as_ref()) {
                        "Id" => found = attr.value.as_ref().trim() == id,
                        "Target" => target = attr.value.as_ref().trim().to_string(),
                        _ => {}
                    }
                }
                if found && !target.is_empty() {
                    return Some(target);
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    None
}

fn safe_sheet_path(target: &str) -> Option<String> {
    let target = target.replace('\\', "/");
    if target.contains("..") || target.contains(':') {
        return None;
    }
    let trimmed = target.trim_start_matches('/');
    let full = if trimmed.starts_with("xl/") {
        trimmed.to_string()
    } else if trimmed.starts_with("worksheets/") {
        format!("xl/{trimmed}")
    } else {
        return None;
    };
    let rest = full.strip_prefix("xl/worksheets/")?;
    if rest.is_empty() || rest.contains('/') || !rest.to_ascii_lowercase().ends_with(".xml") {
        return None;
    }
    if !rest.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '_' || ch == '-') {
        return None;
    }
    Some(full)
}

fn shared_strings(xml: &str) -> Vec<String> {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    let mut items = Vec::new();
    let mut current = String::new();
    let mut in_item = false;
    let mut in_text = false;
    let mut phonetic = 0usize;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(element)) => match local_name(element.name().as_ref()) {
                "si" => {
                    in_item = true;
                    current.clear();
                }
                "rPh" if in_item => phonetic += 1,
                "t" if in_item && phonetic == 0 => in_text = true,
                _ => {}
            },
            Ok(Event::End(element)) => match local_name(element.name().as_ref()) {
                "si" => {
                    items.push(clip_chars(&current, MAX_CELL_CHARS));
                    current.clear();
                    in_item = false;
                    in_text = false;
                    phonetic = 0;
                }
                "rPh" => phonetic = phonetic.saturating_sub(1),
                "t" => in_text = false,
                _ => {}
            },
            Ok(Event::Text(text)) if in_text => {
                let raw: &str = text.as_ref();
                current.push_str(raw);
            }
            Ok(Event::GeneralRef(reference)) if in_text => push_reference(&mut current, &reference),
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    items
}

fn push_reference(out: &mut String, reference: &str) {
    let name: &str = reference;
    if let Some(number) = name.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok(),
            None => number.parse::<u32>().ok(),
        };
        if let Some(ch) = code.and_then(char::from_u32) {
            out.push(ch);
        }
        return;
    }
    match name {
        "amp" => out.push('&'),
        "lt" => out.push('<'),
        "gt" => out.push('>'),
        "quot" => out.push('"'),
        "apos" => out.push('\''),
        _ => {}
    }
}

/// `cellXfs`의 각 서식(번호 = 셀의 `s` 값)이 날짜·시간 표시인지
fn date_style_flags(xml: &str) -> Vec<bool> {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    let mut custom: Vec<(u32, String)> = Vec::new();
    let mut xf_ids: Vec<u32> = Vec::new();
    let mut in_cell_xfs = false;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(element)) => match local_name(element.name().as_ref()) {
                "cellXfs" => in_cell_xfs = true,
                "xf" if in_cell_xfs => xf_ids.push(num_fmt_id(&element)),
                _ => {}
            },
            Ok(Event::Empty(element)) => match local_name(element.name().as_ref()) {
                "numFmt" => {
                    let mut id = None;
                    let mut code = String::new();
                    for attr in element.attributes().flatten() {
                        match local_name(attr.key.as_ref()) {
                            "numFmtId" => id = attr.value.as_ref().trim().parse::<u32>().ok(),
                            "formatCode" => code = unescape_attr(attr.value.as_ref()),
                            _ => {}
                        }
                    }
                    if let Some(id) = id {
                        custom.push((id, code));
                    }
                }
                "xf" if in_cell_xfs => xf_ids.push(num_fmt_id(&element)),
                _ => {}
            },
            Ok(Event::End(element)) if local_name(element.name().as_ref()) == "cellXfs" => in_cell_xfs = false,
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    xf_ids
        .into_iter()
        .map(|id| match custom.iter().find(|(known, _)| *known == id) {
            Some((_, code)) => custom_is_date(code),
            None => builtin_is_date(id),
        })
        .collect()
}

fn num_fmt_id(element: &quick_xml::events::BytesStart<'_>) -> u32 {
    for attr in element.attributes().flatten() {
        if local_name(attr.key.as_ref()) == "numFmtId" {
            return attr.value.as_ref().trim().parse::<u32>().unwrap_or(0);
        }
    }
    0
}

fn unescape_attr(raw: &str) -> String {
    raw
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn builtin_is_date(id: u32) -> bool {
    matches!(id, 14..=22 | 27..=36 | 45..=47 | 50..=58)
}

fn custom_is_date(code: &str) -> bool {
    let mut quoted = false;
    let mut bracket = false;
    let mut escaped = false;
    for ch in code.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' | '_' | '*' if !quoted && !bracket => escaped = true,
            '"' if !bracket => quoted = !quoted,
            '[' if !quoted => bracket = true,
            ']' if !quoted => bracket = false,
            _ if quoted || bracket => {}
            'y' | 'Y' | 'd' | 'D' | 'h' | 'H' | 's' | 'S' | 'm' | 'M' => return true,
            _ => {}
        }
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Number,
    Shared,
    Inline,
    Text,
    Bool,
    Error,
}

fn formula_attrs_of(element: &quick_xml::events::BytesStart<'_>) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    for attr in element.attributes().flatten() {
        if attrs.len() >= 8 {
            break;
        }
        attrs.push((attr.key.as_ref().to_string(), attr.value.as_ref().to_string()));
    }
    attrs
}

/// 수식 태그를 다시 만든다. 본문이 너무 길면 빈 글자를 돌려주고 저장하지 않는다.
fn formula_markup(attrs: &[(String, String)], body: Option<&str>) -> (String, Option<u32>) {
    let group = attrs
        .iter()
        .find(|(key, _)| local_name(key) == "si")
        .and_then(|(_, value)| value.trim().parse::<u32>().ok());
    if body.is_some_and(|text| text.chars().count() > MAX_CELL_CHARS) {
        return (String::new(), group);
    }
    let mut tag = String::from("<f");
    for (key, value) in attrs {
        tag.push(' ');
        tag.push_str(key);
        tag.push_str("=\"");
        tag.push_str(&value.replace('"', "&quot;"));
        tag.push('"');
    }
    match body {
        Some(text) => {
            tag.push('>');
            tag.push_str(&xml_escape(text));
            tag.push_str("</f>");
        }
        None => tag.push_str("/>"),
    }
    (tag, group)
}

fn parse_sheet(xml: &str, shared: &[String], date_styles: &[bool], date1904: bool) -> SheetTable {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    let mut table = SheetTable::default();
    let mut row: Vec<Cell> = Vec::new();
    let mut in_row = false;
    let mut in_cell = false;
    let mut in_value = false;
    let mut in_inline = false;
    let mut in_text = false;
    let mut phonetic = 0usize;
    let mut column = 0usize;
    let mut kind = Kind::Number;
    let mut date_cell = false;
    let mut out_of_range = false;
    let mut text = String::new();
    let mut line_no = 0u32;
    let mut in_formula = false;
    let mut formula_attrs: Vec<(String, String)> = Vec::new();
    let mut formula_body = String::new();
    let mut pending_formula: Option<(String, Option<u32>)> = None;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(element)) => match local_name(element.name().as_ref()) {
                "row" => {
                    in_row = true;
                    row.clear();
                    column = 0;
                    line_no = row_number_of(&element, line_no);
                }
                "c" => {
                    in_cell = true;
                    in_value = false;
                    in_inline = false;
                    in_text = false;
                    in_formula = false;
                    phonetic = 0;
                    text.clear();
                    formula_body.clear();
                    pending_formula = None;
                    let start = cell_start(&element, column);
                    column = start.column;
                    kind = start.kind;
                    out_of_range = start.out_of_range;
                    date_cell = start.style.map(|index| date_styles.get(index).copied().unwrap_or(false)).unwrap_or(false);
                }
                "f" if in_cell => {
                    in_formula = true;
                    formula_body.clear();
                    formula_attrs = formula_attrs_of(&element);
                }
                "v" if in_cell => in_value = true,
                "is" if in_cell => in_inline = true,
                "rPh" if in_inline => phonetic += 1,
                "t" if in_inline && phonetic == 0 => in_text = true,
                _ => {}
            },
            Ok(Event::Empty(element)) => match local_name(element.name().as_ref()) {
                "c" => {
                    let start = cell_start(&element, column);
                    column = start.column.saturating_add(1);
                }
                "f" if in_cell => pending_formula = Some(formula_markup(&formula_attrs_of(&element), None)),
                "row" => line_no = row_number_of(&element, line_no),
                _ => {}
            },
            Ok(Event::End(element)) => match local_name(element.name().as_ref()) {
                "row" => {
                    if in_row {
                        while matches!(row.last(), Some(Cell::Empty)) {
                            row.pop();
                        }
                        if row.iter().any(|cell| !cell.is_blank()) {
                            if table.rows.len() >= MAX_ROWS {
                                table.limited = true;
                                break;
                            }
                            table.rows.push(std::mem::take(&mut row));
                            table.lines.push(line_no);
                        }
                    }
                    in_row = false;
                }
                "c" => {
                    if in_cell {
                        if out_of_range {
                            table.limited = true;
                        } else {
                            let value = finish_cell(kind, &text, shared, date_cell, date1904);
                            if !matches!(value, Cell::Empty) {
                                if row.len() <= column {
                                    row.resize(column + 1, Cell::Empty);
                                }
                                row[column] = value;
                            }
                            if let Some((markup, group)) = pending_formula.take() {
                                if !markup.is_empty() && table.formulas.len() < MAX_ROWS {
                                    table.formulas.push(StoredFormula { line: line_no, column, group, markup });
                                }
                            }
                        }
                        column = column.saturating_add(1);
                    }
                    in_cell = false;
                    in_value = false;
                    in_inline = false;
                    in_text = false;
                    in_formula = false;
                    text.clear();
                    pending_formula = None;
                }
                "f" => {
                    if in_formula {
                        pending_formula = Some(formula_markup(&formula_attrs, Some(formula_body.as_str())));
                    }
                    in_formula = false;
                }
                "v" => in_value = false,
                "is" => in_inline = false,
                "rPh" => phonetic = phonetic.saturating_sub(1),
                "t" => in_text = false,
                _ => {}
            },
            Ok(Event::Text(chunk)) if in_formula => formula_body.push_str(chunk.as_ref()),
            Ok(Event::GeneralRef(reference)) if in_formula => push_reference(&mut formula_body, &reference),
            Ok(Event::Text(chunk)) if in_value || in_text => {
                let raw: &str = chunk.as_ref();
                text.push_str(raw);
            }
            Ok(Event::GeneralRef(reference)) if in_value || in_text => push_reference(&mut text, &reference),
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    table
}

/// `<row r="N">`의 줄 번호. `r`이 없으면 앞 줄의 다음 줄이다.
fn row_number_of(element: &quick_xml::events::BytesStart<'_>, previous: u32) -> u32 {
    for attr in element.attributes().flatten() {
        if local_name(attr.key.as_ref()) == "r" {
            if let Ok(number) = attr.value.as_ref().trim().parse::<u32>() {
                if number > 0 {
                    return number;
                }
            }
        }
    }
    previous.saturating_add(1)
}

struct CellStart {
    column: usize,
    kind: Kind,
    style: Option<usize>,
    out_of_range: bool,
}

fn cell_start(element: &quick_xml::events::BytesStart<'_>, running: usize) -> CellStart {
    let mut column = running;
    let mut kind = Kind::Number;
    let mut style = None;
    let mut out_of_range = false;
    for attr in element.attributes().flatten() {
        let value = attr.value.as_ref().to_string();
        match local_name(attr.key.as_ref()) {
            "r" => match column_index(&value) {
                Some(index) => column = index,
                None => out_of_range = true,
            },
            "t" => {
                kind = match value.as_str() {
                    "s" => Kind::Shared,
                    "inlineStr" => Kind::Inline,
                    "str" | "d" => Kind::Text,
                    "b" => Kind::Bool,
                    "e" => Kind::Error,
                    _ => Kind::Number,
                }
            }
            "s" => style = value.trim().parse::<usize>().ok(),
            _ => {}
        }
    }
    if column >= MAX_COLUMNS {
        out_of_range = true;
    }
    CellStart { column, kind, style, out_of_range }
}

fn finish_cell(kind: Kind, text: &str, shared: &[String], date_cell: bool, date1904: bool) -> Cell {
    match kind {
        Kind::Shared => text
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|index| shared.get(index))
            .map(|value| Cell::text(value.clone()))
            .unwrap_or(Cell::Empty),
        Kind::Inline | Kind::Text | Kind::Error => Cell::text(text.to_string()),
        Kind::Bool => match text.trim() {
            "" => Cell::Empty,
            "0" => Cell::Text("FALSE".into()),
            _ => Cell::Text("TRUE".into()),
        },
        Kind::Number => {
            let raw = text.trim();
            if raw.is_empty() {
                return Cell::Empty;
            }
            let Ok(value) = raw.parse::<f64>() else {
                return Cell::text(raw.to_string());
            };
            if date_cell {
                if let Some(shown) = serial_to_text(value, date1904) {
                    return Cell::Text(shown);
                }
            }
            match number_text(value) {
                Some(shown) => Cell::Number(shown),
                None => Cell::text(raw.to_string()),
            }
        }
    }
}

/// 저장된 실수를 화면에서 보이는 15자리 유효숫자로 다듬는다 (0.30000000000000004 → 0.3)
fn number_text(value: f64) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    if value == value.trunc() && value.abs() < 1e15 {
        return Some(format!("{}", value as i64));
    }
    let rounded: f64 = format!("{:.14e}", value).parse().ok()?;
    Some(format!("{rounded}"))
}

/// 엑셀 날짜 시리얼 → "YYYY-MM-DD", 시각이 있으면 " HH:MM:SS" 덧붙임, 0일이면 시각만
fn serial_to_text(value: f64, date1904: bool) -> Option<String> {
    if !value.is_finite() || value < 0.0 || value >= 2_958_466.0 {
        return None;
    }
    let whole = value.floor();
    let mut days = whole as i64;
    let mut secs = ((value - whole) * 86_400.0).round() as i64;
    if secs >= 86_400 {
        days += 1;
        secs -= 86_400;
    }
    let clock = format!("{:02}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60);
    if !date1904 && days == 0 {
        return Some(clock);
    }
    let unix_days = if date1904 {
        days - 24_107
    } else if days < 60 {
        days - 25_568
    } else {
        days - 25_569
    };
    let (year, month, day) = civil_from_days(unix_days);
    let date = format!("{year:04}-{month:02}-{day:02}");
    if secs == 0 {
        Some(date)
    } else {
        Some(format!("{date} {clock}"))
    }
}

/// `serial_to_text`가 만든 "YYYY-MM-DD" 또는 "YYYY-MM-DD HH:MM:SS"를 엑셀 일련번호로 되돌린다.
fn text_to_serial(text: &str, date1904: bool) -> Option<String> {
    let text = text.trim();
    let (date, clock) = match text.split_once(' ') {
        Some((date, clock)) => (date, Some(clock)),
        None => (text, None),
    };
    let mut parts = date.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let day: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    let unix = unix_from_civil(year, month, day)?;
    let days = if date1904 {
        unix + 24_107
    } else if unix < unix_from_civil(1900, 3, 1)? {
        unix + 25_568
    } else {
        unix + 25_569
    };
    if days < 0 || days >= 2_958_466 {
        return None;
    }
    let fraction = match clock {
        None => 0.0,
        Some(clock) => {
            let mut bits = clock.split(':');
            let hour: i64 = bits.next()?.parse().ok()?;
            let minute: i64 = bits.next()?.parse().ok()?;
            let second: i64 = bits.next()?.parse().ok()?;
            if bits.next().is_some() || !(0..=23).contains(&hour) || !(0..=59).contains(&minute) || !(0..=59).contains(&second) {
                return None;
            }
            (hour * 3600 + minute * 60 + second) as f64 / 86_400.0
        }
    };
    if fraction == 0.0 {
        return Some(days.to_string());
    }
    number_text(days as f64 + fraction)
}

/// `civil_from_days`의 역. 없는 날짜는 None.
fn unix_from_civil(year: i64, month: i64, day: i64) -> Option<i64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let mut low = -80_000i64;
    let mut high = 3_000_000i64;
    while low <= high {
        let mid = low + (high - low) / 2;
        let found = civil_from_days(mid);
        if found == (year, month, day) {
            return Some(mid);
        }
        if found < (year, month, day) {
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }
    None
}

fn cell_to_serial(cell: &Cell, date1904: bool) -> Option<String> {
    match cell {
        Cell::Number(value) if writable_number(value) => Some(value.trim().to_string()),
        Cell::Text(value) => text_to_serial(value, date1904),
        _ => None,
    }
}

/// 1970-01-01 기준 일수 → (연, 월, 일). 그레고리력 계산식
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (if month <= 2 { year + 1 } else { year }, month, day)
}

fn column_index(reference: &str) -> Option<usize> {
    let mut index = 0usize;
    let mut seen = false;
    for ch in reference.chars() {
        if !ch.is_ascii_alphabetic() {
            break;
        }
        seen = true;
        index = index.saturating_mul(26).saturating_add(ch.to_ascii_uppercase() as usize - b'A' as usize + 1);
        if index > MAX_COLUMNS {
            return None;
        }
    }
    if !seen {
        return None;
    }
    index.checked_sub(1)
}

fn local_name(text: &str) -> &str {
    text.rsplit(':').next().unwrap_or(text)
}

fn clip_chars(text: &str, max_chars: usize) -> String {
    text.chars().take(max_chars).collect()
}

// ---------------------------------------------------------------- csv

const CSV_ENCODING_FAIL: &str = "CSV 글자 형식을 읽지 못했습니다. UTF-8 또는 한글 엑셀(CP949)로 저장한 CSV만 읽을 수 있습니다.";

pub fn read_csv(path: &Path) -> Result<SheetTable, String> {
    let meta = std::fs::metadata(path).map_err(|_| "CSV 파일을 읽지 못했습니다.".to_string())?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return Err("CSV 파일을 읽지 못했습니다.".into());
    }
    let bytes = std::fs::read(path).map_err(|_| "CSV 파일을 읽지 못했습니다.".to_string())?;
    // UTF-8이면 그대로, 아니면 한글 엑셀이 저장하는 CP949로 읽는다(이미 있는 변환 함수를 쓴다).
    let text = crate::privacy_scan::read::decode::decode_bytes(&bytes).map_err(|_| CSV_ENCODING_FAIL.to_string())?;
    Ok(parse_csv(&text))
}

fn parse_csv(text: &str) -> SheetTable {
    let mut table = SheetTable::default();
    let mut row: Vec<Cell> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut was_quoted = false;
    let mut chars = text.chars().peekable();
    let finish_field = |row: &mut Vec<Cell>, field: &mut String, was_quoted: &mut bool, table: &mut SheetTable| {
        if row.len() < MAX_COLUMNS {
            row.push(csv_cell(std::mem::take(field), *was_quoted));
        } else {
            table.limited = true;
            field.clear();
        }
        *was_quoted = false;
    };
    let finish_row = |row: &mut Vec<Cell>, table: &mut SheetTable| -> bool {
        while matches!(row.last(), Some(Cell::Empty)) {
            row.pop();
        }
        if row.iter().any(|cell| !cell.is_blank()) {
            if table.rows.len() >= MAX_ROWS {
                table.limited = true;
                row.clear();
                return false;
            }
            table.rows.push(std::mem::take(row));
        } else {
            row.clear();
        }
        true
    };
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        match ch {
            '"' if field.is_empty() => {
                quoted = true;
                was_quoted = true;
            }
            ',' => finish_field(&mut row, &mut field, &mut was_quoted, &mut table),
            '\r' => {}
            '\n' => {
                finish_field(&mut row, &mut field, &mut was_quoted, &mut table);
                if !finish_row(&mut row, &mut table) {
                    return table;
                }
            }
            _ => field.push(ch),
        }
    }
    if !field.is_empty() || was_quoted || !row.is_empty() {
        finish_field(&mut row, &mut field, &mut was_quoted, &mut table);
        finish_row(&mut row, &mut table);
    }
    table
}

fn csv_cell(value: String, was_quoted: bool) -> Cell {
    if value.is_empty() {
        return Cell::Empty;
    }
    if !was_quoted && looks_numeric(&value) {
        Cell::Number(value)
    } else {
        Cell::text(value)
    }
}

/// 앞자리 0이 없는 평범한 숫자만 숫자로 본다 (학번·전화번호는 글자로 남긴다)
fn looks_numeric(value: &str) -> bool {
    let body = value.strip_prefix('-').unwrap_or(value);
    let (int_part, frac_part) = match body.split_once('.') {
        Some((int_part, frac_part)) => (int_part, Some(frac_part)),
        None => (body, None),
    };
    if int_part.is_empty() || !int_part.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    if int_part.len() > 1 && int_part.starts_with('0') {
        return false;
    }
    if let Some(frac) = frac_part {
        if frac.is_empty() || !frac.bytes().all(|byte| byte.is_ascii_digit()) {
            return false;
        }
    }
    int_part.len() + frac_part.map(str::len).unwrap_or(0) <= 15
}

// ---------------------------------------------------------------- 저장

/// 엑셀 한 시트의 최대 행 수
const MAX_WRITE_ROWS: usize = 1_048_576;
const WRITE_FAIL: &str = "결과 엑셀 파일을 만들지 못했습니다.";
const SHEET_NAME: &str = "통합";

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/></Types>"#;

const ROOT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

const WORKBOOK_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="1"><font><sz val="11"/><name val="Malgun Gothic"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/></cellXfs></styleSheet>"#;

/// 표를 새 `.xlsx` 파일로 저장한다. 이미 있는 파일은 덮어쓰지 않고 오류로 돌려준다.
/// 출력 위치가 원본 폴더 안인지는 호출하는 쪽(커맨드)이 확인한다.
pub fn write_xlsx_new(path: &Path, rows: &[Vec<Cell>]) -> Result<(), String> {
    write_xlsx_rows(path, rows, &HashMap::new())
}

fn write_xlsx_rows(path: &Path, rows: &[Vec<Cell>], formulas: &HashMap<(usize, usize), &str>) -> Result<(), String> {
    let is_xlsx = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("xlsx"))
        .unwrap_or(false);
    if !is_xlsx {
        return Err(WRITE_FAIL.into());
    }
    if rows.len() > MAX_WRITE_ROWS {
        return Err("행이 너무 많아 한 시트에 담을 수 없습니다.".into());
    }
    if rows.iter().any(|row| row.len() > MAX_COLUMNS) {
        return Err("열이 너무 많아 결과 파일을 만들 수 없습니다.".into());
    }
    let sheet = sheet_xml_with(rows, formulas);
    let workbook = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="{SHEET_NAME}" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let file = OpenOptions::new().write(true).create_new(true).open(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            "같은 이름의 파일이 이미 있습니다.".to_string()
        } else {
            WRITE_FAIL.to_string()
        }
    })?;
    let parts: [(&str, &str); 6] = [
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", ROOT_RELS),
        ("xl/workbook.xml", &workbook),
        ("xl/_rels/workbook.xml.rels", WORKBOOK_RELS),
        ("xl/styles.xml", STYLES),
        ("xl/worksheets/sheet1.xml", &sheet),
    ];
    let result = (|| -> Result<(), String> {
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, body) in parts {
            writer.start_file(name, options).map_err(|_| WRITE_FAIL.to_string())?;
            writer.write_all(body.as_bytes()).map_err(|_| WRITE_FAIL.to_string())?;
        }
        writer.finish().map_err(|_| WRITE_FAIL.to_string())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(path);
    }
    result
}

fn write_joined_xlsx(path: &Path, built: &JoinBuilt) -> Result<(), String> {
    let edits: Vec<(u32, usize, Cell)> = built
        .edits
        .iter()
        .filter_map(|(row, column, cell)| built.lines.get(*row).map(|line| (*line, *column, cell.clone())))
        .collect();
    let drop_at = formulas_to_drop(&built.formulas, &edits);
    let mut line_at: HashMap<u32, usize> = HashMap::new();
    for (index, line) in built.lines.iter().enumerate() {
        line_at.entry(*line).or_insert(index);
    }
    let mut kept: HashMap<(usize, usize), &str> = HashMap::new();
    for formula in &built.formulas {
        if drop_at.contains(&(formula.line, formula.column)) {
            continue;
        }
        if let Some(row_at) = line_at.get(&formula.line) {
            kept.insert((*row_at, formula.column), formula.markup.as_str());
        }
    }
    write_xlsx_rows(path, &built.rows, &kept)
}

fn sheet_xml_with(rows: &[Vec<Cell>], formulas: &HashMap<(usize, usize), &str>) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#,
    );
    for (row_index, row) in rows.iter().enumerate() {
        let row_number = row_index + 1;
        xml.push_str(&format!(r#"<row r="{row_number}">"#));
        for (column, cell) in row.iter().enumerate() {
            let reference = format!("{}{}", column_letters(column), row_number);
            let formula = formulas.get(&(row_index, column)).copied().unwrap_or("");
            if !formula.is_empty() {
                match cell {
                    Cell::Number(value) if writable_number(value) => {
                        xml.push_str(&format!(r#"<c r="{reference}">{formula}<v>{}</v></c>"#, value.trim()));
                    }
                    Cell::Text(value) | Cell::Number(value) => {
                        xml.push_str(&format!(
                            r#"<c r="{reference}" t="str">{formula}<v>{}</v></c>"#,
                            xml_escape(&clip_chars(value, MAX_CELL_CHARS))
                        ));
                    }
                    Cell::Empty => xml.push_str(&format!(r#"<c r="{reference}">{formula}</c>"#)),
                }
                continue;
            }
            match cell {
                Cell::Empty => {}
                Cell::Number(value) if writable_number(value) => {
                    xml.push_str(&format!(r#"<c r="{reference}"><v>{}</v></c>"#, value.trim()));
                }
                Cell::Number(value) | Cell::Text(value) => {
                    xml.push_str(&format!(
                        r#"<c r="{reference}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
                        xml_escape(&clip_chars(value, MAX_CELL_CHARS))
                    ));
                }
            }
        }
        xml.push_str("</row>");
    }
    xml.push_str("</sheetData></worksheet>");
    xml
}

/// 숫자 셀로 써도 되는 값인지 (엑셀이 읽을 수 있는 평범한 십진수만)
fn writable_number(value: &str) -> bool {
    let text = value.trim();
    !text.is_empty()
        && text.len() <= 32
        && text.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'-' | b'.'))
        && text.parse::<f64>().map(|parsed| parsed.is_finite()).unwrap_or(false)
}

fn column_letters(mut index: usize) -> String {
    let mut letters = Vec::new();
    loop {
        letters.push(b'A' + (index % 26) as u8);
        if index < 26 {
            break;
        }
        index = index / 26 - 1;
    }
    letters.reverse();
    String::from_utf8(letters).unwrap_or_default()
}

/// XML 글자 이스케이프. XML 1.0에서 쓸 수 없는 제어 문자는 뺀다.
fn xml_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            '\t' | '\n' => out.push(ch),
            ch if ch < ' ' || ch == '\u{FFFE}' || ch == '\u{FFFF}' => {}
            ch => out.push(ch),
        }
    }
    out
}

/// 원본 xlsx를 그대로 복사하고 고른 시트의 바뀐 칸만 고쳐 새 파일로 쓴다.
/// 칸 서식·열 너비·병합·다른 시트가 그대로 남는다. 기준 파일이 xlsx가 아니거나 고치지 못하면 false.
fn save_with_original_format(source: &Path, dest: &Path, sheet: Option<&str>, built: &JoinBuilt) -> bool {
    if path_ext(source) != "xlsx" || built.lines.len() != built.rows.len() {
        return false;
    }
    let mut edits = Vec::new();
    for (row_at, column, cell) in &built.edits {
        let Some(line) = built.lines.get(*row_at) else {
            return false;
        };
        edits.push((*line, *column, cell.clone()));
    }
    let drop_at = formulas_to_drop(&built.formulas, &edits);
    write_xlsx_patched(source, dest, sheet, &edits, &drop_at).is_ok()
}

/// 값을 넣은 칸의 수식은 빼고, 그 칸이 묶음 수식이면 같은 묶음도 뺀다.
fn formulas_to_drop(formulas: &[StoredFormula], edits: &[(u32, usize, Cell)]) -> HashSet<(u32, usize)> {
    let edited: HashSet<(u32, usize)> = edits.iter().map(|(line, column, _)| (*line, *column)).collect();
    let mut tainted = HashSet::new();
    for formula in formulas {
        if edited.contains(&(formula.line, formula.column)) {
            if let Some(group) = formula.group {
                tainted.insert(group);
            }
        }
    }
    let mut drop_at = HashSet::new();
    for formula in formulas {
        let tainted_group = formula.group.is_some_and(|group| tainted.contains(&group));
        if edited.contains(&(formula.line, formula.column)) || tainted_group {
            drop_at.insert((formula.line, formula.column));
        }
    }
    drop_at
}

fn sheet_part_of(archive: &mut ZipArchive<File>, sheet: Option<&str>) -> Result<String, String> {
    let mut names = Vec::new();
    for index in 0..archive.len() {
        let entry = archive.by_index_raw(index).map_err(|_| WRITE_FAIL.to_string())?;
        if entry.is_file() {
            names.push(entry.name().map_err(|_| WRITE_FAIL.to_string())?.replace('\\', "/"));
        }
    }
    let mut budget = 0u64;
    let workbook = read_part(archive, "xl/workbook.xml", &mut budget)?.unwrap_or_default();
    let rels = read_part(archive, "xl/_rels/workbook.xml.rels", &mut budget)?.unwrap_or_default();
    match sheet.map(str::trim).filter(|wanted| !wanted.is_empty()) {
        Some(wanted) => named_sheet_path(&workbook, &rels, wanted).ok_or_else(|| WRITE_FAIL.to_string()),
        None => first_sheet_path(&names, &workbook, &rels),
    }
}

/// `edits`는 (원본 시트의 줄 번호 1부터, 열 위치 0부터, 새 값)이다.
/// 이미 있는 파일은 덮어쓰지 않는다. 원본은 읽기만 한다.
pub fn write_xlsx_patched(
    source: &Path,
    dest: &Path,
    sheet: Option<&str>,
    edits: &[(u32, usize, Cell)],
    drop_formulas: &HashSet<(u32, usize)>,
) -> Result<(), String> {
    let is_xlsx = dest
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("xlsx"))
        .unwrap_or(false);
    if !is_xlsx {
        return Err(WRITE_FAIL.into());
    }
    let meta = std::fs::metadata(source).map_err(|_| WRITE_FAIL.to_string())?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return Err(WRITE_FAIL.into());
    }
    let mut archive = ZipArchive::new(File::open(source).map_err(|_| WRITE_FAIL.to_string())?).map_err(|_| WRITE_FAIL.to_string())?;
    if archive.len() > MAX_ENTRIES {
        return Err(WRITE_FAIL.into());
    }
    let part = sheet_part_of(&mut archive, sheet)?;
    let mut budget = 0u64;
    let workbook = read_part(&mut archive, "xl/workbook.xml", &mut budget)?.unwrap_or_default();
    let styles_xml = read_part(&mut archive, "xl/styles.xml", &mut budget)?.unwrap_or_default();
    let xml = read_part(&mut archive, &part, &mut budget)?.ok_or_else(|| WRITE_FAIL.to_string())?;
    let patched = splice_sheet_xml(&xml, edits, drop_formulas, &date_style_flags(&styles_xml), uses_1904_dates(&workbook))?;
    let sheet_id = workbook_sheet_id(&workbook, sheet);
    let dropped_refs: HashSet<String> = drop_formulas.iter().map(|(line, column)| format!("{}{line}", column_letters(*column))).collect();
    let calc_chain = if dropped_refs.is_empty() {
        None
    } else {
        match read_part(&mut archive, "xl/calcChain.xml", &mut budget)? {
            Some(chain) => Some(splice_calc_cells(&chain, &dropped_refs, sheet_id)?),
            None => None,
        }
    };
    let file = OpenOptions::new().write(true).create_new(true).open(dest).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            "같은 이름의 파일이 이미 있습니다.".to_string()
        } else {
            WRITE_FAIL.to_string()
        }
    })?;
    let result = (|| -> Result<(), String> {
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for index in 0..archive.len() {
            let entry = archive.by_index_raw(index).map_err(|_| WRITE_FAIL.to_string())?;
            let name = entry.name().map_err(|_| WRITE_FAIL.to_string())?.replace('\\', "/");
            if entry.is_file() && name == part {
                writer.start_file(part.as_str(), options).map_err(|_| WRITE_FAIL.to_string())?;
                writer.write_all(patched.as_bytes()).map_err(|_| WRITE_FAIL.to_string())?;
            } else if entry.is_file() && name == "xl/calcChain.xml" {
                if let Some(chain) = &calc_chain {
                    writer.start_file("xl/calcChain.xml", options).map_err(|_| WRITE_FAIL.to_string())?;
                    writer.write_all(chain.as_bytes()).map_err(|_| WRITE_FAIL.to_string())?;
                } else {
                    writer.raw_copy_file(entry).map_err(|_| WRITE_FAIL.to_string())?;
                }
            } else {
                writer.raw_copy_file(entry).map_err(|_| WRITE_FAIL.to_string())?;
            }
        }
        writer.finish().map_err(|_| WRITE_FAIL.to_string())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(dest);
    }
    result
}

/// 여는 태그를 글자로 다시 만든다. `skip`에 든 속성은 뺀다.
fn open_tag_text(element: &quick_xml::events::BytesStart<'_>, skip: &[&str], extra: &str) -> String {
    let mut out = format!("<{}", element.name().as_ref());
    for attr in element.attributes().flatten() {
        let key: &str = attr.key.as_ref();
        if skip.contains(&key) {
            continue;
        }
        let value: &str = attr.value.as_ref();
        out.push_str(&format!(" {key}=\"{}\"", value.replace('"', "&quot;")));
    }
    out.push_str(extra);
    out.push('>');
    out
}

/// 태그 이름에서 `x:c`의 `x:`처럼 콜론까지 떼어 낸다. 접두어가 없으면 빈 글자.
fn markup_prefix(name: &str) -> String {
    match name.rfind(':') {
        Some(at) => name[..=at].to_string(),
        None => String::new(),
    }
}

/// 칸 하나의 `t` 속성 글자와 안쪽 글자. `prefix`는 칸 태그의 접두어다.
fn cell_parts(cell: &Cell, prefix: &str) -> (&'static str, String) {
    match cell {
        Cell::Empty => ("", String::new()),
        Cell::Number(value) if writable_number(value) => ("", format!("<{prefix}v>{}</{prefix}v>", value.trim())),
        Cell::Number(value) | Cell::Text(value) => (
            r#" t="inlineStr""#,
            format!(
                r#"<{prefix}is><{prefix}t xml:space="preserve">{}</{prefix}t></{prefix}is>"#,
                xml_escape(&clip_chars(value, MAX_CELL_CHARS))
            ),
        ),
    }
}

fn element_attr(element: &quick_xml::events::BytesStart<'_>, name: &str) -> Option<String> {
    for attr in element.attributes().flatten() {
        if local_name(attr.key.as_ref()) == name {
            return Some(attr.value.as_ref().trim().to_string());
        }
    }
    None
}

fn end_tag_of(element: &quick_xml::events::BytesStart<'_>) -> String {
    format!("</{}>", element.name().as_ref())
}

/// 날짜 서식 칸에는 일련번호를 쓰고, 날짜가 아니면 서식을 뺀 글자로 쓴다.
/// 닫는 이름은 연 태그의 이름과 같다.
fn edited_cell_xml(element: &quick_xml::events::BytesStart<'_>, cell: &Cell, date_styles: &[bool], date1904: bool) -> String {
    let close = end_tag_of(element);
    let prefix = markup_prefix(element.name().as_ref());
    let style = element_attr(element, "s").and_then(|value| value.parse::<usize>().ok());
    let date_style = style.is_some_and(|index| date_styles.get(index).copied().unwrap_or(false));
    let typed_date = element_attr(element, "t").as_deref() == Some("d");
    if date_style || typed_date {
        if let Some(serial) = cell_to_serial(cell, date1904) {
            return format!("{}<{prefix}v>{serial}</{prefix}v>{close}", open_tag_text(element, &["t", "cm", "vm"], ""));
        }
        let (kind, body) = cell_parts(cell, &prefix);
        return format!("{}{body}{close}", open_tag_text(element, &["t", "s", "cm", "vm"], kind));
    }
    let (kind, body) = cell_parts(cell, &prefix);
    format!("{}{body}{close}", open_tag_text(element, &["t", "cm", "vm"], kind))
}

fn new_cell_text(line: u32, column: usize, cell: &Cell, prefix: &str) -> String {
    let (kind, body) = cell_parts(cell, prefix);
    format!(r#"<{prefix}c r="{}{line}"{kind}>{body}</{prefix}c>"#, column_letters(column))
}

fn cell_element<'a, 'b>(event: &'b Event<'a>) -> Option<&'b quick_xml::events::BytesStart<'a>> {
    match event {
        Event::Start(element) | Event::Empty(element) if local_name(element.name().as_ref()) == "c" => Some(element),
        _ => None,
    }
}

fn row_element<'a, 'b>(event: &'b Event<'a>) -> Option<&'b quick_xml::events::BytesStart<'a>> {
    match event {
        Event::Start(element) | Event::Empty(element) if local_name(element.name().as_ref()) == "row" => Some(element),
        _ => None,
    }
}

struct SheetSplice {
    start: usize,
    end: usize,
    text: String,
}

/// 원본 글자에서 표시한 구간만 바꾼다. 구간이 겹치거나 글자 중간이면 실패한다.
fn apply_sheet_splices(xml: &str, mut splices: Vec<SheetSplice>) -> Result<String, String> {
    splices.sort_by(|left, right| left.start.cmp(&right.start).then(left.end.cmp(&right.end)));
    let extra: usize = splices.iter().map(|item| item.text.len()).sum();
    let mut out = String::with_capacity(xml.len().saturating_add(extra));
    let mut cursor = 0usize;
    for splice in splices {
        if splice.start < cursor || splice.end < splice.start || splice.end > xml.len() {
            return Err(WRITE_FAIL.into());
        }
        if !xml.is_char_boundary(splice.start) || !xml.is_char_boundary(splice.end) {
            return Err(WRITE_FAIL.into());
        }
        out.push_str(&xml[cursor..splice.start]);
        out.push_str(&splice.text);
        cursor = splice.end;
    }
    if !xml.is_char_boundary(cursor) {
        return Err(WRITE_FAIL.into());
    }
    out.push_str(&xml[cursor..]);
    if !xml_tags_match(&out) {
        return Err(WRITE_FAIL.into());
    }
    Ok(out)
}

/// 연 태그와 닫는 태그 이름이 맞는지 다시 읽는다. 어긋나면 저장하지 않는다.
fn xml_tags_match(xml: &str) -> bool {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Eof) => return true,
            Ok(_) => buf.clear(),
            Err(_) => return false,
        }
    }
}

/// 시트 XML에서 값을 넣는 칸과 뺄 수식만 바꾼다. 나머지 글자는 그대로 둔다.
fn splice_sheet_xml(
    xml: &str,
    edits: &[(u32, usize, Cell)],
    drop_formulas: &HashSet<(u32, usize)>,
    date_styles: &[bool],
    date1904: bool,
) -> Result<String, String> {
    use std::collections::BTreeMap;
    let mut by_row: HashMap<u32, BTreeMap<usize, Cell>> = HashMap::new();
    for (line, column, cell) in edits {
        if *line == 0 || *column >= MAX_COLUMNS {
            return Err(WRITE_FAIL.into());
        }
        by_row.entry(*line).or_default().insert(*column, cell.clone());
    }
    let fail = || WRITE_FAIL.to_string();
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    let mut splices = Vec::new();
    let mut line_no = 0u32;
    let mut pending: Option<BTreeMap<usize, Cell>> = None;
    let mut column = 0usize;
    let mut cell_column = 0usize;
    let mut skip_cell: Option<(usize, String)> = None;
    let mut skip_formula: Option<usize> = None;
    let mut in_drop_cell = false;
    let mut tag_prefix = String::new();
    loop {
        let start = reader.buffer_position() as usize;
        let event = reader.read_event_into(&mut buf).map_err(|_| fail())?;
        let end = reader.buffer_position() as usize;
        if matches!(event, Event::Eof) {
            break;
        }
        if let Some(from) = skip_formula {
            if let Event::End(element) = &event {
                if local_name(element.name().as_ref()) == "f" {
                    splices.push(SheetSplice { start: from, end, text: String::new() });
                    skip_formula = None;
                }
            }
            buf.clear();
            continue;
        }
        if skip_cell.is_some() {
            if let Event::End(element) = &event {
                if local_name(element.name().as_ref()) == "c" {
                    let (from, text) = skip_cell.take().unwrap();
                    splices.push(SheetSplice { start: from, end, text });
                    column = cell_column.saturating_add(1);
                    in_drop_cell = false;
                }
            }
            buf.clear();
            continue;
        }
        if let Some(element) = row_element(&event) {
            let is_start = matches!(event, Event::Start(_));
            line_no = row_number_of(element, line_no);
            column = 0;
            in_drop_cell = false;
            tag_prefix = markup_prefix(element.name().as_ref());
            match by_row.remove(&line_no) {
                Some(cells) if !is_start => {
                    let mut text = open_tag_text(element, &["spans"], "");
                    for (at, cell) in &cells {
                        text.push_str(&new_cell_text(line_no, *at, cell, &tag_prefix));
                    }
                    text.push_str(&end_tag_of(element));
                    splices.push(SheetSplice { start, end, text });
                }
                Some(cells) => pending = Some(cells),
                None => {}
            }
        } else if let Event::End(element) = &event {
            match local_name(element.name().as_ref()) {
                "row" => {
                    if let Some(rest) = pending.take() {
                        if !rest.is_empty() {
                            let mut text = String::new();
                            for (at, cell) in &rest {
                                text.push_str(&new_cell_text(line_no, *at, cell, &tag_prefix));
                            }
                            splices.push(SheetSplice { start, end: start, text });
                        }
                    }
                    in_drop_cell = false;
                }
                "c" => {
                    column = cell_column.saturating_add(1);
                    in_drop_cell = false;
                }
                _ => {}
            }
        } else if let Some(element) = cell_element(&event) {
            let is_start = matches!(event, Event::Start(_));
            let found = cell_start(element, column);
            cell_column = found.column;
            let mut replaced = false;
            if let Some(cells) = pending.as_mut() {
                let earlier: Vec<usize> = cells.keys().copied().filter(|at| *at < found.column).collect();
                if !earlier.is_empty() {
                    let mut text = String::new();
                    for at in earlier {
                        if let Some(cell) = cells.remove(&at) {
                            text.push_str(&new_cell_text(line_no, at, &cell, &tag_prefix));
                        }
                    }
                    splices.push(SheetSplice { start, end: start, text });
                }
                if let Some(cell) = cells.remove(&found.column) {
                    let text = edited_cell_xml(element, &cell, date_styles, date1904);
                    if is_start {
                        skip_cell = Some((start, text));
                    } else {
                        splices.push(SheetSplice { start, end, text });
                        column = found.column.saturating_add(1);
                    }
                    replaced = true;
                    in_drop_cell = false;
                }
            }
            if !replaced {
                in_drop_cell = is_start && drop_formulas.contains(&(line_no, found.column));
                if !is_start {
                    column = found.column.saturating_add(1);
                    in_drop_cell = false;
                }
            }
        } else if in_drop_cell && cell_element_name_is_f(&event) {
            if matches!(event, Event::Start(_)) {
                skip_formula = Some(start);
            } else if matches!(event, Event::Empty(_)) {
                splices.push(SheetSplice { start, end, text: String::new() });
            }
        }
        buf.clear();
    }
    if !by_row.is_empty() || pending.is_some() || skip_cell.is_some() || skip_formula.is_some() {
        return Err(fail());
    }
    apply_sheet_splices(xml, splices)
}

fn workbook_sheet_id(workbook: &str, sheet: Option<&str>) -> u32 {
    let sheets = workbook_sheets(workbook);
    let found = match sheet.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => sheets.into_iter().find(|item| item.name.trim() == name),
        None => sheets.into_iter().find(|item| !item.hidden),
    };
    found.map(|item| item.sheet_id).filter(|id| *id > 0).unwrap_or(1)
}

fn cell_element_name_is_f(event: &Event<'_>) -> bool {
    let element = match event {
        Event::Start(element) | Event::Empty(element) => element,
        _ => return false,
    };
    local_name(element.name().as_ref()) == "f"
}

fn calc_entry_dropped(element: &quick_xml::events::BytesStart<'_>, refs: &HashSet<String>, sheet_id: u32) -> bool {
    let mut cell_ref = String::new();
    let mut entry_sheet: Option<u32> = None;
    for attr in element.attributes().flatten() {
        match local_name(attr.key.as_ref()) {
            "r" => cell_ref = attr.value.as_ref().trim().to_string(),
            "i" => entry_sheet = attr.value.as_ref().trim().parse().ok(),
            _ => {}
        }
    }
    refs.contains(&cell_ref) && entry_sheet.map(|id| id == sheet_id).unwrap_or(true)
}

/// 계산 사슬에서 뺀 칸의 항목만 지운다. 나머지 글자는 그대로 둔다.
fn splice_calc_cells(xml: &str, refs: &HashSet<String>, sheet_id: u32) -> Result<String, String> {
    let fail = || WRITE_FAIL.to_string();
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    let mut splices = Vec::new();
    let mut skipping: Option<usize> = None;
    loop {
        let start = reader.buffer_position() as usize;
        let event = reader.read_event_into(&mut buf).map_err(|_| fail())?;
        let end = reader.buffer_position() as usize;
        if matches!(event, Event::Eof) {
            break;
        }
        if let Some(from) = skipping {
            if let Event::End(element) = &event {
                if local_name(element.name().as_ref()) == "c" {
                    splices.push(SheetSplice { start: from, end, text: String::new() });
                    skipping = None;
                }
            }
            buf.clear();
            continue;
        }
        let drop_this = match &event {
            Event::Start(element) | Event::Empty(element) if local_name(element.name().as_ref()) == "c" => calc_entry_dropped(element, refs, sheet_id),
            _ => false,
        };
        if drop_this {
            if matches!(event, Event::Start(_)) {
                skipping = Some(start);
            } else {
                splices.push(SheetSplice { start, end, text: String::new() });
            }
        }
        buf.clear();
    }
    if skipping.is_some() {
        return Err(fail());
    }
    apply_sheet_splices(xml, splices)
}

// ---------------------------------------------------------------- 통합

const MAX_MERGE_FILES: usize = 20;
const MAX_UNMATCHED_LISTED: usize = 50;
const MAX_LABEL_CHARS: usize = 40;
const SOURCE_COLUMN: &str = "원본 파일";
const UNNAMED_COLUMN: &str = "(제목 없는 열)";

static EMPTY_CELL: Cell = Cell::Empty;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct MergeOutcome {
    /// 제목 줄 포함
    pub rows: Vec<Vec<Cell>>,
    pub data_rows: usize,
    pub files_used: usize,
    pub skipped_files: Vec<String>,
    /// (파일 이름, 열 이름). 맞출 열이 없어 버린 열. 목록은 일부만 담는다
    pub unmatched: Vec<(String, String)>,
    pub unmatched_total: usize,
    pub limited: bool,
    /// 파일마다 어떻게 됐는지. 넣은 순서대로 담는다
    pub files: Vec<FileReport>,
}

/// 합친 파일 하나의 결과. 줄 번호는 모두 1부터 센다.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FileReport {
    pub name: String,
    pub used: bool,
    pub reason: String,
    /// 원본에서 제목 줄이 있던 줄
    pub header_line: usize,
    pub data_rows: usize,
    /// 결과 파일에서 이 파일의 데이터가 놓인 첫 줄과 끝 줄
    pub first_row: usize,
    pub last_row: usize,
    pub unmatched_columns: usize,
    /// 합계·소계 줄이라 빼 둔 줄 수
    pub totals_skipped: usize,
}

pub struct MergeInput {
    pub name: String,
    pub table: SheetTable,
}

fn cell_text_of(cell: &Cell) -> &str {
    match cell {
        Cell::Text(text) | Cell::Number(text) => text,
        Cell::Empty => "",
    }
}

fn header_key(cell: &Cell) -> String {
    cell_text_of(cell).split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

fn note_unmatched(out: &mut MergeOutcome, file: &str, column: &str) {
    out.unmatched_total += 1;
    if out.unmatched.len() < MAX_UNMATCHED_LISTED {
        out.unmatched.push((file.to_string(), clip_chars(column.trim(), MAX_LABEL_CHARS)));
    }
}

const MAX_HEADER_SCAN: usize = 60;
const REASON_EMPTY: &str = "내용이 없습니다.";
const REASON_NO_DATA: &str = "제목 줄 아래에 합칠 줄이 없습니다.";
const REASON_ROW_LIMIT: &str = "줄 수 한도에 닿아 여기까지만 담았습니다.";
const REASON_NOT_REACHED: &str = "줄 수 한도에 닿아 담지 못했습니다.";
pub const REASON_UNREADABLE: &str = "파일을 읽지 못했습니다.";

/// 합계 줄에 흔히 적는 말. 칸 전체가 이 말과 같을 때만 합계 줄로 본다(띄어쓰기는 무시).
const TOTAL_WORDS: [&str; 6] = ["계", "합계", "소계", "총계", "총합계", "누계"];

fn is_total_row(row: &[Cell]) -> bool {
    row.iter().any(|cell| {
        let text: String = cell_text_of(cell).split_whitespace().collect();
        TOTAL_WORDS.contains(&text.as_str())
    })
}

fn row_is_blank(row: &[Cell]) -> bool {
    row.iter().all(Cell::is_blank)
}

fn first_filled_row(rows: &[Vec<Cell>]) -> Option<usize> {
    rows.iter().position(|row| !row_is_blank(row))
}

/// 첫 파일의 제목들을 모두 가진 줄을 앞쪽에서 찾는다. 제목 위에 표 이름이나 결재란이 있어도 찾는다.
fn find_header_row(rows: &[Vec<Cell>], wanted: &[String]) -> Option<usize> {
    let wanted: Vec<&String> = wanted.iter().filter(|key| !key.is_empty()).collect();
    if wanted.is_empty() {
        return None;
    }
    rows.iter().take(MAX_HEADER_SCAN).position(|row| {
        let keys: Vec<String> = row.iter().map(header_key).collect();
        wanted.iter().all(|key| keys.contains(*key))
    })
}

/// 같은 양식의 표 여러 개를 첫 표의 제목 줄 아래로 잇는다.
pub fn merge_tables(inputs: Vec<MergeInput>, add_source: bool, skip_totals: bool) -> Result<MergeOutcome, String> {
    let mut out = MergeOutcome::default();
    let mut master_keys: Vec<String> = Vec::new();
    let mut width = 0usize;
    let mut has_master = false;
    let offset = usize::from(add_source);
    let mut inputs = inputs.into_iter();
    'files: while let Some(input) = inputs.next() {
        out.limited |= input.table.limited;
        let mut report = FileReport { name: input.name.clone(), ..FileReport::default() };
        let rows = input.table.rows;
        let header_at = if has_master {
            find_header_row(&rows, &master_keys).or_else(|| first_filled_row(&rows))
        } else {
            first_filled_row(&rows)
        };
        let Some(header_at) = header_at else {
            out.skipped_files.push(input.name);
            report.reason = REASON_EMPTY.into();
            out.files.push(report);
            continue;
        };
        report.header_line = header_at + 1;
        let mut lines = rows.into_iter().skip(header_at);
        let header = lines.next().unwrap_or_default();
        let data: Vec<Vec<Cell>> = lines.collect();
        let unmatched_before = out.unmatched_total;
        let map: Vec<Option<usize>> = if !has_master {
            if header.len() + offset > MAX_COLUMNS {
                return Err("열이 너무 많아 원본 파일 열을 붙일 수 없습니다.".into());
            }
            master_keys = header.iter().map(header_key).collect();
            width = header.len();
            let mut head = Vec::with_capacity(width + offset);
            if add_source {
                head.push(Cell::Text(SOURCE_COLUMN.to_string()));
            }
            head.extend(header.iter().cloned());
            out.rows.push(head);
            has_master = true;
            (0..width).map(Some).collect()
        } else {
            let mut used = vec![false; width];
            let mut map = Vec::with_capacity(header.len());
            for (index, cell) in header.iter().enumerate() {
                let key = header_key(cell);
                if key.is_empty() {
                    if data.iter().any(|row| row.get(index).is_some_and(|value| !value.is_blank())) {
                        note_unmatched(&mut out, &input.name, UNNAMED_COLUMN);
                    }
                    map.push(None);
                    continue;
                }
                match master_keys.iter().enumerate().position(|(at, known)| *known == key && !used[at]) {
                    Some(at) => {
                        used[at] = true;
                        map.push(Some(at));
                    }
                    None => {
                        note_unmatched(&mut out, &input.name, cell_text_of(cell));
                        map.push(None);
                    }
                }
            }
            map
        };
        let own_keys: Vec<String> = header.iter().map(header_key).collect();
        let rows_before = out.rows.len();
        let mut cut_short = false;
        for row in data {
            let repeats_header = (0..own_keys.len().max(row.len()))
                .all(|at| header_key(row.get(at).unwrap_or(&EMPTY_CELL)) == own_keys.get(at).cloned().unwrap_or_default());
            if repeats_header {
                continue;
            }
            if skip_totals && is_total_row(&row) {
                report.totals_skipped += 1;
                continue;
            }
            let mut line = vec![Cell::Empty; width + offset];
            for (at, cell) in row.into_iter().enumerate() {
                if let Some(Some(target)) = map.get(at) {
                    line[offset + target] = cell;
                }
            }
            if line[offset..].iter().all(Cell::is_blank) {
                continue;
            }
            if out.rows.len() >= MAX_WRITE_ROWS {
                out.limited = true;
                cut_short = true;
                break;
            }
            if add_source {
                line[0] = Cell::text(input.name.clone());
            }
            out.rows.push(line);
            out.data_rows += 1;
        }
        out.files_used += 1;
        let added = out.rows.len() - rows_before;
        report.data_rows = added;
        report.used = added > 0;
        if added > 0 {
            report.first_row = rows_before + 1;
            report.last_row = out.rows.len();
        }
        report.unmatched_columns = out.unmatched_total - unmatched_before;
        if cut_short {
            report.reason = REASON_ROW_LIMIT.into();
        } else if added == 0 {
            report.reason = REASON_NO_DATA.into();
        }
        out.files.push(report);
        if cut_short {
            break 'files;
        }
    }
    for rest in inputs {
        out.files.push(FileReport { name: rest.name, reason: REASON_NOT_REACHED.into(), ..FileReport::default() });
    }
    if !has_master {
        return Err("합칠 내용이 없습니다. 첫 줄에 제목이 있는 엑셀 파일을 넣어 주세요.".into());
    }
    Ok(out)
}

fn file_label(path: &Path) -> String {
    path.file_name().and_then(|name| name.to_str()).unwrap_or("파일").to_string()
}

fn stem_label(path: &Path) -> String {
    let stem: String = path
        .file_stem()
        .and_then(|text| text.to_str())
        .unwrap_or("엑셀")
        .chars()
        .take(MAX_LABEL_CHARS)
        .collect();
    if stem.is_empty() {
        "엑셀".into()
    } else {
        stem
    }
}

fn result_file_name(title: &str, first: &Path) -> String {
    let trimmed = title.trim();
    let bare = match trimmed.get(trimmed.len().saturating_sub(5)..) {
        Some(tail) if tail.eq_ignore_ascii_case(".xlsx") => trimmed[..trimmed.len() - 5].trim(),
        _ => trimmed,
    };
    let custom = crate::pdf_pages::tidy_merge_title(bare);
    if custom.is_empty() {
        format!("{}_취합.xlsx", stem_label(first))
    } else {
        format!("{custom}.xlsx")
    }
}

fn same_file(left: &Path, right: &Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => left == right,
    }
}

fn fresh_xlsx(dir: &Path, file_name: &str, sources: &[PathBuf]) -> Result<PathBuf, String> {
    let stem = Path::new(file_name).file_stem().and_then(|text| text.to_str()).unwrap_or("엑셀");
    for index in 1..=99 {
        let name = if index == 1 { format!("{stem}.xlsx") } else { format!("{stem}_{index}.xlsx") };
        let candidate = dir.join(name);
        if candidate.exists() || sources.iter().any(|source| same_file(source, &candidate)) {
            continue;
        }
        return Ok(candidate);
    }
    Err("같은 이름의 파일이 너무 많습니다.".into())
}

/// 원본들을 읽어 합치고, 첫 파일 옆에 새 xlsx로 저장한다. 원본은 바꾸지 않는다.
fn merge_files(sources: &[PathBuf], title: &str, add_source: bool, skip_totals: bool) -> Result<(PathBuf, MergeOutcome), String> {
    let first = sources.first().ok_or_else(|| "엑셀 파일을 넣어 주세요.".to_string())?;
    let dir = first.parent().ok_or_else(|| "저장 폴더를 찾지 못했습니다.".to_string())?;
    let mut inputs = Vec::new();
    let mut unreadable = Vec::new();
    for source in sources {
        match read_table(source) {
            Ok(table) => inputs.push(MergeInput { name: file_label(source), table }),
            Err(_) => unreadable.push(file_label(source)),
        }
    }
    if inputs.is_empty() {
        return Err("읽을 수 있는 엑셀 파일이 없습니다. xlsx 또는 csv 파일을 넣어 주세요.".into());
    }
    let mut outcome = merge_tables(inputs, add_source, skip_totals)?;
    for name in &unreadable {
        outcome.files.push(FileReport { name: name.clone(), reason: REASON_UNREADABLE.into(), ..FileReport::default() });
    }
    outcome.skipped_files.extend(unreadable);
    let dest = fresh_xlsx(dir, &result_file_name(title, first), sources)?;
    write_xlsx_new(&dest, &outcome.rows)?;
    Ok((dest, outcome))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcelGlance {
    /// 통합 문서에서 보이는 시트 이름. 시트가 하나뿐이거나 xlsx가 아니면 비어 있다.
    pub sheets: Vec<String>,
    pub data_rows: u32,
    pub columns: u32,
    pub header: Vec<String>,
    pub grid: Vec<Vec<String>>,
    pub limited: bool,
}

#[derive(Serialize)]
pub struct UnmatchedColumn {
    pub file: String,
    pub column: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcelFileResult {
    pub name: String,
    pub used: bool,
    pub reason: String,
    pub header_line: u32,
    pub data_rows: u32,
    pub first_row: u32,
    pub last_row: u32,
    pub unmatched_columns: u32,
    pub totals_skipped: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcelMade {
    pub name: String,
    pub reveal_id: String,
    pub data_rows: u32,
    pub files_used: u32,
    pub skipped_files: Vec<String>,
    pub unmatched: Vec<UnmatchedColumn>,
    pub unmatched_total: u32,
    pub limited: bool,
    pub files: Vec<ExcelFileResult>,
}

fn granted_table(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    let book = app.state::<path_grant::GrantBook>();
    path_grant::view_read(&book, id).map_err(|text| text.to_string())
}

/// 파일 하나의 제목 줄과 줄 수를 미리 본다 (원본은 읽기만 한다)
#[tauri::command(async)]
pub fn excel_merge_glance(app: AppHandle, id: String) -> Result<ExcelGlance, String> {
    let path = granted_table(&app, &id)?;
    let table = read_table(&path)?;
    let header: Vec<String> = table
        .rows
        .first()
        .map(|row| row.iter().map(|cell| clip_chars(cell_text_of(cell).trim(), MAX_LABEL_CHARS)).collect())
        .unwrap_or_default();
    Ok(ExcelGlance {
        sheets: Vec::new(),
        data_rows: table.rows.len().saturating_sub(1) as u32,
        columns: header.len() as u32,
        header,
        grid: grid_of(&table),
        limited: table.limited,
    })
}

/// 합치기 전에 파일마다 제목 줄이 어디인지, 첫 파일에 없는 열이 무엇인지 미리 본다.
#[derive(Debug, Default, PartialEq, Eq)]
struct Review {
    header_line: usize,
    data_rows: usize,
    missing: Vec<String>,
}

fn review_tables(tables: &[Option<&[Vec<Cell>]>]) -> Vec<Review> {
    let mut master_keys: Option<Vec<String>> = None;
    let mut out = Vec::with_capacity(tables.len());
    for table in tables {
        let Some(rows) = table else {
            out.push(Review::default());
            continue;
        };
        let header_at = match &master_keys {
            Some(keys) => find_header_row(rows, keys).or_else(|| first_filled_row(rows)),
            None => first_filled_row(rows),
        };
        let Some(at) = header_at else {
            out.push(Review::default());
            continue;
        };
        let header = &rows[at];
        let data_rows = rows[at + 1..].iter().filter(|row| !row_is_blank(row)).count();
        let mut missing: Vec<String> = Vec::new();
        match &master_keys {
            None => master_keys = Some(header.iter().map(header_key).collect()),
            Some(keys) => {
                let mut seen: Vec<String> = Vec::new();
                for cell in header {
                    let key = header_key(cell);
                    if key.is_empty() || keys.contains(&key) || seen.contains(&key) {
                        continue;
                    }
                    seen.push(key);
                    missing.push(clip_chars(cell_text_of(cell).trim(), MAX_LABEL_CHARS));
                }
            }
        }
        out.push(Review { header_line: at + 1, data_rows, missing });
    }
    out
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcelReview {
    pub id: String,
    pub header_line: u32,
    pub data_rows: u32,
    pub missing: Vec<String>,
}

/// 고른 순서대로 파일마다 제목 줄 위치와 첫 파일에 없는 열을 미리 알려 준다 (원본은 읽기만 한다)
#[tauri::command(async)]
pub fn excel_merge_review(app: AppHandle, ids: Vec<String>) -> Result<Vec<ExcelReview>, String> {
    if ids.len() > MAX_MERGE_FILES {
        return Err(format!("한 번에 {MAX_MERGE_FILES}개까지 합칠 수 있습니다."));
    }
    let mut tables: Vec<Option<SheetTable>> = Vec::with_capacity(ids.len());
    for id in &ids {
        let path = granted_table(&app, id)?;
        tables.push(read_table(&path).ok());
    }
    let borrowed: Vec<Option<&[Vec<Cell>]>> = tables.iter().map(|table| table.as_ref().map(|t| t.rows.as_slice())).collect();
    let reviews = review_tables(&borrowed);
    Ok(ids
        .into_iter()
        .zip(reviews)
        .map(|(id, review)| ExcelReview {
            id,
            header_line: review.header_line as u32,
            data_rows: review.data_rows as u32,
            missing: review.missing,
        })
        .collect())
}

/// 고른 파일들을 하나로 합쳐 첫 파일 옆에 새 xlsx로 저장한다
#[tauri::command(async)]
pub fn excel_merge_run(app: AppHandle, ids: Vec<String>, title: String, add_source: bool, skip_totals: bool) -> Result<ExcelMade, String> {
    if ids.is_empty() {
        return Err("엑셀 파일을 넣어 주세요.".into());
    }
    if ids.len() > MAX_MERGE_FILES {
        return Err(format!("한 번에 {MAX_MERGE_FILES}개까지 합칠 수 있습니다."));
    }
    let sources = ids.iter().map(|id| granted_table(&app, id)).collect::<Result<Vec<_>, _>>()?;
    let dir = sources
        .first()
        .and_then(|path| path.parent())
        .ok_or_else(|| "저장 폴더를 찾지 못했습니다.".to_string())?;
    path_grant::output_dir_allowed(dir).map_err(|text| text.to_string())?;
    let (dest, outcome) = merge_files(&sources, &title, add_source, skip_totals)?;
    let book = app.state::<path_grant::GrantBook>();
    let write_id = path_grant::begin_derived_write(&book, &dest).map_err(|text| text.to_string())?;
    let card = match path_grant::finish_made(&book, write_id) {
        Ok(card) => card,
        Err(text) => {
            path_grant::drop_grant(&book, write_id);
            return Err(text.to_string());
        }
    };
    Ok(ExcelMade {
        name: card.name,
        reveal_id: card.reveal_id,
        data_rows: outcome.data_rows as u32,
        files_used: outcome.files_used as u32,
        skipped_files: outcome.skipped_files,
        unmatched: outcome
            .unmatched
            .into_iter()
            .map(|(file, column)| UnmatchedColumn { file, column })
            .collect(),
        unmatched_total: outcome.unmatched_total as u32,
        limited: outcome.limited,
        files: outcome
            .files
            .into_iter()
            .map(|file| ExcelFileResult {
                name: file.name,
                used: file.used,
                reason: file.reason,
                header_line: file.header_line as u32,
                data_rows: file.data_rows as u32,
                first_row: file.first_row as u32,
                last_row: file.last_row as u32,
                unmatched_columns: file.unmatched_columns as u32,
                totals_skipped: file.totals_skipped as u32,
            })
            .collect(),
    })
}

// ---------------------------------------------------------------- 병합

const MAX_JOIN_PAIRS: usize = 40;
const MAX_JOIN_SHOWN: usize = 40;
const MAX_JOIN_NOTES: usize = 8;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinPair {
    pub file_index: u32,
    pub source: String,
    pub target: String,
    /// 이 파일에서 맞출 열 이름. 비어 있으면 기준 파일의 맞출 열 이름을 쓴다.
    #[serde(default)]
    pub key: String,
    /// 비어 있으면 제목 글자로 칸을 찾는다. 번호는 0부터다.
    #[serde(default)]
    pub key_at: Option<u32>,
    #[serde(default)]
    pub source_at: Option<u32>,
    #[serde(default)]
    pub target_at: Option<u32>,
    #[serde(default)]
    pub data_from: Option<u32>,
    #[serde(default)]
    pub data_to: Option<u32>,
}

/// 기준 파일에서 사용자가 고른 칸과 줄. 비어 있으면 첫 줄을 제목으로 본다.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinAnchor {
    #[serde(default)]
    pub key_at: Option<u32>,
    #[serde(default)]
    pub data_from: Option<u32>,
    #[serde(default)]
    pub data_to: Option<u32>,
}

struct Slot {
    name: String,
    table: Option<SheetTable>,
}

struct JoinBuilt {
    rows: Vec<Vec<Cell>>,
    /// 표의 줄이 원본 시트에서 몇 번째 줄이었는지(xlsx일 때만)
    lines: Vec<u32>,
    /// 바뀐 칸: (표의 줄 위치, 열 위치, 새 값)
    edits: Vec<(usize, usize, Cell)>,
    formulas: Vec<StoredFormula>,
    shown: Vec<JoinShown>,
    fill_count: usize,
    keep_count: usize,
    miss_count: usize,
    notes: Vec<String>,
    limited: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinShown {
    pub key: String,
    pub column: String,
    pub value: String,
    pub kind: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinLook {
    pub shown: Vec<JoinShown>,
    pub fill_count: u32,
    pub keep_count: u32,
    pub miss_count: u32,
    pub notes: Vec<String>,
    pub limited: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinMade {
    pub name: String,
    pub reveal_id: String,
    pub fill_count: u32,
    pub keep_count: u32,
    pub miss_count: u32,
    pub notes: Vec<String>,
    pub limited: bool,
}

fn name_key(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// 값 채우기에서 같은 줄을 찾는 키. 띄어쓰기를 무시하고, 학교 이름의 긴 끝말과 짧은 끝말을 같게 본다.
/// OO초 = OO초등학교, OO중 = OO중학교, OO고 = OO고등학교, OO유 = OO유치원.
fn value_key(text: &str) -> String {
    let squeezed: String = name_key(text).split_whitespace().collect();
    squeezed
        .replace("초등학교", "초")
        .replace("중학교", "중")
        .replace("고등학교", "고")
        .replace("유치원", "유")
}

fn clip_label(text: &str) -> String {
    clip_chars(text.trim(), MAX_LABEL_CHARS)
}

fn column_at(header: &[Cell], name: &str) -> Option<usize> {
    let want = name_key(name);
    if want.is_empty() {
        return None;
    }
    header.iter().position(|cell| header_key(cell) == want)
}

fn repeats_header(header: &[Cell], row: &[Cell]) -> bool {
    let width = header.len().max(row.len());
    (0..width).all(|at| header_key(row.get(at).unwrap_or(&EMPTY_CELL)) == header_key(header.get(at).unwrap_or(&EMPTY_CELL)))
}

fn pad_row(row: &mut Vec<Cell>, len: usize) {
    if row.len() < len {
        row.resize(len, Cell::Empty);
    }
}

fn push_note(notes: &mut Vec<String>, text: String) {
    if notes.len() < MAX_JOIN_NOTES && notes.iter().all(|item| item != &text) {
        notes.push(text);
    }
}

fn slots_from(paths: &[PathBuf], sheets: &[String]) -> Vec<Slot> {
    paths
        .iter()
        .enumerate()
        .map(|(at, path)| Slot {
            name: file_label(path),
            table: read_slot_sheet(path, sheets.get(at).map(String::as_str)).ok(),
        })
        .collect()
}

const GRID_PREVIEW_ROWS: usize = 12;
const GRID_PREVIEW_COLS: usize = 12;

fn grid_of(table: &SheetTable) -> Vec<Vec<String>> {
    table
        .rows
        .iter()
        .take(GRID_PREVIEW_ROWS)
        .map(|row| {
            row.iter()
                .take(GRID_PREVIEW_COLS)
                .map(|cell| clip_chars(cell_text_of(cell).trim(), MAX_LABEL_CHARS))
                .collect()
        })
        .collect()
}

fn table_width(rows: &[Vec<Cell>]) -> usize {
    rows.iter().map(|row| row.len()).max().unwrap_or(0).min(MAX_COLUMNS)
}

fn index_in(at: u32, width: usize) -> Option<usize> {
    let index = at as usize;
    if index < width { Some(index) } else { None }
}

/// `from`·`to`는 0부터이고 `to`는 포함한다. 비어 있으면 둘째 줄부터 마지막 줄까지다.
fn row_band(len: usize, from: Option<u32>, to: Option<u32>) -> Option<(usize, usize)> {
    if len == 0 {
        return None;
    }
    let start = match from {
        Some(n) => n as usize,
        None => 1,
    };
    let end = match to {
        Some(n) => (n as usize).saturating_add(1),
        None => len,
    };
    if start >= len || start >= end {
        return None;
    }
    Some((start, end.min(len)))
}

/// 기준 표의 키와 같은 줄에서, 다른 표의 열 값을 빈 칸에만 넣는다.
fn join_tables(mut slots: Vec<Slot>, key_name: &str, pairs: &[JoinPair], anchor: JoinAnchor) -> Result<JoinBuilt, String> {
    let key_name = clip_label(key_name);
    let marked = anchor.key_at.is_some() || anchor.data_from.is_some() || anchor.data_to.is_some();
    if !marked && name_key(&key_name).is_empty() {
        return Err("맞출 열을 골라 주세요.".into());
    }
    if pairs.is_empty() {
        return Err("가져올 열과 넣을 열을 골라 주세요.".into());
    }
    if pairs.len() > MAX_JOIN_PAIRS {
        return Err(format!("한 번에 {MAX_JOIN_PAIRS}개 열까지 넣을 수 있습니다."));
    }
    let base = slots
        .first_mut()
        .and_then(|slot| slot.table.take())
        .ok_or_else(|| "기준 파일을 읽지 못했습니다.".to_string())?;
    if !marked && base.rows.len() < 2 {
        return Err("기준 파일의 첫 줄에 제목이 있고, 그 아래 내용이 있어야 합니다.".into());
    }
    let mut limited = base.limited;
    let mut rows = base.rows;
    let lines = base.lines;
    let formulas = base.formulas;
    let mut edits: Vec<(usize, usize, Cell)> = Vec::new();
    let Some((data_start, data_end)) = row_band(rows.len(), anchor.data_from, anchor.data_to) else {
        return Err("값으로 쓸 줄이 없습니다.".into());
    };
    let label_at = data_start.saturating_sub(1);
    let header = rows.get(label_at).cloned().unwrap_or_default();
    let base_key_at = if let Some(at) = anchor.key_at {
        index_in(at, table_width(&rows)).ok_or_else(|| "맞출 칸이 표 안에 없습니다.".to_string())?
    } else {
        column_at(&header, &key_name).ok_or_else(|| "기준 파일에 고른 맞출 열이 없습니다.".to_string())?
    };
    let mut notes = Vec::new();
    let mut fills = Vec::new();
    let mut keeps = Vec::new();
    let mut fill_count = 0usize;
    let mut keep_count = 0usize;
    // 열 쌍이 여러 개여도 같은 줄은 한 번만 세도록 줄 번호를 모은다.
    let mut missed_rows: HashSet<usize> = HashSet::new();
    let skip_repeat = !marked;

    for pair in pairs {
        let index = pair.file_index as usize;
        if index == 0 || index >= slots.len() {
            push_note(&mut notes, "가져올 파일을 다시 골라 주세요.".into());
            continue;
        }
        let source_name = clip_label(&pair.source);
        let target_name = clip_label(&pair.target);
        let picked = pair.key_at.is_some() || pair.source_at.is_some() || pair.target_at.is_some() || pair.data_from.is_some() || pair.data_to.is_some();
        if pair.source_at.is_none() && name_key(&source_name).is_empty() {
            push_note(&mut notes, "가져올 열과 넣을 열을 모두 골라 주세요.".into());
            continue;
        }
        if pair.target_at.is_none() && name_key(&target_name).is_empty() {
            push_note(&mut notes, "가져올 열과 넣을 열을 모두 골라 주세요.".into());
            continue;
        }
        let file_name = clip_label(&slots[index].name);
        let Some(table) = slots[index].table.as_ref() else {
            push_note(&mut notes, format!("{file_name} 파일을 읽지 못했습니다."));
            continue;
        };
        limited |= table.limited;
        let Some((src_start, src_end)) = row_band(table.rows.len(), pair.data_from, pair.data_to) else {
            push_note(&mut notes, format!("{file_name} 파일에서 값으로 쓸 줄이 없습니다."));
            continue;
        };
        let source_header = table.rows.get(src_start.saturating_sub(1)).cloned().unwrap_or_default();
        let src_width = table_width(&table.rows);
        let source_key_at = if let Some(at) = pair.key_at {
            match index_in(at, src_width) {
                Some(found) => found,
                None => {
                    push_note(&mut notes, format!("{file_name} 파일의 맞출 칸이 표 안에 없습니다."));
                    continue;
                }
            }
        } else {
            let own_key = clip_label(&pair.key);
            let wanted_key = if name_key(&own_key).is_empty() { &key_name } else { &own_key };
            match column_at(&source_header, wanted_key) {
                Some(found) => found,
                None => {
                    push_note(&mut notes, format!("{file_name} 파일에 맞출 열이 없습니다."));
                    continue;
                }
            }
        };
        let source_col = if let Some(at) = pair.source_at {
            match index_in(at, src_width) {
                Some(found) => found,
                None => {
                    push_note(&mut notes, format!("{file_name} 파일의 가져올 칸이 표 안에 없습니다."));
                    continue;
                }
            }
        } else {
            match column_at(&source_header, &source_name) {
                Some(found) => found,
                None => {
                    push_note(&mut notes, format!("{file_name} 파일에 가져올 열이 없습니다."));
                    continue;
                }
            }
        };
        if source_key_at == source_col {
            push_note(&mut notes, "맞출 열과 가져올 열은 서로 달라야 합니다.".into());
            continue;
        }
        let mut bag: HashMap<String, Cell> = HashMap::new();
        let mut repeated = false;
        for row in table.rows.iter().take(src_end).skip(src_start) {
            if !picked && repeats_header(&source_header, row) {
                continue;
            }
            let key = value_key(&cell_text_of(row.get(source_key_at).unwrap_or(&EMPTY_CELL)));
            if key.is_empty() {
                continue;
            }
            let cell = row.get(source_col).cloned().unwrap_or(Cell::Empty);
            if cell.is_blank() {
                continue;
            }
            match bag.get(&key) {
                None => {
                    bag.insert(key, cell);
                }
                Some(prev) if cell_text_of(prev) != cell_text_of(&cell) => repeated = true,
                _ => {}
            }
        }
        if repeated {
            push_note(&mut notes, format!("{file_name} 파일은 같은 키가 여러 줄이라 먼저 나온 값을 씁니다."));
        }
        let target_at = if let Some(at) = pair.target_at {
            match index_in(at, table_width(&rows)) {
                Some(found) if found != base_key_at => found,
                Some(_) => {
                    push_note(&mut notes, "넣을 칸은 맞출 칸과 달라야 합니다.".into());
                    continue;
                }
                None => {
                    push_note(&mut notes, "넣을 칸이 표 안에 없습니다.".into());
                    continue;
                }
            }
        } else if let Some(found) = column_at(rows.get(label_at).unwrap_or(&Vec::new()), &target_name) {
            if found == base_key_at {
                push_note(&mut notes, "넣을 열은 맞출 열과 달라야 합니다.".into());
                continue;
            }
            found
        } else {
            let width = rows.get(label_at).map(|row| row.len()).unwrap_or(0);
            if width >= MAX_COLUMNS {
                limited = true;
                push_note(&mut notes, "열이 너무 많아 더 붙이지 못했습니다.".into());
                continue;
            }
            if let Some(head) = rows.get_mut(label_at) {
                head.push(Cell::text(target_name.clone()));
                edits.push((label_at, width, Cell::text(target_name.clone())));
            }
            width
        };
        let shown_name = if target_name.is_empty() { "고른 칸".to_string() } else { target_name.clone() };
        for (row_at, row) in rows.iter_mut().enumerate().take(data_end).skip(data_start) {
            if skip_repeat && repeats_header(&header, row) {
                continue;
            }
            pad_row(row, target_at + 1);
            let raw_key = cell_text_of(row.get(base_key_at).unwrap_or(&EMPTY_CELL)).to_string();
            let key = value_key(&raw_key);
            if key.is_empty() {
                continue;
            }
            let Some(incoming) = bag.get(&key).cloned() else {
                missed_rows.insert(row_at);
                continue;
            };
            let shown_key = clip_label(&raw_key);
            let shown_column = clip_label(&shown_name);
            let shown_value = clip_label(cell_text_of(&incoming));
            if row.get(target_at).is_some_and(|cell| !cell.is_blank()) {
                keep_count += 1;
                if keeps.len() < MAX_JOIN_SHOWN {
                    keeps.push(JoinShown {
                        key: shown_key,
                        column: shown_column,
                        value: shown_value,
                        kind: "그대로".into(),
                    });
                }
                continue;
            }
            edits.push((row_at, target_at, incoming.clone()));
            row[target_at] = incoming;
            fill_count += 1;
            if fills.len() < MAX_JOIN_SHOWN {
                fills.push(JoinShown {
                    key: shown_key,
                    column: shown_column,
                    value: shown_value,
                    kind: "넣음".into(),
                });
            }
        }
    }

    let miss_count = missed_rows.len();
    if miss_count > 0 {
        push_note(&mut notes, format!("다른 파일에 없는 키 {miss_count}건"));
    }
    let mut shown = fills;
    for line in keeps {
        if shown.len() >= MAX_JOIN_SHOWN {
            break;
        }
        shown.push(line);
    }
    Ok(JoinBuilt { rows, lines, edits, formulas, shown, fill_count, keep_count, miss_count, notes, limited })
}

fn join_file_name(title: &str, first: &Path) -> String {
    let trimmed = title.trim();
    let bare = match trimmed.get(trimmed.len().saturating_sub(5)..) {
        Some(tail) if tail.eq_ignore_ascii_case(".xlsx") => trimmed[..trimmed.len() - 5].trim(),
        _ => trimmed,
    };
    let custom = crate::pdf_pages::tidy_merge_title(bare);
    if custom.is_empty() {
        format!("{}_병합.xlsx", stem_label(first))
    } else {
        format!("{custom}.xlsx")
    }
}

fn look_from(built: JoinBuilt) -> JoinLook {
    JoinLook {
        shown: built.shown,
        fill_count: built.fill_count as u32,
        keep_count: built.keep_count as u32,
        miss_count: built.miss_count as u32,
        notes: built.notes,
        limited: built.limited,
    }
}

fn granted_paths(app: &AppHandle, ids: &[String]) -> Result<Vec<PathBuf>, String> {
    if ids.len() < 2 {
        return Err("기준 파일과 값을 가져올 파일을 넣어 주세요.".into());
    }
    if ids.len() > MAX_MERGE_FILES {
        return Err(format!("한 번에 {MAX_MERGE_FILES}개까지 넣을 수 있습니다."));
    }
    let paths = ids.iter().map(|id| granted_table(app, id)).collect::<Result<Vec<_>, _>>()?;
    if !paths.first().is_some_and(|path| spreadsheet_base(path)) {
        return Err("기준 파일은 xlsx 또는 csv입니다.".into());
    }
    Ok(paths)
}

/// 맞출 키와 넣을 값을 미리 본다. 원본은 읽기만 하고 파일을 만들지 않는다.
#[tauri::command(async)]
pub fn excel_join_look(
    app: AppHandle,
    ids: Vec<String>,
    key: String,
    pairs: Vec<JoinPair>,
    anchor: Option<JoinAnchor>,
    sheets: Option<Vec<String>>,
) -> Result<JoinLook, String> {
    let paths = granted_paths(&app, &ids)?;
    let built = join_tables(slots_from(&paths, &sheets.unwrap_or_default()), &key, &pairs, anchor.unwrap_or_default())?;
    Ok(look_from(built))
}

/// 빈 칸에 값을 넣은 새 xlsx를 첫 파일 옆에 만든다. 원본은 바꾸지 않는다.
#[tauri::command(async)]
pub fn excel_join_save(
    app: AppHandle,
    ids: Vec<String>,
    title: String,
    key: String,
    pairs: Vec<JoinPair>,
    anchor: Option<JoinAnchor>,
    sheets: Option<Vec<String>>,
) -> Result<JoinMade, String> {
    let paths = granted_paths(&app, &ids)?;
    let dir = paths
        .first()
        .and_then(|path| path.parent())
        .ok_or_else(|| "저장 폴더를 찾지 못했습니다.".to_string())?;
    path_grant::output_dir_allowed(dir).map_err(|text| text.to_string())?;
    let sheets_given = sheets.unwrap_or_default();
    let built = join_tables(slots_from(&paths, &sheets_given), &key, &pairs, anchor.unwrap_or_default())?;
    if built.fill_count == 0 {
        return Err("넣을 값이 없습니다. 비어 있는 칸이 있는 열을 골라 주세요.".into());
    }
    let first = paths.first().ok_or_else(|| "엑셀 파일을 넣어 주세요.".to_string())?;
    let dest = fresh_xlsx(dir, &join_file_name(&title, first), &paths)?;
    let mut notes = built.notes.clone();
    if !save_with_original_format(first, &dest, sheets_given.first().map(String::as_str), &built) {
        write_joined_xlsx(&dest, &built)?;
        if path_ext(first) == "xlsx" {
            push_note(&mut notes, "원본의 서식을 그대로 두지 못해 값만 담은 새 파일로 만들었습니다.".into());
        }
    }
    let book = app.state::<path_grant::GrantBook>();
    let write_id = path_grant::begin_derived_write(&book, &dest).map_err(|text| text.to_string())?;
    let card = match path_grant::finish_made(&book, write_id) {
        Ok(card) => card,
        Err(text) => {
            path_grant::drop_grant(&book, write_id);
            return Err(text.to_string());
        }
    };
    Ok(JoinMade {
        name: card.name,
        reveal_id: card.reveal_id,
        fill_count: built.fill_count as u32,
        keep_count: built.keep_count as u32,
        miss_count: built.miss_count as u32,
        notes,
        limited: built.limited,
    })
}

const PREVIEW_ROWS: usize = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfSheetLook {
    pub data_rows: u32,
    pub columns: u32,
    pub header: Vec<String>,
    pub preview: Vec<Vec<String>>,
    pub limited: bool,
    pub broken: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfSheetMade {
    pub name: String,
    pub reveal_id: String,
    pub data_rows: u32,
    pub limited: bool,
}

fn header_of(table: &SheetTable) -> Vec<String> {
    table
        .rows
        .first()
        .map(|row| row.iter().map(|cell| clip_chars(cell_text_of(cell).trim(), MAX_LABEL_CHARS)).collect())
        .unwrap_or_default()
}

fn preview_of(table: &SheetTable) -> Vec<Vec<String>> {
    table
        .rows
        .iter()
        .take(PREVIEW_ROWS)
        .map(|row| row.iter().map(|cell| clip_chars(cell_text_of(cell).trim(), MAX_LABEL_CHARS)).collect())
        .collect()
}

fn sheet_stem(path: &Path) -> String {
    let stem: String = path
        .file_stem()
        .and_then(|text| text.to_str())
        .unwrap_or("문서")
        .chars()
        .take(MAX_LABEL_CHARS)
        .collect();
    if stem.is_empty() { "문서".into() } else { stem }
}

fn sheet_file_name(title: &str, first: &Path) -> String {
    let trimmed = title.trim();
    let bare = match trimmed.get(trimmed.len().saturating_sub(5)..) {
        Some(tail) if tail.eq_ignore_ascii_case(".xlsx") => trimmed[..trimmed.len() - 5].trim(),
        _ => trimmed,
    };
    let custom = crate::pdf_pages::tidy_merge_title(bare);
    if custom.is_empty() {
        format!("{}_엑셀.xlsx", sheet_stem(first))
    } else {
        format!("{custom}.xlsx")
    }
}

fn finish_made_file(app: &AppHandle, dest: &Path) -> Result<(String, String), String> {
    let book = app.state::<path_grant::GrantBook>();
    let write_id = path_grant::begin_derived_write(&book, dest).map_err(|text| text.to_string())?;
    match path_grant::finish_made(&book, write_id) {
        Ok(card) => Ok((card.name, card.reveal_id)),
        Err(text) => {
            path_grant::drop_grant(&book, write_id);
            Err(text.to_string())
        }
    }
}

/// xlsx·csv·글자 PDF의 제목 줄을 본다. 값 채우기에서 PDF를 추가 파일로 고를 때 쓴다.
#[tauri::command(async)]
pub fn sheet_glance(app: AppHandle, id: String, sheet: Option<String>) -> Result<ExcelGlance, String> {
    let path = granted_table(&app, &id)?;
    let table = read_slot_sheet(&path, sheet.as_deref())?;
    let header = header_of(&table);
    let sheets = if path_ext(&path) == "xlsx" { xlsx_sheet_names(&path).unwrap_or_default() } else { Vec::new() };
    Ok(ExcelGlance {
        sheets,
        data_rows: table.rows.len().saturating_sub(1) as u32,
        columns: header.len() as u32,
        header,
        grid: grid_of(&table),
        limited: table.limited,
    })
}

/// PDF 글자 표의 앞부분을 본다. 파일은 만들지 않는다.
#[tauri::command(async)]
pub fn pdf_sheet_look(app: AppHandle, id: String) -> Result<PdfSheetLook, String> {
    let path = granted_table(&app, &id)?;
    if path_ext(&path) != "pdf" {
        return Err("PDF 파일을 골라 주세요.".into());
    }
    let parsed = crate::pdf_sheet::read_rows(&path)?;
    let broken = parsed.broken;
    let table = labels_to_table(parsed.rows, parsed.limited);
    let header = header_of(&table);
    Ok(PdfSheetLook {
        data_rows: table.rows.len().saturating_sub(1) as u32,
        columns: header.len() as u32,
        header,
        preview: preview_of(&table),
        limited: table.limited,
        broken,
    })
}

/// 글자가 있는 PDF를 새 xlsx로 저장한다. 원본은 바꾸지 않는다.
#[tauri::command(async)]
pub fn pdf_sheet_save(app: AppHandle, id: String, title: String) -> Result<PdfSheetMade, String> {
    let path = granted_table(&app, &id)?;
    if path_ext(&path) != "pdf" {
        return Err("PDF 파일을 골라 주세요.".into());
    }
    let dir = path.parent().ok_or_else(|| "저장 폴더를 찾지 못했습니다.".to_string())?;
    path_grant::output_dir_allowed(dir).map_err(|text| text.to_string())?;
    let parsed = crate::pdf_sheet::read_rows(&path)?;
    if parsed.broken {
        return Err("미리보기의 글자가 깨져 엑셀로 저장할 수 없습니다.".into());
    }
    let table = labels_to_table(parsed.rows, parsed.limited);
    if table.rows.is_empty() {
        return Err("글자가 없는 PDF는 엑셀로 바꾸지 않습니다.".into());
    }
    let dest = fresh_xlsx(dir, &sheet_file_name(&title, &path), &[path.clone()])?;
    write_xlsx_new(&dest, &table.rows)?;
    let (name, reveal_id) = finish_made_file(&app, &dest)?;
    Ok(PdfSheetMade {
        name,
        reveal_id,
        data_rows: table.rows.len().saturating_sub(1) as u32,
        limited: table.limited,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use std::sync::atomic::{AtomicU32, Ordering};
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn temp_file(ext: &str) -> std::path::PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        std::env::temp_dir().join(format!("excel_merge_test_{}_{}.{}", std::process::id(), n, ext))
    }

    fn write_xlsx(parts: &[(&str, &str)]) -> std::path::PathBuf {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            for (name, body) in parts {
                writer.start_file(*name, options).unwrap();
                writer.write_all(body.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
        }
        let path = temp_file("xlsx");
        std::fs::write(&path, cursor.into_inner()).unwrap();
        path
    }

    const WORKBOOK: &str = r#"<workbook xmlns:r="r"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
    const RELS: &str = r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#;

    fn sheet(body: &str) -> String {
        format!(r#"<worksheet><sheetData>{body}</sheetData></worksheet>"#)
    }

    fn read(parts: &[(&str, &str)]) -> Result<SheetTable, String> {
        let path = write_xlsx(parts);
        let result = read_xlsx(&path);
        let _ = std::fs::remove_file(&path);
        result
    }

    fn text(value: &str) -> Cell {
        Cell::Text(value.to_string())
    }

    fn number(value: &str) -> Cell {
        Cell::Number(value.to_string())
    }

    #[test]
    fn reads_shared_strings_numbers_and_column_gaps() {
        let sheet_xml = sheet(
            r#"<row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1" t="s"><v>1</v></c></row>
               <row r="2"><c r="A2"><v>12</v></c><c r="B2"><v>3.5</v></c></row>
               <row r="3"><c r="A3"/></row>"#,
        );
        let shared = r#"<sst><si><t>이름</t></si><si><t>점수</t></si></sst>"#;
        let table = read(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/sharedStrings.xml", shared),
            ("xl/worksheets/sheet1.xml", &sheet_xml),
        ])
        .unwrap();
        assert_eq!(
            table.rows,
            vec![
                vec![text("이름"), Cell::Empty, text("점수")],
                vec![number("12"), number("3.5")],
            ]
        );
        assert!(!table.limited);
    }

    #[test]
    fn formula_keeps_only_cached_value() {
        let sheet_xml = sheet(
            r#"<row r="1"><c r="A1"><f>SUM(B1:B2)</f><v>3</v></c><c r="B1" t="str"><f>"a"&amp;"b"</f><v>ab</v></c></row>"#,
        );
        let table = read(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/worksheets/sheet1.xml", &sheet_xml),
        ])
        .unwrap();
        assert_eq!(table.rows, vec![vec![number("3"), text("ab")]]);
        assert_eq!(table.formulas.len(), 2);
        assert!(table.formulas[0].markup.contains("SUM(B1:B2)"));
        assert!(table.formulas[1].markup.contains("&amp;"));
        assert!(table.formulas.iter().all(|item| item.line == 1));
    }

    #[test]
    fn keeps_entities_and_skips_phonetic_runs() {
        let sheet_xml = sheet(
            r#"<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="inlineStr"><is><t>가 &amp; 나</t></is></c></row>"#,
        );
        let shared = r#"<sst><si><r><t>A&amp;B </t></r><r><t>&#x41;&lt;</t></r><rPh sb="0" eb="1"><t>ふりがな</t></rPh></si></sst>"#;
        let table = read(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/sharedStrings.xml", shared),
            ("xl/worksheets/sheet1.xml", &sheet_xml),
        ])
        .unwrap();
        assert_eq!(table.rows, vec![vec![text("A&B A<"), text("가 & 나")]]);
    }

    #[test]
    fn converts_date_styles_and_tidies_floats() {
        let styles = r#"<styleSheet>
            <numFmts count="1"><numFmt numFmtId="164" formatCode="yyyy&quot;년&quot; m&quot;월&quot;"/></numFmts>
            <cellStyleXfs count="1"><xf numFmtId="14"/></cellStyleXfs>
            <cellXfs count="3"><xf numFmtId="0"/><xf numFmtId="14"/><xf numFmtId="164"/></cellXfs>
        </styleSheet>"#;
        let sheet_xml = sheet(
            r#"<row r="1"><c r="A1" s="1"><v>45000</v></c><c r="B1" s="2"><v>44927.5</v></c><c r="C1" s="0"><v>45000</v></c><c r="D1"><v>0.30000000000000004</v></c></row>"#,
        );
        let table = read(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/styles.xml", styles),
            ("xl/worksheets/sheet1.xml", &sheet_xml),
        ])
        .unwrap();
        assert_eq!(
            table.rows,
            vec![vec![text("2023-03-15"), text("2023-01-01 12:00:00"), number("45000"), number("0.3")]]
        );
    }

    #[test]
    fn booleans_and_errors_become_text() {
        let sheet_xml = sheet(
            r#"<row r="1"><c r="A1" t="b"><v>1</v></c><c r="B1" t="b"><v>0</v></c><c r="C1" t="e"><v>#N/A</v></c></row>"#,
        );
        let table = read(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/worksheets/sheet1.xml", &sheet_xml),
        ])
        .unwrap();
        assert_eq!(table.rows, vec![vec![text("TRUE"), text("FALSE"), text("#N/A")]]);
    }

    #[test]
    fn drops_columns_past_limit_and_marks_limited() {
        let sheet_xml = sheet(r#"<row r="1"><c r="A1"><v>1</v></c><c r="ZZ1"><v>2</v></c></row>"#);
        let table = read(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/worksheets/sheet1.xml", &sheet_xml),
        ])
        .unwrap();
        assert_eq!(table.rows, vec![vec![number("1")]]);
        assert!(table.limited);
    }

    #[test]
    fn rejects_path_escape_and_wrong_extension() {
        let path = write_xlsx(&[("../evil.xml", "x"), ("xl/workbook.xml", WORKBOOK)]);
        assert!(read_table(&path).is_err());
        let _ = std::fs::remove_file(&path);

        let other = temp_file("hwp");
        std::fs::write(&other, b"x").unwrap();
        assert!(read_table(&other).is_err());
        let _ = std::fs::remove_file(&other);
    }

    #[test]
    fn falls_back_to_lowest_sheet_file_without_workbook_info() {
        let sheet_xml = sheet(r#"<row r="1"><c r="A1"><v>7</v></c></row>"#);
        let table = read(&[("xl/worksheets/sheet2.xml", &sheet(r#"<row r="1"><c r="A1"><v>9</v></c></row>"#)), ("xl/worksheets/sheet1.xml", &sheet_xml)]).unwrap();
        assert_eq!(table.rows, vec![vec![number("7")]]);
    }

    #[test]
    fn serial_dates_match_known_days() {
        assert_eq!(serial_to_text(1.0, false).as_deref(), Some("1900-01-01"));
        assert_eq!(serial_to_text(61.0, false).as_deref(), Some("1900-03-01"));
        assert_eq!(serial_to_text(25_569.0, false).as_deref(), Some("1970-01-01"));
        assert_eq!(serial_to_text(0.25, false).as_deref(), Some("06:00:00"));
        assert_eq!(serial_to_text(0.0, true).as_deref(), Some("1904-01-01"));
        assert_eq!(serial_to_text(-1.0, false), None);
    }

    #[test]
    fn custom_formats_are_classified() {
        assert!(custom_is_date("yyyy-mm-dd"));
        assert!(custom_is_date("[$-412]yyyy\"년\" m\"월\""));
        assert!(custom_is_date("[h]:mm:ss"));
        assert!(!custom_is_date("General"));
        assert!(!custom_is_date("#,##0\"원\""));
        assert!(!custom_is_date("0.00E+00"));
        assert!(!custom_is_date("0\\d"));
    }

    #[test]
    fn csv_handles_quotes_bom_and_leading_zeros() {
        let path = temp_file("csv");
        std::fs::write(&path, "\u{feff}번호,이름,점수\r\n001,\"홍,길동\",90\r\n002,\"한\n\"\"줄\"\"\",85.5\r\n\r\n").unwrap();
        let table = read_table(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(
            table.rows,
            vec![
                vec![text("번호"), text("이름"), text("점수")],
                vec![text("001"), text("홍,길동"), number("90")],
                vec![text("002"), text("한\n\"줄\""), number("85.5")],
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn csv_that_is_not_utf8_is_read_as_cp949() {
        let path = temp_file("csv");
        std::fs::write(&path, [0xC8u8, 0xAB, 0xB1, 0xE6]).unwrap();
        let table = read_table(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(table.rows, vec![vec![text("홍길")]]);
    }

    fn fresh_output() -> std::path::PathBuf {
        let path = temp_file("xlsx");
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn written_table_reads_back_the_same() {
        let rows = vec![
            vec![text("번호"), text("이름"), Cell::Empty, text("메모")],
            vec![text("001"), text("A&B <c> \"d\""), Cell::Empty, text(" 앞공백")],
            vec![number("12"), number("-3.5"), number("0.3"), text("줄\n바꿈\r끝")],
            vec![text("=SUM(A1:A2)"), text("+1"), text("-2"), text("@x")],
        ];
        let path = fresh_output();
        write_xlsx_new(&path, &rows).unwrap();
        let table = read_table(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(table.rows, rows);
        assert!(!table.limited);
    }

    #[test]
    fn written_file_has_no_formulas_and_drops_control_chars() {
        let rows = vec![vec![text("=1+1"), text("a\u{1}b\u{b}c")]];
        let path = fresh_output();
        write_xlsx_new(&path, &rows).unwrap();
        let mut archive = ZipArchive::new(File::open(&path).unwrap()).unwrap();
        let mut sheet = String::new();
        archive.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut sheet).unwrap();
        let names: Vec<String> = (0..archive.len()).map(|i| archive.by_index(i).unwrap().name().unwrap().to_string()).collect();
        let back = read_table(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(!sheet.contains("<f>") && !sheet.contains("<f "));
        assert!(sheet.contains("inlineStr"));
        assert!(names.iter().all(|name| !name.contains("vba") && !name.contains("externalLink")));
        assert_eq!(back.rows, vec![vec![text("=1+1"), text("abc")]]);
    }

    #[test]
    fn unsafe_numbers_are_written_as_text() {
        let rows = vec![vec![number("1e999"), number("12abc"), number("")]];
        let path = fresh_output();
        write_xlsx_new(&path, &rows).unwrap();
        let back = read_table(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(back.rows, vec![vec![text("1e999"), text("12abc")]]);
    }

    #[test]
    fn write_never_overwrites_and_checks_limits() {
        let rows = vec![vec![text("a")]];
        let path = fresh_output();
        write_xlsx_new(&path, &rows).unwrap();
        let first = std::fs::read(&path).unwrap();
        assert!(write_xlsx_new(&path, &[vec![text("b")]]).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), first);
        let _ = std::fs::remove_file(&path);

        let wrong_ext = temp_file("csv");
        assert!(write_xlsx_new(&wrong_ext, &rows).is_err());
        assert!(!wrong_ext.exists());

        let too_wide = fresh_output();
        let wide = vec![vec![text("x"); MAX_COLUMNS + 1]];
        assert!(write_xlsx_new(&too_wide, &wide).is_err());
        assert!(!too_wide.exists());
    }

    #[test]
    fn column_letters_follow_spreadsheet_order() {
        assert_eq!(column_letters(0), "A");
        assert_eq!(column_letters(25), "Z");
        assert_eq!(column_letters(26), "AA");
        assert_eq!(column_letters(51), "AZ");
        assert_eq!(column_letters(52), "BA");
        assert_eq!(column_letters(199), "GR");
        assert_eq!(column_index("GR1"), Some(199));
    }

    fn input(name: &str, rows: Vec<Vec<Cell>>) -> MergeInput {
        MergeInput { name: name.to_string(), table: SheetTable { rows, limited: false, lines: Vec::new(), formulas: Vec::new() } }
    }

    #[test]
    fn merge_matches_columns_by_header_name() {
        let first = input(
            "1반.xlsx",
            vec![vec![text("번호"), text("이름"), text("점수")], vec![number("1"), text("가"), number("90")]],
        );
        let second = input(
            "2반.xlsx",
            vec![
                vec![text(" 이름 "), text("점수"), text("비고"), text("번호")],
                vec![text("나"), number("80"), text("메모"), number("2")],
                vec![text("이름"), text("점수"), text("비고"), text("번호")],
                vec![Cell::Empty, Cell::Empty, text("   ")],
            ],
        );
        let out = merge_tables(vec![first, second], true, false).unwrap();
        assert_eq!(
            out.rows,
            vec![
                vec![text("원본 파일"), text("번호"), text("이름"), text("점수")],
                vec![text("1반.xlsx"), number("1"), text("가"), number("90")],
                vec![text("2반.xlsx"), number("2"), text("나"), number("80")],
            ]
        );
        assert_eq!(out.data_rows, 2);
        assert_eq!(out.files_used, 2);
        assert_eq!(out.unmatched, vec![("2반.xlsx".to_string(), "비고".to_string())]);
        assert_eq!(out.unmatched_total, 1);
    }

    #[test]
    fn merge_without_source_column_and_with_missing_columns() {
        let first = input("a.csv", vec![vec![text("A"), text("B")], vec![text("x"), text("y")]]);
        let second = input("b.csv", vec![vec![text("a")], vec![text("z")]]);
        let out = merge_tables(vec![first, second], false, false).unwrap();
        assert_eq!(
            out.rows,
            vec![vec![text("A"), text("B")], vec![text("x"), text("y")], vec![text("z"), Cell::Empty]]
        );
        assert!(out.unmatched.is_empty());
    }

    #[test]
    fn merge_skips_empty_files_and_reports_unnamed_columns_with_data() {
        let first = input("a.csv", vec![vec![text("A")], vec![text("1")]]);
        let empty = input("empty.csv", Vec::new());
        let unnamed = input("c.csv", vec![vec![text("A"), Cell::Empty], vec![text("2"), text("버려짐")]]);
        let out = merge_tables(vec![empty, first, unnamed], false, false).unwrap();
        assert_eq!(out.rows, vec![vec![text("A")], vec![text("1")], vec![text("2")]]);
        assert_eq!(out.skipped_files, vec!["empty.csv".to_string()]);
        assert_eq!(out.unmatched, vec![("c.csv".to_string(), "(제목 없는 열)".to_string())]);
        assert!(merge_tables(vec![input("x", Vec::new())], true, false).is_err());
    }

    #[test]
    fn merge_finds_the_header_line_below_a_title_and_reports_each_file() {
        let first = input("1반.xlsx", vec![vec![text("번호"), text("이름")], vec![number("1"), text("가")]]);
        let second = input(
            "2반.xlsx",
            vec![
                vec![text("2학년 점검표"), Cell::Empty],
                vec![Cell::Empty, Cell::Empty],
                vec![text("이름"), text("번호")],
                vec![text("나"), number("2")],
                vec![text("다"), number("3")],
            ],
        );
        let third = input("3반.xlsx", vec![vec![text("번호"), text("이름")]]);
        let out = merge_tables(vec![first, second, third], false, false).unwrap();
        assert_eq!(
            out.rows,
            vec![
                vec![text("번호"), text("이름")],
                vec![number("1"), text("가")],
                vec![number("2"), text("나")],
                vec![number("3"), text("다")],
            ]
        );
        assert_eq!(out.files.len(), 3);
        assert_eq!((out.files[0].header_line, out.files[0].first_row, out.files[0].last_row), (1, 2, 2));
        assert_eq!((out.files[1].header_line, out.files[1].first_row, out.files[1].last_row), (3, 3, 4));
        assert!(out.files[1].used && out.files[1].reason.is_empty());
        assert!(!out.files[2].used && out.files[2].data_rows == 0 && !out.files[2].reason.is_empty());
    }

    #[test]
    fn merge_reports_empty_and_unmatched_per_file() {
        let first = input("a.csv", vec![vec![text("A")], vec![text("1")]]);
        let empty = input("empty.csv", Vec::new());
        let extra = input("b.csv", vec![vec![text("A"), text("기타")], vec![text("2"), text("x")]]);
        let out = merge_tables(vec![first, empty, extra], false, false).unwrap();
        assert_eq!(out.files[1].name, "empty.csv");
        assert!(!out.files[1].used && out.files[1].header_line == 0);
        assert_eq!(out.files[2].unmatched_columns, 1);
        assert_eq!((out.files[2].first_row, out.files[2].last_row), (3, 3));
    }

    #[test]
    fn review_finds_header_lines_and_missing_columns_like_the_merge_does() {
        let first = vec![vec![text("번호"), text("이름")], vec![number("1"), text("가")]];
        let titled = vec![
            vec![text("점검표"), Cell::Empty, Cell::Empty],
            vec![text("이름"), text("번호"), text("비고")],
            vec![text("나"), number("2"), text("x")],
            vec![Cell::Empty, Cell::Empty, Cell::Empty],
        ];
        let empty: Vec<Vec<Cell>> = Vec::new();
        let tables = [Some(first.as_slice()), Some(titled.as_slice()), Some(empty.as_slice()), None];
        let reviews = review_tables(&tables);
        assert_eq!(reviews[0], Review { header_line: 1, data_rows: 1, missing: Vec::new() });
        assert_eq!(reviews[1], Review { header_line: 2, data_rows: 1, missing: vec!["비고".to_string()] });
        assert_eq!(reviews[2], Review::default());
        assert_eq!(reviews[3], Review::default());
    }

    #[test]
    fn merge_can_leave_out_total_rows_and_reports_how_many() {
        let rows = || {
            vec![
                vec![text("학교"), text("수")],
                vec![text("강릉초"), number("3")],
                vec![text("소계"), number("3")],
                vec![text("강릉중"), number("4")],
                vec![text(" 합 계 "), number("7")],
                vec![text("계"), number("7")],
                vec![text("계열고"), number("1")],
            ]
        };
        let out = merge_tables(vec![input("a.xlsx", rows())], false, true).unwrap();
        assert_eq!(
            out.rows,
            vec![
                vec![text("학교"), text("수")],
                vec![text("강릉초"), number("3")],
                vec![text("강릉중"), number("4")],
                vec![text("계열고"), number("1")],
            ]
        );
        assert_eq!(out.files[0].totals_skipped, 3);
        let kept = merge_tables(vec![input("a.xlsx", rows())], false, false).unwrap();
        assert_eq!(kept.rows.len(), 7);
        assert_eq!(kept.files[0].totals_skipped, 0);
    }

    #[cfg(windows)]
    #[test]
    fn csv_saved_as_cp949_is_read_like_utf8() {
        let cp949 = temp_file("csv");
        std::fs::write(&cp949, [0xC7u8, 0xD0, 0xB1, 0xB3, 0xB8, 0xED, 0x2C, 0xC1, 0xA1, 0xBC, 0xF6, 0x0A, 0xB0, 0xAD, 0xB8, 0xAA, 0xC3, 0xCA, 0x2C, 0x31, 0x0A]).unwrap();
        let utf8 = temp_file("csv");
        std::fs::write(&utf8, "\u{feff}학교명,점수\n강릉초,1\n").unwrap();
        let from_cp949 = read_csv(&cp949).unwrap();
        let from_utf8 = read_csv(&utf8).unwrap();
        let _ = std::fs::remove_file(&cp949);
        let _ = std::fs::remove_file(&utf8);
        assert_eq!(from_cp949.rows, vec![vec![text("학교명"), text("점수")], vec![text("강릉초"), number("1")]]);
        assert_eq!(from_cp949.rows, from_utf8.rows);
    }

    #[test]
    fn csv_that_is_neither_utf8_nor_cp949_is_refused_without_paths() {
        let bad = temp_file("csv");
        std::fs::write(&bad, [0xFFu8, 0xFE, 0xFF, 0xFE]).unwrap();
        let error = read_csv(&bad).unwrap_err();
        let _ = std::fs::remove_file(&bad);
        assert!(error.contains("CSV") && !error.contains('\\') && !error.contains('/'));
    }

    #[test]
    fn merge_keeps_the_limited_flag_and_refuses_too_many_columns() {
        let mut limited = input("a.csv", vec![vec![text("A")], vec![text("1")]]);
        limited.table.limited = true;
        assert!(merge_tables(vec![limited], false, false).unwrap().limited);
        let wide = input("w.csv", vec![vec![text("x"); MAX_COLUMNS], vec![text("1")]]);
        assert!(merge_tables(vec![wide], true, false).is_err());
    }

    #[test]
    fn result_file_names_are_tidy() {
        let first = Path::new("C:/문서/1반 출석.xlsx");
        assert_eq!(result_file_name("", first), "1반 출석_취합.xlsx");
        assert_eq!(result_file_name("  3월 취합.XLSX ", first), "3월 취합.xlsx");
        assert_eq!(result_file_name("..\\evil", first), "1반 출석_취합.xlsx");
        assert_eq!(result_file_name("a/b", first), "1반 출석_취합.xlsx");
        assert_eq!(result_file_name("CON", first), "1반 출석_취합.xlsx");
    }

    #[test]
    fn merge_files_writes_a_new_file_beside_the_first_and_never_overwrites() {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("excel_merge_dir_{}_{}", std::process::id(), n));
        std::fs::create_dir_all(&dir).unwrap();
        let first = dir.join("1반.csv");
        let second = dir.join("2반.csv");
        let broken = dir.join("깨짐.csv");
        std::fs::write(&first, "번호,이름\n1,가\n").unwrap();
        std::fs::write(&second, "이름,번호\n나,2\n").unwrap();
        std::fs::write(&broken, [0xFFu8, 0xFE, 0xFF]).unwrap();
        let sources = vec![first.clone(), second.clone(), broken.clone()];

        let (dest, outcome) = merge_files(&sources, "", true, false).unwrap();
        assert_eq!(dest, dir.join("1반_취합.xlsx"));
        assert_eq!(outcome.skipped_files, vec!["깨짐.csv".to_string()]);
        let back = read_table(&dest).unwrap();
        assert_eq!(
            back.rows,
            vec![
                vec![text("원본 파일"), text("번호"), text("이름")],
                vec![text("1반.csv"), number("1"), text("가")],
                vec![text("2반.csv"), number("2"), text("나")],
            ]
        );

        let (again, _) = merge_files(&sources, "", true, false).unwrap();
        assert_eq!(again, dir.join("1반_취합_2.xlsx"));
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "번호,이름\n1,가\n");
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "이름,번호\n나,2\n");

        assert!(merge_files(&[broken], "", true, false).is_err());
        assert!(merge_files(&[], "", true, false).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn named_pair(file_index: u32, source: &str, target: &str) -> JoinPair {
        JoinPair {
            file_index,
            source: source.into(),
            target: target.into(),
            key: String::new(),
            key_at: None,
            source_at: None,
            target_at: None,
            data_from: None,
            data_to: None,
        }
    }

    fn slot(name: &str, rows: Vec<Vec<Cell>>) -> Slot {
        Slot { name: name.into(), table: Some(SheetTable { rows, limited: false, lines: Vec::new(), formulas: Vec::new() }) }
    }

    #[test]
    fn join_fills_blank_cells_for_the_same_key_and_keeps_existing_values() {
        let base = slot(
            "기준.xlsx",
            vec![
                vec![text("학교명"), text("점검날짜")],
                vec![text("A학교"), Cell::Empty],
                vec![text("B학교"), text("2026-01-01")],
                vec![text("C학교"), Cell::Empty],
            ],
        );
        let other = slot(
            "시행.xlsx",
            vec![
                vec![text("학교명"), text("시행일자")],
                vec![text(" A학교 "), text("2026-03-01")],
                vec![text("B학교"), text("2026-04-01")],
                vec![text("A학교"), text("2099-01-01")],
            ],
        );
        let pairs = vec![named_pair(1, "시행일자", "점검날짜")];
        let built = join_tables(vec![base, other], " 학교명 ", &pairs, JoinAnchor::default()).unwrap();
        assert_eq!(
            built.rows,
            vec![
                vec![text("학교명"), text("점검날짜")],
                vec![text("A학교"), text("2026-03-01")],
                vec![text("B학교"), text("2026-01-01")],
                vec![text("C학교"), Cell::Empty],
            ]
        );
        assert_eq!(built.fill_count, 1);
        assert_eq!(built.keep_count, 1);
        assert_eq!(built.miss_count, 1);
        assert_eq!(built.shown[0].kind, "넣음");
        assert_eq!(built.shown[0].key, "A학교");
        assert_eq!(built.shown[0].value, "2026-03-01");
        assert!(built.notes.iter().any(|note| note.contains("여러 줄")));
        assert!(built.notes.iter().any(|note| note.contains("없는 키")));
    }

    #[test]
    fn join_treats_short_and_long_school_names_as_the_same_key() {
        assert_eq!(value_key("강릉초"), value_key("강릉초등학교"));
        assert_eq!(value_key("주문진 중"), value_key("주문진중학교"));
        assert_eq!(value_key("강릉고"), value_key("강릉고등학교"));
        assert_eq!(value_key("솔향유"), value_key("솔향유치원"));
        assert_ne!(value_key("강릉초"), value_key("강릉중"));

        let base = slot(
            "기준.xlsx",
            vec![
                vec![text("학교명"), text("점검날짜")],
                vec![text("강릉초"), Cell::Empty],
                vec![text("주문진중학교"), Cell::Empty],
                vec![text("강릉고"), Cell::Empty],
                vec![text("솔향유치원"), Cell::Empty],
            ],
        );
        let other = slot(
            "시행.xlsx",
            vec![
                vec![text("학교명"), text("시행일자")],
                vec![text("강릉초등학교"), text("1")],
                vec![text("주문진중"), text("2")],
                vec![text("강릉고등학교"), text("3")],
                vec![text("솔향유"), text("4")],
            ],
        );
        let pairs = vec![named_pair(1, "시행일자", "점검날짜")];
        let built = join_tables(vec![base, other], "학교명", &pairs, JoinAnchor::default()).unwrap();
        assert_eq!(built.fill_count, 4);
        assert_eq!(built.miss_count, 0);
        assert_eq!(built.rows[1][1], text("1"));
        assert_eq!(built.rows[4][1], text("4"));
    }

    #[test]
    fn join_adds_a_column_when_the_target_name_is_new_and_skips_a_file_without_the_key() {
        let base = slot("기준.xlsx", vec![vec![text("학교명")], vec![text("A학교")]]);
        let other = slot("시행.xlsx", vec![vec![text("학교명"), text("시행일자")], vec![text("A학교"), text("2026-03-01")]]);
        let missing = slot("없음.xlsx", vec![vec![text("이름")], vec![text("A학교")]]);
        let pairs = vec![named_pair(1, "시행일자", "시행일자"), named_pair(2, "이름", "이름")];
        let built = join_tables(vec![base, other, missing], "학교명", &pairs, JoinAnchor::default()).unwrap();
        assert_eq!(
            built.rows,
            vec![vec![text("학교명"), text("시행일자")], vec![text("A학교"), text("2026-03-01")]]
        );
        assert_eq!(built.fill_count, 1);
        assert!(built.notes.iter().any(|note| note.contains("맞출 열")));
        assert!(join_tables(vec![slot("a", vec![vec![text("학교명")], vec![text("A")]])], "", &pairs, JoinAnchor::default()).is_err());
    }

    #[test]
    fn join_counts_a_missing_key_once_even_with_several_column_pairs() {
        let base = slot(
            "기준.xlsx",
            vec![
                vec![text("학교명"), text("연락처"), text("담당")],
                vec![text("A학교"), Cell::Empty, Cell::Empty],
                vec![text("없는학교"), Cell::Empty, Cell::Empty],
            ],
        );
        let other = slot(
            "값.xlsx",
            vec![
                vec![text("학교명"), text("전화"), text("이름")],
                vec![text("A학교"), text("111"), text("김")],
            ],
        );
        let pairs = vec![named_pair(1, "전화", "연락처"), named_pair(1, "이름", "담당")];
        let built = join_tables(vec![base, other], "학교명", &pairs, JoinAnchor::default()).unwrap();
        assert_eq!(built.fill_count, 2);
        assert_eq!(built.miss_count, 1);
        assert!(built.notes.iter().any(|note| note == "다른 파일에 없는 키 1건"));
    }

    const TWO_SHEETS: &str = r#"<workbook xmlns:r="r"><sheets><sheet name="총괄" sheetId="1" r:id="rId1"/><sheet name="먹는물 &amp; 수질" sheetId="2" r:id="rId2"/><sheet name="숨김" sheetId="3" state="hidden" r:id="rId3"/></sheets></workbook>"#;
    const TWO_RELS: &str = r#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Target="worksheets/sheet2.xml"/><Relationship Id="rId3" Target="worksheets/sheet3.xml"/></Relationships>"#;

    fn two_sheet_book() -> std::path::PathBuf {
        let first = sheet(r#"<row r="1"><c r="A1" t="inlineStr"><is><t>첫 시트</t></is></c></row>"#);
        let second = sheet(r#"<row r="1"><c r="A1" t="inlineStr"><is><t>둘째 시트</t></is></c></row>"#);
        let third = sheet(r#"<row r="1"><c r="A1" t="inlineStr"><is><t>숨긴 시트</t></is></c></row>"#);
        write_xlsx(&[
            ("xl/workbook.xml", TWO_SHEETS),
            ("xl/_rels/workbook.xml.rels", TWO_RELS),
            ("xl/worksheets/sheet1.xml", &first),
            ("xl/worksheets/sheet2.xml", &second),
            ("xl/worksheets/sheet3.xml", &third),
        ])
    }

    #[test]
    fn reads_the_sheet_by_name_and_lists_only_visible_sheets() {
        let path = two_sheet_book();
        let names = xlsx_sheet_names(&path).unwrap();
        assert_eq!(names, vec!["총괄".to_string(), "먹는물 & 수질".to_string()]);
        let first = read_xlsx_sheet(&path, None).unwrap();
        assert_eq!(first.rows, vec![vec![text("첫 시트")]]);
        let named = read_xlsx_sheet(&path, Some("먹는물 & 수질")).unwrap();
        assert_eq!(named.rows, vec![vec![text("둘째 시트")]]);
        assert!(read_xlsx_sheet(&path, Some("없는 시트")).is_err());
        assert_eq!(read_xlsx_sheet(&path, Some("  ")).unwrap().rows, first.rows);
        let slots = slots_from(&[path.clone()], &["먹는물 & 수질".to_string()]);
        assert_eq!(slots[0].table.as_ref().unwrap().rows, named.rows);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn join_matches_each_file_by_its_own_key_name() {
        let base = slot(
            "기준.xlsx",
            vec![
                vec![text("급별"), text("대상학교"), text("점검일자")],
                vec![text("초"), text("강릉초등학교"), Cell::Empty],
                vec![text("초"), text("신영초"), Cell::Empty],
            ],
        );
        let other = slot(
            "계획표.pdf",
            vec![
                vec![text("번호"), text("학교명"), text("채수일자")],
                vec![text("1"), text("강릉초"), text("2026-10-26")],
                vec![text("2"), text("신영초등학교"), text("2026-10-27")],
            ],
        );
        let mut pair = named_pair(1, "채수일자", "점검일자");
        pair.key = "학교명".into();
        let built = join_tables(vec![base, other], "대상학교", &[pair], JoinAnchor::default()).unwrap();
        assert_eq!(built.fill_count, 2);
        assert_eq!(built.rows[1][2], text("2026-10-26"));
        assert_eq!(built.rows[2][2], text("2026-10-27"));

        // 이 파일의 맞출 열 이름이 비어 있으면 기준 파일의 맞출 열 이름을 쓴다.
        let base = slot("기준.xlsx", vec![vec![text("학교명"), text("점검일자")], vec![text("강릉초"), Cell::Empty]]);
        let other = slot("값.xlsx", vec![vec![text("학교명"), text("채수일자")], vec![text("강릉초"), text("1")]]);
        let built = join_tables(vec![base, other], "학교명", &[named_pair(1, "채수일자", "점검일자")], JoinAnchor::default()).unwrap();
        assert_eq!(built.fill_count, 1);
    }

    #[test]
    fn join_reads_columns_by_number_when_the_header_spans_two_rows() {
        // 기준 파일은 표제 아래 제목 줄, 값 파일은 두 줄짜리 제목이라 이름 대신 열 번호로 맞춘다.
        let base = slot(
            "기준.xlsx",
            vec![
                vec![text("순회점검 결과")],
                vec![text("급별"), text("번호"), text("대상학교"), text("점검일자")],
                vec![text("초"), text("1"), text("강릉초"), Cell::Empty],
                vec![Cell::Empty, text("2"), text("신영초"), text("2026-01-01")],
            ],
        );
        let other = slot(
            "계획표.pdf",
            vec![
                vec![text("채수 일정")],
                vec![text("연"), text("급"), text("학교명"), text("채수일자")],
                vec![text("번"), text("별"), Cell::Empty, Cell::Empty],
                vec![text("1"), text("초"), text("강릉초등학교"), text("2026-10-26")],
                vec![text("2"), text("초"), text("신영초"), text("2026-10-27")],
            ],
        );
        let pair = JoinPair {
            file_index: 1,
            source: "채수일자".into(),
            target: "점검일자".into(),
            key: "학교명".into(),
            key_at: Some(2),
            source_at: Some(3),
            target_at: Some(3),
            data_from: Some(3),
            data_to: None,
        };
        let anchor = JoinAnchor { key_at: Some(2), data_from: Some(2), data_to: None };
        let built = join_tables(vec![base, other], "", &[pair], anchor).unwrap();
        assert_eq!(built.fill_count, 1);
        assert_eq!(built.keep_count, 1);
        assert_eq!(built.rows[2][3], text("2026-10-26"));
        assert_eq!(built.rows[3][3], text("2026-01-01"));
    }

    #[test]
    fn join_file_name_uses_merge_suffix_only_when_a_title_is_given() {
        let first = Path::new("C:/문서/점검.xlsx");
        assert_eq!(join_file_name("", first), "점검_병합.xlsx");
        assert_eq!(join_file_name("3월 맞춤", first), "3월 맞춤.xlsx");
        assert_eq!(join_file_name("..\\evil", first), "점검_병합.xlsx");
    }

    #[test]
    fn sheet_file_name_uses_excel_suffix_and_keeps_a_spreadsheet_base() {
        let first = Path::new("C:/문서/점검표.pdf");
        assert_eq!(sheet_file_name("", first), "점검표_엑셀.xlsx");
        assert_eq!(sheet_file_name("3월 표", first), "3월 표.xlsx");
        assert_eq!(sheet_file_name("..\\evil", first), "점검표_엑셀.xlsx");
        assert!(spreadsheet_base(Path::new("a.xlsx")));
        assert!(spreadsheet_base(Path::new("a.CSV")));
        assert!(!spreadsheet_base(Path::new("a.pdf")));
    }

    #[test]
    fn join_reads_only_the_rows_and_columns_the_user_marked() {
        let base = slot(
            "기준.xlsx",
            vec![
                vec![text("2026 현황")],
                vec![text("학교명"), text("남"), text("여")],
                vec![text("강릉초"), Cell::Empty, text("1")],
                vec![text("합계"), text("9"), text("9")],
            ],
        );
        let other = slot(
            "시행.xlsx",
            vec![
                vec![text("표제")],
                vec![text("학교"), text("날짜")],
                vec![text("강릉초등학교"), text("3월")],
                vec![text("다른학교"), text("4월")],
            ],
        );
        let pairs = vec![JoinPair {
            file_index: 1,
            source: String::new(),
            target: String::new(),
            key: String::new(),
            key_at: Some(0),
            source_at: Some(1),
            target_at: Some(1),
            data_from: Some(2),
            data_to: Some(2),
        }];
        let anchor = JoinAnchor { key_at: Some(0), data_from: Some(2), data_to: Some(2) };
        let built = join_tables(vec![base, other], "", &pairs, anchor).unwrap();
        assert_eq!(built.fill_count, 1);
        assert_eq!(built.rows[2][1], text("3월"));
        assert_eq!(built.rows[3][1], text("9"));
        assert!(built.notes.iter().all(|note| !note.contains("강릉") && !note.contains('\\')));

        let wide = JoinPair {
            file_index: 1,
            source: String::new(),
            target: String::new(),
            key: String::new(),
            key_at: Some(40),
            source_at: Some(1),
            target_at: Some(1),
            data_from: Some(2),
            data_to: Some(2),
        };
        let again = slot(
            "기준.xlsx",
            vec![
                vec![text("2026 현황")],
                vec![text("학교명"), text("남")],
                vec![text("강릉초"), Cell::Empty],
            ],
        );
        let other = slot(
            "시행.xlsx",
            vec![vec![text("학교"), text("날짜")], vec![text("강릉초"), text("3월")], vec![text("강릉초"), text("3월")]],
        );
        let missed = join_tables(vec![again, other], "", &[wide], anchor).unwrap();
        assert_eq!(missed.fill_count, 0);
        assert!(missed.notes.iter().any(|note| note.contains("칸")));
        assert!(missed.notes.iter().all(|note| !note.contains("강릉") && !note.contains('\\')));
    }

    fn part_of(path: &std::path::Path, name: &str) -> String {
        let mut archive = ZipArchive::new(File::open(path).unwrap()).unwrap();
        let mut budget = 0u64;
        read_part(&mut archive, name, &mut budget).unwrap().unwrap_or_default()
    }

    #[test]
    fn saving_keeps_the_original_cell_styles_and_other_sheets() {
        let other = sheet(r#"<row r="1"><c r="A1" t="inlineStr"><is><t>다른 시트</t></is></c></row>"#);
        let target = sheet(concat!(
            r#"<row r="1" spans="1:2"><c r="A1" t="inlineStr"><is><t>학교명</t></is></c><c r="B1" t="inlineStr"><is><t>점검일자</t></is></c></row>"#,
            r#"<row r="2" spans="1:2"><c r="A2" s="1" t="inlineStr"><is><t>강릉초등학교</t></is></c><c r="B2" s="2"/></row>"#,
            r#"<row r="4"><c r="A4" t="inlineStr"><is><t>신영초</t></is></c><c r="B4" s="2"><v></v></c></row>"#,
            r#"<row r="5"><c r="A5" t="inlineStr"><is><t>한솔초</t></is></c></row>"#,
            r#"<row r="6"><c r="A6" t="inlineStr"><is><t>남산초</t></is></c><c r="B6" s="2" t="inlineStr"><is><t>이미 있음</t></is></c></row>"#,
        ));
        let styles = r#"<styleSheet><cellXfs count="3"><xf numFmtId="0"/><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs></styleSheet>"#;
        let path = write_xlsx(&[
            ("xl/workbook.xml", TWO_SHEETS),
            ("xl/_rels/workbook.xml.rels", TWO_RELS),
            ("xl/styles.xml", styles),
            ("xl/worksheets/sheet1.xml", &other),
            ("xl/worksheets/sheet2.xml", &target),
        ]);
        let table = read_xlsx_sheet(&path, Some("먹는물 & 수질")).unwrap();
        assert_eq!(table.lines, vec![1, 2, 4, 5, 6]);
        let base = Slot { name: "기준.xlsx".into(), table: Some(table) };
        let values = slot(
            "값.csv",
            vec![
                vec![text("학교명"), text("채수일자")],
                vec![text("강릉초"), text("2026-10-26")],
                vec![text("신영초"), text("2026-10-27")],
                vec![text("한솔초"), text("2026-10-28")],
                vec![text("남산초"), text("2026-10-29")],
            ],
        );
        let built = join_tables(vec![base, values], "학교명", &[named_pair(1, "채수일자", "점검일자")], JoinAnchor::default()).unwrap();
        assert_eq!((built.fill_count, built.keep_count), (3, 1));

        let dest = temp_file("xlsx");
        assert!(save_with_original_format(&path, &dest, Some("먹는물 & 수질"), &built));
        let saved = part_of(&dest, "xl/worksheets/sheet2.xml");
        // 날짜 서식 칸은 일련번호로 쓰고, 서식 번호는 그대로 둔다.
        let first_day = text_to_serial("2026-10-26", false).unwrap();
        let second_day = text_to_serial("2026-10-27", false).unwrap();
        assert!(saved.contains(&format!(r#"<c r="B2" s="2"><v>{first_day}</v></c>"#)), "{saved}");
        assert!(saved.contains(&format!(r#"<c r="B4" s="2"><v>{second_day}</v></c>"#)), "{saved}");
        assert!(saved.contains(r#"<c r="B5" t="inlineStr"><is><t xml:space="preserve">2026-10-28</t></is></c></row>"#), "{saved}");
        assert!(saved.contains(r#"<c r="A2" s="1" t="inlineStr">"#));
        assert!(saved.contains("이미 있음") && !saved.contains("2026-10-29"));
        // 다른 시트와 서식 파일은 글자 그대로
        assert_eq!(part_of(&dest, "xl/worksheets/sheet1.xml"), other);
        assert_eq!(part_of(&dest, "xl/styles.xml"), styles);
        assert_eq!(part_of(&dest, "xl/workbook.xml"), TWO_SHEETS);
        // 다시 읽으면 값이 들어 있고, 원본은 바뀌지 않았다
        let again = read_xlsx_sheet(&dest, Some("먹는물 & 수질")).unwrap();
        assert_eq!(again.rows[1][1], text("2026-10-26"));
        assert_eq!(again.rows[2][1], text("2026-10-27"));
        assert_eq!(again.rows[3][1], text("2026-10-28"));
        assert_eq!(read_xlsx_sheet(&path, Some("먹는물 & 수질")).unwrap().rows[1].get(1), None);
        // 이미 있는 파일 위에는 쓰지 않는다
        assert!(!save_with_original_format(&path, &dest, Some("먹는물 & 수질"), &built));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&dest);
    }

    #[test]
    fn saving_puts_formulas_back_except_on_filled_cells() {
        let target = sheet(concat!(
            r#"<row r="1"><c r="A1" t="inlineStr"><is><t>학교</t></is></c><c r="B1" t="inlineStr"><is><t>값</t></is></c></row>"#,
            r#"<row r="2"><c r="A2" t="inlineStr"><is><t>가학교</t></is></c><c r="B2"><f>1+1</f><v>2</v></c></row>"#,
            r#"<row r="3"><c r="A3" t="inlineStr"><is><t>나학교</t></is></c><c r="B3"><f>2+2</f><v></v></c></row>"#,
            r#"<row r="4"><c r="A4" t="inlineStr"><is><t>다학교</t></is></c><c r="B4"><f t="shared" si="0" ref="B4">3+3</f><v>6</v></c></row>"#,
            r#"<row r="5"><c r="A5" t="inlineStr"><is><t>라학교</t></is></c><c r="B5"><f t="shared" si="0"/><v></v></c></row>"#,
        ));
        let chain = r#"<calcChain><c r="B2" i="1"/><c r="B3" i="1"/><c r="B4" i="1"/><c r="B5" i="1"/></calcChain>"#;
        let path = write_xlsx(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/calcChain.xml", chain),
            ("xl/worksheets/sheet1.xml", &target),
        ]);
        let table = read_xlsx(&path).unwrap();
        assert_eq!(table.formulas.len(), 4);
        let base = Slot { name: "기준.xlsx".into(), table: Some(table) };
        let values = slot(
            "값.csv",
            vec![vec![text("학교"), text("값")], vec![text("나학교"), text("9")], vec![text("라학교"), text("8")]],
        );
        let built = join_tables(vec![base, values], "학교", &[named_pair(1, "값", "값")], JoinAnchor::default()).unwrap();
        assert_eq!(built.fill_count, 2);
        let dest = temp_file("xlsx");
        assert!(save_with_original_format(&path, &dest, None, &built));
        let saved = part_of(&dest, "xl/worksheets/sheet1.xml");
        assert!(saved.contains("<f>1+1</f>"), "{saved}");
        assert!(saved.contains("<f>2+2</f>") == false, "{saved}");
        assert!(saved.contains("9"), "{saved}");
        assert!(!saved.contains(r#"t="shared""#), "{saved}");
        let calc = part_of(&dest, "xl/calcChain.xml");
        assert!(calc.contains(r#"r="B2""#), "{calc}");
        assert!(!calc.contains(r#"r="B3""#), "{calc}");
        assert!(!calc.contains(r#"r="B4""#), "{calc}");
        assert!(!calc.contains(r#"r="B5""#), "{calc}");
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&dest);
    }

    #[test]
    fn saving_keeps_untouched_sheet_bytes() {
        let marker = r#"xr:uid="{01234567-89AB-CDEF-0123-456789ABCDEF}""#;
        let sheet_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" mc:Ignorable=\"x14ac\" {marker}><sheetViews><sheetView workbookViewId=\"0\"/></sheetViews><sheetData><row r=\"1\"><c r=\"A1\" t=\"inlineStr\"><is><t>학교</t></is></c><c r=\"B1\" t=\"inlineStr\"><is><t>날짜</t></is></c></row><row r=\"2\" spans=\"1:2\"><c r=\"A2\" t=\"inlineStr\"><is><t>가학교</t></is></c><c r=\"B2\" s=\"2\"/></row></sheetData></worksheet>"
        );
        let styles = r#"<styleSheet><cellXfs count="3"><xf numFmtId="0"/><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs></styleSheet>"#;
        let path = write_xlsx(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/styles.xml", styles),
            ("xl/worksheets/sheet1.xml", &sheet_xml),
        ]);
        let table = read_xlsx(&path).unwrap();
        let base = Slot { name: "기준.xlsx".into(), table: Some(table) };
        let values = slot(
            "값.csv",
            vec![vec![text("학교"), text("날짜")], vec![text("가학교"), text("2026-10-26")]],
        );
        let built = join_tables(vec![base, values], "학교", &[named_pair(1, "날짜", "날짜")], JoinAnchor::default()).unwrap();
        assert_eq!(built.fill_count, 1);
        let dest = temp_file("xlsx");
        assert!(save_with_original_format(&path, &dest, None, &built));
        let saved = part_of(&dest, "xl/worksheets/sheet1.xml");
        let cut = sheet_xml.find("<sheetData").unwrap();
        assert_eq!(&saved[..cut], &sheet_xml[..cut], "{saved}");
        assert!(saved.contains("spans=\"1:2\""), "{saved}");
        let serial = text_to_serial("2026-10-26", false).unwrap();
        assert!(saved.contains(&format!("<c r=\"B2\" s=\"2\"><v>{serial}</v></c>")), "{saved}");
        assert!(xml_tags_match(&saved));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&dest);
    }

    #[test]
    fn saving_prefixed_sheet_writes_the_value_with_the_same_prefix() {
        let sheet_xml = r#"<?xml version="1.0" encoding="utf-8"?><x:worksheet xmlns:x="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><x:sheetData><x:row r="1"><x:c r="A1" t="str"><x:v>학교</x:v></x:c><x:c r="B1" t="str"><x:v>날짜</x:v></x:c></x:row><x:row r="2"><x:c r="A2" t="str"><x:v>가학교</x:v></x:c><x:c r="B2" s="1" /></x:row></x:sheetData></x:worksheet>"#;
        let styles = r#"<styleSheet><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs></styleSheet>"#;
        let path = write_xlsx(&[
            ("xl/workbook.xml", WORKBOOK),
            ("xl/_rels/workbook.xml.rels", RELS),
            ("xl/styles.xml", styles),
            ("xl/worksheets/sheet1.xml", sheet_xml),
        ]);
        let table = read_xlsx(&path).unwrap();
        let base = Slot { name: "기준.xlsx".into(), table: Some(table) };
        let values = slot(
            "값.csv",
            vec![vec![text("학교"), text("날짜")], vec![text("가학교"), text("2026-10-26")]],
        );
        let built = join_tables(vec![base, values], "학교", &[named_pair(1, "날짜", "날짜")], JoinAnchor::default()).unwrap();
        assert_eq!(built.fill_count, 1);
        let dest = temp_file("xlsx");
        assert!(save_with_original_format(&path, &dest, None, &built));
        let saved = part_of(&dest, "xl/worksheets/sheet1.xml");
        let serial = text_to_serial("2026-10-26", false).unwrap();
        assert!(saved.contains(&format!(r#"<x:c r="B2" s="1"><x:v>{serial}</x:v></x:c>"#)), "{saved}");
        assert!(!saved.contains("<v>"), "{saved}");
        assert!(xml_tags_match(&saved));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&dest);
    }

    #[test]
    fn date_text_roundtrip_uses_excel_serial() {
        let shown = serial_to_text(44927.0, false).unwrap();
        assert_eq!(text_to_serial(&shown, false).as_deref(), Some("44927"));
        let with_time = serial_to_text(44927.5, false).unwrap();
        let back = text_to_serial(&with_time, false).unwrap();
        let parsed: f64 = back.parse().unwrap();
        assert!((parsed - 44927.5).abs() < 0.0001, "{back}");
    }
}
