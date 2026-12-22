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

/// 비교용 경로 글. 대소문자와 구분 기호 차이를 없애고 끝에 구분 기호를 하나 둔다.
fn folded(path: &Path) -> String {
    let mut text = path.to_string_lossy().replace('/', "\\").to_lowercase();
    if !text.ends_with('\\') {
        text.push('\\');
    }
    text
}

/// 파일이 런처에 등록한 폴더 안에 있는지. 폴더 자신은 안에 있는 것으로 보지 않는다.
fn inside_any(file: &Path, roots: &[String]) -> bool {
    let mut name = file.to_string_lossy().replace('/', "\\").to_lowercase();
    if name.ends_with('\\') {
        name.pop();
    }
    roots.iter().any(|root| name.len() > root.len() && name.starts_with(root.as_str()))
}

/// 런처에 끌어와 둔 폴더들. 꺼 둔 항목은 뺀다.
fn folder_roots(app: &AppHandle) -> Vec<String> {
    let Ok(store) = app.store("tools.json") else {
        return Vec::new();
    };
    let _ = store.reload();
    let Some(list) = store.get("items").and_then(|value| value.as_array().cloned()) else {
        return Vec::new();
    };
    list.iter()
        .filter(|item| item.get("type").and_then(|value| value.as_str()) == Some("folder"))
        .filter(|item| item.get("enabled").and_then(|value| value.as_bool()) != Some(false))
        .filter_map(|item| item.get("target").and_then(|value| value.as_str()))
        .filter_map(|target| crate::path_grant::file_target(target).ok())
        .map(|path| folded(&path))
        .take(500)
        .collect()
}

#[cfg(windows)]
fn recent_dir() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    let dir = PathBuf::from(base).join("Microsoft").join("Windows").join("Recent");
    dir.is_dir().then_some(dir)
}

/// 최근 항목 폴더에서 `since` 이후 새로 쓰인 바로가기. 한 번에 50개까지만 본다.
#[cfg(windows)]
fn fresh_links(recent: &Path, since: SystemTime) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(recent) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()).map(|ext| ext.eq_ignore_ascii_case("lnk")).unwrap_or(false))
        .filter(|path| std::fs::metadata(path).and_then(|meta| meta.modified()).map(|time| time >= since).unwrap_or(false))
        .take(50)
        .collect()
}

const INDEX_DEPTH: usize = 6;
const INDEX_CAP: usize = 20000;
const INDEX_LIFE: Duration = Duration::from_secs(60);
const NAME_MIN: usize = 6;
const PER_TITLE: usize = 3;

/// 등록한 폴더 안의 점검 대상 파일 이름 목록. 이름과 경로만 두고 내용은 읽지 않는다.
struct NameIndex {
    roots: Vec<String>,
    built: SystemTime,
    names: Vec<(String, PathBuf)>,
}

/// 폴더 목록을 돌며 이름 목록을 만든다. 깊이와 개수를 제한한다.
fn build_names(roots: &[String]) -> Vec<(String, PathBuf)> {
    let mut names = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = roots
        .iter()
        .map(|root| (PathBuf::from(root.trim_end_matches('\\')), 0))
        .collect();
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if names.len() >= INDEX_CAP {
                return names;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                if depth < INDEX_DEPTH {
                    stack.push((path, depth + 1));
                }
            } else if kind.is_file() && supported(&path) {
                let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
                    continue;
                };
                if name.chars().count() >= NAME_MIN && !name.starts_with("~$") {
                    names.push((name.to_lowercase(), path));
                }
            }
        }
    }
    names
}

/// 창 제목에 이름이 들어 있는 파일. 이름이 같은 파일이 여럿이면 앞의 몇 개만 돌려준다.
fn match_title(title: &str, names: &[(String, PathBuf)]) -> Vec<PathBuf> {
    let title = title.to_lowercase();
    names
        .iter()
        .filter(|(name, _)| title.contains(name.as_str()))
        .map(|(_, path)| path.clone())
        .take(PER_TITLE)
        .collect()
}

fn title_key(hwnd: isize, title: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    hwnd.hash(&mut hasher);
    title.hash(&mut hasher);
    hasher.finish()
}

/// 보이는 창의 제목들. 제목 글은 이 함수를 부른 쪽에서 맞춰 보고 바로 버린다.
#[cfg(windows)]
fn visible_titles() -> Vec<(isize, String)> {
    use windows::core::BOOL;
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowTextW, IsWindowVisible};

    unsafe extern "system" fn take(hwnd: HWND, param: LPARAM) -> BOOL {
        let rows = &mut *(param.0 as *mut Vec<(isize, String)>);
        if rows.len() >= 400 || !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut buffer = [0u16; 512];
        let count = GetWindowTextW(hwnd, &mut buffer);
        if count > 0 {
            rows.push((hwnd.0 as isize, String::from_utf16_lossy(&buffer[..count as usize])));
        }
        BOOL(1)
    }

    let mut rows: Vec<(isize, String)> = Vec::new();
    let _ = unsafe { EnumWindows(Some(take), LPARAM(&mut rows as *mut Vec<(isize, String)> as isize)) };
    rows
}

/// 런처에 등록한 폴더 안의 파일이 다른 프로그램에서 열리면 알리기 위해 두 가지를 본다.
/// 1) 1초마다 새로 나타난 창의 제목에 등록 폴더 안 파일 이름이 있는지.
/// 2) 윈도우가 파일을 열 때 만드는 최근 항목 바로가기가 등록 폴더 안 파일을 가리키는지.
/// 설정이 켜져 있고 등록한 폴더가 있을 때만 본다. 폴더 밖 파일과 맞지 않는 제목은 저장하지 않고 버린다.
/// 이미 열려 있던 창은 새로 열린 것이 아니므로 알리지 않는다.
#[cfg(windows)]
pub fn watch_recent(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let recent = recent_dir();
        let mut last = SystemTime::now();
        let mut known: std::collections::HashSet<u64> = std::collections::HashSet::new();
        let mut warmed = false;
        let mut index: Option<NameIndex> = None;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let since = last;
            last = SystemTime::now();
            if !enabled(&app) {
                known.clear();
                warmed = false;
                index = None;
                continue;
            }
            let roots = folder_roots(&app);
            if roots.is_empty() {
                continue;
            }

            let now_keys: Vec<(u64, String)> = visible_titles()
                .into_iter()
                .map(|(hwnd, title)| (title_key(hwnd, &title), title))
                .collect();
            let fresh: Vec<&String> = now_keys.iter().filter(|(key, _)| !known.contains(key)).map(|(_, title)| title).collect();
            if warmed && !fresh.is_empty() {
                let stale = index
                    .as_ref()
                    .map(|built| built.roots != roots || last.duration_since(built.built).unwrap_or_default() > INDEX_LIFE)
                    .unwrap_or(true);
                if stale {
                    index = Some(NameIndex { names: build_names(&roots), roots: roots.clone(), built: last });
                }
                if let Some(built) = index.as_ref() {
                    for title in fresh {
                        for path in match_title(title, &built.names) {
                            after_open(&app, &path);
                        }
                    }
                }
            }
            known = now_keys.into_iter().map(|(key, _)| key).collect();
            warmed = true;

            if let Some(recent) = recent.as_ref() {
                for link in fresh_links(recent, since) {
                    let Some(target) = crate::shortcut::resolve_shortcut_target(&link) else {
                        continue;
                    };
                    if inside_any(&target, &roots) && target.is_file() {
                        after_open(&app, &target);
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_with_file_name_matches_only_listed_files() {
        let names = vec![
            ("성적처리.xlsx".to_string(), PathBuf::from(r"D:\업무\성적처리.xlsx")),
            ("공문 초안.hwpx".to_string(), PathBuf::from(r"D:\업무\공문 초안.hwpx")),
        ];
        assert_eq!(match_title("성적처리.XLSX - Excel", &names).len(), 1);
        assert_eq!(match_title("공문 초안.hwpx [D:\\업무] - 한글", &names).len(), 1);
        assert!(match_title("제목 없음 - 메모장", &names).is_empty());
        assert!(match_title("성적처리 - Excel", &names).is_empty(), "확장자 없는 제목은 맞추지 않는다");
    }

    /// 실제 창으로 확인한다. 메모장을 열어 제목을 읽고, 맞는 파일을 찾은 뒤 그 창을 닫는다.
    /// 화면이 있는 PC에서만 의미가 있어 기본 시험에서는 뺀다. `cargo test open_scan -- --ignored`
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn real_notepad_window_title_is_found() {
        use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

        let base = std::env::temp_dir().join(format!("open_scan_real_{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let file = base.join("실제확인용 파일.txt");
        std::fs::write(&file, "홍길동 000229-3000000".as_bytes()).unwrap();
        let names = build_names(&[folded(&base)]);
        assert_eq!(names.len(), 1);

        let before: std::collections::HashSet<isize> = visible_titles().into_iter().map(|(hwnd, _)| hwnd).collect();
        let _ = std::process::Command::new("notepad.exe").arg(&file).spawn();
        let mut hit: Option<(isize, Vec<PathBuf>)> = None;
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(500));
            for (hwnd, title) in visible_titles() {
                if before.contains(&hwnd) {
                    continue;
                }
                let found = match_title(&title, &names);
                if !found.is_empty() {
                    hit = Some((hwnd, found));
                }
            }
            if hit.is_some() {
                break;
            }
        }
        if let Some((hwnd, _)) = hit.as_ref() {
            unsafe {
                let _ = PostMessageW(Some(HWND(*hwnd as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        std::thread::sleep(Duration::from_millis(800));
        let _ = std::fs::remove_dir_all(&base);
        let (_, found) = hit.expect("새로 열린 메모장 창 제목에서 파일을 찾지 못했다");
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn same_name_in_many_places_is_capped() {
        let names: Vec<(String, PathBuf)> = (0..10).map(|n| ("same-name.txt".to_string(), PathBuf::from(format!("D:\\f{n}\\same-name.txt")))).collect();
        assert_eq!(match_title("same-name.txt - 메모장", &names).len(), PER_TITLE);
    }

    #[test]
    fn name_list_keeps_supported_files_and_skips_lock_files() {
        let base = std::env::temp_dir().join(format!("open_scan_names_{}", std::process::id()));
        let deep = base.join("하위");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(base.join("보고서 최종.hwpx"), b"x").unwrap();
        std::fs::write(deep.join("명단표.xlsx"), b"x").unwrap();
        std::fs::write(base.join("~$보고서 최종.hwpx"), b"x").unwrap();
        std::fs::write(base.join("프로그램.exe"), b"x").unwrap();
        std::fs::write(base.join("a.txt"), b"x").unwrap();
        let names = build_names(&[folded(&base)]);
        let mut found: Vec<String> = names.into_iter().map(|(name, _)| name).collect();
        found.sort();
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(found, vec!["명단표.xlsx".to_string(), "보고서 최종.hwpx".to_string()]);
    }

    #[test]
    fn file_inside_registered_folder_is_matched() {
        let roots = vec![folded(Path::new(r"D:\업무\공문"))];
        assert!(inside_any(Path::new(r"D:\업무\공문\a.hwpx"), &roots));
        assert!(inside_any(Path::new(r"d:/업무/공문/하위/b.xlsx"), &roots));
        assert!(!inside_any(Path::new(r"D:\업무\공문"), &roots));
        assert!(!inside_any(Path::new(r"D:\업무\공문2\a.hwpx"), &roots));
        assert!(!inside_any(Path::new(r"C:\다른곳\a.hwpx"), &roots));
    }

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
