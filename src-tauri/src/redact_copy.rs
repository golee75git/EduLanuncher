//! 개인정보 자리를 검은 칸(█)으로 가린 사본을 원본 옆에 새 파일로 만든다.
//! 원본은 읽기만 하고 고치거나 덮어쓰지 않는다. 같은 이름이 있으면 번호를 붙여 새로 만든다.
//! 글 파일(txt, csv, md)과 docx, hwpx의 글자 조각 안에서만 값을 바꾼다. 글자가 여러 조각으로 나뉜 곳은
//! 못 가릴 수 있어서, 만든 뒤 사본을 다시 검사해 남은 개인정보 수를 알린다.

use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::privacy_scan;

pub const BLOCK: char = '\u{2588}';
const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Outcome {
    pub ok: bool,
    pub note: String,
    pub saved: Option<PathBuf>,
}

impl Outcome {
    fn fail(note: impl Into<String>) -> Self {
        Self { ok: false, note: note.into(), saved: None }
    }
}

/// 가린 사본을 만들 수 있는 형식인지.
pub fn supported(path: &Path) -> bool {
    matches!(extension_of(path).as_str(), "txt" | "csv" | "md" | "docx" | "hwpx")
}

fn extension_of(path: &Path) -> String {
    path.extension().and_then(|ext| ext.to_str()).unwrap_or("").to_ascii_lowercase()
}

/// 값을 같은 글자 수의 블록으로 바꾼다. 긴 값부터 놓인 목록을 받는다.
fn block_values(text: &str, values: &[String]) -> String {
    let mut out = text.to_string();
    for value in values {
        if value.is_empty() || !out.contains(value.as_str()) {
            continue;
        }
        let blocks: String = std::iter::repeat(BLOCK).take(value.chars().count()).collect();
        out = out.replace(value.as_str(), &blocks);
    }
    out
}

/// XML에서 태그 밖의 글자 조각에만 값 바꾸기를 적용한다. 태그와 속성은 건드리지 않는다.
fn block_in_xml_text(xml: &str, values: &[String]) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while !rest.is_empty() {
        match rest.find('<') {
            Some(at) => {
                out.push_str(&block_values(&rest[..at], values));
                let tail = &rest[at..];
                let end = tail.find('>').map(|index| index + 1).unwrap_or(tail.len());
                out.push_str(&tail[..end]);
                rest = &tail[end..];
            }
            None => {
                out.push_str(&block_values(rest, values));
                break;
            }
        }
    }
    out
}

/// 원본 옆에서 아직 없는 이름을 고른다. 예: 명단_가림.docx, 명단_가림(2).docx
fn free_name(original: &Path) -> Option<PathBuf> {
    let dir = original.parent()?;
    let stem = original.file_stem()?.to_string_lossy().into_owned();
    let ext = original.extension().map(|ext| format!(".{}", ext.to_string_lossy())).unwrap_or_default();
    for number in 1..=99u32 {
        let suffix = if number == 1 { String::new() } else { format!("({number})") };
        let candidate = dir.join(format!("{stem}_가림{suffix}{ext}"));
        if !candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

/// 글 파일: 원래 BOM이 있으면 그대로, 한글 코드 페이지였으면 읽을 수 있게 BOM을 붙여 UTF-8로 쓴다.
fn redact_text(bytes: &[u8], values: &[String]) -> Result<Vec<u8>, String> {
    let had_bom = bytes.starts_with(&[0xEF, 0xBB, 0xBF]);
    let was_utf8 = std::str::from_utf8(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)).is_ok();
    let text = privacy_scan::decode_text(bytes).ok_or_else(|| "글 파일을 읽지 못했습니다.".to_string())?;
    let mut out = Vec::new();
    if had_bom || !was_utf8 {
        out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    }
    out.extend_from_slice(block_values(&text, values).as_bytes());
    Ok(out)
}

/// docx, hwpx: 압축 안의 xml에서 글자 조각만 바꾸고 나머지 항목은 그대로 옮긴다.
fn redact_zip(bytes: &[u8], values: &[String], inside: fn(&str) -> bool) -> Result<Vec<u8>, String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| "압축 문서를 읽지 못했습니다.".to_string())?;
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let mut total = 0u64;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|_| "압축 문서를 읽지 못했습니다.".to_string())?;
        let name = entry.name().map_err(|_| "압축 항목 이름을 읽지 못했습니다.".to_string())?.into_owned();
        let mut options = SimpleFileOptions::default().compression_method(entry.compression());
        if let Some(time) = entry.last_modified() {
            options = options.last_modified_time(time);
        }
        if entry.is_dir() || name.ends_with('/') {
            writer.add_directory(name, options).map_err(|_| "사본을 쓰지 못했습니다.".to_string())?;
            continue;
        }
        if entry.size() > MAX_ENTRY_BYTES {
            return Err("문서 안의 항목이 너무 커서 사본을 만들지 못했습니다.".into());
        }
        total = total.saturating_add(entry.size());
        if total > 4 * MAX_ENTRY_BYTES {
            return Err("문서가 너무 커서 사본을 만들지 못했습니다.".into());
        }
        let mut body = Vec::new();
        entry.read_to_end(&mut body).map_err(|_| "압축 문서를 읽지 못했습니다.".to_string())?;
        if inside(&name.to_ascii_lowercase()) {
            if let Ok(xml) = String::from_utf8(body.clone()) {
                body = block_in_xml_text(&xml, values).into_bytes();
            }
        }
        writer.start_file(name, options).map_err(|_| "사본을 쓰지 못했습니다.".to_string())?;
        writer.write_all(&body).map_err(|_| "사본을 쓰지 못했습니다.".to_string())?;
    }
    let cursor = writer.finish().map_err(|_| "사본을 마무리하지 못했습니다.".to_string())?;
    Ok(cursor.into_inner())
}

fn docx_text_part(lower: &str) -> bool {
    lower.starts_with("word/") && lower.ends_with(".xml") && !lower.contains("/_rels/")
}

fn hwpx_text_part(lower: &str) -> bool {
    lower.ends_with(".xml") && (lower.starts_with("contents/") || lower.contains("section"))
}

/// path의 가린 사본을 원본 옆에 만든다.
pub fn make_copy(path: &Path) -> Outcome {
    if !supported(path) {
        return Outcome::fail("이 형식은 가린 사본을 만들 수 없습니다. 글 파일, 워드, 한글 문서만 됩니다.");
    }
    let ext = extension_of(path);
    let Ok(bytes) = std::fs::read(path) else {
        return Outcome::fail("원본 파일을 읽지 못했습니다.");
    };
    let values = match privacy_scan::redaction_values(&ext, &bytes) {
        Ok(values) => values,
        Err(_) => return Outcome::fail("개인정보를 다시 찾지 못해 사본을 만들지 못했습니다."),
    };
    if values.is_empty() {
        return Outcome::fail("가릴 개인정보가 없습니다.");
    }
    let made = match ext.as_str() {
        "docx" => redact_zip(&bytes, &values, docx_text_part),
        "hwpx" => redact_zip(&bytes, &values, hwpx_text_part),
        _ => redact_text(&bytes, &values),
    };
    let made = match made {
        Ok(made) => made,
        Err(note) => return Outcome::fail(note),
    };
    let Some(target) = free_name(path) else {
        return Outcome::fail("사본 이름을 정하지 못했습니다. 같은 이름의 사본이 너무 많습니다.");
    };
    let written = std::fs::OpenOptions::new().write(true).create_new(true).open(&target).and_then(|mut file| file.write_all(&made));
    if written.is_err() {
        let _ = std::fs::remove_file(&target);
        return Outcome::fail("사본을 저장하지 못했습니다. 폴더에 쓸 수 있는지 확인해 주세요.");
    }
    let name = target.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    // 만든 사본을 다시 검사해 남은 개인정보를 알린다. 글자가 여러 조각으로 나뉜 곳은 못 가렸을 수 있다.
    let remain: u32 = privacy_scan::scan_path(&target).types.iter().filter(|item| item.kind != privacy_scan::FindingKind::Org && !item.kind.is_check()).map(|item| item.count).sum();
    // 알림창의 한 줄에 들어가도록 짧게 쓰고, 핵심인 남은 건수를 앞에 둔다. 전체 문장은 마우스를 올리면 보인다.
    let note = if remain == 0 {
        format!("가린 사본을 만들었습니다 · 남은 개인정보 0건 · {name}")
    } else {
        format!("가린 사본을 만들었습니다 · 남은 개인정보 {remain}건(글자가 나뉜 곳 등) · {name}")
    };
    Outcome { ok: true, note, saved: Some(target) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(list: &[&str]) -> Vec<String> {
        let mut out: Vec<String> = list.iter().map(|text| text.to_string()).collect();
        out.sort_by_key(|value| std::cmp::Reverse(value.chars().count()));
        out
    }

    #[test]
    fn values_become_blocks_of_the_same_length() {
        let shown = block_values("연락처 010-2111-2222 입니다", &values(&["010-2111-2222"]));
        assert_eq!(shown, "연락처 █████████████ 입니다");
        assert!(!shown.contains("2111"));
    }

    #[test]
    fn xml_tags_and_attributes_stay_and_only_text_changes() {
        let xml = r#"<w:p w:rsid="010-2111-2222"><w:r><w:t>전화 010-2111-2222</w:t></w:r></w:p>"#;
        let out = block_in_xml_text(xml, &values(&["010-2111-2222"]));
        assert!(out.contains(r#"w:rsid="010-2111-2222""#), "{out}");
        assert!(out.contains("전화 █████████████"), "{out}");
    }

    #[test]
    fn copy_name_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("redact-name-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("명단.docx");
        assert_eq!(free_name(&original).unwrap(), dir.join("명단_가림.docx"));
        std::fs::write(dir.join("명단_가림.docx"), b"x").unwrap();
        assert_eq!(free_name(&original).unwrap(), dir.join("명단_가림(2).docx"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn text_copy_hides_everything_and_leaves_the_original_alone() {
        let dir = std::env::temp_dir().join(format!("redact-txt-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("연락.txt");
        let source = "담당 010-2111-2222\n문의 teacher@school.kr\n";
        std::fs::write(&original, source).unwrap();
        let outcome = make_copy(&original);
        assert!(outcome.ok, "{}", outcome.note);
        let saved = outcome.saved.clone().expect("사본 경로");
        let copy = std::fs::read_to_string(&saved).unwrap();
        let after = std::fs::read_to_string(&original).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(after, source, "원본은 바뀌면 안 된다");
        assert!(copy.contains("담당 ") && copy.contains('\u{2588}'));
        assert!(!copy.contains("2111") && !copy.contains("teacher"), "{copy}");
        assert!(outcome.note.contains("남은 개인정보 0건"), "{}", outcome.note);
        assert!(saved.file_name().unwrap().to_string_lossy().contains("_가림"));
    }

    #[test]
    fn docx_copy_blocks_text_and_keeps_other_entries() {
        let dir = std::env::temp_dir().join(format!("redact-docx-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("안내.docx");
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        writer.start_file("[Content_Types].xml", options).unwrap();
        writer.write_all(br#"<?xml version="1.0"?><Types></Types>"#).unwrap();
        writer.start_file("word/document.xml", options).unwrap();
        writer
            .write_all("<?xml version=\"1.0\"?><w:document><w:body><w:p><w:r><w:t>학부모 연락처 010-2111-2222 입니다</w:t></w:r></w:p></w:body></w:document>".as_bytes())
            .unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        std::fs::write(&original, &bytes).unwrap();
        let outcome = make_copy(&original);
        assert!(outcome.ok, "{}", outcome.note);
        let saved = outcome.saved.clone().unwrap();
        let mut archive = ZipArchive::new(Cursor::new(std::fs::read(&saved).unwrap())).unwrap();
        let mut xml = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut xml).unwrap();
        let mut types = String::new();
        archive.by_name("[Content_Types].xml").unwrap().read_to_string(&mut types).unwrap();
        let untouched = std::fs::read(&original).unwrap() == bytes;
        let _ = std::fs::remove_dir_all(&dir);
        assert!(untouched, "원본은 바뀌면 안 된다");
        assert!(xml.contains("학부모 연락처 █████████████ 입니다") && !xml.contains("2111"), "{xml}");
        assert!(xml.contains("<w:t>") && types.contains("<Types>"), "{xml}");
    }

    #[test]
    fn unsupported_and_clean_files_are_refused_without_writing() {
        let dir = std::env::temp_dir().join(format!("redact-no-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sheet = dir.join("명단.xlsx");
        std::fs::write(&sheet, b"x").unwrap();
        assert!(!make_copy(&sheet).ok);
        let clean = dir.join("공지.txt");
        std::fs::write(&clean, "안녕하세요 오늘 회의는 3시입니다").unwrap();
        let outcome = make_copy(&clean);
        let files = std::fs::read_dir(&dir).unwrap().count();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!outcome.ok && outcome.note.contains("없습니다"), "{}", outcome.note);
        assert_eq!(files, 2, "새 파일을 만들면 안 된다");
    }

    #[test]
    fn hwpx_copy_keeps_the_stored_mimetype_first_and_blocks_text() {
        let dir = std::env::temp_dir().join(format!("redact-hwpx-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("안내.hwpx");
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let deflated = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        writer.start_file("mimetype", stored).unwrap();
        writer.write_all(b"application/hwp+zip").unwrap();
        writer.start_file("Contents/section0.xml", deflated).unwrap();
        writer
            .write_all("<?xml version=\"1.0\"?><hs:sec><hp:p><hp:run><hp:t>보호자 연락처 010-2111-2222 (아버지)</hp:t></hp:run></hp:p></hs:sec>".as_bytes())
            .unwrap();
        std::fs::write(&original, writer.finish().unwrap().into_inner()).unwrap();
        let outcome = make_copy(&original);
        assert!(outcome.ok, "{}", outcome.note);
        let mut archive = ZipArchive::new(Cursor::new(std::fs::read(outcome.saved.as_ref().unwrap()).unwrap())).unwrap();
        let first = archive.by_index(0).unwrap();
        assert_eq!(first.name().unwrap(), "mimetype");
        assert_eq!(first.compression(), zip::CompressionMethod::Stored);
        drop(first);
        let mut xml = String::new();
        archive.by_name("Contents/section0.xml").unwrap().read_to_string(&mut xml).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(xml.contains("연락처 █████████████ (아버지)") && !xml.contains("2111"), "{xml}");
    }
}
