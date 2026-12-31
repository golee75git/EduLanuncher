//! 개인정보 보호 사전 점검 엔진.
//! 파일 읽기 → 패턴 → 문맥 → 위험도. 패턴과 위험도는 파일을 다시 열지 않는다.
//! 결과는 화면 메모리용이다. 원문, 가린 문자열, 경로, 파일 이름은 넣지 않는다.
//! 화면이 쓰는 id와 경로는 file_desk가 메모리에만 둔다. 이 모듈은 경로를 명령 결과로 내보내지 않는다.

mod budget;
mod cells;
mod context;
mod detect;
mod mask;
mod model;
mod profile;
pub(crate) mod read;
mod risk;

use std::fs::OpenOptions;
use std::io::Read;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub use budget::ReadBudget;
pub use detect::find_patterns;
pub use model::{ExtractStatus, FindingKind, Grade, Location, PreviewTarget, ReasonCode, ScanResult, TypeCount};
pub use profile::Profile;

use model::ExtractedDocument;

pub fn scan_path(path: &Path) -> ScanResult {
    scan_path_with(path, &ReadBudget::standard())
}

pub fn scan_path_with(path: &Path, budget: &ReadBudget) -> ScanResult {
    scan_path_halt(path, budget, &AtomicBool::new(false))
}

pub fn scan_path_halt(path: &Path, budget: &ReadBudget, halt: &AtomicBool) -> ScanResult {
    let loaded = match read_file(path, budget, halt) {
        Ok(loaded) => loaded,
        Err(reason) => return ScanResult::failed(reason),
    };
    scan_bytes_halt(&loaded.0, &loaded.1, budget, halt)
}

pub fn scan_bytes(extension: &str, bytes: &[u8], budget: &ReadBudget) -> ScanResult {
    scan_bytes_halt(extension, bytes, budget, &AtomicBool::new(false))
}

pub fn scan_bytes_halt(extension: &str, bytes: &[u8], budget: &ReadBudget, halt: &AtomicBool) -> ScanResult {
    if halt.load(Ordering::Relaxed) {
        return ScanResult::failed(ReasonCode::TimedOut);
    }
    if bytes.len() as u64 > budget.max_file_bytes {
        return ScanResult::failed(ReasonCode::TooLarge);
    }
    let _guard = read::arm_halt(halt);
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        if read::halted() {
            return ScanResult::failed(ReasonCode::TimedOut);
        }
        let doc = read::read_document(extension, bytes, budget);
        if doc.reason == Some(ReasonCode::TimedOut) {
            return ScanResult::failed(ReasonCode::TimedOut);
        }
        inspect(&doc)
    }));
    match outcome {
        Ok(result) => result,
        Err(_) => ScanResult::failed(ReasonCode::ParserPanic),
    }
}

pub fn preview_path(path: &Path, targets: &[PreviewTarget]) -> Result<Vec<String>, ReasonCode> {
    preview_path_with(path, targets, &ReadBudget::standard())
}

pub fn preview_path_with(path: &Path, targets: &[PreviewTarget], budget: &ReadBudget) -> Result<Vec<String>, ReasonCode> {
    let (extension, bytes) = read_file(path, budget, &AtomicBool::new(false))?;
    preview_bytes(&extension, &bytes, targets, budget)
}

/// 가린 사본에서 지울 값들(원문). 화면이나 결과로 내보내지 않고 사본을 만드는 동안만 쓴다.
/// 알림에 센 것과 같은 후보(참고로만 둔 반복 번호와 기관명·이름 제외)이며 긴 것부터 놓는다.
pub fn redaction_values(extension: &str, bytes: &[u8]) -> Result<Vec<String>, ReasonCode> {
    let budget = ReadBudget::standard();
    if bytes.len() as u64 > budget.max_file_bytes {
        return Err(ReasonCode::TooLarge);
    }
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let doc = read::read_document(extension, bytes, &budget);
        if doc.status == model::ExtractStatus::Failed {
            return Err(doc.reason.unwrap_or(ReasonCode::Damaged));
        }
        let (_records, hits, _marks) = context::prepare(&doc, &Profile::v1());
        let mut values: Vec<String> = hits
            .iter()
            .filter(|hit| !hit.reference && !matches!(hit.kind, FindingKind::Org | FindingKind::Name | FindingKind::Face) && !hit.kind.is_check())
            .map(|hit| hit.value.trim().to_string())
            .filter(|value| value.chars().count() >= 3)
            .collect();
        values.sort();
        values.dedup();
        values.sort_by_key(|value| std::cmp::Reverse(value.chars().count()));
        Ok(values)
    }));
    match outcome {
        Ok(result) => result,
        Err(_) => Err(ReasonCode::ParserPanic),
    }
}

/// 글 파일의 바이트를 글자로 읽는다(UTF-8, 안 되면 한글 코드 페이지). 읽지 못하면 None.
pub fn decode_text(bytes: &[u8]) -> Option<String> {
    read::decode::decode_bytes(bytes).ok()
}

/// 엑셀 파일의 (시트 번호, 시트 이름, 숨김 여부) 표. 칩의 위치를 엑셀의 시트로 옮길 때 쓴다.
pub fn xlsx_sheet_names(path: &Path) -> Vec<(u32, String, bool)> {
    let budget = ReadBudget::standard();
    match read_file(path, &budget, &AtomicBool::new(false)) {
        Ok((extension, bytes)) if extension.eq_ignore_ascii_case("xlsx") => read::xlsx::sheet_names(&bytes, &budget),
        _ => Vec::new(),
    }
}

/// 칩 목록에 보여 줄 한 항목: 가린 값과, 있으면 개인정보를 검은 블록으로 바꾼 앞뒤 글.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    pub masked: String,
    /// 개인정보 자리가 블록(█)으로 바뀐 앞뒤 글. 줄 안의 글자 위치를 알 수 없는 후보는 없다.
    pub context: Option<String>,
}

/// 대상마다 가린 값과 가린 문맥을 하나씩 돌려준다. 파일이 바뀌어 못 찾은 대상은 None이라 위치와 짝이 어긋나지 않는다.
pub fn preview_path_each(path: &Path, targets: &[PreviewTarget]) -> Result<Vec<Option<Preview>>, ReasonCode> {
    let budget = ReadBudget::standard();
    let (extension, bytes) = read_file(path, &budget, &AtomicBool::new(false))?;
    if bytes.len() as u64 > budget.max_file_bytes {
        return Err(ReasonCode::TooLarge);
    }
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let doc = read::read_document(&extension, &bytes, &budget);
        if doc.status == model::ExtractStatus::Failed {
            return Err(doc.reason.unwrap_or(ReasonCode::Damaged));
        }
        let (records, hits, _marks) = context::prepare(&doc, &Profile::v1());
        Ok(targets
            .iter()
            .map(|target| {
                hits.iter().find(|hit| hit.kind == target.kind && hit.location == target.location).map(|hit| Preview {
                    masked: mask::mask(hit.kind, &hit.value),
                    context: blocked_context(&records, &hits, hit),
                })
            })
            .collect())
    }));
    match outcome {
        Ok(result) => result,
        Err(_) => Err(ReasonCode::ParserPanic),
    }
}

pub fn preview_bytes(extension: &str, bytes: &[u8], targets: &[PreviewTarget], budget: &ReadBudget) -> Result<Vec<String>, ReasonCode> {
    if bytes.len() as u64 > budget.max_file_bytes {
        return Err(ReasonCode::TooLarge);
    }
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let doc = read::read_document(extension, bytes, budget);
        if doc.status == model::ExtractStatus::Failed {
            return Err(doc.reason.unwrap_or(ReasonCode::Damaged));
        }
        let (_records, hits, _marks) = context::prepare(&doc, &Profile::v1());
        let mut masked = Vec::new();
        for target in targets {
            if let Some(hit) = hits.iter().find(|hit| hit.kind == target.kind && hit.location == target.location) {
                masked.push(mask::mask(hit.kind, &hit.value));
            }
        }
        Ok(masked)
    }));
    match outcome {
        Ok(result) => result,
        Err(_) => Err(ReasonCode::ParserPanic),
    }
}

/// 개인정보 자리를 검은 블록으로 바꾼 앞뒤 글의 길이(글자 수).
const CONTEXT_SIDE: usize = 16;
/// 블록 한 덩어리의 최대 길이. 원래 글자 수를 그대로 드러내지 않기 위해 자른다.
const BLOCK_MAX: usize = 10;
pub const BLOCK_CHAR: char = '\u{2588}';

/// 후보가 있는 줄에서 이 줄의 모든 개인정보 후보 자리를 블록으로 바꾸고, 이 후보 앞뒤 일부만 돌려준다.
fn blocked_context(records: &[model::Record], hits: &[context::Hit], focus: &context::Hit) -> Option<String> {
    let span = focus.span?;
    let record = records.get(focus.record as usize)?;
    let text = context::record_text(record);
    let spans: Vec<(usize, usize)> = hits.iter().filter(|hit| hit.record == focus.record).filter_map(|hit| hit.span).collect();
    Some(block_out(&text, &spans, span))
}

/// text에서 spans 범위를 블록으로 바꾸고 focus 앞뒤 CONTEXT_SIDE글자만 남긴다. 줄바꿈과 겹친 공백은 한 칸으로 줄인다.
pub(crate) fn block_out(text: &str, spans: &[(usize, usize)], focus: (usize, usize)) -> String {
    let chars: Vec<char> = text.chars().collect();
    // 겹치거나 맞닿은 범위는 하나로 합친다.
    let mut merged: Vec<(usize, usize)> = Vec::new();
    let mut sorted: Vec<(usize, usize)> = spans.iter().copied().filter(|(start, end)| start < end && *end <= chars.len()).collect();
    sorted.sort();
    for (start, end) in sorted {
        match merged.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    let mut out: Vec<char> = Vec::new();
    let (mut focus_from, mut focus_to) = (0usize, 0usize);
    let mut at = 0usize;
    for (start, end) in merged {
        out.extend(&chars[at..start]);
        let from = out.len();
        out.extend(std::iter::repeat(BLOCK_CHAR).take((end - start).min(BLOCK_MAX)));
        if start <= focus.0 && focus.0 < end {
            focus_from = from;
            focus_to = out.len();
        }
        at = end;
    }
    out.extend(&chars[at..]);
    let begin = focus_from.saturating_sub(CONTEXT_SIDE);
    let finish = (focus_to + CONTEXT_SIDE).min(out.len());
    let mut shown = String::new();
    if begin > 0 {
        shown.push('…');
    }
    let mut last_space = false;
    for ch in &out[begin..finish] {
        let ch = if ch.is_whitespace() { ' ' } else { *ch };
        if ch == ' ' {
            if last_space {
                continue;
            }
            last_space = true;
        } else {
            last_space = false;
        }
        shown.push(ch);
    }
    if finish < out.len() {
        shown.push('…');
    }
    shown.trim().to_string()
}

pub(crate) fn inspect(doc: &ExtractedDocument) -> ScanResult {
    let profile = Profile::v1();
    if doc.status == model::ExtractStatus::Failed {
        return ScanResult::failed(doc.reason.unwrap_or(ReasonCode::Damaged));
    }
    let (_records, hits, marks) = context::prepare(doc, &profile);
    risk::judge(doc, &hits, &marks, &profile)
}

fn read_file(path: &Path, budget: &ReadBudget, halt: &AtomicBool) -> Result<(String, Vec<u8>), ReasonCode> {
    if halt.load(Ordering::Relaxed) {
        return Err(ReasonCode::TimedOut);
    }
    let extension = path.extension().and_then(|value| value.to_str()).unwrap_or("").to_string();
    let mut file = OpenOptions::new().read(true).open(path).map_err(|err| match err.kind() {
        std::io::ErrorKind::NotFound => ReasonCode::Missing,
        std::io::ErrorKind::PermissionDenied => ReasonCode::Denied,
        _ => ReasonCode::Io,
    })?;
    let length = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    if length > budget.max_file_bytes {
        return Err(ReasonCode::TooLarge);
    }
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 65536];
    loop {
        if halt.load(Ordering::Relaxed) {
            return Err(ReasonCode::TimedOut);
        }
        let read = file.read(&mut chunk).map_err(|_| ReasonCode::Io)?;
        if read == 0 {
            break;
        }
        if bytes.len().saturating_add(read) as u64 > budget.max_file_bytes {
            return Err(ReasonCode::TooLarge);
        }
        bytes.extend_from_slice(&chunk[..read]);
    }
    Ok((extension, bytes))
}

#[cfg(test)]
mod tests;
