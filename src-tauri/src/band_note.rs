//! 홈 영역을 바탕화면에 띄우는 쪽지 창. 내용은 패널이 보내 주고, 쪽지는 누른 것만 패널에 알린다.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};

const BANDS: [&str; 9] = [
    "notice", "url", "app", "file", "folder", "icons", "todo", "sign", "memo",
];
const PREFIX: &str = "band-";
const MIN_WIDE: f64 = 240.0;
const MAX_WIDE: f64 = 640.0;
const MIN_HIGH: f64 = 60.0;
const MAX_HIGH: f64 = 900.0;
const FIRST_HIGH: f64 = 220.0;
/// 끌 때 커서 곁에 따라다니는 안내 창. 패널 밖에서도 보이게 따로 둔다.
const TIP: &str = "drag-tip";
const TIP_WIDE: f64 = 104.0;
const TIP_HIGH: f64 = 34.0;
/// 커서에서 안내 창까지의 간격(논리 픽셀).
const TIP_GAP: f64 = 18.0;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct BandBoard {
    title: String,
    width: f64,
    /// 화면에 그릴 자료. 모양은 패널과 쪽지의 화면 코드가 정한다.
    data: serde_json::Value,
}

fn note_size(width: f64, height: f64) -> (f64, f64) {
    let pick = |value: f64, low: f64, high: f64| if value.is_finite() { value.clamp(low, high) } else { low };
    (pick(width, MIN_WIDE, MAX_WIDE), pick(height, MIN_HIGH, MAX_HIGH))
}

#[derive(Default)]
pub struct BandBoards(Mutex<HashMap<String, BandBoard>>);

#[derive(Clone, Serialize)]
struct BandName {
    band: String,
}

#[derive(Clone, Serialize)]
struct BandPlace {
    band: String,
    x: i32,
    y: i32,
}

#[derive(Clone, Serialize)]
struct BandAct {
    band: String,
    act: serde_json::Value,
}

fn label_of(band: &str) -> Option<String> {
    BANDS.contains(&band).then(|| format!("{PREFIX}{band}"))
}

fn band_of(label: &str) -> Option<&str> {
    label.strip_prefix(PREFIX).filter(|band| BANDS.contains(band))
}

fn panel_only(window: &WebviewWindow) -> Result<(), String> {
    if window.label() == "main" {
        Ok(())
    } else {
        Err("패널에서만 할 수 있습니다.".to_string())
    }
}

/// 창이 들어갈 작업 영역 안으로 자리를 당긴다. 값은 모두 화면 픽셀이다.
fn inside_area(x: i32, y: i32, w: i32, h: i32, area: (i32, i32, i32, i32)) -> (i32, i32) {
    let (left, top, width, height) = area;
    (
        x.min(left + width - w).max(left),
        y.min(top + height - h).max(top),
    )
}

fn clamp_to_screen(app: &AppHandle, x: i32, y: i32, width: f64, height: f64) -> (i32, i32) {
    let Some(monitor) = app
        .monitor_from_point(x as f64, y as f64)
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten())
    else {
        return (x, y);
    };
    let scale = monitor.scale_factor().max(0.5);
    let work = monitor.work_area();
    inside_area(
        x,
        y,
        (width * scale).round() as i32,
        (height * scale).round() as i32,
        (
            work.position.x,
            work.position.y,
            work.size.width as i32,
            work.size.height as i32,
        ),
    )
}

/// 커서가 보이는 패널 위에 있는지 본다.
fn cursor_on_panel(app: &AppHandle, x: f64, y: f64) -> bool {
    let Some(panel) = app.get_webview_window("main") else {
        return false;
    };
    if !panel.is_visible().unwrap_or(false) || panel.is_minimized().unwrap_or(false) {
        return false;
    }
    let (Ok(pos), Ok(size)) = (panel.outer_position(), panel.outer_size()) else {
        return false;
    };
    x >= pos.x as f64
        && y >= pos.y as f64
        && x < (pos.x + size.width as i32) as f64
        && y < (pos.y + size.height as i32) as f64
}

/// 끌던 제목을 패널 밖에서 놓았으면 그 화면 자리를 돌려준다.
#[tauri::command]
pub fn band_drop_point(app: AppHandle, window: WebviewWindow) -> Result<Option<(i32, i32)>, String> {
    panel_only(&window)?;
    let cursor = app.cursor_position().map_err(|err| err.to_string())?;
    if cursor_on_panel(&app, cursor.x, cursor.y) {
        return Ok(None);
    }
    Ok(Some((cursor.x.round() as i32 - 15, cursor.y.round() as i32 - 15)))
}

// 창을 만드는 명령은 async여야 Windows에서 멈추지 않는다.
#[tauri::command]
pub async fn band_open(
    app: AppHandle,
    window: WebviewWindow,
    boards: State<'_, BandBoards>,
    band: String,
    board: BandBoard,
    x: i32,
    y: i32,
) -> Result<(), String> {
    panel_only(&window)?;
    let label = label_of(&band).ok_or_else(|| "띄울 수 없는 영역입니다.".to_string())?;
    let (width, height) = note_size(board.width, FIRST_HIGH);
    let title = board.title.clone();
    boards
        .0
        .lock()
        .map_err(|_| "쪽지를 열 수 없습니다.".to_string())?
        .insert(label.clone(), board.clone());
    // 패널이 다시 불려 온 경우처럼 창이 이미 있으면 새 내용만 보낸다.
    if app.get_webview_window(&label).is_some() {
        let _ = app.emit_to(label.as_str(), "band-board", board);
        return Ok(());
    }
    let url = match &app.config().build.dev_url {
        Some(dev_url) if cfg!(dev) => WebviewUrl::External(dev_url.clone()),
        _ => WebviewUrl::App("index.html".into()),
    };
    let note = WebviewWindowBuilder::new(&app, &label, url)
        .title(&title)
        .inner_size(width, height)
        .decorations(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()
        .map_err(|err| err.to_string())?;
    let (x, y) = clamp_to_screen(&app, x, y, width, height);
    let _ = note.set_position(PhysicalPosition::new(x, y));
    let _ = note.set_size(Size::Logical(LogicalSize::new(width, height)));
    let app_for_close = app.clone();
    let band_for_close = band.clone();
    // Alt+F4 같은 닫기는 돌려놓기로 본다.
    note.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = app_for_close.emit_to(
                "main",
                "band-return",
                BandName {
                    band: band_for_close.clone(),
                },
            );
        }
    });
    let _ = note.show();
    Ok(())
}

#[tauri::command]
pub fn band_publish(
    app: AppHandle,
    window: WebviewWindow,
    boards: State<'_, BandBoards>,
    band: String,
    board: BandBoard,
) -> Result<(), String> {
    panel_only(&window)?;
    let label = label_of(&band).ok_or_else(|| "띄울 수 없는 영역입니다.".to_string())?;
    if let Ok(mut guard) = boards.0.lock() {
        guard.insert(label.clone(), board.clone());
    }
    if app.get_webview_window(&label).is_some() {
        let _ = app.emit_to(label.as_str(), "band-board", board);
    }
    Ok(())
}

#[tauri::command]
pub fn band_close(app: AppHandle, window: WebviewWindow, band: String) -> Result<(), String> {
    panel_only(&window)?;
    if let Some(note) = label_of(&band).and_then(|label| app.get_webview_window(&label)) {
        let _ = note.destroy();
    }
    Ok(())
}

#[tauri::command]
pub fn band_board(window: WebviewWindow, boards: State<'_, BandBoards>) -> BandBoard {
    boards
        .0
        .lock()
        .ok()
        .and_then(|guard| guard.get(window.label()).cloned())
        .unwrap_or_default()
}

/// 책등을 잡고 끄는 동안 창을 커서에 맞춘다. dx, dy는 잡은 지점(화면 픽셀)이다.
#[tauri::command]
pub fn band_drag(app: AppHandle, window: WebviewWindow, dx: f64, dy: f64) {
    if band_of(window.label()).is_none() || !dx.is_finite() || !dy.is_finite() {
        return;
    }
    if let Ok(cursor) = app.cursor_position() {
        let _ = window.set_position(PhysicalPosition::new(
            (cursor.x - dx).round() as i32,
            (cursor.y - dy).round() as i32,
        ));
    }
}

/// 끌기를 마쳤다. 패널 위면 돌려놓고, 아니면 자리를 남긴다.
#[tauri::command]
pub fn band_release(app: AppHandle, window: WebviewWindow) {
    let Some(band) = band_of(window.label()).map(str::to_string) else {
        return;
    };
    let on_panel = app
        .cursor_position()
        .map(|cursor| cursor_on_panel(&app, cursor.x, cursor.y))
        .unwrap_or(false);
    if on_panel {
        let _ = app.emit_to("main", "band-return", BandName { band });
        return;
    }
    if let Ok(pos) = window.outer_position() {
        let _ = app.emit_to(
            "main",
            "band-placed",
            BandPlace {
                band,
                x: pos.x,
                y: pos.y,
            },
        );
    }
}

/// 쪽지가 그린 내용의 크기에 창을 맞춘다. 아래가 화면을 넘으면 위로 당긴다.
#[tauri::command]
pub fn band_fit(app: AppHandle, window: WebviewWindow, width: f64, height: f64) {
    if band_of(window.label()).is_none() {
        return;
    }
    let scale = window.scale_factor().unwrap_or(1.0).max(0.5);
    let room = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|monitor| monitor.work_area().size.height as f64 / scale)
        .unwrap_or(MAX_HIGH);
    let (width, height) = note_size(width, height.min(room));
    let _ = window.set_size(Size::Logical(LogicalSize::new(width, height)));
    if let Ok(pos) = window.outer_position() {
        let (x, y) = clamp_to_screen(&app, pos.x, pos.y, width, height);
        if (x, y) != (pos.x, pos.y) {
            let _ = window.set_position(PhysicalPosition::new(x, y));
        }
    }
}

#[tauri::command]
pub fn band_return(app: AppHandle, window: WebviewWindow) {
    if let Some(band) = band_of(window.label()) {
        let _ = app.emit_to(
            "main",
            "band-return",
            BandName {
                band: band.to_string(),
            },
        );
    }
}

/// 쪽지에서 누른 것을 패널에 알린다. 무엇을 할지는 패널이 정해진 것만 고른다.
#[tauri::command]
pub fn band_act(app: AppHandle, window: WebviewWindow, act: serde_json::Value) {
    if let Some(band) = band_of(window.label()) {
        let _ = app.emit_to(
            "main",
            "band-act",
            BandAct {
                band: band.to_string(),
                act,
            },
        );
    }
}

/// 안내 창의 왼쪽 위 모서리. 커서 오른쪽 아래에 두되, 작업 영역을 넘으면 커서 반대편으로 접는다.
fn tip_corner(cursor: (i32, i32), size: (i32, i32), gap: i32, area: (i32, i32, i32, i32)) -> (i32, i32) {
    let (left, top, width, height) = area;
    let mut x = cursor.0 + gap;
    let mut y = cursor.1 + gap;
    if x + size.0 > left + width {
        x = cursor.0 - gap - size.0;
    }
    if y + size.1 > top + height {
        y = cursor.1 - gap - size.1;
    }
    inside_area(x, y, size.0, size.1, area)
}

/// 안내 창을 만든다. 숨겨 둔 채로 두고, 글자는 같은 화면 코드가 그린다.
// 창을 만드는 명령은 async여야 Windows에서 멈추지 않는다.
#[tauri::command]
pub async fn band_tip_open(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    panel_only(&window)?;
    if app.get_webview_window(TIP).is_some() {
        return Ok(());
    }
    let url = match &app.config().build.dev_url {
        Some(dev_url) if cfg!(dev) => WebviewUrl::External(dev_url.clone()),
        _ => WebviewUrl::App("index.html".into()),
    };
    let tip = WebviewWindowBuilder::new(&app, TIP, url)
        .title("안내")
        .inner_size(TIP_WIDE, TIP_HIGH)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()
        .map_err(|err| err.to_string())?;
    // 마우스는 그대로 아래 창으로 지나가야 끌기가 끊기지 않는다.
    let _ = tip.set_ignore_cursor_events(true);
    Ok(())
}

/// 안내 창을 커서 곁으로 옮겨 보이거나 숨긴다. 자리는 운영체제의 커서 위치로 정한다.
#[tauri::command]
pub fn band_tip_move(app: AppHandle, window: WebviewWindow, show: bool) -> Result<(), String> {
    panel_only(&window)?;
    let Some(tip) = app.get_webview_window(TIP) else {
        return Ok(());
    };
    if !show {
        let _ = tip.hide();
        return Ok(());
    }
    let cursor = app.cursor_position().map_err(|err| err.to_string())?;
    let monitor = app
        .monitor_from_point(cursor.x, cursor.y)
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else {
        return Ok(());
    };
    let scale = monitor.scale_factor().max(0.5);
    let work = monitor.work_area();
    let (x, y) = tip_corner(
        (cursor.x.round() as i32, cursor.y.round() as i32),
        ((TIP_WIDE * scale).round() as i32, (TIP_HIGH * scale).round() as i32),
        (TIP_GAP * scale).round() as i32,
        (
            work.position.x,
            work.position.y,
            work.size.width as i32,
            work.size.height as i32,
        ),
    );
    let _ = tip.set_size(Size::Logical(LogicalSize::new(TIP_WIDE, TIP_HIGH)));
    let _ = tip.set_position(PhysicalPosition::new(x, y));
    if !tip.is_visible().unwrap_or(false) {
        let _ = tip.show();
    }
    Ok(())
}

/// 끌기가 끝나면 안내 창을 없앤다.
#[tauri::command]
pub fn band_tip_close(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    panel_only(&window)?;
    if let Some(tip) = app.get_webview_window(TIP) {
        let _ = tip.destroy();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_only_known_bands() {
        assert_eq!(label_of("notice").as_deref(), Some("band-notice"));
        assert_eq!(label_of("../x"), None);
        assert_eq!(band_of("band-url"), Some("url"));
        assert_eq!(band_of("main"), None);
        assert_eq!(band_of("band-internal"), None);
    }

    #[test]
    fn note_size_stays_in_range() {
        assert_eq!(note_size(520.0, 300.0), (520.0, 300.0));
        assert_eq!(note_size(10.0, 5000.0), (MIN_WIDE, MAX_HIGH));
        assert_eq!(note_size(f64::NAN, f64::INFINITY), (MIN_WIDE, MIN_HIGH));
    }

    #[test]
    fn keeps_note_inside_work_area() {
        let area = (0, 0, 1920, 1040);
        assert_eq!(inside_area(1900, 1030, 250, 200, area), (1670, 840));
        assert_eq!(inside_area(-50, -5, 250, 200, area), (0, 0));
        assert_eq!(inside_area(2000, 100, 250, 200, (1920, 0, 1280, 720)), (2000, 100));
    }

    #[test]
    fn tip_follows_cursor_and_folds_at_edges() {
        let area = (0, 0, 1920, 1040);
        let size = (230, 34);
        assert_eq!(tip_corner((500, 400), size, 18, area), (518, 418));
        assert_eq!(tip_corner((1900, 400), size, 18, area), (1652, 418));
        assert_eq!(tip_corner((500, 1030), size, 18, area), (518, 978));
        assert_eq!(tip_corner((1915, 1035), size, 18, area), (1667, 983));
        assert_eq!(tip_corner((-30, -30), size, 18, area), (0, 0));
    }
}
