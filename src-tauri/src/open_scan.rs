//! 런처에서 파일을 열 때 하는 개인정보 알림.
//! 설정이 켜져 있을 때만 동작한다. 파일은 이미 열린 뒤에 다른 스레드에서 읽기만 한다.
//! 알림에는 파일 이름, 경로, 원문을 넣지 않는다. 종류와 건수만 말한다.
//! 같은 파일은 크기나 수정 시각이 바뀌기 전에는 한 번만 알린다.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_store::StoreExt;

use crate::privacy_scan::{self, FindingKind, Grade, ReadBudget};

const SUPPORTED: [&str; 7] = ["txt", "csv", "md", "xlsx", "docx", "hwpx", "pdf"];
const SCAN_LIMIT: Duration = Duration::from_secs(20);
const SEEN_CAP: usize = 200;

type Stamp = (u64, Option<SystemTime>);

fn seen() -> &'static Mutex<HashMap<PathBuf, Stamp>> {
    static SEEN: OnceLock<Mutex<HashMap<PathBuf, Stamp>>> = OnceLock::new();
    SEEN.get_or_init(|| Mutex::new(HashMap::new()))
}

fn enabled(app: &AppHandle) -> bool {
    let Ok(store) = app.store("settings.json") else {
        return false;
    };
    let _ = store.reload();
    store
        .get("value")
        .and_then(|value| value.get("scanOnOpen").and_then(|flag| flag.as_bool()))
        .unwrap_or(false)
}

fn supported(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .map(|ext| SUPPORTED.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// 이미 알린 같은 상태의 파일이면 false. 처음이거나 바뀌었으면 기록하고 true.
fn first_time(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    let stamp: Stamp = (meta.len(), meta.modified().ok());
    let Ok(mut map) = seen().lock() else {
        return true;
    };
    if map.get(path) == Some(&stamp) {
        return false;
    }
    if map.len() >= SEEN_CAP {
        map.clear();
    }
    map.insert(path.to_path_buf(), stamp);
    true
}

fn kind_name(kind: FindingKind) -> &'static str {
    match kind {
        FindingKind::Rrn => "주민등록번호",
        FindingKind::Account => "계좌번호",
        FindingKind::Mobile => "휴대전화번호",
        FindingKind::Landline => "일반전화번호",
        FindingKind::Email => "이메일",
        FindingKind::Address => "주소",
        FindingKind::Birth => "생년월일",
        FindingKind::Ip => "IP 주소",
    }
}

fn message(result: &privacy_scan::ScanResult) -> Option<String> {
    if !matches!(result.grade, Grade::High | Grade::Possible) {
        return None;
    }
    let kinds: Vec<String> = result
        .types
        .iter()
        .filter(|item| item.count > 0)
        .map(|item| format!("{} {}건", kind_name(item.kind), item.count))
        .collect();
    let mut text = format!("방금 연 파일에 개인정보로 보이는 내용이 있을 수 있습니다. (위험도: {})", result.grade.label());
    if !kinds.is_empty() {
        text.push_str("\n\n");
        text.push_str(&kinds.join(", "));
    }
    if let Some(note) = result.partial_note {
        text.push_str("\n\n");
        text.push_str(note);
    }
    text.push_str("\n\n보내거나 올리기 전에 확인해 주세요. 자동 점검이라 틀릴 수 있습니다.");
    Some(text)
}

/// 파일을 연 직후에 부른다. 기다리지 않고 바로 돌아온다.
pub fn after_open(app: &AppHandle, path: &Path) {
    if !supported(path) || !enabled(app) || !first_time(path) {
        return;
    }
    let app = app.clone();
    let path = path.to_path_buf();
    std::thread::spawn(move || {
        let halt = Arc::new(AtomicBool::new(false));
        let watch = Arc::clone(&halt);
        std::thread::spawn(move || {
            std::thread::sleep(SCAN_LIMIT);
            watch.store(true, Ordering::Relaxed);
        });
        let result = privacy_scan::scan_path_halt(&path, &ReadBudget::standard(), &halt);
        let Some(text) = message(&result) else {
            return;
        };
        app.dialog()
            .message(text)
            .title("개인정보 확인")
            .kind(MessageDialogKind::Warning)
            .show(|_| {});
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_listed_extensions_are_scanned() {
        assert!(supported(Path::new("a.HWPX")));
        assert!(supported(Path::new("b.pdf")));
        assert!(!supported(Path::new("c.exe")));
        assert!(!supported(Path::new("noext")));
    }

    #[test]
    fn clear_result_gives_no_message() {
        let result = privacy_scan::scan_bytes("txt", "안녕하세요 공지입니다".as_bytes(), &ReadBudget::standard());
        assert!(message(&result).is_none());
    }

    #[test]
    fn message_has_no_raw_text() {
        let result = privacy_scan::scan_bytes("txt", "홍길동 000229-3000000 010-1234-5678".as_bytes(), &ReadBudget::standard());
        if let Some(text) = message(&result) {
            assert!(!text.contains("000229"));
            assert!(!text.contains("1234"));
        }
    }
}
