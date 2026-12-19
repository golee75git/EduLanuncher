//! 홈 영역을 바탕화면에 띄우는 쪽지 창. 내용은 패널이 보내 주고, 쪽지는 누른 것만 패널에 알린다.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};

const BANDS: [&str; 5] = ["notice", "url", "app", "file", "folder"];
const PREFIX: &str = "band-";
const WIDE: f64 = 250.0;
const SPINE: f64 = 30.0;
const FOLDED_HIGH: f64 = 130.0;
const ROW_HIGH: f64 = 29.0;
const HEAD_HIGH: f64 = 52.0;
const MAX_HIGH: f64 = 420.0;
const MAX_ROWS: usize = 30;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct BandRow {
    id: String,
    label: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct BandBoard {
    title: String,
    skin: String,
    font: String,
    folded: bool,
    rows: Vec<BandRow>,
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
struct BandFold {
    band: String,
    folded: bool,
}

#[derive(Clone, Serialize)]
struct BandPick {
    band: String,
    row: String,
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

fn note_size(board: &BandBoard) -> (f64, f64) {
    if board.folded {
        return (SPINE, FOLDED_HIGH);
    }
    let rows = board.rows.len().max(1) as f64;
    (WIDE, (HEAD_HIGH + rows * ROW_HIGH).clamp(FOLDED_HIGH, MAX_HIGH))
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

fn trim_board(mut board: BandBoard) -> BandBoard {
    board.rows.truncate(MAX_ROWS);
    board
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
    let board = trim_board(board);
    let (width, height) = note_size(&board);
    let title = board.title.clone();
    boards
        .0
        .lock()
        .map_err(|_| "쪽지를 열 수 없습니다.".to_string())?
        .insert(label.clone(), board.clone());
    // 패널이 다시 불려 온 경우처럼 창이 이미 있으면 새 내용만 보낸다.
    if let Some(note) = app.get_webview_window(&label) {
        let _ = note.set_size(Size::Logical(LogicalSize::new(width, height)));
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
    let board = trim_board(board);
    let (width, height) = note_size(&board);
    if let Ok(mut guard) = boards.0.lock() {
        guard.insert(label.clone(), board.clone());
    }
    if let Some(note) = app.get_webview_window(&label) {
        let _ = note.set_size(Size::Logical(LogicalSize::new(width, height)));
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

#[tauri::command]
pub fn band_fold(app: AppHandle, window: WebviewWindow, folded: bool) {
    if let Some(band) = band_of(window.label()) {
        let _ = app.emit_to(
            "main",
            "band-folded",
            BandFold {
                band: band.to_string(),
                folded,
            },
        );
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

#[tauri::command]
pub fn band_pick(app: AppHandle, window: WebviewWindow, row: String) {
    if let Some(band) = band_of(window.label()) {
        let _ = app.emit_to(
            "main",
            "band-pick",
            BandPick {
                band: band.to_string(),
                row,
            },
        );
    }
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
    fn sizes_follow_rows_and_fold() {
        let mut board = BandBoard::default();
        assert_eq!(note_size(&board), (WIDE, FOLDED_HIGH));
        board.rows = vec![BandRow::default(); 30];
        assert_eq!(note_size(&board), (WIDE, MAX_HIGH));
        board.folded = true;
        assert_eq!(note_size(&board), (SPINE, FOLDED_HIGH));
    }

    #[test]
    fn keeps_note_inside_work_area() {
        let area = (0, 0, 1920, 1040);
        assert_eq!(inside_area(1900, 1030, 250, 200, area), (1670, 840));
        assert_eq!(inside_area(-50, -5, 250, 200, area), (0, 0));
        assert_eq!(inside_area(2000, 100, 250, 200, (1920, 0, 1280, 720)), (2000, 100));
    }
}
