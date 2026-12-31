//! 런처에서 파일을 열 때 하는 개인정보 알림.
//! 설정이 켜져 있을 때만 동작한다. 파일은 이미 열린 뒤에 다른 스레드에서 읽기만 한다.
//! 알림에는 파일 이름, 경로, 원문을 넣지 않는다. 종류와 건수만 말한다.
//! 같은 파일은 크기나 수정 시각이 바뀌기 전에는 한 번만 알린다.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering, AtomicU64};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use serde::Serialize;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_store::StoreExt;

use crate::privacy_scan::{self, FindingKind, Grade, ReadBudget};

const SUPPORTED: [&str; 7] = ["txt", "csv", "md", "xlsx", "docx", "hwpx", "pdf"];
/// 사진 파일. 열 때 얼굴이 있는지 본다.
const PICTURES: [&str; 4] = ["jpg", "jpeg", "png", "bmp"];
/// 사진 한 장에서 얼굴을 찾는 데 쓰는 최대 시간.
const FACE_LIMIT: Duration = Duration::from_secs(25);
const SCAN_LIMIT: Duration = Duration::from_secs(20);
const SEEN_CAP: usize = 200;

/// 한 번 여는 동안 런처 경로, 창 제목 감지, 최근 파일 감지가 겹쳐 알려도 한 번만 알리도록 묶는 시간.
const SAME_OPEN: Duration = Duration::from_secs(6);

fn seen() -> &'static Mutex<HashMap<PathBuf, Instant>> {
    static SEEN: OnceLock<Mutex<HashMap<PathBuf, Instant>>> = OnceLock::new();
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
        .map(|ext| {
            let ext = ext.to_ascii_lowercase();
            SUPPORTED.contains(&ext.as_str()) || PICTURES.contains(&ext.as_str())
        })
        .unwrap_or(false)
}

fn is_picture(path: &Path) -> bool {
    path.extension().and_then(|value| value.to_str()).map(|ext| PICTURES.contains(&ext.to_ascii_lowercase().as_str())).unwrap_or(false)
}

/// 방금 같은 파일을 알렸으면 false. 파일이 바뀌었는지와 상관없이 다시 열 때마다 true가 된다.
fn mark_seen(path: &Path) {
    if let Ok(mut map) = seen().lock() {
        map.insert(path.to_path_buf(), Instant::now());
    }
}

fn first_time(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let now = Instant::now();
    let Ok(mut map) = seen().lock() else {
        return true;
    };
    if map.get(path).map(|at| now.duration_since(*at) < SAME_OPEN).unwrap_or(false) {
        return false;
    }
    if map.len() >= SEEN_CAP {
        map.retain(|_, at| now.duration_since(*at) < SAME_OPEN);
    }
    map.insert(path.to_path_buf(), now);
    true
}

fn kind_code(kind: FindingKind) -> &'static str {
    match kind {
        FindingKind::Rrn => "rrn",
        FindingKind::Account => "account",
        FindingKind::Mobile => "mobile",
        FindingKind::Landline => "landline",
        FindingKind::Email => "email",
        FindingKind::Address => "address",
        FindingKind::Birth => "birth",
        FindingKind::Ip => "ip",
        FindingKind::Org => "org",
        FindingKind::Serial => "serial",
        FindingKind::Name => "name",
        FindingKind::Face => "face",
        FindingKind::CheckName => "checkName",
        FindingKind::CheckNumber => "checkNumber",
        FindingKind::CheckWord => "checkWord",
    }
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
        FindingKind::Org => "기관명",
        FindingKind::Serial => "일련번호",
        FindingKind::Name => "이름",
        FindingKind::Face => "얼굴",
        FindingKind::CheckName => "확인 필요(이름 칸)",
        FindingKind::CheckNumber => "확인 필요(번호)",
        FindingKind::CheckWord => "확인 필요(민감할 수 있는 칸)",
    }
}

const ALERT: &str = "scan-alert";
const ALERT_W: f64 = 420.0;
const ALERT_H: f64 = 284.0;
const ALERT_MARGIN: f64 = 10.0;
const ALERT_ROWS: usize = 6;

#[derive(Clone, Serialize)]
pub struct AlertRow {
    label: String,
    /// 칩을 눌러 내용을 볼 때 쓰는 종류 코드.
    code: &'static str,
    count: u32,
}

/// 알림 창에 보여 줄 내용. 파일 이름(경로 없이)만 넣고, 원문과 경로는 넣지 않는다.
#[derive(Clone, Serialize)]
pub struct AlertData {
    /// "high" 또는 "possible". 창의 색을 정한다.
    tone: &'static str,
    grade: &'static str,
    rows: Vec<AlertRow>,
    /// 종류가 더 있어 줄인 개수.
    more: u32,
    partial: bool,
    seq: u64,
    /// 화면에 보이지 않는 곳(숨긴 시트·행·열, 메모 등)에서 나온 후보 수.
    hidden: u32,
    /// 원본 옆에 개인정보를 가린 사본을 만들 수 있는지(글 파일, 워드, 한글 문서).
    copyable: bool,
    /// 숨겨진 시트에서 후보가 나온 시트의 이름(엑셀 파일일 때). 이름만 있고 내용은 없다.
    hidden_sheets: Vec<String>,
    /// 지금 연 파일의 이름. 경로는 없다.
    file: String,
    /// 파일이 열려 있는 것을 확인해, 닫을 때까지 알림을 남기는 중인지.
    tracking: bool,
}

/// 가장 최근 알림 내용. 알림 창이 열릴 때 가져가고, 새 알림이 오면 갈아 끼운다.
#[derive(Default)]
pub struct AlertSlot(Mutex<Option<AlertData>>);

fn alert_of(result: &privacy_scan::ScanResult) -> Option<AlertData> {
    let tone = match result.grade {
        Grade::High => "high",
        Grade::Possible => "possible",
        _ => return None,
    };
    let mut rows: Vec<AlertRow> = result
        .types
        .iter()
        .filter(|item| item.count > 0)
        .map(|item| AlertRow { label: kind_name(item.kind).to_string(), code: kind_code(item.kind), count: item.count })
        .collect();
    let hidden: u32 = result.types.iter().map(|item| item.hidden).sum();
    let more = rows.len().saturating_sub(ALERT_ROWS) as u32;
    rows.truncate(ALERT_ROWS);
    Some(AlertData { tone, grade: result.grade.label(), rows, more, partial: result.partial_note.is_some(), seq: 0, hidden, copyable: false, hidden_sheets: Vec::new(), file: String::new(), tracking: false })
}

/// 알림 창의 왼쪽 위 모서리. 작업 영역의 오른쪽 아래에 여백을 두고 붙인다.
fn alert_corner(area: (i32, i32, i32, i32), size: (i32, i32), margin: i32) -> (i32, i32) {
    let (left, top, width, height) = area;
    let x = (left + width - size.0 - margin).max(left);
    let y = (top + height - size.1 - margin).max(top);
    (x, y)
}

/// 알림 창을 만든다. 숨겨 둔 채로 두고, 글자는 같은 화면 코드가 그린다.
fn ensure_alert_window(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(window) = app.get_webview_window(ALERT) {
        return Some(window);
    }
    let url = match &app.config().build.dev_url {
        Some(dev_url) if cfg!(dev) => WebviewUrl::External(dev_url.clone()),
        _ => WebviewUrl::App("index.html".into()),
    };
    WebviewWindowBuilder::new(app, ALERT, url)
        .title("개인정보 확인")
        .inner_size(ALERT_W, ALERT_H)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .visible(false)
        .build()
        .ok()
        .inspect(|window| {
            // 사용자가 제목 줄을 끌어 옮기면 자동으로 정한 자리에서 얼마나 옮겼는지 기억한다.
            let handle = app.clone();
            window.on_window_event(move |event| {
                let tauri::WindowEvent::Moved(position) = event else {
                    return;
                };
                let Some(state) = handle.try_state::<AlertPlace>() else {
                    return;
                };
                let Ok(mut held) = state.0.lock() else {
                    return;
                };
                if held.quiet_until.map(|until| Instant::now() < until).unwrap_or(false) {
                    return;
                }
                let Some(anchor) = held.anchor else {
                    return;
                };
                let height = handle.get_webview_window(ALERT).and_then(|alert| alert.outer_size().ok()).map(|size| size.height as i32).unwrap_or(0);
                held.offset = (position.x - anchor.0, position.y + height - anchor.1);
            });
        })
}

/// 알림 창을 끌어 옮긴 만큼을 이번 실행 동안 기억한다.
#[derive(Default)]
pub struct AlertPlace(Mutex<PlaceState>);

#[derive(Default)]
struct PlaceState {
    /// 가장 최근에 계산한 자리의 (왼쪽, 아래쪽). 끌어 옮긴 양을 이 자리에서 잰다.
    anchor: Option<(i32, i32)>,
    /// 사용자가 끌어 옮긴 양(가로, 아래쪽 기준 세로).
    offset: (i32, i32),
    /// 프로그램이 창을 옮긴 직후에는 옮김 알림을 사용자의 끌기로 보지 않는다.
    quiet_until: Option<Instant>,
}

const PLACE_QUIET: Duration = Duration::from_millis(500);
/// 파일 창이 뜰 때까지 알림을 늦출 수 있는 최대 시간. 엑셀·한글처럼 늦게 뜨는 창을 기다린다.
/// 제목에 파일 이름이 없는 프로그램은 이 시간이 지난 뒤 화면 오른쪽 아래에 띄운다.
const WINDOW_WAIT: Duration = Duration::from_secs(8);
/// 창이 처음 보인 뒤 크기와 자리가 잡힐 때까지 두는 시간.
const WINDOW_SETTLE: Duration = Duration::from_millis(300);
/// 창이 작업 영역의 이만큼(100분율) 이상을 덮으면 가득 찬 창으로 본다.
const FULL_PERCENT: i32 = 90;

fn keep_quiet(app: &AppHandle) {
    if let Some(state) = app.try_state::<AlertPlace>() {
        if let Ok(mut held) = state.0.lock() {
            held.quiet_until = Some(Instant::now() + PLACE_QUIET);
        }
    }
}

/// 설정의 알림창 위치. corner가 아니면 파일 창 가까이다.
fn wants_near(app: &AppHandle) -> bool {
    let Ok(store) = app.store("settings.json") else {
        return true;
    };
    let _ = store.reload();
    store
        .get("value")
        .and_then(|value| value.get("scanAlertPlace").and_then(|place| place.as_str().map(|text| text != "corner")))
        .unwrap_or(true)
}

/// 작업 영역 안으로 창을 밀어 넣는다. (왼쪽, 위쪽) 반환.
fn clamp_into(area: (i32, i32, i32, i32), size: (i32, i32), at: (i32, i32)) -> (i32, i32) {
    let (left, top, width, height) = area;
    let x = at.0.min(left + width - size.0).max(left);
    let y = at.1.min(top + height - size.1).max(top);
    (x, y)
}

/// 파일 창(왼쪽, 위, 오른쪽, 아래) 옆에 둘 알림 창의 왼쪽 위 모서리.
/// 창이 작업 영역을 거의 채우면 영역의 오른쪽 아래, 아니면 그 창의 오른쪽 아래 구석 안쪽이다.
fn near_corner(window: (i32, i32, i32, i32), area: (i32, i32, i32, i32), size: (i32, i32), margin: i32) -> (i32, i32) {
    let (left, top, width, height) = area;
    let covered_w = (window.2.min(left + width) - window.0.max(left)).max(0) * 100;
    let covered_h = (window.3.min(top + height) - window.1.max(top)).max(0) * 100;
    if covered_w >= width * FULL_PERCENT && covered_h >= height * FULL_PERCENT {
        return alert_corner(area, size, margin);
    }
    clamp_into(area, size, (window.2 - size.0 - margin, window.3 - size.1 - margin))
}

/// 파일 이름이 제목에 있는 보이는 창의 (왼쪽, 위, 오른쪽, 아래). 접힌 창은 건너뛴다.
#[cfg(windows)]
fn file_window_rect(file: &str) -> Option<(i32, i32, i32, i32)> {
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsIconic};
    let name = file.trim().to_lowercase();
    if name.is_empty() {
        return None;
    }
    let stem = Path::new(&name).file_stem().map(|part| part.to_string_lossy().into_owned()).unwrap_or_default();
    let stem_ok = stem.chars().count() >= STEM_MIN;
    for (hwnd, title) in visible_titles() {
        let title = title.to_lowercase();
        if !(title.contains(name.as_str()) || (stem_ok && title.contains(stem.as_str()))) {
            continue;
        }
        let handle = HWND(hwnd as *mut core::ffi::c_void);
        let mut rect = RECT::default();
        unsafe {
            if IsIconic(handle).as_bool() || GetWindowRect(handle, &mut rect).is_err() {
                continue;
            }
        }
        if rect.right > rect.left && rect.bottom > rect.top {
            return Some((rect.left, rect.top, rect.right, rect.bottom));
        }
    }
    None
}

#[cfg(not(windows))]
fn file_window_rect(_file: &str) -> Option<(i32, i32, i32, i32)> {
    None
}

/// 찾을 때까지 되풀이한다. 기다리는 동안 `tick`을 부르고, `tick`이 거짓이면 그만둔다.
fn wait_for<T>(limit: Duration, mut find: impl FnMut() -> Option<T>, mut tick: impl FnMut() -> bool) -> Option<T> {
    let end = Instant::now() + limit;
    loop {
        if !tick() {
            return None;
        }
        if let Some(found) = find() {
            return Some(found);
        }
        if Instant::now() >= end {
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn place_alert(app: &AppHandle, window: &WebviewWindow, near: Option<(i32, i32, i32, i32)>) {
    let monitor = near
        .and_then(|rect| app.monitor_from_point(f64::from((rect.0 + rect.2) / 2), f64::from((rect.1 + rect.3) / 2)).ok().flatten())
        .or_else(|| {
            app.cursor_position().ok().and_then(|cursor| app.monitor_from_point(cursor.x, cursor.y).ok().flatten())
        })
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else {
        return;
    };
    let scale = monitor.scale_factor().max(0.5);
    let work = monitor.work_area();
    let area = (work.position.x, work.position.y, work.size.width as i32, work.size.height as i32);
    let size = ((ALERT_W * scale).round() as i32, (ALERT_H * scale).round() as i32);
    let margin = (ALERT_MARGIN * scale).round() as i32;
    let (auto_x, auto_y) = match near {
        Some(rect) => near_corner(rect, area, size, margin),
        None => alert_corner(area, size, margin),
    };
    let auto_bottom = auto_y + size.1;
    // 끌어 옮긴 양이 있으면 그만큼 비켜 놓는다. 화면 밖으로 나가지 않게 작업 영역 안으로 민다.
    let offset = app.try_state::<AlertPlace>().and_then(|state| state.0.lock().ok().map(|held| held.offset)).unwrap_or((0, 0));
    let (x, y) = clamp_into(area, size, (auto_x + offset.0, auto_bottom + offset.1 - size.1));
    if let Some(state) = app.try_state::<AlertPlace>() {
        if let Ok(mut held) = state.0.lock() {
            held.anchor = Some((auto_x, auto_bottom));
            held.quiet_until = Some(Instant::now() + PLACE_QUIET);
        }
    }
    let _ = window.set_size(Size::Logical(LogicalSize::new(ALERT_W, ALERT_H)));
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

/// 가장 최근에 시작한 알림의 번호. 창을 기다리는 사이 다른 파일 알림이 오면 앞의 것은 버린다.
static LATEST_ALERT: AtomicU64 = AtomicU64::new(0);

fn show_alert(app: &AppHandle, path: &Path, mut data: AlertData) {
    let Some(window) = ensure_alert_window(app) else {
        return;
    };
    let ticket = LATEST_ALERT.fetch_add(1, Ordering::SeqCst) + 1;
    let newest = || LATEST_ALERT.load(Ordering::SeqCst) == ticket;
    // 파일 창이 뜬 뒤에 알림 창을 보여, 다른 자리에 먼저 떴다가 옮겨 가지 않게 한다.
    let near = if wants_near(app) {
        let found = wait_for(
            WINDOW_WAIT,
            || file_window_rect(&data.file),
            || {
                // 기다리는 동안 창 제목 감지가 같은 파일을 다시 알리지 않게 한다.
                mark_seen(path);
                newest()
            },
        );
        found.map(|first| {
            std::thread::sleep(WINDOW_SETTLE);
            file_window_rect(&data.file).unwrap_or(first)
        })
    } else {
        None
    };
    if !newest() {
        return;
    }
    if let Some(slot) = app.try_state::<AlertSlot>() {
        if let Ok(mut held) = slot.0.lock() {
            data.seq = held.as_ref().map(|old| old.seq + 1).unwrap_or(1);
            data.tracking = false;
            start_track(&data.file);
            *held = Some(data);
        }
    }
    place_alert(app, &window, near);
    let _ = window.emit("scan-alert-update", ());
    let _ = window.show();
}

/// 알림을 띄운 파일이 아직 열려 있는지 따라가는 상태.
struct Track {
    name: String,
    stem: String,
    /// 열린 창 제목에서 한 번이라도 찾았는지.
    seen: bool,
    /// 찾은 뒤로 연이어 못 찾은 횟수.
    missing: u8,
}

enum TrackStep {
    Idle,
    /// 방금 처음 찾았다. 닫힐 때까지 알림을 남긴다.
    Started,
    /// 열려 있던 파일이 닫혔다.
    Closed,
}

/// 창 제목이 잠깐 깜박여도 닫힌 것으로 보지 않도록 연이어 못 찾아야 하는 횟수.
const GONE_TICKS: u8 = 3;
const STEM_MIN: usize = 3;

fn tracker() -> &'static Mutex<Option<Track>> {
    static TRACK: OnceLock<Mutex<Option<Track>>> = OnceLock::new();
    TRACK.get_or_init(|| Mutex::new(None))
}

fn track_of(file: &str) -> Option<Track> {
    let name = file.trim().to_lowercase();
    if name.is_empty() {
        return None;
    }
    let stem = Path::new(&name).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    Some(Track { name, stem, seen: false, missing: 0 })
}

fn start_track(file: &str) {
    if let Ok(mut held) = tracker().lock() {
        *held = track_of(file);
    }
}

fn stop_track() {
    if let Ok(mut held) = tracker().lock() {
        *held = None;
    }
}

/// 열린 창 제목들(소문자)을 보고 한 걸음 나아간다. 확장자를 숨기는 프로그램을 위해 이름만으로도 찾는다.
fn track_step(track: &mut Track, titles: &[String]) -> TrackStep {
    let open = titles.iter().any(|title| {
        title.contains(track.name.as_str()) || (track.stem.chars().count() >= STEM_MIN && title.contains(track.stem.as_str()))
    });
    if open {
        track.missing = 0;
        let first = !track.seen;
        track.seen = true;
        return if first { TrackStep::Started } else { TrackStep::Idle };
    }
    if track.seen {
        track.missing = track.missing.saturating_add(1);
        if track.missing >= GONE_TICKS {
            return TrackStep::Closed;
        }
    }
    TrackStep::Idle
}

/// 알림 창이 떠 있는 동안 그 파일이 열려 있는지 보고, 닫히면 알림 창도 닫는다.
fn follow_open_file(app: &AppHandle, titles: &[(isize, String)]) {
    let folded: Vec<String> = titles.iter().map(|(_, title)| title.to_lowercase()).collect();
    let step = match tracker().lock() {
        Ok(mut held) => match held.as_mut() {
            Some(track) => {
                let step = track_step(track, &folded);
                if matches!(step, TrackStep::Closed) {
                    *held = None;
                }
                step
            }
            None => return,
        },
        Err(_) => return,
    };
    match step {
        TrackStep::Idle => {}
        TrackStep::Started => {
            if let Some(slot) = app.try_state::<AlertSlot>() {
                if let Ok(mut held) = slot.0.lock() {
                    if let Some(data) = held.as_mut() {
                        data.tracking = true;
                    }
                }
            }
            if let Some(window) = app.get_webview_window(ALERT) {
                let _ = window.emit("scan-alert-update", ());
            }
        }
        TrackStep::Closed => {
            if let Some(window) = app.get_webview_window(ALERT) {
                let _ = window.hide();
            }
        }
    }
}

/// 칩을 눌렀을 때 보여 줄 만큼만 다시 읽기 위한 출처. 경로는 이 안에만 있고 화면으로 나가지 않는다.
#[derive(Default)]
pub struct AlertSource(Mutex<Option<Source>>);

struct Source {
    path: PathBuf,
    /// 방금 만든 가린 사본의 경로. 폴더에서 보여 줄 때 쓴다.
    copy: Option<PathBuf>,
    /// (종류 코드, 전체 건수, 위치 목록)
    kinds: Vec<(&'static str, u32, Vec<privacy_scan::PreviewTarget>)>,
}

#[derive(Clone, Serialize)]
pub struct DetailItem {
    /// 이 종류 목록 안의 번호. 칸을 선택해 달라고 할 때 쓴다.
    index: u32,
    /// 가린 값. 원문은 아니다.
    masked: String,
    /// 파일 안의 위치.
    place: String,
    /// 개인정보 자리를 검은 블록(█)으로 바꾼 앞뒤 글. 엑셀 칸과 줄 안의 위치를 모르는 항목에는 없다.
    context: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct DetailData {
    /// 열려 있는 엑셀에서 이 칸들을 골라 줄 수 있는지(엑셀 파일이고 엑셀이 설치돼 있을 때).
    selectable: bool,
    items: Vec<DetailItem>,
    /// 보여 주지 못한 나머지 건수.
    more: u32,
}

/// 한 번에 보여 줄 최대 줄 수와, 목록이 열릴 때 창이 위로 늘어나는 높이.
const DETAIL_MAX: usize = 30;
const DETAIL_EXTRA: f64 = 236.0;

fn source_of(path: &Path, result: &privacy_scan::ScanResult) -> Source {
    let kinds = result
        .types
        .iter()
        .filter(|item| item.kind != FindingKind::Face && !item.locations.is_empty())
        .map(|item| {
            let targets = item
                .locations
                .iter()
                .map(|location| privacy_scan::PreviewTarget { kind: item.kind, location: location.clone() })
                .collect();
            (kind_code(item.kind), item.count, targets)
        })
        .collect();
    Source { path: path.to_path_buf(), copy: None, kinds }
}

/// 시트 이름이 너무 길면 줄인다.
fn short_name(name: &str) -> String {
    let mut chars = name.chars();
    let head: String = chars.by_ref().take(SHEET_NAME_MAX).collect();
    if chars.next().is_some() { format!("{head}…") } else { head }
}

/// 숨겨진 시트 중 후보가 나온 시트의 이름. 알림창에 이름만 보여 준다.
fn hidden_sheet_names(path: &Path, result: &privacy_scan::ScanResult) -> Vec<String> {
    let is_xlsx = path.extension().and_then(|ext| ext.to_str()).map(|ext| ext.eq_ignore_ascii_case("xlsx")).unwrap_or(false);
    if !is_xlsx || result.types.iter().all(|item| item.hidden == 0) {
        return Vec::new();
    }
    let used: std::collections::BTreeSet<u32> = result
        .types
        .iter()
        .flat_map(|item| item.locations.iter())
        .filter_map(|location| match location {
            privacy_scan::Location::SheetCell { sheet, .. } => Some(*sheet),
            _ => None,
        })
        .collect();
    privacy_scan::xlsx_sheet_names(path)
        .into_iter()
        .filter(|(number, _, hidden)| *hidden && used.contains(number))
        .map(|(_, name, _)| short_name(&name))
        .collect()
}

const SHEET_NAME_MAX: usize = 14;

fn place_label(location: &privacy_scan::Location, sheets: &[(u32, String, bool)]) -> String {
    use privacy_scan::Location;
    match location {
        Location::Line { line } => format!("{line}번째 줄"),
        Location::SheetCell { sheet, row, col } => match sheets.iter().find(|(number, _, _)| number == sheet) {
            Some((_, name, hidden)) => format!("{}{} · {row}행 {col}열", short_name(name), if *hidden { "(숨김)" } else { "" }),
            None => format!("시트 {sheet} · {row}행 {col}열"),
        },
        Location::Paragraph { index } => format!("{index}번째 문단"),
        Location::TableCell { table, row, col } => format!("표 {table} · {row}행 {col}열"),
        Location::Page { page, line } => format!("{page}쪽 {line}번째 줄"),
    }
}

/// 한 종류의 찾은 내용을 가린 값과 위치로 돌려준다. 파일을 다시 읽으므로 기다려야 한다.
fn detail_items(path: &Path, count: u32, targets: &[privacy_scan::PreviewTarget]) -> Option<DetailData> {
    let shown = &targets[..targets.len().min(DETAIL_MAX)];
    let masked = privacy_scan::preview_path_each(path, shown).ok()?;
    let sheets = privacy_scan::xlsx_sheet_names(path);
    let is_sheet_file = path.extension().and_then(|ext| ext.to_str()).map(|ext| ext.eq_ignore_ascii_case("xlsx")).unwrap_or(false);
    let items: Vec<DetailItem> = shown
        .iter()
        .zip(masked)
        .enumerate()
        .filter_map(|(index, (target, preview))| {
            preview.map(|preview| DetailItem {
                index: index as u32,
                masked: preview.masked,
                place: place_label(&target.location, &sheets),
                context: if is_sheet_file { None } else { preview.context },
            })
        })
        .collect();
    let more = count.saturating_sub(items.len() as u32);
    let is_xlsx = path.extension().and_then(|ext| ext.to_str()).map(|ext| ext.eq_ignore_ascii_case("xlsx")).unwrap_or(false);
    let on_sheet = shown.iter().all(|target| matches!(target.location, privacy_scan::Location::SheetCell { .. }));
    let selectable = is_xlsx && on_sheet && crate::excel_select::excel_available();
    Some(DetailData { selectable, items, more })
}

/// 칩을 눌렀을 때 그 종류의 찾은 내용(가린 값과 위치)을 가져온다. 알림 창만 부를 수 있다.
#[tauri::command]
pub async fn scan_alert_detail(app: AppHandle, window: WebviewWindow, code: String) -> Option<DetailData> {
    if window.label() != ALERT {
        return None;
    }
    let (path, count, targets) = {
        let source = app.try_state::<AlertSource>()?;
        let held = source.0.lock().ok()?;
        let source = held.as_ref()?;
        let (_, count, targets) = source.kinds.iter().find(|(kind, _, _)| *kind == code)?;
        (source.path.clone(), *count, targets.clone())
    };
    tauri::async_runtime::spawn_blocking(move || detail_items(&path, count, &targets)).await.ok().flatten()
}

#[derive(Clone, Serialize)]
pub struct SelectResult {
    ok: bool,
    note: String,
}

/// 칩 목록에서 고른 칸들을, 열려 있는 엑셀에서 선택해 달라고 한다. 알림 창만 부를 수 있다.
/// 시트가 여러 개면 첫 칸이 있는 시트의 칸만 고른다.
#[tauri::command]
pub async fn scan_alert_select(app: AppHandle, window: WebviewWindow, code: String, indexes: Vec<u32>) -> Option<SelectResult> {
    if window.label() != ALERT {
        return None;
    }
    let (path, targets) = {
        let source = app.try_state::<AlertSource>()?;
        let held = source.0.lock().ok()?;
        let source = held.as_ref()?;
        let (_, _, targets) = source.kinds.iter().find(|(kind, _, _)| *kind == code)?;
        (source.path.clone(), targets.clone())
    };
    let outcome = tauri::async_runtime::spawn_blocking(move || select_in_excel(&path, &targets, &indexes)).await.ok()?;
    Some(SelectResult { ok: outcome.ok, note: outcome.note })
}

/// 번호로 고른 대상들을 (시트 번호, 행, 열)로 바꿔 엑셀에 선택을 부탁한다.
fn select_in_excel(path: &Path, targets: &[privacy_scan::PreviewTarget], indexes: &[u32]) -> crate::excel_select::Outcome {
    let mut picked: Vec<(u32, u32, u32)> = Vec::new();
    for index in indexes.iter().take(DETAIL_MAX) {
        if let Some(target) = targets.get(*index as usize) {
            if let privacy_scan::Location::SheetCell { sheet, row, col } = target.location {
                picked.push((sheet, row, col));
            }
        }
    }
    let Some(first_sheet) = picked.first().map(|cell| cell.0) else {
        return crate::excel_select::Outcome { ok: false, note: "엑셀 칸이 아니라 선택할 수 없습니다.".into() };
    };
    let names = privacy_scan::xlsx_sheet_names(path);
    let Some((_, sheet_name, hidden)) = names.iter().find(|(number, _, _)| *number == first_sheet) else {
        return crate::excel_select::Outcome { ok: false, note: "시트 이름을 찾지 못했습니다.".into() };
    };
    if *hidden {
        return crate::excel_select::Outcome { ok: false, note: "숨겨진 시트라 선택할 수 없습니다.".into() };
    }
    let cells: Vec<(u32, u32)> = picked.iter().filter(|cell| cell.0 == first_sheet).map(|cell| (cell.1, cell.2)).collect();
    crate::excel_select::select_cells(path, sheet_name, &cells)
}

#[derive(Clone, Serialize)]
pub struct CopyResult {
    ok: bool,
    note: String,
    /// 사본을 만들었고 폴더에서 보여 줄 수 있는지.
    can_reveal: bool,
}

/// 원본 옆에 개인정보를 검은 칸으로 가린 사본을 만든다. 원본은 고치지 않는다. 알림 창만 부를 수 있다.
#[tauri::command]
pub async fn scan_alert_copy(app: AppHandle, window: WebviewWindow) -> Option<CopyResult> {
    if window.label() != ALERT {
        return None;
    }
    let path = {
        let source = app.try_state::<AlertSource>()?;
        let held = source.0.lock().ok()?;
        held.as_ref()?.path.clone()
    };
    let outcome = tauri::async_runtime::spawn_blocking(move || crate::redact_copy::make_copy(&path)).await.ok()?;
    if let Some(saved) = outcome.saved.as_ref() {
        if let Some(source) = app.try_state::<AlertSource>() {
            if let Ok(mut held) = source.0.lock() {
                if let Some(source) = held.as_mut() {
                    source.copy = Some(saved.clone());
                }
            }
        }
    }
    Some(CopyResult { ok: outcome.ok, note: outcome.note, can_reveal: outcome.saved.is_some() })
}

/// 방금 만든 가린 사본을 탐색기에서 보여 준다. 알림 창만 부를 수 있다.
#[tauri::command]
pub fn scan_alert_reveal_copy(app: AppHandle, window: WebviewWindow) {
    use tauri_plugin_opener::OpenerExt;
    if window.label() != ALERT {
        return;
    }
    let copy = app.try_state::<AlertSource>().and_then(|source| source.0.lock().ok().and_then(|held| held.as_ref().and_then(|item| item.copy.clone())));
    if let Some(path) = copy {
        let _ = app.opener().reveal_item_in_dir(path);
    }
}

/// 목록을 열고 닫을 때 알림 창의 높이를 바꾼다. 아래쪽 가장자리는 그대로 두고 위로 늘어난다.
#[tauri::command]
pub fn scan_alert_resize(app: AppHandle, window: WebviewWindow, open: bool) {
    if window.label() != ALERT {
        return;
    }
    keep_quiet(&app);
    let extra = if open { DETAIL_EXTRA } else { 0.0 };
    let scale = window.scale_factor().unwrap_or(1.0).max(0.5);
    let (Ok(position), Ok(size)) = (window.outer_position(), window.outer_size()) else {
        return;
    };
    let bottom = position.y + size.height as i32;
    let new_height = ((ALERT_H + extra) * scale).round() as i32;
    let mut top = bottom - new_height;
    if let Ok(Some(monitor)) = window.current_monitor() {
        top = top.max(monitor.work_area().position.y);
    }
    let _ = window.set_size(Size::Logical(LogicalSize::new(ALERT_W, ALERT_H + extra)));
    let _ = window.set_position(PhysicalPosition::new(position.x, top));
}

/// 알림 창이 지금 보여 줄 내용을 가져간다. 알림 창만 부를 수 있다.
#[tauri::command]
pub fn scan_alert_peek(app: AppHandle, window: WebviewWindow) -> Option<AlertData> {
    if window.label() != ALERT {
        return None;
    }
    app.try_state::<AlertSlot>().and_then(|slot| slot.0.lock().ok().and_then(|held| held.clone()))
}

/// 알림 창을 숨긴다. 다음 알림에 다시 쓰도록 없애지는 않는다.
#[tauri::command]
pub fn scan_alert_hide(window: WebviewWindow) {
    if window.label() == ALERT {
        stop_track();
        let _ = window.hide();
    }
}

/// 파일을 연 직후에 부른다. 기다리지 않고 바로 돌아온다.
pub fn after_open(app: &AppHandle, path: &Path) {
    if !supported(path) || !enabled(app) || !first_time(path) {
        return;
    }
    let app = app.clone();
    let path = path.to_path_buf();
    std::thread::spawn(move || {
        if is_picture(&path) {
            // 사진은 얼굴이 있는지만 본다. 얼굴 찾기를 쓸 수 없는 PC에서는 알리지 않는다.
            if let Ok(faces) = crate::privacy_find::face_count_in_file(&path, FACE_LIMIT) {
                if let Some(mut data) = alert_of(&privacy_scan::ScanResult::faces(faces)) {
                    if let Some(source) = app.try_state::<AlertSource>() {
                        if let Ok(mut held) = source.0.lock() {
                            *held = None;
                        }
                    }
                    data.file = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
                    show_alert(&app, &path, data);
                }
            }
            return;
        }
        let halt = Arc::new(AtomicBool::new(false));
        let watch = Arc::clone(&halt);
        std::thread::spawn(move || {
            std::thread::sleep(SCAN_LIMIT);
            watch.store(true, Ordering::Relaxed);
        });
        let result = privacy_scan::scan_path_halt(&path, &ReadBudget::standard(), &halt);
        if let Some(mut data) = alert_of(&result) {
            data.file = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            data.hidden_sheets = hidden_sheet_names(&path, &result);
            data.copyable = crate::redact_copy::supported(&path) && result.types.iter().any(|item| item.kind != FindingKind::Face && !item.kind.is_check());
            if let Some(source) = app.try_state::<AlertSource>() {
                if let Ok(mut held) = source.0.lock() {
                    *held = Some(source_of(&path, &result));
                }
            }
            show_alert(&app, &path, data);
        }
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
/// 창 제목을 보는 간격. 짧을수록 알림이 빨리 뜨고, 창 목록 읽기는 가볍다.
const WATCH_STEP: Duration = Duration::from_millis(300);
/// 설정과 폴더 목록을 다시 읽는 간격은 이 횟수마다 한 번.
const SLOW_EVERY: u32 = 7;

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
        let mut on = false;
        let mut roots: Vec<String> = Vec::new();
        let mut round: u32 = 0;
        loop {
            std::thread::sleep(WATCH_STEP);
            // 설정과 폴더 목록은 파일을 읽어야 해서 몇 번에 한 번만 다시 본다.
            if round % SLOW_EVERY == 0 {
                let was = on;
                on = enabled(&app);
                roots = if on { folder_roots(&app) } else { Vec::new() };
                if on && !was {
                    // 켜는 순간 알림 창을 미리 만들어 두면 첫 알림도 바로 뜬다.
                    let _ = ensure_alert_window(&app);
                }
                if !on {
                    if was {
                        if let Some(window) = app.get_webview_window(ALERT) {
                            let _ = window.destroy();
                        }
                    }
                    stop_track();
                    known.clear();
                    warmed = false;
                    index = None;
                }
                if on && !roots.is_empty() {
                    if let Some(recent) = recent.as_ref() {
                        let since = last;
                        last = SystemTime::now();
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
            }
            round = round.wrapping_add(1);
            if !on {
                continue;
            }
            let titles = visible_titles();
            follow_open_file(&app, &titles);
            if roots.is_empty() {
                continue;
            }

            let now_keys: Vec<(u64, String)> = titles
                .into_iter()
                .map(|(hwnd, title)| (title_key(hwnd, &title), title))
                .collect();
            let fresh: Vec<&String> = now_keys.iter().filter(|(key, _)| !known.contains(key)).map(|(_, title)| title).collect();
            if warmed && !fresh.is_empty() {
                let stale = index
                    .as_ref()
                    .map(|built| built.roots != roots || SystemTime::now().duration_since(built.built).unwrap_or_default() > INDEX_LIFE)
                    .unwrap_or(true);
                if stale {
                    index = Some(NameIndex { names: build_names(&roots), roots: roots.clone(), built: SystemTime::now() });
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
    fn clear_result_gives_no_alert() {
        let result = privacy_scan::scan_bytes("txt", "안녕하세요 공지입니다".as_bytes(), &ReadBudget::standard());
        assert!(alert_of(&result).is_none());
    }

    #[test]
    fn alert_has_kinds_but_no_raw_text() {
        let text = "성명 홍길동\n주민등록번호 000229-3000000\n휴대전화 010-1234-5678\n";
        let result = privacy_scan::scan_bytes("txt", text.as_bytes(), &ReadBudget::standard());
        let data = alert_of(&result).expect("개인정보가 있는 글은 알림 내용이 나와야 한다");
        assert!(data.tone == "high" || data.tone == "possible");
        assert!(!data.rows.is_empty());
        let json = serde_json::to_string(&data).unwrap();
        assert!(!json.contains("000229") && !json.contains("1234") && !json.contains("홍길동"), "{json}");
    }

    #[test]
    fn alert_sits_at_bottom_right_inside_work_area() {
        // 작업 영역 (0,0)-(1920,1040), 창 420x200, 여백 10
        assert_eq!(alert_corner((0, 0, 1920, 1040), (420, 200), 10), (1490, 830));
        // 둘째 모니터처럼 왼쪽이 0이 아닌 영역
        assert_eq!(alert_corner((1920, 0, 1280, 1000), (420, 200), 10), (2770, 790));
        // 창이 영역보다 크면 왼쪽 위로 당긴다.
        assert_eq!(alert_corner((0, 0, 300, 100), (420, 200), 10), (0, 0));
    }

    #[test]
    fn open_file_is_followed_until_it_closes() {
        let mut track = track_of("보고서 최종.docx").unwrap();
        let open = vec!["보고서 최종.docx - 워드".to_string()];
        let other = vec!["메모장".to_string()];
        // 열기 전에는 아무 일도 없고, 닫힌 것으로 보지도 않는다.
        assert!(matches!(track_step(&mut track, &other), TrackStep::Idle));
        assert!(matches!(track_step(&mut track, &other), TrackStep::Idle));
        assert!(matches!(track_step(&mut track, &open), TrackStep::Started));
        assert!(matches!(track_step(&mut track, &open), TrackStep::Idle));
        // 잠깐 안 보이다 돌아오면 닫힌 것이 아니다.
        assert!(matches!(track_step(&mut track, &other), TrackStep::Idle));
        assert!(matches!(track_step(&mut track, &other), TrackStep::Idle));
        assert!(matches!(track_step(&mut track, &open), TrackStep::Idle));
        for _ in 0..GONE_TICKS - 1 {
            assert!(matches!(track_step(&mut track, &other), TrackStep::Idle));
        }
        assert!(matches!(track_step(&mut track, &other), TrackStep::Closed));
    }

    #[test]
    fn open_file_is_found_by_name_when_extension_is_hidden() {
        let mut track = track_of("학부모 명단.xlsx").unwrap();
        let titles = vec!["학부모 명단 - excel".to_string()];
        assert!(matches!(track_step(&mut track, &titles), TrackStep::Started));
        // 이름이 너무 짧으면 이름만으로는 찾지 않는다.
        let mut short = track_of("ab.txt").unwrap();
        assert!(matches!(track_step(&mut short, &vec!["ab - 메모장".to_string()]), TrackStep::Idle));
    }

    #[test]
    fn alert_carries_only_the_file_name() {
        let mut data = alert_of(&privacy_scan::scan_bytes("txt", "주민등록번호 000229-3000000\n".as_bytes(), &ReadBudget::standard()))
            .expect("알림 내용이 나와야 한다");
        data.file = Path::new("C:\\Users\\x\\문서\\명단.txt").file_name().unwrap().to_string_lossy().into_owned();
        let json = serde_json::to_string(&data).unwrap();
        assert!(json.contains("명단.txt") && !json.contains("Users") && !json.contains("000229"), "{json}");
    }

    #[test]
    fn same_open_is_counted_once_but_an_unchanged_file_alerts_on_every_open() {
        let path = std::env::temp_dir().join(format!("open-scan-once-{}.txt", std::process::id()));
        std::fs::write(&path, "x").unwrap();
        assert!(first_time(&path), "처음 열면 점검한다");
        assert!(!first_time(&path), "같은 순간에 여러 경로로 감지돼도 한 번만 알린다");
        // 시간이 지난 것처럼 기록을 옛날로 돌리면 파일이 그대로여도 다시 점검한다.
        if let Ok(mut map) = seen().lock() {
            if let Some(at) = map.get_mut(&path) {
                *at = Instant::now() - SAME_OPEN - Duration::from_secs(1);
            }
        }
        assert!(first_time(&path), "다시 열면 파일이 그대로여도 점검한다");
        let _ = std::fs::remove_file(&path);
        assert!(!first_time(&path), "없는 파일은 점검하지 않는다");
    }

    #[test]
    fn alert_counts_candidates_found_in_hidden_places() {
        let book = {
            // 숨긴 시트에만 휴대전화가 있는 통합 문서.
            let workbook = r#"<?xml version="1.0"?><workbook><sheets><sheet name="숨김" sheetId="1" state="hidden" r:id="rId1"/></sheets></workbook>"#;
            let sheet = r#"<?xml version="1.0"?><worksheet><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>010-2111-2222</t></is></c></row></sheetData></worksheet>"#;
            let mut cursor = std::io::Cursor::new(Vec::new());
            {
                use std::io::Write;
                let mut writer = zip::ZipWriter::new(&mut cursor);
                let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
                for (name, body) in [("xl/workbook.xml", workbook), ("xl/worksheets/sheet1.xml", sheet)] {
                    writer.start_file(name, options).unwrap();
                    writer.write_all(body.as_bytes()).unwrap();
                }
                writer.finish().unwrap();
            }
            cursor.into_inner()
        };
        let hidden = alert_of(&privacy_scan::scan_bytes("xlsx", &book, &ReadBudget::standard())).expect("숨긴 시트의 번호도 알려야 한다");
        assert_eq!(hidden.hidden, 1);
        let shown = alert_of(&privacy_scan::scan_bytes("txt", "연락처 010-2111-2222\n".as_bytes(), &ReadBudget::standard())).expect("알림");
        assert_eq!(shown.hidden, 0);
    }

    #[test]
    fn chip_detail_shows_masked_values_with_places() {
        let path = std::env::temp_dir().join(format!("open-scan-detail-{}.txt", std::process::id()));
        std::fs::write(&path, "담당 010-2111-2222\n문의 teacher@school.kr\n").unwrap();
        let result = privacy_scan::scan_path(&path);
        let source = source_of(&path, &result);
        let mobile = source.kinds.iter().find(|(code, _, _)| *code == "mobile").expect("휴대전화 종류");
        let detail = detail_items(&path, mobile.1, &mobile.2).expect("내용을 읽어야 한다");
        let email = source.kinds.iter().find(|(code, _, _)| *code == "email").expect("이메일 종류");
        let email_detail = detail_items(&path, email.1, &email.2).expect("내용을 읽어야 한다");
        let _ = std::fs::remove_file(&path);
        assert_eq!(detail.items.len(), 1);
        assert_eq!(detail.items[0].masked, "010-****-****");
        assert_eq!(detail.items[0].place, "1번째 줄");
        assert_eq!(email_detail.items[0].masked, "te***@school.kr");
        assert_eq!(email_detail.items[0].place, "2번째 줄");
        let json = serde_json::to_string(&detail).unwrap();
        assert!(!json.contains("2111") && !json.contains("2222"), "{json}");
    }

    #[test]
    fn places_read_naturally() {
        use privacy_scan::Location;
        let sheets = vec![(2, "명단".to_string(), false), (3, "보관".to_string(), true)];
        assert_eq!(place_label(&Location::SheetCell { sheet: 2, row: 3, col: 4 }, &sheets), "명단 · 3행 4열");
        assert_eq!(place_label(&Location::SheetCell { sheet: 3, row: 1, col: 1 }, &sheets), "보관(숨김) · 1행 1열");
        assert_eq!(place_label(&Location::SheetCell { sheet: 9, row: 3, col: 4 }, &sheets), "시트 9 · 3행 4열");
        assert_eq!(place_label(&Location::Page { page: 5, line: 6 }, &sheets), "5쪽 6번째 줄");
        assert_eq!(place_label(&Location::TableCell { table: 1, row: 2, col: 3 }, &sheets), "표 1 · 2행 3열");
        assert_eq!(short_name("아주아주아주긴시트이름입니다만더있습니다"), "아주아주아주긴시트이름입니다…");
    }

    #[test]
    fn changed_file_does_not_misalign_places_and_values() {
        let path = std::env::temp_dir().join(format!("open-scan-changed-{}.txt", std::process::id()));
        std::fs::write(&path, "담당 010-2111-2222\n").unwrap();
        let result = privacy_scan::scan_path(&path);
        let source = source_of(&path, &result);
        // 열어 본 뒤 파일 내용이 바뀌어 번호가 사라졌다.
        std::fs::write(&path, "내용 없음\n").unwrap();
        let mobile = source.kinds.iter().find(|(code, _, _)| *code == "mobile").unwrap();
        let detail = detail_items(&path, mobile.1, &mobile.2).expect("읽기는 된다");
        let _ = std::fs::remove_file(&path);
        assert!(detail.items.is_empty());
        assert_eq!(detail.more, 1);
    }

    #[test]
    fn alert_names_the_hidden_sheets_that_hold_candidates() {
        use std::io::Write;
        let workbook = r#"<?xml version="1.0"?><workbook><sheets><sheet name="명단" sheetId="1" r:id="rId1"/><sheet name="보관 자료" sheetId="2" state="hidden" r:id="rId2"/><sheet name="비어 있음" sheetId="3" state="hidden" r:id="rId3"/></sheets></workbook>"#;
        let rels = r#"<?xml version="1.0"?><Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Target="worksheets/sheet2.xml"/><Relationship Id="rId3" Target="worksheets/sheet3.xml"/></Relationships>"#;
        let cell = |text: &str| format!(r#"<?xml version="1.0"?><worksheet><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>{text}</t></is></c></row></sheetData></worksheet>"#);
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut cursor);
            let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
            let parts: Vec<(&str, String)> = vec![
                ("xl/workbook.xml", workbook.to_string()),
                ("xl/_rels/workbook.xml.rels", rels.to_string()),
                ("xl/worksheets/sheet1.xml", cell("010-2111-0001")),
                ("xl/worksheets/sheet2.xml", cell("010-2111-0002")),
                ("xl/worksheets/sheet3.xml", cell("없음")),
            ];
            for (name, body) in parts {
                writer.start_file(name, options).unwrap();
                writer.write_all(body.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
        }
        let path = std::env::temp_dir().join(format!("open-scan-hidden-{}.xlsx", std::process::id()));
        std::fs::write(&path, cursor.into_inner()).unwrap();
        let result = privacy_scan::scan_path(&path);
        let names = hidden_sheet_names(&path, &result);
        let source = source_of(&path, &result);
        let mobile = source.kinds.iter().find(|(code, _, _)| *code == "mobile").unwrap();
        let detail = detail_items(&path, mobile.1, &mobile.2).unwrap();
        let _ = std::fs::remove_file(&path);
        // 후보가 없는 숨김 시트(비어 있음)는 이름에 넣지 않는다.
        assert_eq!(names, vec!["보관 자료".to_string()]);
        let places: Vec<&str> = detail.items.iter().map(|item| item.place.as_str()).collect();
        assert!(places.contains(&"명단 · 1행 1열"), "{places:?}");
        assert!(places.contains(&"보관 자료(숨김) · 1행 1열"), "{places:?}");
    }

    #[test]
    fn alert_sits_in_the_corner_of_a_small_file_window() {
        let area = (0, 0, 1920, 1040);
        let size = (420, 284);
        // 가운데쯤의 작은 창: 창의 오른쪽 아래 구석 안쪽.
        assert_eq!(near_corner((300, 200, 1100, 800), area, size, 10), (670, 506));
        // 화면을 거의 채우는 창은 화면 오른쪽 아래.
        assert_eq!(near_corner((0, 0, 1920, 1040), area, size, 10), alert_corner(area, size, 10));
        assert_eq!(near_corner((-8, -8, 1928, 1048), area, size, 10), alert_corner(area, size, 10));
        // 창이 화면 오른쪽 밖으로 나가 있어도 작업 영역 안으로 당긴다.
        assert_eq!(near_corner((1500, 100, 2400, 700), area, size, 10), (1500, 406));
        // 창이 아주 작아 알림창이 위로 넘치면 작업 영역 위쪽에 붙인다.
        assert_eq!(near_corner((100, 20, 400, 120), area, size, 10).1, 0);
    }

    #[test]
    fn alert_follows_the_file_window_onto_a_second_monitor() {
        // 둘째 모니터는 x가 1920부터. 파일 창이 거기에 있으면 그 모니터 안에 놓인다.
        let second = (1920, 0, 2560, 1400);
        let size = (420, 284);
        let at = near_corner((2300, 200, 3600, 1100), second, size, 10);
        assert_eq!(at, (3170, 806));
        // 긴 모니터(3440x1440)에서 최대화한 창은 모니터 오른쪽 아래.
        let wide = (0, 0, 3440, 1400);
        assert_eq!(near_corner((0, 0, 3440, 1400), wide, size, 10), alert_corner(wide, size, 10));
        // 긴 모니터에서 가운데에 띄운 창은 그 창 옆(가까이)에 둔다.
        assert_eq!(near_corner((900, 100, 2500, 1300), wide, size, 10), (2070, 1006));
    }

    #[test]
    fn waits_for_a_late_window_and_gives_up_for_a_newer_alert() {
        let mut looks = 0;
        let late = wait_for(Duration::from_secs(5), || { looks += 1; (looks == 3).then_some(looks) }, || true);
        assert_eq!(late, Some(3));
        assert_eq!(wait_for(Duration::ZERO, || None::<u8>, || true), None);
        assert_eq!(wait_for(Duration::from_secs(5), || Some(1), || false), None);
    }

    #[test]
    fn dragged_offset_stays_inside_the_work_area() {
        let area = (0, 0, 1920, 1040);
        let size = (420, 284);
        assert_eq!(clamp_into(area, size, (100, 200)), (100, 200));
        assert_eq!(clamp_into(area, size, (5000, 5000)), (1500, 756));
        assert_eq!(clamp_into(area, size, (-300, -50)), (0, 0));
    }

    /// 실제 메모장 창 하나를 열어 파일 창 위치를 찾는 수동 시험. 이미 메모장이 떠 있으면 사용자의 창을 닫지 않도록 건너뛴다.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn real_notepad_window_rect_is_found() {
        use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

        let before = visible_titles();
        if before.iter().any(|(_, title)| title.contains("메모장") || title.to_lowercase().contains("notepad")) {
            eprintln!("메모장이 이미 떠 있어 건너뜁니다.");
            return;
        }
        let file = std::env::temp_dir().join(format!("창위치확인용 {}.txt", std::process::id()));
        std::fs::write(&file, b"x").unwrap();
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let _ = std::process::Command::new("notepad.exe").arg(&file).spawn();
        let found = wait_for(WINDOW_WAIT, || file_window_rect(&name), || true);
        let hwnd = visible_titles().into_iter().find(|(_, title)| title.contains(&name)).map(|(hwnd, _)| hwnd);
        if let Some(hwnd) = hwnd {
            unsafe {
                let _ = PostMessageW(Some(HWND(hwnd as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        std::thread::sleep(Duration::from_millis(800));
        let _ = std::fs::remove_file(&file);
        let rect = found.expect("메모장 창의 위치를 찾지 못했다");
        eprintln!("notepad-rect {rect:?}");
        assert!(rect.2 > rect.0 && rect.3 > rect.1);
    }
}
