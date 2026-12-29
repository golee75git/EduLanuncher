use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use serde::{Deserialize, Serialize};
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_opener::OpenerExt;

mod doc_shrink;
mod document_search;
mod excel_merge;
mod excel_select;
mod redact_copy;
mod pdf_sheet;
mod handover;
mod desk_count;
mod loopback;
mod netcheck;
mod fixed_https;
mod ref_site;
mod knowledge_sign;
mod printcheck;
mod security_judge;
mod security_read;
mod securitycheck;
mod pdf_pages;
mod received;
mod photo_pdf;
mod admin_tools;
mod org_policy;
mod index_key;
mod netutil;
mod shortcut;
mod privacy_find;
mod privacy_mask;
#[allow(dead_code)]
mod privacy_scan;
mod privacy_folder;
mod file_desk;
mod open_scan;
mod path_grant;
mod site_list;
mod lap_book;
#[cfg(windows)]
mod snip_clip;
mod url_mark;
mod user_folder;
mod band_note;
mod pin_badge;
mod window_pin;
use doc_shrink::{doc_picture_bytes, write_new_picture};
use document_search::{
    doc_search_add_folder, doc_search_clear, doc_search_folders, doc_search_forget, doc_search_halt, doc_search_query,
    doc_search_remove_folder, doc_search_start, doc_search_status,
};
use excel_merge::{
    excel_join_look, excel_join_save, excel_merge_glance, excel_merge_review, excel_merge_run, pdf_sheet_look, pdf_sheet_save, sheet_glance,
};
use pdf_pages::{pdf_arrange, pdf_extract, pdf_glance, pdf_halt, pdf_merge};
use photo_pdf::photos_to_pdf;
use privacy_find::{find_privacy_regions, privacy_find_caps, stop_privacy_find};
use privacy_mask::{read_privacy_picture, write_privacy_picture};
use url_mark::{build_url_mark, read_picture_file, write_png_file};
#[cfg(windows)]
mod drop_target;
#[cfg(windows)]
mod folder_pin;
#[cfg(windows)]
mod shell_icon;
#[cfg(windows)]
mod favicon_db;

#[cfg(windows)]
#[link(name = "shell32")]
extern "system" {
    fn SHChangeNotify(event: i32, flags: u32, item1: *const std::ffi::c_void, item2: *const std::ffi::c_void);
}

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn run_reg(args: &[&str]) {
    let mut cmd = Command::new("reg");
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let _ = cmd.status();
}

struct PanelState {
    position: Mutex<String>,
    above: Mutex<bool>,
    shade: Mutex<f64>,
}

struct StartupPacks(Mutex<Vec<String>>);

struct StartupUrls(Mutex<Vec<String>>);

struct RangeHalt(Arc<AtomicBool>);

struct FolderWalkHalt(Arc<AtomicBool>);

struct WorkMapFocus(Mutex<String>);

struct MemoDraft(Mutex<String>);

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BoardNote {
    id: String,
    text: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MemoBoardBody {
    text: String,
    notes: Vec<BoardNote>,
    selected: String,
}

struct MemoPages(Mutex<MemoBoardBody>);

struct NoteSlot {
    text: String,
    title: String,
}

struct NoteDrafts(Mutex<HashMap<String, NoteSlot>>);

const PANEL_DEFAULT_W: f64 = 520.0;
const PANEL_DEFAULT_H: f64 = 720.0;
const PANEL_MIN_W: f64 = 400.0;
const PANEL_MIN_H: f64 = 550.0;
const PANEL_MAX_W: f64 = 720.0;
const PANEL_MAX_H: f64 = 900.0;
const MEMO_MIN_W: f64 = 280.0;
const MEMO_MIN_H: f64 = 400.0;
const MEMO_MAX_W: f64 = 720.0;
const MEMO_MAX_H: f64 = 900.0;
const NOTE_MIN_W: f64 = 220.0;
const NOTE_MIN_H: f64 = 180.0;
const NOTE_MAX_W: f64 = 720.0;
const NOTE_MAX_H: f64 = 900.0;
fn clip_panel_size(width: f64, height: f64) -> (f64, f64) {
    (
        width.clamp(PANEL_MIN_W, PANEL_MAX_W),
        height.clamp(PANEL_MIN_H, PANEL_MAX_H),
    )
}

fn stored_panel_size(app: &AppHandle) -> Option<(f64, f64)> {
    use tauri_plugin_store::StoreExt;

    let store = app.store("settings.json").ok()?;
    let value = store.get("value")?;
    let width = value.get("panelWidth")?.as_f64()?;
    let height = value.get("panelHeight")?.as_f64()?;
    Some(clip_panel_size(width, height))
}

fn panel_fit_marked(app: &AppHandle) -> bool {
    use tauri_plugin_store::StoreExt;

    app.store("settings.json")
        .ok()
        .and_then(|store| store.get("panelFit"))
        .and_then(|entry| entry.as_bool())
        .unwrap_or(false)
}

fn mark_panel_fit(app: &AppHandle) {
    use tauri_plugin_store::StoreExt;

    let Ok(store) = app.store("settings.json") else {
        return;
    };
    if store.get("panelFit").and_then(|entry| entry.as_bool()) == Some(true) {
        return;
    }
    let _ = store.set("panelFit", serde_json::Value::Bool(true));
    let _ = store.save();
}

fn factory_panel_size(width: f64, height: f64) -> bool {
    (width.round() - PANEL_DEFAULT_W).abs() < 0.5 && (height.round() - PANEL_DEFAULT_H).abs() < 0.5
}

fn first_panel_size(window: &tauri::WebviewWindow) -> (f64, f64) {
    let scale = window.scale_factor().unwrap_or(1.0).max(0.5);
    let inner = window.inner_size().ok();
    let outer = window.outer_size().ok();
    let (chrome_w, chrome_h) = match (inner, outer) {
        (Some(inner), Some(outer)) => (
            ((outer.width as f64 - inner.width as f64) / scale).max(0.0),
            ((outer.height as f64 - inner.height as f64) / scale).max(32.0),
        ),
        _ => (0.0, 32.0),
    };
    let Some(monitor) = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())
    else {
        return clip_panel_size(PANEL_DEFAULT_W, PANEL_MAX_H);
    };
    let work = monitor.work_area();
    let margin = 12.0;
    let work_w = work.size.width as f64 / scale;
    let work_h = work.size.height as f64 / scale;
    clip_panel_size(
        PANEL_DEFAULT_W.min(work_w - chrome_w - margin),
        work_h - chrome_h - margin,
    )
}

fn open_panel_size(app: &AppHandle, window: &tauri::WebviewWindow) -> (f64, f64) {
    if panel_fit_marked(app) {
        return stored_panel_size(app).unwrap_or((PANEL_DEFAULT_W, PANEL_DEFAULT_H));
    }
    if let Some((width, height)) = stored_panel_size(app) {
        if !factory_panel_size(width, height) {
            mark_panel_fit(app);
            return (width, height);
        }
    }
    let (width, height) = first_panel_size(window);
    save_panel_size(app, width, height);
    mark_panel_fit(app);
    (width, height)
}

static PREVIEW_FRAME_HOLD: AtomicBool = AtomicBool::new(false);

#[tauri::command]
fn hold_preview_frame(hold: bool) {
    PREVIEW_FRAME_HOLD.store(hold, Ordering::Relaxed);
}

fn save_panel_size(app: &AppHandle, width: f64, height: f64) {
    use tauri_plugin_store::StoreExt;

    let (width, height) = clip_panel_size(width, height);
    let Ok(store) = app.store("settings.json") else {
        return;
    };
    let mut value = store
        .get("value")
        .and_then(|entry| entry.as_object().cloned())
        .unwrap_or_default();
    value.insert(
        "panelWidth".into(),
        serde_json::Value::from(width.round() as u32),
    );
    value.insert(
        "panelHeight".into(),
        serde_json::Value::from(height.round() as u32),
    );
    let _ = store.set("value", serde_json::Value::Object(value));
    let _ = store.save();
}

fn panel_logical_size(window: &tauri::WebviewWindow) -> (f64, f64) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window
        .inner_size()
        .unwrap_or(tauri::PhysicalSize::new(
            (PANEL_DEFAULT_W * scale).round() as u32,
            (PANEL_DEFAULT_H * scale).round() as u32,
        ));
    clip_panel_size(
        inner.width as f64 / scale,
        inner.height as f64 / scale,
    )
}

fn apply_panel_size(window: &tauri::WebviewWindow, width: f64, height: f64) {
    let (width, height) = clip_panel_size(width, height);
    let _ = window.set_size(Size::Logical(LogicalSize::new(width, height)));
}

fn persist_panel_size(app: &AppHandle, window: &tauri::WebviewWindow) {
    if PREVIEW_FRAME_HOLD.load(Ordering::Relaxed) {
        return;
    }
    let (width, height) = panel_logical_size(window);
    save_panel_size(app, width, height);
}

fn clip_memo_size(width: f64, height: f64) -> (f64, f64) {
    (
        width.clamp(MEMO_MIN_W, MEMO_MAX_W),
        height.clamp(MEMO_MIN_H, MEMO_MAX_H),
    )
}

fn read_saved_memo_size(app: &AppHandle) -> Option<(f64, f64)> {
    use tauri_plugin_store::StoreExt;

    let Ok(store) = app.store("settings.json") else {
        return None;
    };
    let value = store.get("value")?;
    let width = value.get("memoWidth")?.as_f64()?;
    let height = value.get("memoHeight")?.as_f64()?;
    Some(clip_memo_size(width, height))
}

fn save_memo_size(app: &AppHandle, width: f64, height: f64) {
    use tauri_plugin_store::StoreExt;

    let (width, height) = clip_memo_size(width, height);
    let Ok(store) = app.store("settings.json") else {
        return;
    };
    let mut value = store
        .get("value")
        .and_then(|entry| entry.as_object().cloned())
        .unwrap_or_default();
    value.insert(
        "memoWidth".into(),
        serde_json::Value::from(width.round() as u32),
    );
    value.insert(
        "memoHeight".into(),
        serde_json::Value::from(height.round() as u32),
    );
    let _ = store.set("value", serde_json::Value::Object(value));
    let _ = store.save();
}

fn memo_logical_size(window: &tauri::WebviewWindow) -> (f64, f64) {
    let scale = window.scale_factor().unwrap_or(1.0);
    let inner = window
        .inner_size()
        .unwrap_or(tauri::PhysicalSize::new(
            (MEMO_MIN_W * scale).round() as u32,
            (MEMO_MIN_H * scale).round() as u32,
        ));
    clip_memo_size(inner.width as f64 / scale, inner.height as f64 / scale)
}

fn persist_memo_size(app: &AppHandle, window: &tauri::WebviewWindow) {
    let (width, height) = memo_logical_size(window);
    save_memo_size(app, width, height);
}

fn clip_memo_text(raw: &str) -> String {
    raw.chars()
        .filter(|ch| *ch == '\n' || *ch == '\r' || *ch == '\t' || (*ch >= ' ' && *ch != '\u{007f}'))
        .take(2000)
        .collect()
}

fn memo_draft_text(app: &AppHandle) -> String {
    app.state::<MemoDraft>()
        .0
        .lock()
        .map(|value| value.clone())
        .unwrap_or_default()
}


fn empty_board() -> MemoBoardBody {
    MemoBoardBody {
        text: String::new(),
        notes: Vec::new(),
        selected: String::new(),
    }
}

fn note_id_ok(raw: &str) -> bool {
    (4..=16).contains(&raw.len())
        && raw
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
}

fn clip_board_notes(notes: Vec<BoardNote>) -> Vec<BoardNote> {
    let mut kept = Vec::new();
    for note in notes {
        if kept.len() >= 4 || !note_id_ok(&note.id) {
            continue;
        }
        if kept.iter().any(|item: &BoardNote| item.id == note.id) {
            continue;
        }
        kept.push(BoardNote {
            id: note.id,
            text: clip_memo_text(&note.text),
        });
    }
    kept
}

fn chosen_note(selected: &str, notes: &[BoardNote]) -> String {
    if note_id_ok(selected) && notes.iter().any(|note| note.id == selected) {
        selected.to_string()
    } else {
        String::new()
    }
}

fn write_board(app: &AppHandle, body: MemoBoardBody) {
    if let Ok(mut guard) = app.state::<MemoPages>().0.lock() {
        *guard = body;
    }
}

fn read_board(app: &AppHandle) -> MemoBoardBody {
    app.state::<MemoPages>()
        .0
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_else(|_| empty_board())
}

fn emit_board(app: &AppHandle) {
    if app.get_webview_window("memo-pad").is_some() {
        let body = read_board(app);
        let _ = app.emit_to("memo-pad", "memo-board", &body);
    }
}

fn remember_home_text(app: &AppHandle, text: &str) {
    if let Ok(mut guard) = app.state::<MemoPages>().0.lock() {
        guard.text = text.to_string();
    }
}


fn safe_map_id(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .take(80)
        .collect();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LaunchResult {
    ok: bool,
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DroppedPathInfo {
    id: String,
    exists: bool,
    kind: String,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BoundShortcut {
    name: String,
    kind: String,
    target: String,
    exists: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon_image: Option<String>,
}

fn panel_place_mode(app: &AppHandle) -> String {
    app.state::<PanelState>()
        .position
        .lock()
        .map(|value| value.clone())
        .unwrap_or_else(|_| "bottom-right".to_string())
}

fn place_main_panel(app: &AppHandle, window: &tauri::WebviewWindow) {
    position_panel(window, &panel_place_mode(app));
}

fn reveal_panel(app: &AppHandle) {
    window_pin::end_yield();
    if let Some(window) = app.get_webview_window("main") {
        place_main_panel(app, &window);
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        desk_count::sync_taskbar(app);
        let _ = window.emit("focus-search", ());
        let _ = window.emit("panel-shown", ());
        hold_panel_above(app);
        restore_panel_shade(app, &window);
        show_map_window(app);
        place_map_next_to_panel(app, &window, false);
        show_memo_pad(app);
        #[cfg(windows)]
        {
            let _ = drop_target::install(&window, app);
        }
    }
}

/// 시작 때 창은 보이되 키보드 포커스는 그대로 둔다.
fn reveal_panel_quiet(app: &AppHandle) {
    window_pin::end_yield();
    if let Some(window) = app.get_webview_window("main") {
        place_main_panel(app, &window);
        show_without_key(&window);
        desk_count::sync_taskbar(app);
        let _ = window.emit("panel-shown", ());
        hold_panel_above(app);
        restore_panel_shade(app, &window);
        show_side_quiet(app);
        place_map_next_to_panel(app, &window, false);
        #[cfg(windows)]
        {
            let _ = drop_target::install(&window, app);
        }
    }
}

fn show_without_key(window: &tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
        if let Some(hwnd) = panel_hwnd(window) {
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            return;
        }
    }
    let _ = window.show();
}

fn park_without_key(window: &tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWMINNOACTIVE};
        if let Some(hwnd) = panel_hwnd(window) {
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOWMINNOACTIVE);
            }
            return;
        }
    }
    let _ = window.minimize();
}

fn show_side_quiet(app: &AppHandle) {
    if let Some(map) = app.get_webview_window("work-map") {
        show_without_key(&map);
    }
    if let Some(pad) = app.get_webview_window("memo-pad") {
        show_without_key(&pad);
    }
    each_note_window(app, |window| show_without_key(window));
}

fn hide_map_window(app: &AppHandle) {
    if let Some(map) = app.get_webview_window("work-map") {
        let _ = map.hide();
    }
}

fn show_map_window(app: &AppHandle) {
    if let Some(map) = app.get_webview_window("work-map") {
        let _ = map.unminimize();
        let _ = map.show();
    }
}

fn each_note_window(app: &AppHandle, mut visit: impl FnMut(&tauri::WebviewWindow)) {
    for (label, window) in app.webview_windows() {
        if label.starts_with("memo-n-") {
            visit(&window);
        }
    }
}

fn hide_memo_pad(app: &AppHandle) {
    if let Some(pad) = app.get_webview_window("memo-pad") {
        persist_memo_size(app, &pad);
        let _ = pad.hide();
    }
    each_note_window(app, |window| {
        let _ = window.hide();
    });
}

fn show_memo_pad(app: &AppHandle) {
    if let Some(pad) = app.get_webview_window("memo-pad") {
        let _ = pad.unminimize();
        let _ = pad.show();
    }
    each_note_window(app, |window| {
        let _ = window.unminimize();
        let _ = window.show();
    });
}

fn panel_is_open(window: &tauri::WebviewWindow) -> bool {
    window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false)
}

fn hide_window(app: &AppHandle) {
    window_pin::dismiss_pin_words(app);
    file_desk::disarm(app, true);
    hide_map_window(app);
    hide_memo_pad(app);
    if let Some(window) = app.get_webview_window("main") {
        persist_panel_size(app, &window);
        let _ = window.minimize();
        desk_count::sync_taskbar(app);
    }
}

fn toggle_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if panel_is_open(&window) {
            hide_window(app);
        } else {
            reveal_panel(app);
        }
    }
}

fn panel_inner_logical(panel: &tauri::WebviewWindow) -> (f64, f64) {
    let scale = panel.scale_factor().unwrap_or(1.0);
    let inner = panel
        .inner_size()
        .unwrap_or(tauri::PhysicalSize::new(440, 650));
    (
        (inner.width as f64 / scale).max(280.0),
        (inner.height as f64 / scale).max(400.0),
    )
}

fn map_inner_from_panel(panel: &tauri::WebviewWindow) -> (f64, f64) {
    let (pw, ph) = panel_inner_logical(panel);
    let want = (pw * 1.4).max(320.0);
    let scale = panel.scale_factor().unwrap_or(1.0);
    let Some(pos) = panel.outer_position().ok() else {
        return (want, ph);
    };
    let Some(outer) = panel.outer_size().ok() else {
        return (want, ph);
    };
    let Some(monitor) = panel
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| panel.primary_monitor().ok().flatten())
    else {
        return (want, ph);
    };
    let work = monitor.work_area();
    let gap = 4i32;
    let left = pos.x - work.position.x - gap;
    let right = work.position.x + work.size.width as i32 - pos.x - outer.width as i32 - gap;
    let cap = (left.max(right).max(280) as f64) / scale;
    (want.min(cap).max(280.0), ph)
}

fn map_end_x(panel: &tauri::WebviewWindow, map_outer_width: u32) -> Option<i32> {
    let panel_pos = panel.outer_position().ok()?;
    let panel_size = panel.outer_size().ok()?;
    let monitor = panel
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| panel.primary_monitor().ok().flatten())?;
    let work = monitor.work_area();
    let gap = 4i32;
    let left_x = panel_pos.x - map_outer_width as i32 - gap;
    let right_x = panel_pos.x + panel_size.width as i32 + gap;
    let work_left = work.position.x;
    let work_right = work.position.x + work.size.width as i32;
    if left_x >= work_left {
        Some(left_x)
    } else if right_x + map_outer_width as i32 <= work_right {
        Some(right_x)
    } else {
        Some(work_left)
    }
}

fn place_map_next_to_panel(app: &AppHandle, panel: &tauri::WebviewWindow, glide: bool) {
    let Some(map) = app.get_webview_window("work-map") else {
        return;
    };
    let (end_w, end_h) = map_inner_from_panel(panel);
    let (start_w, start_h) = panel_inner_logical(panel);
    let Ok(panel_pos) = panel.outer_position() else {
        return;
    };
    let scale = panel.scale_factor().unwrap_or(1.0);
    let end_outer_w = (end_w * scale).round().max(1.0) as u32;
    let Some(end_x) = map_end_x(panel, end_outer_w) else {
        return;
    };
    let start_x = panel_pos.x;
    let y = panel_pos.y;
    if !glide {
        let _ = map.set_size(Size::Logical(LogicalSize::new(end_w, end_h)));
        let _ = map.set_position(PhysicalPosition::new(end_x, y));
        return;
    }
    let _ = map.set_size(Size::Logical(LogicalSize::new(start_w, start_h)));
    let _ = map.set_position(PhysicalPosition::new(start_x, y));
    let moving = map.clone();
    thread::spawn(move || {
        let steps = 12u32;
        for i in 1..=steps {
            thread::sleep(Duration::from_millis(16));
            let t = i as f64 / f64::from(steps);
            let w = start_w + (end_w - start_w) * t;
            let x = start_x + ((end_x - start_x) as f64 * t).round() as i32;
            let _ = moving.set_size(Size::Logical(LogicalSize::new(w, end_h)));
            let _ = moving.set_position(PhysicalPosition::new(x, y));
        }
        let _ = moving.set_size(Size::Logical(LogicalSize::new(end_w, end_h)));
        let _ = moving.set_position(PhysicalPosition::new(end_x, y));
    });
}

/// 업그레이드 안내 창을 열려 있는 런처 옆에 윗변을 맞춰 둔다. 왼쪽을 먼저 보고, 좁으면 오른쪽이다.
fn place_update_next_to_panel(app: &AppHandle) {
    let (Some(notes), Some(panel)) = (app.get_webview_window("update-notes"), app.get_webview_window("main")) else {
        return;
    };
    if !panel_is_open(&panel) {
        return;
    }
    let (Ok(size), Ok(panel_pos)) = (notes.outer_size(), panel.outer_position()) else {
        return;
    };
    if let Some(x) = map_end_x(&panel, size.width) {
        let _ = notes.set_position(PhysicalPosition::new(x, panel_pos.y));
    }
}

fn place_memo_next_to_panel(app: &AppHandle, panel: &tauri::WebviewWindow) {
    let Some(pad) = app.get_webview_window("memo-pad") else {
        return;
    };
    let (end_w, end_h) = read_saved_memo_size(app).unwrap_or_else(|| map_inner_from_panel(panel));
    let (start_w, start_h) = panel_inner_logical(panel);
    let Ok(panel_pos) = panel.outer_position() else {
        return;
    };
    let scale = panel.scale_factor().unwrap_or(1.0);
    let end_outer_w = (end_w * scale).round().max(1.0) as u32;
    let Some(end_x) = map_end_x(panel, end_outer_w) else {
        return;
    };
    let start_x = panel_pos.x;
    let y = panel_pos.y;
    let _ = pad.set_size(Size::Logical(LogicalSize::new(start_w, start_h)));
    let _ = pad.set_position(PhysicalPosition::new(start_x, y));
    let moving = pad.clone();
    thread::spawn(move || {
        let steps = 12u32;
        for i in 1..=steps {
            thread::sleep(Duration::from_millis(16));
            let t = i as f64 / f64::from(steps);
            let w = start_w + (end_w - start_w) * t;
            let h = start_h + (end_h - start_h) * t;
            let x = start_x + ((end_x - start_x) as f64 * t).round() as i32;
            let _ = moving.set_size(Size::Logical(LogicalSize::new(w, h)));
            let _ = moving.set_position(PhysicalPosition::new(x, y));
        }
        let _ = moving.set_size(Size::Logical(LogicalSize::new(end_w, end_h)));
        let _ = moving.set_position(PhysicalPosition::new(end_x, y));
    });
}

fn position_panel(window: &tauri::WebviewWindow, mode: &str) {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());

    let Some(monitor) = monitor else {
        return;
    };

    let work = monitor.work_area();
    let size = window
        .outer_size()
        .unwrap_or(tauri::PhysicalSize::new(440, 650));
    let margin = 12i32;
    let (x, y) = if mode == "center" {
        (
            work.position.x + (work.size.width as i32 - size.width as i32) / 2,
            work.position.y + (work.size.height as i32 - size.height as i32) / 2,
        )
    } else {
        (
            work.position.x + work.size.width as i32 - size.width as i32 - margin,
            work.position.y + work.size.height as i32 - size.height as i32 - margin,
        )
    };
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let open = MenuItemBuilder::with_id("open", "AI런처 열기").build(app)?;
    let settings = MenuItemBuilder::with_id("settings", "설정").build(app)?;
    let quit = MenuItemBuilder::with_id("quit", "종료").build(app)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let menu = MenuBuilder::new(app)
        .items(&[&open, &sep, &settings, &quit])
        .build()?;

    let mut tray = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("AILauncher")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => reveal_panel(app),
            "settings" => {
                reveal_panel(app);
                let _ = app.emit("open-settings", ());
            }
            "quit" => {
                if let Some(window) = app.get_webview_window("main") {
                    persist_panel_size(app, &window);
                }
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }

    tray.build(app)?;
    Ok(())
}

fn setup_window(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let window = app
        .get_webview_window("main")
        .ok_or("main window is missing")?;
    let (width, height) = open_panel_size(app.handle(), &window);
    apply_panel_size(&window, width, height);
    place_main_panel(app.handle(), &window);
    let app_handle = app.handle().clone();
    window.on_window_event(move |event| {
        match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                hide_window(&app_handle);
            }
            WindowEvent::Focused(true) => {
                if let Some(panel) = app_handle.get_webview_window("main") {
                    if !panel.is_minimized().unwrap_or(false) {
                        place_main_panel(&app_handle, &panel);
                        hold_panel_above(&app_handle);
                        restore_panel_shade(&app_handle, &panel);
                    }
                }
            }
            WindowEvent::Moved(_) | WindowEvent::Resized(_) => place_update_next_to_panel(&app_handle),
            _ => {}
        }
    });
    #[cfg(windows)]
    {
        let _ = drop_target::install(&window, app.handle());
        drop_target::install_later(app.handle().clone());
    }
    show_without_key(&window);
    park_without_key(&window);
    Ok(())
}

fn wanted_auto_start(app: &tauri::App) -> bool {
    use tauri_plugin_store::StoreExt;

    let Ok(store) = app.store("settings.json") else {
        return true;
    };
    store
        .get("value")
        .and_then(|value| value.get("autoStart").and_then(|flag| flag.as_bool()))
        .unwrap_or(true)
}

fn installed_launcher_exe() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        for name in ["AILauncher", "EduLauncher"] {
            for file in ["AILauncher.exe", "edulauncher.exe"] {
                candidates.push(PathBuf::from(&local).join(name).join(file));
                candidates.push(PathBuf::from(&local).join("Programs").join(name).join(file));
            }
        }
    }
    let release = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("release");
    candidates.push(release.join("AILauncher.exe"));
    candidates.push(release.join("edulauncher.exe"));
    candidates.into_iter().find(|path| path.exists())
}

fn pack_association_exe() -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        return installed_launcher_exe();
    }
    std::env::current_exe()
        .ok()
        .filter(|path| path.exists())
        .or_else(installed_launcher_exe)
}

fn reg_set_default(key: &str, data: &str) {
    run_reg(&["add", key, "/ve", "/t", "REG_SZ", "/d", data, "/f"]);
}

fn register_edupack_association(exe: &std::path::Path) {
    let exe_quoted = format!("\"{}\"", exe.display());
    let open_command = format!("{exe_quoted} \"%1\"");
    let icon = format!("{exe_quoted},0");
    reg_set_default(r"HKCU\Software\Classes\.edupack", "EduLauncher.NoticePack");
    reg_set_default(
        r"HKCU\Software\Classes\EduLauncher.NoticePack",
        "EduLauncher Notice Pack",
    );
    reg_set_default(
        r"HKCU\Software\Classes\EduLauncher.NoticePack\DefaultIcon",
        &icon,
    );
    reg_set_default(
        r"HKCU\Software\Classes\EduLauncher.NoticePack\shell\open\command",
        &open_command,
    );
    #[cfg(windows)]
    unsafe {
        SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null());
    }
}

fn setup_edupack_association() {
    if let Some(exe) = pack_association_exe() {
        register_edupack_association(&exe);
    }
}

fn setup_send_to_link() {
    shortcut::retire_old_launcher_links();
    if let Some(exe) = pack_association_exe() {
        let _ = shortcut::write_send_to_link(&exe);
    }
}

fn enable_login_item(exe: &std::path::Path) {
    let value = format!("\"{}\"", exe.display());
    run_reg(&[
        "add",
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "/v",
        "AILauncher",
        "/t",
        "REG_SZ",
        "/d",
        &value,
        "/f",
    ]);
    run_reg(&[
        "delete",
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "/v",
        "EduLauncher",
        "/f",
    ]);
}

fn setup_autostart(app: &tauri::App) {
    use tauri_plugin_autostart::ManagerExt;

    run_reg(&[
        "delete",
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "/v",
        "EduLauncher",
        "/f",
    ]);
    if !wanted_auto_start(app) {
        let _ = app.autolaunch().disable();
        return;
    }

    // Never register the Vite-backed debug binary. That loads localhost:1420
    // after login and shows a connection error.
    if cfg!(debug_assertions) {
        if let Some(exe) = installed_launcher_exe() {
            enable_login_item(&exe);
        }
        return;
    }

    let _ = app.autolaunch().enable();
}

#[tauri::command]
async fn open_work_map_window(app: AppHandle, root_id: String) -> Result<(), String> {
    let id = safe_map_id(&root_id).ok_or_else(|| "그릴 업무를 열 수 없습니다.".to_string())?;
    if let Ok(mut slot) = app.state::<WorkMapFocus>().0.lock() {
        *slot = id.clone();
    }
    if let Some(existing) = app.get_webview_window("work-map") {
        let _ = existing.destroy();
    }
    let panel = app
        .get_webview_window("main")
        .ok_or_else(|| "패널을 열 수 없습니다.".to_string())?;
    let mode = app
        .state::<PanelState>()
        .position
        .lock()
        .map(|value| value.clone())
        .unwrap_or_else(|_| "bottom-right".to_string());
    position_panel(&panel, &mode);
    let _ = panel.unminimize();
    let _ = panel.show();
    let (start_w, start_h) = panel_inner_logical(&panel);
    let url = if cfg!(dev) {
        match &app.config().build.dev_url {
            Some(dev_url) => WebviewUrl::External(dev_url.clone()),
            None => WebviewUrl::App("index.html".into()),
        }
    } else {
        WebviewUrl::App("index.html".into())
    };
    WebviewWindowBuilder::new(&app, "work-map", url)
        .title("업무 그림")
        .inner_size(start_w, start_h)
        .min_inner_size(280.0, 400.0)
        .resizable(false)
        .closable(true)
        .visible(false)
        .skip_taskbar(true)
        .build()
        .map_err(|err| err.to_string())?;
    if let Some(created) = app.get_webview_window("work-map") {
        if let Ok(pos) = panel.outer_position() {
            let _ = created.set_position(pos);
        }
        let _ = created.set_size(Size::Logical(LogicalSize::new(start_w, start_h)));
        let _ = created.emit("work-map-root", &id);
        let _ = created.show();
    }
    place_map_next_to_panel(&app, &panel, true);
    Ok(())
}

#[tauri::command]
fn work_map_root_id(app: AppHandle) -> String {
    app.state::<WorkMapFocus>()
        .0
        .lock()
        .map(|value| value.clone())
        .unwrap_or_default()
}

/// 텍스트도구 창. 닫으면 창을 없애 넣었던 글이 남지 않는다.
#[tauri::command]
async fn open_text_tool_window(app: AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("text-tool") {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }
    let url = if cfg!(dev) {
        match &app.config().build.dev_url {
            Some(dev_url) => WebviewUrl::External(dev_url.clone()),
            None => WebviewUrl::App("index.html".into()),
        }
    } else {
        WebviewUrl::App("index.html".into())
    };
    WebviewWindowBuilder::new(&app, "text-tool", url)
        .title("텍스트도구")
        .inner_size(560.0, 720.0)
        .min_inner_size(420.0, 480.0)
        .resizable(true)
        .center()
        .build()
        .map_err(|err| err.to_string())?;
    Ok(())
}

#[tauri::command]
async fn probe_reference_site(address: String) -> Result<ref_site::SiteProbe, String> {
    tauri::async_runtime::spawn_blocking(move || ref_site::probe(&address))
        .await
        .map_err(|_| "확인하지 못했습니다.".to_string())?
}

#[tauri::command]
async fn search_reference_site(
    host: String,
    path: String,
    tool: String,
    query: String,
) -> Result<Vec<ref_site::SiteRow>, String> {
    tauri::async_runtime::spawn_blocking(move || ref_site::search(&host, &path, &tool, &query))
        .await
        .map_err(|_| "불러오지 못했습니다.".to_string())?
}

/// 검색란이 보이는 자리까지 한 번 내린다. 화면을 늦게 그리는 사이트가 있어 잠시 기다린다.
const RESULT_SCROLL: &str = "(()=>{let n=0;const t=setInterval(()=>{const b=document.querySelector('input[type=search],input[name=q],input[type=text]');if(b&&b.value&&b.getBoundingClientRect().top>innerHeight/4){b.scrollIntoView({block:'start'});clearInterval(t)}if(++n>20)clearInterval(t)},300)})()";

/// 결과 창을 런처 옆에 런처 높이로 놓는다.
fn place_results_next_to_panel(app: &AppHandle, results: &tauri::WebviewWindow) {
    let Some(panel) = app.get_webview_window("main") else {
        return;
    };
    if !panel_is_open(&panel) {
        return;
    }
    let width = map_inner_from_panel(&panel).0.clamp(420.0, 720.0);
    let height = panel_inner_logical(&panel).1.max(460.0);
    let _ = results.set_size(Size::Logical(LogicalSize::new(width, height)));
    let (Ok(size), Ok(panel_pos)) = (results.outer_size(), panel.outer_position()) else {
        return;
    };
    if let Some(x) = map_end_x(&panel, size.width) {
        let _ = results.set_position(PhysicalPosition::new(x, panel_pos.y));
    }
}

/// 입력 커서를 가져가지 않고 다른 창 위로만 올린다.
/// 창 라이브러리의 상태를 거치면 창이 다시 숨을 수 있어 Win32 로만 올린다.
fn raise_without_key(window: &tauri::WebviewWindow) {
    show_without_key(window);
    #[cfg(windows)]
    if let Some(hwnd) = panel_hwnd(window) {
        use windows::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        };
        for order in [HWND_TOPMOST, HWND_NOTOPMOST] {
            unsafe {
                let _ = SetWindowPos(hwnd, Some(order), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
            }
        }
    }
}

/// 참고 사이트의 검색 결과를 런처의 별도 창에서 연다. 이 창에는 앱 권한을 주지 않는다.
/// `auto` 는 누르지 않고 연 것이라 입력 커서를 런처에 둔다.
#[tauri::command]
async fn open_site_window(app: AppHandle, window: tauri::WebviewWindow, url: String, auto: bool) -> Result<(), String> {
    const FAIL: &str = "결과 창을 열지 못했습니다.";
    if window.label() != "main" || org_policy::reference_sites_blocked() || !ref_site::window_url_ok(&url) {
        return Err(FAIL.to_string());
    }
    let target: tauri::Url = url.parse().map_err(|_| FAIL.to_string())?;
    if let Some(existing) = app.get_webview_window("site-results") {
        existing.navigate(target).map_err(|_| FAIL.to_string())?;
        if auto {
            raise_without_key(&existing);
        } else {
            let _ = existing.unminimize();
            let _ = existing.show();
            let _ = existing.set_focus();
        }
        return Ok(());
    }
    let created = WebviewWindowBuilder::new(&app, "site-results", WebviewUrl::External(target))
        .title("참고 사이트 검색 결과")
        .inner_size(720.0, 720.0)
        .min_inner_size(420.0, 400.0)
        .resizable(true)
        .center()
        .focused(false)
        .on_navigation(|next| matches!(next.scheme(), "https" | "about" | "data" | "blob"))
        .on_page_load(|page, payload| {
            if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                let _ = page.eval(RESULT_SCROLL);
            }
        })
        .build()
        .map_err(|_| FAIL.to_string())?;
    place_results_next_to_panel(&app, &created);
    if auto {
        raise_without_key(&created);
    } else {
        let _ = created.set_focus();
    }
    Ok(())
}

#[tauri::command]
async fn release_history() -> Result<Vec<netutil::ReleaseNote>, String> {
    tauri::async_runtime::spawn_blocking(netutil::release_history)
        .await
        .map_err(|_| "버전 내역을 가져오지 못했습니다.".to_string())?
}

/// 업그레이드 안내 창. 시작할 때 뜨므로 쓰던 프로그램의 글자 입력을 가져가지 않는다.
#[tauri::command]
async fn open_update_window(app: AppHandle) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("update-notes") {
        let _ = existing.unminimize();
        let _ = existing.show();
        return Ok(());
    }
    let url = if cfg!(dev) {
        match &app.config().build.dev_url {
            Some(dev_url) => WebviewUrl::External(dev_url.clone()),
            None => WebviewUrl::App("index.html".into()),
        }
    } else {
        WebviewUrl::App("index.html".into())
    };
    WebviewWindowBuilder::new(&app, "update-notes", url)
        .title("AI런처 업그레이드 안내")
        .inner_size(520.0, 620.0)
        .min_inner_size(420.0, 460.0)
        .resizable(true)
        .center()
        .focused(false)
        .visible(false)
        .build()
        .map_err(|err| err.to_string())?;
    if let Some(created) = app.get_webview_window("update-notes") {
        if let Some(panel) = app.get_webview_window("main") {
            // 옆에 붙이려면 런처가 보여야 한다. 쓰던 프로그램의 글자 입력은 그대로 둔다.
            if !panel_is_open(&panel) {
                reveal_panel_quiet(&app);
            }
            let width = map_inner_from_panel(&panel).0.clamp(420.0, 520.0);
            let height = panel_inner_logical(&panel).1.max(460.0);
            let _ = created.set_size(Size::Logical(LogicalSize::new(width, height)));
            place_update_next_to_panel(&app);
        }
        show_without_key(&created);
    }
    Ok(())
}

#[tauri::command]
async fn open_memo_window(app: AppHandle) -> Result<(), String> {
    let draft = memo_draft_text(&app);
    if let Some(existing) = app.get_webview_window("memo-pad") {
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        let _ = existing.emit("memo-draft", &draft);
        emit_board(&app);
        return Ok(());
    }
    let panel = app
        .get_webview_window("main")
        .ok_or_else(|| "패널을 열 수 없습니다.".to_string())?;
    let mode = app
        .state::<PanelState>()
        .position
        .lock()
        .map(|value| value.clone())
        .unwrap_or_else(|_| "bottom-right".to_string());
    position_panel(&panel, &mode);
    let _ = panel.unminimize();
    let _ = panel.show();
    let (start_w, start_h) = panel_inner_logical(&panel);
    let url = if cfg!(dev) {
        match &app.config().build.dev_url {
            Some(dev_url) => WebviewUrl::External(dev_url.clone()),
            None => WebviewUrl::App("index.html".into()),
        }
    } else {
        WebviewUrl::App("index.html".into())
    };
    WebviewWindowBuilder::new(&app, "memo-pad", url)
        .title("메모")
        .inner_size(start_w, start_h)
        .min_inner_size(MEMO_MIN_W, MEMO_MIN_H)
        .max_inner_size(MEMO_MAX_W, MEMO_MAX_H)
        .resizable(true)
        .closable(true)
        .visible(false)
        .skip_taskbar(true)
        .build()
        .map_err(|err| err.to_string())?;
    if let Some(created) = app.get_webview_window("memo-pad") {
        if let Ok(pos) = panel.outer_position() {
            let _ = created.set_position(pos);
        }
        let _ = created.set_size(Size::Logical(LogicalSize::new(start_w, start_h)));
        let app_for_close = app.clone();
        let pad_for_close = created.clone();
        created.on_window_event(move |event| {
            if let WindowEvent::CloseRequested { .. } = event {
                persist_memo_size(&app_for_close, &pad_for_close);
            }
        });
        let _ = created.emit("memo-draft", &draft);
        let _ = created.show();
    }
    place_memo_next_to_panel(&app, &panel);
    if let Some(shown) = app.get_webview_window("memo-pad") {
        let _ = shown.set_focus();
        emit_board(&app);
    }
    Ok(())
}

#[tauri::command]
fn memo_draft(app: AppHandle) -> String {
    memo_draft_text(&app)
}

#[tauri::command]
fn set_memo_draft(app: AppHandle, text: String, source: String) {
    let clipped = clip_memo_text(&text);
    let state = app.state::<MemoDraft>();
    let changed = {
        let Ok(mut slot) = state.0.lock() else {
            return;
        };
        if *slot == clipped {
            false
        } else {
            *slot = clipped.clone();
            true
        }
    };
    if !changed {
        return;
    }
    remember_home_text(&app, &clipped);
    if source == "memo-pad" {
        let _ = app.emit_to("main", "memo-draft", &clipped);
    } else if let Some(pad) = app.get_webview_window("memo-pad") {
        let _ = pad.emit("memo-draft", &clipped);
    }
}


#[derive(Clone, Serialize)]
struct NoteChange {
    id: String,
    text: String,
}

#[tauri::command]
fn publish_memo_board(app: AppHandle, text: String, notes: Vec<BoardNote>, selected: String) {
    let notes = clip_board_notes(notes);
    let body = MemoBoardBody {
        text: clip_memo_text(&text),
        selected: chosen_note(&selected, &notes),
        notes,
    };
    if let Ok(mut slot) = app.state::<MemoDraft>().0.lock() {
        *slot = body.text.clone();
    }
    write_board(&app, body);
    emit_board(&app);
}

#[tauri::command]
fn memo_board(app: AppHandle) -> MemoBoardBody {
    read_board(&app)
}

#[tauri::command]
fn commit_memo_note(app: AppHandle, id: String, text: String) {
    if !note_id_ok(&id) {
        return;
    }
    let clipped = clip_memo_text(&text);
    if let Ok(mut guard) = app.state::<MemoPages>().0.lock() {
        if let Some(note) = guard.notes.iter_mut().find(|note| note.id == id) {
            note.text = clipped.clone();
        }
    }
    let drafts = app.state::<NoteDrafts>();
    if let Ok(mut guard) = drafts.0.lock() {
        if let Some(slot) = guard.get_mut(&id) {
            slot.text = clipped.clone();
        }
    }
    let _ = app.emit_to(
        "main",
        "memo-note-changed",
        NoteChange {
            id,
            text: clipped,
        },
    );
}

#[tauri::command]
fn request_memo_note(app: AppHandle) {
    let _ = app.emit_to("main", "memo-add-request", ());
}

#[tauri::command]
fn request_memo_remove(app: AppHandle, id: String) {
    if !note_id_ok(&id) {
        return;
    }
    let _ = app.emit_to("main", "memo-remove-request", &id);
}

fn note_label(raw: &str) -> Option<String> {
    if !note_id_ok(raw) {
        return None;
    }
    Some(format!("memo-n-{raw}"))
}

fn clip_note_size(width: f64, height: f64) -> (f64, f64) {
    (
        width.clamp(NOTE_MIN_W, NOTE_MAX_W),
        height.clamp(NOTE_MIN_H, NOTE_MAX_H),
    )
}

fn title_for_slot(slot: i32) -> String {
    let number = slot + 2;
    if (2..=5).contains(&number) {
        format!("메모 {number}")
    } else {
        "메모".to_string()
    }
}

fn clip_note_title(raw: &str, slot: i32) -> String {
    match raw.trim() {
        "메모 2" | "메모 3" | "메모 4" | "메모 5" => raw.trim().to_string(),
        _ => title_for_slot(slot),
    }
}

fn clamp_note_box(anchor: &tauri::WebviewWindow, x: f64, y: f64, width: f64, height: f64) -> (f64, f64, f64, f64) {
    let (mut width, mut height) = clip_note_size(width, height);
    let Some(monitor) = anchor
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| anchor.primary_monitor().ok().flatten())
    else {
        return (x, y, width, height);
    };
    let scale = anchor.scale_factor().unwrap_or(1.0).max(0.5);
    let work = monitor.work_area();
    let left = work.position.x as f64 / scale;
    let top = work.position.y as f64 / scale;
    let work_w = (work.size.width as f64 / scale).max(NOTE_MIN_W);
    let work_h = (work.size.height as f64 / scale).max(NOTE_MIN_H);
    width = width.min(work_w);
    height = height.min(work_h);
    let max_x = left + work_w - width;
    let max_y = top + work_h - height;
    let x = x.clamp(left, max_x.max(left));
    let y = y.clamp(top, max_y.max(top));
    (x, y, width, height)
}

fn fresh_note_place(panel: &tauri::WebviewWindow, width: f64, height: f64, slot: i32) -> (f64, f64, f64, f64) {
    let (width, height) = clip_note_size(width, height);
    let scale = panel.scale_factor().unwrap_or(1.0).max(0.5);
    let outer_w = (width * scale).round().max(1.0) as u32;
    let x_px = map_end_x(panel, outer_w).unwrap_or_else(|| panel.outer_position().map(|pos| pos.x).unwrap_or(0));
    let y_px = panel.outer_position().map(|pos| pos.y).unwrap_or(0) + slot.clamp(0, 3) * 36;
    clamp_note_box(panel, x_px as f64 / scale, y_px as f64 / scale, width, height)
}

fn remember_note(app: &AppHandle, id: &str, text: String, title: String) {
    let drafts = app.state::<NoteDrafts>();
    if let Ok(mut guard) = drafts.0.lock() {
        guard.insert(
            id.to_string(),
            NoteSlot { text, title },
        );
    };
}

#[derive(Serialize)]
struct NoteTextBody {
    text: String,
    title: String,
}

#[derive(Clone, Serialize)]
struct NotePlace {
    id: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[tauri::command]
fn memo_note_text(app: AppHandle, id: String) -> NoteTextBody {
    let drafts = app.state::<NoteDrafts>();
    let Ok(guard) = drafts.0.lock() else {
        return NoteTextBody {
            text: String::new(),
            title: "메모".to_string(),
        };
    };
    guard
        .get(&id)
        .map(|slot| NoteTextBody {
            text: slot.text.clone(),
            title: slot.title.clone(),
        })
        .unwrap_or_else(|| NoteTextBody {
            text: String::new(),
            title: "메모".to_string(),
        })
}

#[tauri::command]
async fn open_memo_note(
    app: AppHandle,
    id: String,
    text: String,
    title: String,
    x: Option<f64>,
    y: Option<f64>,
    width: f64,
    height: f64,
    slot: i32,
    large: Option<bool>,
) -> Result<(), String> {
    let Some(label) = note_label(&id) else {
        return Err("메모를 열 수 없습니다.".to_string());
    };
    let title = clip_note_title(&title, slot);
    let text = clip_memo_text(&text);
    remember_note(&app, &id, text, title.clone());
    let large = large.unwrap_or(false);
    let panel = app
        .get_webview_window("main")
        .ok_or_else(|| "패널을 열 수 없습니다.".to_string())?;
    // 크게 보기는 런처 창과 같은 크기로 연다.
    let (width, height) = if large {
        panel_inner_logical(&panel)
    } else {
        (width, height)
    };
    if let Some(existing) = app.get_webview_window(&label) {
        if large {
            let (w, h) = clip_note_size(width, height);
            let _ = existing.set_size(Size::Logical(LogicalSize::new(w, h)));
        }
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        notify_note_open(&app, &id, true);
        return Ok(());
    }
    let (x, y, width, height) = match (x, y) {
        (Some(x), Some(y)) if x.is_finite() && y.is_finite() => clamp_note_box(&panel, x, y, width, height),
        _ => fresh_note_place(&panel, width, height, slot),
    };
    let url = if cfg!(dev) {
        match &app.config().build.dev_url {
            Some(dev_url) => WebviewUrl::External(dev_url.clone()),
            None => WebviewUrl::App("index.html".into()),
        }
    } else {
        WebviewUrl::App("index.html".into())
    };
    WebviewWindowBuilder::new(&app, &label, url)
        .title(&title)
        .inner_size(width, height)
        .min_inner_size(NOTE_MIN_W, NOTE_MIN_H)
        .max_inner_size(NOTE_MAX_W, NOTE_MAX_H)
        .resizable(true)
        .closable(true)
        .visible(false)
        .skip_taskbar(true)
        .build()
        .map_err(|err| err.to_string())?;
    if let Some(created) = app.get_webview_window(&label) {
        let scale = panel.scale_factor().unwrap_or(1.0).max(0.5);
        let _ = created.set_size(Size::Logical(LogicalSize::new(width, height)));
        let _ = created.set_position(PhysicalPosition::new(
            (x * scale).round() as i32,
            (y * scale).round() as i32,
        ));
        let app_for_close = app.clone();
        let id_for_close = id.clone();
        created.on_window_event(move |event| {
            if let WindowEvent::Destroyed = event {
                notify_note_open(&app_for_close, &id_for_close, false);
            }
        });
        let _ = created.show();
        let _ = created.set_focus();
        notify_note_open(&app, &id, true);
    }
    Ok(())
}

#[derive(Clone, Serialize)]
struct NoteOpenState {
    id: String,
    open: bool,
}

fn notify_note_open(app: &AppHandle, id: &str, open: bool) {
    let _ = app.emit_to(
        "main",
        "memo-note-open",
        NoteOpenState {
            id: id.to_string(),
            open,
        },
    );
}

#[tauri::command]
fn place_memo_note(app: AppHandle, id: String, x: f64, y: f64, width: f64, height: f64) {
    let Some(label) = note_label(&id) else {
        return;
    };
    if !x.is_finite() || !y.is_finite() || !width.is_finite() || !height.is_finite() {
        return;
    }
    let anchor = app
        .get_webview_window("main")
        .or_else(|| app.get_webview_window(&label));
    let (x, y, width, height) = if let Some(anchor) = anchor {
        clamp_note_box(&anchor, x, y, width, height)
    } else {
        let (width, height) = clip_note_size(width, height);
        (x, y, width, height)
    };
    let _ = app.emit_to(
        "main",
        "memo-note-placed",
        NotePlace {
            id,
            x,
            y,
            width,
            height,
        },
    );
}

#[tauri::command]
fn dismiss_memo_note(app: AppHandle, id: String) {
    let Some(label) = note_label(&id) else {
        return;
    };
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.destroy();
    }
    let drafts = app.state::<NoteDrafts>();
    if let Ok(mut guard) = drafts.0.lock() {
        guard.remove(&id);
    };
    notify_note_open(&app, &id, false);
}

#[tauri::command]
fn set_memo_window_size(app: AppHandle, width: f64, height: f64) {
    save_memo_size(&app, width, height);
}

#[tauri::command]
fn reveal_topic(app: AppHandle, topic_id: String) -> Result<(), String> {
    let id = safe_map_id(&topic_id).ok_or_else(|| "항목을 열 수 없습니다.".to_string())?;
    if let Some(window) = app.get_webview_window("main") {
        let position = app
            .state::<PanelState>()
            .position
            .lock()
            .map(|value| value.clone())
            .unwrap_or_else(|_| "bottom-right".to_string());
        position_panel(&window, &position);
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        let _ = window.emit("open-topic", id);
        #[cfg(windows)]
        {
            let _ = drop_target::install(&window, &app);
        }
    }
    Ok(())
}

#[tauri::command]
fn hide_panel(app: AppHandle) {
    hide_window(&app);
}

#[tauri::command]
fn show_panel(app: AppHandle) {
    reveal_panel(&app);
}

#[tauri::command]
fn show_panel_quiet(app: AppHandle) {
    reveal_panel_quiet(&app);
}

#[tauri::command]
fn toggle_panel(app: AppHandle) {
    toggle_window(&app);
}

const LAUNCHER_PLACES: &[&str] = &["bottom-right", "center"];

const SHORTCUT_DENY: &[&str] = &[
    "ALT+F4",
    "ALT+TAB",
    "ALT+ESC",
    "CTRL+ESC",
    "CTRL+SHIFT+ESC",
    "CTRL+ALT+DEL",
    "CTRL+ALT+DELETE",
    "WIN+L",
    "WIN+D",
    "WIN+E",
    "WIN+R",
    "WIN+TAB",
    "CTRL+A",
    "CTRL+C",
    "CTRL+S",
    "CTRL+V",
    "CTRL+X",
    "CTRL+Z",
];

fn shortcut_piece(raw: &str) -> Option<&'static str> {
    let key = raw.trim().to_ascii_lowercase();
    match key.as_str() {
        "ctrl" | "control" => Some("Ctrl"),
        "alt" => Some("Alt"),
        "shift" => Some("Shift"),
        "win" | "super" | "meta" | "windows" => Some("Super"),
        _ => None,
    }
}

fn shortcut_key(raw: &str) -> Option<String> {
    let key = raw.trim();
    if key.len() == 1 {
        let ch = key.chars().next()?;
        if ch.is_ascii_alphanumeric() {
            return Some(ch.to_ascii_uppercase().to_string());
        }
        return None;
    }
    let upper = key.to_ascii_uppercase();
    let number = upper.strip_prefix('F')?.parse::<u8>().ok()?;
    if (1..=12).contains(&number) {
        Some(upper)
    } else {
        None
    }
}

pub(crate) fn shortcut_chord(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 40 || trimmed.chars().any(|ch| ch.is_control()) {
        return Err("이 단축키는 쓸 수 없습니다. 수정키와 일반 키를 다시 지정하세요.");
    }
    let bits: Vec<&str> = trimmed.split('+').map(str::trim).filter(|part| !part.is_empty()).collect();
    if bits.len() < 2 {
        return Err("이 단축키는 쓸 수 없습니다. 수정키와 일반 키를 다시 지정하세요.");
    }
    let key = shortcut_key(bits[bits.len() - 1]).ok_or("이 단축키는 쓸 수 없습니다. 수정키와 일반 키를 다시 지정하세요.")?;
    let mut mods = Vec::new();
    for part in &bits[..bits.len() - 1] {
        let name = shortcut_piece(part).ok_or("이 단축키는 쓸 수 없습니다. 수정키와 일반 키를 다시 지정하세요.")?;
        if mods.contains(&name) {
            return Err("이 단축키는 쓸 수 없습니다. 수정키와 일반 키를 다시 지정하세요.");
        }
        mods.push(name);
    }
    let mut ordered = Vec::new();
    for name in ["Ctrl", "Alt", "Shift", "Super"] {
        if mods.contains(&name) {
            ordered.push(name);
        }
    }
    let mut code_parts = Vec::new();
    for name in &ordered {
        code_parts.push(if *name == "Super" {
            "WIN".to_string()
        } else {
            name.to_ascii_uppercase()
        });
    }
    code_parts.push(key.clone());
    let code = code_parts.join("+");
    if SHORTCUT_DENY.iter().any(|item| *item == code) {
        return Err("이 단축키는 쓸 수 없습니다. 수정키와 일반 키를 다시 지정하세요.");
    }
    ordered.push(key.as_str());
    Ok(ordered.join("+"))
}

#[tauri::command]
fn set_launcher_position(
    app: AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<PanelState>,
    position: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 바꿀 수 없습니다.".into());
    }
    let place = position.trim();
    if !LAUNCHER_PLACES.contains(&place) {
        return Err("이 위치는 쓸 수 없습니다.".into());
    }
    if let Ok(mut current) = state.position.lock() {
        *current = place.to_string();
    }
    if let Some(panel) = app.get_webview_window("main") {
        position_panel(&panel, place);
        place_map_next_to_panel(&app, &panel, false);
    }
    Ok(())
}

const PANEL_SHADE_FLOOR: f64 = 0.6;

fn panel_shade_held(raw: f64) -> f64 {
    if !raw.is_finite() {
        return 1.0;
    }
    raw.clamp(PANEL_SHADE_FLOOR, 1.0)
}

fn panel_shade_byte(raw: f64) -> u8 {
    let held = panel_shade_held(raw);
    let byte = (held * 255.0).round();
    if !byte.is_finite() {
        return 255;
    }
    byte.clamp(153.0, 255.0) as u8
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PanelFace {
    above: bool,
    shade: f64,
}

fn restore_panel_shade(app: &AppHandle, window: &tauri::WebviewWindow) {
    let shade = app
        .state::<PanelState>()
        .shade
        .lock()
        .map(|value| *value)
        .unwrap_or(1.0);
    if panel_shade_byte(shade) == 255 {
        return;
    }
    let _ = paint_panel_shade(window, shade);
}

#[cfg(windows)]
fn panel_hwnd(window: &tauri::WebviewWindow) -> Option<windows::Win32::Foundation::HWND> {
    use std::ffi::c_void;

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;

    let handle = window.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(raw) => Some(HWND(raw.hwnd.get() as *mut c_void)),
        _ => None,
    }
}

fn paint_panel_shade(window: &tauri::WebviewWindow, shade: f64) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::COLORREF;
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos,
            GWL_EXSTYLE, LWA_ALPHA, SET_WINDOW_POS_FLAGS, SWP_FRAMECHANGED, SWP_NOACTIVATE,
            SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_LAYERED,
        };

        let hwnd = panel_hwnd(window).ok_or("이 창을 찾지 못했습니다.")?;
        let byte = panel_shade_byte(shade);
        unsafe {
            let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let layer = WS_EX_LAYERED.0 as isize;
            let next = if byte == 255 {
                current & !layer
            } else {
                current | layer
            };
            if next != current {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
            }
            if byte != 255 {
                SetLayeredWindowAttributes(hwnd, COLORREF(0), byte, LWA_ALPHA)
                    .map_err(|_| "패널 진하기를 바꾸지 못했습니다.".to_string())?;
            }
            if next != current || byte != 255 {
                let flags = SET_WINDOW_POS_FLAGS(
                    SWP_NOMOVE.0 | SWP_NOSIZE.0 | SWP_NOZORDER.0 | SWP_NOACTIVATE.0 | SWP_FRAMECHANGED.0,
                );
                SetWindowPos(hwnd, None, 0, 0, 0, 0, flags)
                    .map_err(|_| "패널 진하기를 바꾸지 못했습니다.".to_string())?;
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (window, shade);
        Err("이 PC에서만 바꿉니다.".into())
    }
}

#[tauri::command]
fn read_panel_face(window: tauri::WebviewWindow, state: tauri::State<PanelState>) -> Result<PanelFace, String> {
    if window.label() != "main" {
        return Err("이 창에서는 볼 수 없습니다.".into());
    }
    let above = state.above.lock().map(|value| *value).unwrap_or(false);
    let shade = state.shade.lock().map(|value| *value).unwrap_or(1.0);
    Ok(PanelFace {
        above,
        shade: panel_shade_held(shade),
    })
}

#[tauri::command]
fn place_panel_above(
    window: tauri::WebviewWindow,
    state: tauri::State<PanelState>,
    book: tauri::State<window_pin::PinBook>,
    above: bool,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 바꿀 수 없습니다.".into());
    }
    let previous = state.above.lock().map(|value| *value).unwrap_or(false);
    let held = book.holding();
    window
        .set_always_on_top(above || held)
        .map_err(|_| "이 창을 앞에 두지 못했습니다.".to_string())?;
    if let Ok(mut slot) = state.above.lock() {
        *slot = above;
    } else {
        let _ = window.set_always_on_top(previous || held);
        return Err("이 창을 앞에 두지 못했습니다.".into());
    }
    Ok(())
}

/// 고른 창을 앞에 보인 동안 패널을 그 창 바로 뒤에 둔다. 설정값은 바꾸지 않는다.
pub(crate) fn yield_panel_behind(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.set_always_on_top(false);
    #[cfg(windows)]
    window_pin::keep_plain_in_front(window_pin::yielded_raw());
}

/// 다른 창을 고정한 동안에는 패널이 그 창에 가리지 않게 항상 위로 둔다. 설정값은 바꾸지 않는다.
pub(crate) fn hold_panel_above(app: &AppHandle) {
    if window_pin::panel_is_yielding() {
        if window_pin::yield_is_fresh() {
            yield_panel_behind(app);
            return;
        }
        window_pin::end_yield();
    }
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let wanted = app
        .state::<PanelState>()
        .above
        .lock()
        .map(|value| *value)
        .unwrap_or(false);
    let holding = app.state::<window_pin::PinBook>().holding();
    let _ = window.set_always_on_top(wanted || holding);
    #[cfg(windows)]
    if holding {
        if let Some(hwnd) = panel_hwnd(&window) {
            window_pin::raise(hwnd.0 as isize);
        }
    }
}

#[tauri::command]
fn place_panel_shade(window: tauri::WebviewWindow, state: tauri::State<PanelState>, shade: f64) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 바꿀 수 없습니다.".into());
    }
    let held = panel_shade_held(shade);
    let previous = state.shade.lock().map(|value| *value).unwrap_or(1.0);
    if let Err(error) = paint_panel_shade(&window, held) {
        let _ = paint_panel_shade(&window, previous);
        return Err(error);
    }
    if let Ok(mut slot) = state.shade.lock() {
        *slot = held;
        Ok(())
    } else {
        let _ = paint_panel_shade(&window, previous);
        Err("패널 진하기를 바꾸지 못했습니다.".into())
    }
}

#[tauri::command]
fn register_shortcut(app: AppHandle, window: tauri::WebviewWindow, shortcut: String) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 바꿀 수 없습니다.".into());
    }
    let chord = shortcut_chord(&shortcut)?;
    let manager = app.global_shortcut();
    manager.unregister_all().map_err(|_| "단축키를 등록하지 못했습니다.".to_string())?;
    manager
        .register(chord.as_str())
        .map_err(|_| "단축키를 등록하지 못했습니다.".to_string())
}

fn launch_ok() -> LaunchResult {
    LaunchResult { ok: true, error: None }
}

fn launch_err(code: &str) -> LaunchResult {
    LaunchResult {
        ok: false,
        error: Some(code.to_string()),
    }
}

fn main_window(window: &tauri::WebviewWindow) -> bool {
    window.label() == "main"
}

#[cfg(windows)]
unsafe extern "system" fn take_font_name(
    face: *const windows::Win32::Graphics::Gdi::LOGFONTW,
    _metric: *const windows::Win32::Graphics::Gdi::TEXTMETRICW,
    _kind: u32,
    param: windows::Win32::Foundation::LPARAM,
) -> i32 {
    if face.is_null() {
        return 0;
    }
    let Some(list) = (param.0 as *mut Vec<String>).as_mut() else {
        return 0;
    };
    if list.len() >= 160 {
        return 0;
    }
    let raw = unsafe { (*face).lfFaceName };
    let end = raw.iter().position(|unit| *unit == 0).unwrap_or(raw.len());
    let name = String::from_utf16_lossy(&raw[..end]);
    let name = name.trim();
    if name.is_empty() || name.starts_with('@') || name.chars().count() > 31 {
        return 1;
    }
    if name.chars().any(|ch| ch.is_control() || "\\\"/:*?<>|;{}".contains(ch)) {
        return 1;
    }
    if !list.iter().any(|item| item == name) {
        list.push(name.to_string());
    }
    1
}

#[tauri::command]
fn installed_font_names(window: tauri::WebviewWindow) -> Result<Vec<String>, String> {
    if !main_window(&window) {
        return Err("이 창에서는 글꼴을 보지 않습니다.".to_string());
    }
    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::LPARAM;
        use windows::Win32::Graphics::Gdi::{
            EnumFontFamiliesExW, GetDC, ReleaseDC, DEFAULT_CHARSET, LOGFONTW,
        };
        unsafe {
            let dc = GetDC(None);
            if dc.is_invalid() {
                return Err("이 PC의 글꼴을 보지 못했습니다.".to_string());
            }
            let mut names = Vec::<String>::new();
            let mut query = LOGFONTW::default();
            query.lfCharSet = DEFAULT_CHARSET;
            let _ = EnumFontFamiliesExW(
                dc,
                &query,
                Some(take_font_name),
                LPARAM(&mut names as *mut Vec<String> as isize),
                0,
            );
            let _ = ReleaseDC(None, dc);
            names.sort();
            Ok(names)
        }
    }
}

pub(crate) struct StoredTool {
    kind: String,
    target: String,
    enabled: bool,
}

pub(crate) fn stored_tool(app: &AppHandle, id: &str) -> Result<StoredTool, &'static str> {
    use tauri_plugin_store::StoreExt;

    let id = id.trim();
    if id.is_empty() || id.len() > 80 {
        return Err("missing");
    }
    let store = app.store("tools.json").map_err(|_| "missing")?;
    let _ = store.reload();
    let items = store.get("items").ok_or("missing")?;
    let list = items.as_array().ok_or("missing")?;
    for item in list {
        if item.get("id").and_then(|value| value.as_str()) != Some(id) {
            continue;
        }
        let kind = item.get("type").and_then(|value| value.as_str()).unwrap_or("").to_string();
        let target = item.get("target").and_then(|value| value.as_str()).unwrap_or("").to_string();
        let enabled = item.get("enabled").and_then(|value| value.as_bool()).unwrap_or(true);
        return Ok(StoredTool { kind, target, enabled });
    }
    Err("missing")
}

fn open_dir(target: &str) -> LaunchResult {
    let path = match path_grant::file_target(target) {
        Ok(path) => path,
        Err(code) => return launch_err(code),
    };
    if !path.is_dir() {
        return launch_err("missing");
    }
    #[cfg(windows)]
    {
        let explorer = PathBuf::from(r"C:\Windows\explorer.exe");
        if !explorer.is_file() {
            return launch_err("failed");
        }
        return match std::process::Command::new(explorer).arg(&path).spawn() {
            Ok(_) => launch_ok(),
            Err(_) => launch_err("failed"),
        };
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        launch_err("unsupported")
    }
}

fn open_file(app: &AppHandle, target: &str) -> LaunchResult {
    let path = match path_grant::file_target(target) {
        Ok(path) => path,
        Err(code) => return launch_err(code),
    };
    if !path.is_file() {
        return launch_err("missing");
    }
    match app.opener().open_path(path.as_os_str().to_string_lossy().as_ref(), None::<&str>) {
        Ok(_) => {
            open_scan::after_open(app, &path);
            launch_ok()
        }
        Err(_) => launch_err("failed"),
    }
}

fn open_web(app: &AppHandle, target: &str) -> LaunchResult {
    let url = match path_grant::web_target(target) {
        Ok(url) => url,
        Err(code) => return launch_err(code),
    };
    match app.opener().open_url(url, None::<&str>) {
        Ok(_) => launch_ok(),
        Err(_) => launch_err("failed"),
    }
}

fn run_app(app: &AppHandle, target: &str) -> LaunchResult {
    let path = match path_grant::file_target(target) {
        Ok(path) => path,
        Err(code) => return launch_err(code),
    };
    if !path.is_file() {
        return launch_err("missing");
    }
    if shortcut::is_shortcut(&path) {
        return open_file(app, target);
    }
    match std::process::Command::new(&path).spawn() {
        Ok(_) => launch_ok(),
        Err(err) => {
            if err.raw_os_error() == Some(740) {
                open_file(app, target)
            } else {
                launch_err("failed")
            }
        }
    }
}

fn kind_is_present(kind: &str, path: &Path) -> bool {
    match kind {
        "file" | "app" => path.is_file(),
        "folder" => path.is_dir(),
        _ => true,
    }
}

#[cfg(windows)]
fn fixed_disk(path: &Path) -> bool {
    let text = path.to_string_lossy();
    let mut letters = text.chars();
    let Some(letter) = letters.next() else {
        return false;
    };
    if !letter.is_ascii_alphabetic() || letters.next() != Some(':') {
        return false;
    }
    let root: Vec<u16> = format!("{letter}:\\")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    const DRIVE_FIXED: u32 = 3;
    unsafe { GetDriveTypeW(root.as_ptr()) == DRIVE_FIXED }
}

fn clip_saved_name(raw: &str) -> String {
    let cleaned: String = raw.chars().filter(|ch| !ch.is_control()).take(40).collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "항목".to_string()
    } else {
        trimmed.to_string()
    }
}

#[derive(Serialize)]
struct GoneName {
    id: String,
    name: String,
}

#[tauri::command]
fn gone_saved_names(app: AppHandle, window: tauri::WebviewWindow) -> Vec<GoneName> {
    if !main_window(&window) {
        return Vec::new();
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        return Vec::new();
    }
    #[cfg(windows)]
    {
        use tauri_plugin_store::StoreExt;

        let Ok(store) = app.store("tools.json") else {
            return Vec::new();
        };
        let _ = store.reload();
        let Some(list) = store.get("items").and_then(|value| value.as_array().cloned()) else {
            return Vec::new();
        };
        let mut gone = Vec::new();
        for item in list {
            if gone.len() >= 16 {
                break;
            }
            let Some(id) = item.get("id").and_then(|value| value.as_str()) else {
                continue;
            };
            if id.is_empty() || id.len() > 80 || id.chars().any(|ch| ch.is_control()) {
                continue;
            }
            if item.get("enabled").and_then(|value| value.as_bool()) == Some(false) {
                continue;
            }
            let kind = item.get("type").and_then(|value| value.as_str()).unwrap_or("");
            if kind != "file" && kind != "folder" && kind != "app" {
                continue;
            }
            let target = item.get("target").and_then(|value| value.as_str()).unwrap_or("");
            let name = clip_saved_name(item.get("name").and_then(|value| value.as_str()).unwrap_or(""));
            let path = match path_grant::file_target(target) {
                Ok(path) => path,
                Err("missing") => continue,
                Err(_) => {
                    gone.push(GoneName {
                        id: id.to_string(),
                        name,
                    });
                    continue;
                }
            };
            if !fixed_disk(&path) || kind_is_present(kind, &path) {
                continue;
            }
            gone.push(GoneName {
                id: id.to_string(),
                name,
            });
        }
        gone
    }
}

fn run_saved(app: &AppHandle, kind: &str, target: &str) -> LaunchResult {
    match kind {
        "url" => open_web(app, target),
        "file" => open_file(app, target),
        "folder" => open_dir(target),
        "app" => run_app(app, target),
        _ => launch_err("unsupported"),
    }
}

#[tauri::command]
fn launch_tool(app: AppHandle, window: tauri::WebviewWindow, id: String) -> LaunchResult {
    if !main_window(&window) {
        return launch_err("denied");
    }
    let tool = match stored_tool(&app, &id) {
        Ok(tool) => tool,
        Err(code) => return launch_err(code),
    };
    if !tool.enabled {
        return launch_err("disabled");
    }
    run_saved(&app, &tool.kind, &tool.target)
}

#[tauri::command]
fn launch_result(app: AppHandle, window: tauri::WebviewWindow, id: String) -> LaunchResult {
    if !main_window(&window) {
        return launch_err("denied");
    }
    let book = app.state::<path_grant::GrantBook>();
    let held = match path_grant::view_launch(&book, &id) {
        Ok(held) => held,
        Err(code) => return launch_err(code),
    };
    let target = held.path.to_string_lossy().into_owned();
    let result = match held.kind.as_str() {
        "url" => open_web(&app, &target),
        "file" => open_file(&app, &target),
        "folder" => open_dir(&target),
        _ => launch_err("denied"),
    };
    if result.ok && held.once {
        path_grant::spend(&book, &id);
    }
    result
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn LockWorkStation() -> i32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetDriveTypeW(root: *const u16) -> u32;
}

#[tauri::command]
fn sync_launcher_tree(app: AppHandle, window: tauri::WebviewWindow, enabled: bool, targets: Vec<String>) -> Result<(), String> {
    if !main_window(&window) {
        return Err("이 창에서는 바꿀 수 없습니다.".into());
    }
    #[cfg(windows)]
    {
        if pane_tree::release_pending() {
            for target in targets.iter().take(200) {
                let _ = folder_pin::release_save_place(target);
            }
            let _ = pane_tree::mark_released();
        }
        if !enabled {
            return pane_tree::apply(false, &[], std::path::Path::new("ailauncher_pane.dll"), None).map_err(|message| message.to_string());
        }
        let dll = pane_dll(&app, "ailauncher_pane.dll")?;
        // 개발 실행처럼 32비트 DLL이 없으면 64비트 항목만 둔다.
        let dll32 = pane_dll(&app, "ailauncher_pane32.dll").ok();
        return pane_tree::apply(true, &targets, &dll, dll32.as_deref()).map_err(|message| message.to_string());
    }
    #[cfg(not(windows))]
    {
        let _ = (app, enabled, targets);
        Err("이 PC에서는 탐색기 항목을 두지 않습니다.".into())
    }
}

#[cfg(windows)]
fn pane_dll(app: &AppHandle, name: &str) -> Result<std::path::PathBuf, String> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join(name);
            if beside.is_file() {
                return Ok(beside);
            }
        }
    }
    let root = app.path().resource_dir().map_err(|_| "탐색기 항목을 준비하지 못했습니다.".to_string())?;
    let bundled = root.join(name);
    if bundled.is_file() {
        return Ok(bundled);
    }
    Err("탐색기 항목을 준비하지 못했습니다.".into())
}

#[tauri::command]
fn open_folder_with_explorer(app: AppHandle, window: tauri::WebviewWindow, id: String) -> LaunchResult {
    if !main_window(&window) {
        return launch_err("denied");
    }
    let book = app.state::<path_grant::GrantBook>();
    match path_grant::view_launch(&book, &id) {
        Ok(held) => {
            if held.kind != "place" && held.kind != "folder" {
                return launch_err("denied");
            }
            let result = open_dir(&held.path.to_string_lossy());
            if result.ok && held.once {
                path_grant::spend(&book, &id);
            }
            result
        }
        Err("denied") => launch_err("denied"),
        Err(_) => match stored_tool(&app, &id) {
            Ok(tool) if !tool.enabled => launch_err("disabled"),
            Ok(tool) if tool.kind == "folder" => open_dir(&tool.target),
            Ok(_) => launch_err("denied"),
            Err(code) => launch_err(code),
        },
    }
}

#[derive(Serialize)]
struct SnipCard {
    id: String,
    name: String,
}

#[cfg(windows)]
fn watch_snip(app: AppHandle) {
    let before = snip_clip::clipboard_sequence();
    let ticket = snip_clip::next_ticket();
    thread::spawn(move || {
        for _ in 0..120 {
            if !snip_clip::ticket_is(ticket) {
                return;
            }
            thread::sleep(Duration::from_millis(400));
            if snip_clip::clipboard_sequence() == before {
                continue;
            }
            let Some(png) = snip_clip::clipboard_png() else {
                continue;
            };
            if let Some(card) = store_snip(&app, &png) {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                let _ = app.emit_to("main", "snip-picture", &card);
            }
            return;
        }
    });
}

#[cfg(windows)]
fn store_snip(app: &AppHandle, png: &[u8]) -> Option<SnipCard> {
    if !snip_clip::is_png(png) || png.len() > 8 * 1024 * 1024 {
        return None;
    }
    let dir = app.path().app_data_dir().ok()?;
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("snip-capture.png");
    std::fs::write(&path, png).ok()?;
    let book = app.state::<path_grant::GrantBook>();
    let id = book
        .issue(
            path_grant::GrantUse::Read,
            &path,
            "화면캡처.png",
            "png",
            path_grant::GrantOrigin::Drop,
        )
        .ok()?;
    Some(SnipCard {
        id: path_grant::id_text(id),
        name: "화면캡처.png".into(),
    })
}

#[tauri::command]
fn run_shortcut_action(window: tauri::WebviewWindow, app: AppHandle, action_id: String) -> Result<(), String> {
    if !main_window(&window) {
        return Err("실행할 수 없습니다.".into());
    }
    let id = action_id.trim();
    if id.len() > 40 || !id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
        return Err("실행할 수 없습니다.".into());
    }
    #[cfg(windows)]
    {
        match id {
            "explorer" => {
                let explorer = PathBuf::from(r"C:\Windows\explorer.exe");
                if !explorer.is_file() {
                    return Err("탐색기를 열 수 없습니다.".into());
                }
                std::process::Command::new(explorer)
                    .spawn()
                    .map_err(|err| err.to_string())?;
                Ok(())
            }
            "taskmgr" => {
                let taskmgr = PathBuf::from(r"C:\Windows\System32\taskmgr.exe");
                if !taskmgr.is_file() {
                    return Err("작업 관리자를 열 수 없습니다.".into());
                }
                std::process::Command::new(taskmgr)
                    .spawn()
                    .map_err(|err| err.to_string())?;
                Ok(())
            }
            "snip" => {
                let snip = PathBuf::from(r"C:\Windows\System32\SnippingTool.exe");
                if snip.is_file() {
                    std::process::Command::new(snip)
                        .spawn()
                        .map_err(|err| err.to_string())?;
                    watch_snip(app);
                    return Ok(());
                }
                let explorer = PathBuf::from(r"C:\Windows\explorer.exe");
                if !explorer.is_file() {
                    return Err("화면 캡처를 열 수 없습니다.".into());
                }
                std::process::Command::new(explorer)
                    .arg("ms-screenclip:")
                    .spawn()
                    .map_err(|err| err.to_string())?;
                watch_snip(app);
                Ok(())
            }
            "settings" => {
                let explorer = PathBuf::from(r"C:\Windows\explorer.exe");
                if !explorer.is_file() {
                    return Err("설정을 열 수 없습니다.".into());
                }
                std::process::Command::new(explorer)
                    .arg("ms-settings:")
                    .spawn()
                    .map_err(|err| err.to_string())?;
                Ok(())
            }
            "lock" => {
                let ok = unsafe { LockWorkStation() };
                if ok == 0 {
                    return Err("화면을 잠그지 못했습니다.".into());
                }
                Ok(())
            }
            _ => Err("실행할 수 없습니다.".into()),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (id, app, window);
        Err("unsupported".into())
    }
}

fn windows_builtin_path(id: &str) -> Option<PathBuf> {
    let rel = match id {
        "calc" => r"System32\calc.exe",
        "notepad" => r"System32\notepad.exe",
        "paint" => r"System32\mspaint.exe",
        "command" => r"System32\cmd.exe",
        "powershell" => r"System32\WindowsPowerShell\v1.0\powershell.exe",
        "explorer" => "explorer.exe",
        "remote-desktop" => r"System32\mstsc.exe",
        "charmap" => r"System32\charmap.exe",
        "magnifier" => r"System32\magnify.exe",
        "onscreen-keyboard" => r"System32\osk.exe",
        "steps" => r"System32\psr.exe",
        "disk-cleanup" => r"System32\cleanmgr.exe",
        "resource-monitor" => r"System32\resmon.exe",
        _ => return None,
    };
    if rel.contains("..") || rel.contains('/') {
        return None;
    }
    Some(PathBuf::from(r"C:\Windows").join(rel))
}

const BASIC_APP_IDS: &[&str] = &[
    "calc",
    "notepad",
    "paint",
    "command",
    "powershell",
    "explorer",
    "remote-desktop",
    "charmap",
    "magnifier",
    "onscreen-keyboard",
    "steps",
    "disk-cleanup",
    "resource-monitor",
];

fn pc_panel_name(id: &str) -> Result<&'static str, &'static str> {
    let id = id.trim();
    if id.is_empty()
        || id.len() > 40
        || !id.chars().all(|ch| ch.is_ascii_lowercase() || ch == '-')
    {
        return Err("denied");
    }
    match id {
        "rename-pc" | "system-props" => Ok("SystemPropertiesComputerName.exe"),
        "display" => Ok("desk.cpl"),
        "sound" => Ok("mmsys.cpl"),
        "devices" => Ok("devmgmt.msc"),
        "net-links" => Ok("ncpa.cpl"),
        "clock" => Ok("timedate.cpl"),
        "programs" => Ok("appwiz.cpl"),
        "task-manager" => Ok("taskmgr.exe"),
        "control-panel" => Ok("control.exe"),
        "internet-options" => Ok("inetcpl.cpl"),
        "pc-info" => Ok("msinfo32.exe"),
        _ => Err("denied"),
    }
}

#[tauri::command]
fn open_pc_panel(app: AppHandle, window: tauri::WebviewWindow, id: String) -> LaunchResult {
    if !main_window(&window) {
        return launch_err("denied");
    }
    let path = if let Some(path) = windows_builtin_path(id.trim()) {
        path
    } else {
        let name = match pc_panel_name(&id) {
            Ok(name) => name,
            Err(code) => return launch_err(code),
        };
        PathBuf::from(r"C:\Windows\System32").join(name)
    };
    #[cfg(windows)]
    {
        if !path.is_file() {
            return launch_err("missing");
        }
        return match app.opener().open_path(path.to_string_lossy().as_ref(), None::<&str>) {
            Ok(_) => launch_ok(),
            Err(_) => launch_err("failed"),
        };
    }
    #[cfg(not(windows))]
    {
        let _ = (app, path);
        launch_err("unsupported")
    }
}

#[tauri::command]
fn present_system_apps(window: tauri::WebviewWindow) -> Result<Vec<String>, String> {
    if !main_window(&window) {
        return Err("이 창에서는 볼 수 없습니다.".into());
    }
    let mut found = Vec::new();
    for id in BASIC_APP_IDS {
        let Some(path) = windows_builtin_path(id) else {
            continue;
        };
        if path.is_file() {
            found.push((*id).to_string());
        }
    }
    Ok(found)
}

#[tauri::command]
fn open_ie_reset() -> Result<(), String> {
    #[cfg(windows)]
    {
        let rundll = PathBuf::from(r"C:\Windows\System32\rundll32.exe");
        if !rundll.is_file() {
            return Err("복원 화면을 열 수 없습니다.".into());
        }
        std::process::Command::new(rundll)
            .arg("inetcpl.cpl,ResetIEtoDefaults")
            .spawn()
            .map_err(|err| err.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Windows에서만 열 수 있습니다.".into())
    }
}

fn is_pack_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json") || ext.eq_ignore_ascii_case("edupack"))
}

fn is_url_shortcut_file(path: &Path) -> bool {
    path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| {
        ext.eq_ignore_ascii_case("url") || ext.eq_ignore_ascii_case("website")
    })
}

fn is_http_url(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed.len() <= 2048
        && (trimmed.len() >= 10)
        && (trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("HTTP://")
            || trimmed.starts_with("HTTPS://"))
}

fn decode_shortcut_bytes(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|chunk| u16::from_be_bytes([chunk[0], chunk[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    String::from_utf8_lossy(bytes).into_owned()
}

fn parse_url_from_shortcut(contents: &str) -> Option<String> {
    for line in contents.lines() {
        let line = line.trim();
        let value = line
            .strip_prefix("URL=")
            .or_else(|| line.strip_prefix("url="))
            .or_else(|| line.strip_prefix("Url="));
        let Some(value) = value else {
            continue;
        };
        let url = value.trim();
        if is_http_url(url) {
            return Some(url.to_string());
        }
    }
    None
}

fn host_label(url: &str) -> String {
    let rest = url
        .split_once("://")
        .map(|(_, after)| after)
        .unwrap_or(url);
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .split('@')
        .next_back()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .trim()
        .trim_start_matches("www.");
    if host.is_empty() {
        "사이트".into()
    } else {
        host.into()
    }
}

fn shortcut_display_name(path: &Path, url: &str) -> String {
    let stem = path
        .file_stem()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_default()
        .trim()
        .to_string();
    let lower = stem.to_ascii_lowercase();
    if stem.is_empty() || lower.starts_with("http") || stem.contains("://") || lower.starts_with("www.")
    {
        return host_label(url);
    }
    stem.chars().take(80).collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UrlShortcut {
    url: String,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon_image: Option<String>,
}

fn local_file_icon(path: &Path) -> Option<String> {
    #[cfg(windows)]
    {
        shell_icon::png_data_url(path)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        None
    }
}

fn shortcut_body_icon(contents: &str) -> Option<String> {
    #[cfg(windows)]
    {
        shell_icon::png_data_url_from_shortcut(contents)
    }
    #[cfg(not(windows))]
    {
        let _ = contents;
        None
    }
}

fn pack_paths_from(args: impl IntoIterator<Item = String>) -> Vec<String> {
    args.into_iter()
        .filter(|arg| {
            let path = Path::new(arg);
            is_pack_file(path) && path.is_file()
        })
        .collect()
}

fn emit_pack_paths(app: &AppHandle, paths: &[String]) {
    let book = app.state::<path_grant::GrantBook>();
    for path in paths {
        if let Ok(id) = path_grant::issue_read(&book, Path::new(path), path_grant::GrantOrigin::Startup) {
            let _ = app.emit("apply-notice-pack", id);
        }
    }
}

fn url_paths_from(args: impl IntoIterator<Item = String>) -> Vec<String> {
    args.into_iter()
        .filter(|arg| {
            if arg.len() > 4096 || arg.contains('\0') {
                return false;
            }
            let path = Path::new(arg);
            is_url_shortcut_file(path) && path.is_file()
        })
        .collect()
}

fn emit_url_paths(app: &AppHandle, paths: &[String]) {
    let book = app.state::<path_grant::GrantBook>();
    for path in paths {
        if let Ok(id) = path_grant::issue_read(&book, Path::new(path), path_grant::GrantOrigin::Startup) {
            let _ = app.emit("apply-url-shortcut", id);
        }
    }
}

fn startup_ids(app: &AppHandle, paths: Vec<String>) -> Vec<String> {
    let book = app.state::<path_grant::GrantBook>();
    paths
        .into_iter()
        .filter_map(|path| path_grant::issue_read(&book, Path::new(&path), path_grant::GrantOrigin::Startup).ok())
        .collect()
}

#[tauri::command]
fn take_startup_pack_paths(app: AppHandle, state: tauri::State<StartupPacks>) -> Vec<String> {
    let paths = state
        .0
        .lock()
        .map(|mut pending| std::mem::take(&mut *pending))
        .unwrap_or_default();
    startup_ids(&app, paths)
}

#[tauri::command]
fn take_startup_url_paths(app: AppHandle, state: tauri::State<StartupUrls>) -> Vec<String> {
    let paths = state
        .0
        .lock()
        .map(|mut pending| std::mem::take(&mut *pending))
        .unwrap_or_default();
    startup_ids(&app, paths)
}

#[tauri::command(async)]
fn favicon_for_url(url: String) -> Option<String> {
    if !is_http_url(&url) {
        return None;
    }
    #[cfg(windows)]
    {
        favicon_db::icon_data_url(url.trim())
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[tauri::command(async)]
fn favicon_for_urls(urls: Vec<String>) -> Vec<Option<String>> {
    let urls: Vec<String> = urls.into_iter().take(1000).collect();
    #[cfg(windows)]
    {
        let valid: Vec<String> = urls
            .iter()
            .map(|url| if is_http_url(url) { url.trim().to_string() } else { String::new() })
            .collect();
        favicon_db::icon_data_urls(&valid)
    }
    #[cfg(not(windows))]
    {
        vec![None; urls.len()]
    }
}

fn granted_path(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    let book = app.state::<path_grant::GrantBook>();
    path_grant::view_read(&book, id).map_err(|text| text.to_string())
}

#[tauri::command]
fn read_site_list(app: AppHandle, id: String) -> Result<site_list::SiteSheet, String> {
    let path = granted_path(&app, &id)?;
    let is_sheet = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("xlsx"));
    if !is_sheet {
        return Err("엑셀 파일을 읽지 못했습니다.".into());
    }
    site_list::read_site_sheet(&path)
}

#[tauri::command]
fn read_file_urls(app: AppHandle, id: String) -> Result<site_list::SiteSheet, String> {
    let path = granted_path(&app, &id)?;
    site_list::urls_in_document(&path)
}

#[tauri::command]
fn read_bookmark_html(app: AppHandle, id: String) -> Result<String, String> {
    let path = granted_path(&app, &id)?;
    let is_html = path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| {
        ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm")
    });
    if !is_html {
        return Err("즐겨찾기 파일을 읽지 못했습니다.".into());
    }
    let meta = fs::metadata(&path).map_err(|_| "즐겨찾기 파일을 읽지 못했습니다.".to_string())?;
    if !meta.is_file() {
        return Err("즐겨찾기 파일을 읽지 못했습니다.".into());
    }
    if meta.len() > 8 * 1024 * 1024 {
        return Err("파일이 너무 큽니다.".into());
    }
    let bytes = fs::read(&path).map_err(|_| "즐겨찾기 파일을 읽지 못했습니다.".to_string())?;
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

fn notices_window_allowed(label: &str) -> bool {
    label == "main"
}

#[tauri::command]
fn read_open_source_notices(window: tauri::WebviewWindow, app: AppHandle) -> Result<String, String> {
    if !notices_window_allowed(window.label()) {
        return Err("이 창에서는 열 수 없습니다.".into());
    }
    let root = app
        .path()
        .resource_dir()
        .map_err(|_| "고지 파일 위치를 찾지 못했습니다.".to_string())?;
    let path = root.join("THIRD_PARTY_NOTICES.txt");
    let root_real = root
        .canonicalize()
        .map_err(|_| "고지 파일 위치를 찾지 못했습니다.".to_string())?;
    let file_real = path
        .canonicalize()
        .map_err(|_| "고지 파일을 찾지 못했습니다.".to_string())?;
    if !file_real.starts_with(&root_real) {
        return Err("고지 파일을 열 수 없습니다.".into());
    }
    let meta = fs::metadata(&file_real).map_err(|_| "고지 파일을 찾지 못했습니다.".to_string())?;
    if !meta.is_file() || meta.len() > 5 * 1024 * 1024 {
        return Err("고지 파일을 열 수 없습니다.".into());
    }
    fs::read_to_string(&file_real).map_err(|_| "고지 파일을 읽지 못했습니다.".to_string())
}

#[tauri::command]
fn read_json_file(app: AppHandle, id: String) -> Result<String, String> {
    let path = granted_path(&app, &id)?;
    if !is_pack_file(&path) {
        return Err("Pack 파일을 읽지 못했습니다.".into());
    }
    let meta = fs::metadata(&path).map_err(|_| "Pack 파일을 읽지 못했습니다.".to_string())?;
    if meta.len() > 2 * 1024 * 1024 {
        return Err("파일이 너무 큽니다.".into());
    }
    let text = fs::read_to_string(&path).map_err(|_| "Pack 파일을 읽지 못했습니다.".to_string())?;
    if text.len() > 256 * 1024 && !handover::handover_box::looks_like_handover(&text) {
        return Err("파일이 너무 큽니다.".into());
    }
    Ok(text)
}

#[tauri::command]
fn read_url_shortcut(app: AppHandle, id: String) -> Result<UrlShortcut, String> {
    let path = granted_path(&app, &id)?;
    if !is_url_shortcut_file(&path) {
        return Err("바로가기 파일을 읽지 못했습니다.".into());
    }
    let meta = fs::metadata(&path).map_err(|_| "바로가기 파일을 읽지 못했습니다.".to_string())?;
    if !meta.is_file() {
        return Err("바로가기 파일을 읽지 못했습니다.".into());
    }
    if meta.len() > 16 * 1024 {
        return Err("파일이 너무 큽니다.".into());
    }
    let bytes = fs::read(&path).map_err(|_| "바로가기 파일을 읽지 못했습니다.".to_string())?;
    let contents = decode_shortcut_bytes(&bytes);
    let url = parse_url_from_shortcut(&contents).ok_or_else(|| "바로가기 파일을 읽지 못했습니다.".to_string())?;
    let icon_image = shortcut_body_icon(&contents)
        .or_else(|| favicon_for_url(url.clone()))
        .or_else(|| local_file_icon(&path));
    Ok(UrlShortcut {
        name: shortcut_display_name(&path, &url),
        url,
        icon_image,
    })
}

#[tauri::command]
fn dropped_path_info(app: AppHandle, id: String) -> Result<DroppedPathInfo, String> {
    let dropped = granted_path(&app, &id)?;
    let name = shortcut::display_stem(&dropped);
    match fs::metadata(&dropped) {
        Ok(meta) => {
            let (kind, _target) = classify_dropped_path(&dropped, meta.is_dir());
            Ok(DroppedPathInfo {
                id,
                exists: true,
                kind,
                name,
            })
        }
        Err(_) => Ok(DroppedPathInfo {
            id,
            exists: false,
            kind: "file".into(),
            name,
        }),
    }
}

#[tauri::command]
fn bind_dropped_shortcut(app: AppHandle, id: String) -> Result<BoundShortcut, String> {
    let dropped = granted_path(&app, &id)?;
    let name = shortcut::display_stem(&dropped);
    match fs::metadata(&dropped) {
        Ok(meta) => {
            let (kind, target) = classify_dropped_path(&dropped, meta.is_dir());
            Ok(BoundShortcut {
                name,
                kind,
                target,
                exists: true,
                icon_image: local_file_icon(&dropped),
            })
        }
        Err(_) => Ok(BoundShortcut {
            name,
            kind: "file".into(),
            target: String::new(),
            exists: false,
            icon_image: None,
        }),
    }
}

pub(crate) fn dropped_kind(path: &Path) -> String {
    match fs::metadata(path) {
        Ok(meta) => classify_dropped_path(path, meta.is_dir()).0,
        Err(_) => "file".into(),
    }
}

fn classify_dropped_path(dropped: &Path, is_dir: bool) -> (String, String) {
    if is_dir {
        return ("folder".into(), dropped.to_string_lossy().into_owned());
    }
    if shortcut::is_shortcut(dropped) {
        if let Some(target) = shortcut::resolve_shortcut_target(dropped) {
            if let Ok(meta) = fs::metadata(&target) {
                if meta.is_dir() {
                    return ("folder".into(), target.to_string_lossy().into_owned());
                }
                if shortcut::is_exe(&target) {
                    return ("app".into(), target.to_string_lossy().into_owned());
                }
                return ("file".into(), target.to_string_lossy().into_owned());
            }
        }
        return ("file".into(), dropped.to_string_lossy().into_owned());
    }
    if shortcut::is_exe(dropped) {
        return ("app".into(), dropped.to_string_lossy().into_owned());
    }
    ("file".into(), dropped.to_string_lossy().into_owned())
}

#[tauri::command]
fn write_json_file(app: AppHandle, window: tauri::WebviewWindow, id: String, contents: String) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 저장할 수 없습니다.".into());
    }
    let book = app.state::<path_grant::GrantBook>();
    path_grant::write_text(&book, &id, &["json", "edupack"], &contents, 256 * 1024).map_err(|text| text.to_string())
}

#[tauri::command]
fn write_csv_file(app: AppHandle, window: tauri::WebviewWindow, id: String, contents: String) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 저장할 수 없습니다.".into());
    }
    if contents.len() > 512 * 1024 {
        return Err("내용이 너무 큽니다.".into());
    }
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(contents.as_bytes());
    let book = app.state::<path_grant::GrantBook>();
    path_grant::write_bytes(&book, &id, &["csv"], &bytes, 512 * 1024 + 3).map_err(|text| text.to_string())
}

#[tauri::command]
fn write_xlsx_file(
    app: AppHandle,
    window: tauri::WebviewWindow,
    id: String,
    rows: Vec<Vec<String>>,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 저장할 수 없습니다.".into());
    }
    let bytes = lap_book::workbook_bytes(&rows).map_err(|text| text.to_string())?;
    if bytes.len() > 256 * 1024 {
        return Err("내용이 너무 큽니다.".into());
    }
    let book = app.state::<path_grant::GrantBook>();
    path_grant::write_bytes(&book, &id, &["xlsx"], &bytes, 256 * 1024).map_err(|text| text.to_string())
}

#[tauri::command]
fn this_pc_ipv4() -> Vec<netutil::LocalAddress> {
    netutil::this_pc_ipv4()
}

#[tauri::command]
fn lookup_public_ipv4() -> Result<String, String> {
    netutil::lookup_public_ipv4()
}

#[tauri::command]
fn latest_release_tag() -> Result<String, String> {
    if org_policy::startup_update_blocked() {
        return Err("관리자가 설정함".to_string());
    }
    netutil::latest_release_tag()
}

#[tauri::command]
fn install_newer_release(app: AppHandle, window: tauri::WebviewWindow, tag: String) -> Result<(), String> {
    if !matches!(window.label(), "main" | "update-notes") {
        return Err("denied".into());
    }
    if org_policy::startup_update_blocked() {
        return Err("관리자가 설정함".to_string());
    }
    netutil::install_release_setup(&tag)?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
fn start_launcher_uninstall(app: AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 제거할 수 없습니다.".into());
    }
    let exe = std::env::current_exe().map_err(|_| "설치 폴더를 찾지 못했습니다.".to_string())?;
    let dir = exe.parent().ok_or_else(|| "설치 폴더를 찾지 못했습니다.".to_string())?;
    let uninstaller = dir.join("uninstall.exe");
    if uninstaller.file_name().and_then(|name| name.to_str()) != Some("uninstall.exe") || !uninstaller.is_file() {
        return Err("설치본에서만 제거할 수 있습니다.".into());
    }
    let mut cmd = Command::new(&uninstaller);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        cmd.creation_flags(0x0000_0008);
    }
    cmd.spawn().map_err(|_| "제거 프로그램을 열지 못했습니다.".to_string())?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
fn org_policy_flags() -> org_policy::OrgFlags {
    org_policy::current()
}

fn admin_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|_| "관리자 도구 설정을 읽지 못했습니다.".to_string())
}

#[tauri::command]
fn admin_tools_query(app: AppHandle, window: tauri::WebviewWindow) -> Result<bool, String> {
    if window.label() != "main" {
        return Err("denied".into());
    }
    Ok(admin_tools::allowed(&admin_dir(&app)?))
}

#[tauri::command]
fn admin_tools_enable(app: AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    if window.label() != "main" {
        return Err("denied".into());
    }
    let _ = app;
    if org_policy::admin_tools_blocked() {
        return Err("관리자가 설정함".into());
    }
    Err("사용하려면 개발자에게 문의".into())
}

#[tauri::command]
fn admin_tools_disable(
    app: AppHandle,
    window: tauri::WebviewWindow,
    halt: tauri::State<RangeHalt>,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("denied".into());
    }
    halt.0.store(true, Ordering::SeqCst);
    admin_tools::write_enabled(&admin_dir(&app)?, false)
}

#[tauri::command]
fn scan_ipv4_range(
    app: AppHandle,
    window: tauri::WebviewWindow,
    halt: tauri::State<RangeHalt>,
    start: String,
    end: String,
) -> Result<Vec<netutil::HostHit>, String> {
    if window.label() != "main" {
        return Err("denied".into());
    }
    let dir = admin_dir(&app)?;
    admin_tools::caller_result("main", &dir).map_err(|code| code.to_string())?;
    halt.0.store(false, Ordering::SeqCst);
    netutil::scan_ipv4_range(&app, &halt.0, &start, &end)
}

#[tauri::command]
fn scan_cctv_range(
    app: AppHandle,
    window: tauri::WebviewWindow,
    halt: tauri::State<RangeHalt>,
    start: String,
    end: String,
) -> Result<Vec<netutil::HostHit>, String> {
    if window.label() != "main" {
        return Err("denied".into());
    }
    let dir = admin_dir(&app)?;
    admin_tools::caller_result("main", &dir).map_err(|code| code.to_string())?;
    halt.0.store(false, Ordering::SeqCst);
    netutil::scan_cctv_range(&app, &halt.0, &start, &end)
}

#[tauri::command]
fn halt_range_check(window: tauri::WebviewWindow, halt: tauri::State<RangeHalt>) -> Result<(), String> {
    if window.label() != "main" {
        return Err("denied".into());
    }
    halt.0.store(true, Ordering::SeqCst);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserFolderCard {
    name: String,
    kind: String,
    zone: String,
    place: String,
    launch_id: String,
    folder_id: String,
    #[serde(rename = "iconImage", skip_serializing_if = "Option::is_none")]
    icon_image: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UserFolderQuery {
    hits: Vec<UserFolderCard>,
    batch: String,
}

fn publish_user_hits(app: &AppHandle, found: Vec<user_folder::UserFolderHit>) -> UserFolderQuery {
    let book = app.state::<path_grant::GrantBook>();
    let batch = book.begin_batch(path_grant::GrantOrigin::SearchUser);
    let mut folders: Vec<(PathBuf, String)> = Vec::new();
    let mut hits = Vec::new();
    for item in found {
        let path = PathBuf::from(&item.path);
        let kind = if item.kind == "folder" { "folder" } else { "file" };
        let launch_id = path_grant::remember_launch(&book, path_grant::GrantOrigin::SearchUser, batch, &path, kind)
            .unwrap_or_default();
        let parent = path.parent().map(Path::to_path_buf).unwrap_or_default();
        let folder_id = if parent.as_os_str().is_empty() {
            String::new()
        } else if let Some((_, id)) = folders.iter().find(|(dir, _)| dir == &parent) {
            id.clone()
        } else {
            let id = path_grant::remember_launch(&book, path_grant::GrantOrigin::SearchUser, batch, &parent, "place")
                .unwrap_or_default();
            folders.push((parent, id.clone()));
            id
        };
        let icon_image = shell_icon::search_png_data_url(&path, kind == "folder");
        hits.push(UserFolderCard {
            name: item.name,
            kind: item.kind,
            zone: item.zone,
            place: path_grant::place_label(&path),
            launch_id,
            folder_id,
            icon_image,
        });
    }
    UserFolderQuery {
        hits,
        batch: batch.to_string(),
    }
}

#[tauri::command]
fn find_user_folder_names(
    app: AppHandle,
    window: tauri::WebviewWindow,
    halt: tauri::State<FolderWalkHalt>,
    query: String,
    include_media: bool,
    limit: u32,
) -> Result<UserFolderQuery, String> {
    if !main_window(&window) {
        return Err("이 창에서는 실행할 수 없습니다.".into());
    }
    let found = user_folder::find_names(&query, include_media, limit as usize, &halt.0)?;
    Ok(publish_user_hits(&app, found))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReceivedCard {
    name: String,
    place: String,
    arrived_ms: u64,
    folder_only: bool,
    launch_id: String,
    folder_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon_image: Option<String>,
}

#[derive(Serialize)]
struct ReceivedFolderCard {
    id: String,
    label: String,
}

#[derive(Serialize)]
struct ReceivedList {
    files: Vec<ReceivedCard>,
    folders: Vec<ReceivedFolderCard>,
    places: Vec<PlaceCard>,
}

/// 최근에 작업한 폴더. 경로 대신 임시 번호를 준다.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaceCard {
    id: String,
    name: String,
    place: String,
    arrived_ms: u64,
}

const MAX_PLACES: usize = 5;

const MAX_RECEIVED: u32 = 30;

fn received_prefs_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|_| "폴더 설정을 열지 못했습니다.".to_string())?;
    Ok(dir.join("received-folders.json"))
}

/// 경로는 화면에 넘기지 않고 임시 번호만 준다. 폴더에서만 볼 형식은 여는 번호를 주지 않는다.
fn publish_received(
    app: &AppHandle,
    found: Vec<received::FoundFile>,
    roots: Vec<PathBuf>,
    recent: Vec<(PathBuf, u64)>,
) -> ReceivedList {
    let book = app.state::<path_grant::GrantBook>();
    let origin = path_grant::GrantOrigin::Recent;
    let batch = book.begin_batch(origin);
    let grant = |path: &Path, kind: &str| {
        path_grant::remember_launch(&book, origin, batch, path, kind).unwrap_or_default()
    };
    let files = found
        .into_iter()
        .map(|item| {
            let parent = item.path.parent().map(Path::to_path_buf).unwrap_or_default();
            ReceivedCard {
                place: path_grant::place_label(&item.path),
                arrived_ms: item.arrived_ms,
                folder_only: item.folder_only,
                launch_id: if item.folder_only { String::new() } else { grant(&item.path, "file") },
                folder_id: grant(&parent, "place"),
                // 실행 파일이나 바로 가기는 자기 아이콘을 읽지 않는다. 읽는 것만으로 다른 서버에 접속할 수 있다.
                icon_image: if item.folder_only { None } else { shell_icon::search_png_data_url(&item.path, false) },
                name: item.name,
            }
        })
        .collect();
    let folders = roots
        .iter()
        .map(|dir| ReceivedFolderCard {
            id: grant(dir, "place"),
            label: dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
        })
        .collect();
    let places = recent
        .into_iter()
        .map(|(dir, arrived_ms)| PlaceCard {
            id: grant(&dir, "place"),
            name: dir.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
            place: path_grant::place_label(&dir),
            arrived_ms,
        })
        .collect();
    ReceivedList { files, folders, places }
}

/// 런처에 넣어 둔 폴더.
fn stored_folders(app: &AppHandle) -> Vec<PathBuf> {
    use tauri_plugin_store::StoreExt;

    let Ok(store) = app.store("tools.json") else {
        return Vec::new();
    };
    let _ = store.reload();
    let Some(items) = store.get("items") else {
        return Vec::new();
    };
    let text = |item: &serde_json::Value, key: &str| item.get(key).and_then(|value| value.as_str()).map(str::to_string);
    items
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| text(item, "type").as_deref() == Some("folder"))
        .filter(|item| item.get("enabled").and_then(|value| value.as_bool()).unwrap_or(true))
        .filter_map(|item| text(item, "target"))
        .map(PathBuf::from)
        .collect()
}

#[tauri::command]
async fn list_edited_files(app: AppHandle, window: tauri::WebviewWindow, limit: u32) -> Result<ReceivedList, String> {
    if !main_window(&window) {
        return Err("이 창에서는 실행할 수 없습니다.".into());
    }
    let mut dirs = received::desk_and_documents();
    dirs.extend(stored_folders(&app));
    tauri::async_runtime::spawn_blocking(move || {
        let roots = received::edited_roots(&dirs);
        let all = received::collect_edited(&roots, MAX_RECEIVED as usize, received::MAX_VISIT);
        let places = received::parent_folders(&all, MAX_PLACES);
        let found = all.into_iter().take(limit.min(MAX_RECEIVED) as usize).collect();
        publish_received(&app, found, Vec::new(), places)
    })
    .await
    .map_err(|_| "수정한 파일을 읽지 못했습니다.".to_string())
}

#[tauri::command]
async fn list_received_files(app: AppHandle, window: tauri::WebviewWindow, limit: u32) -> Result<ReceivedList, String> {
    if !main_window(&window) {
        return Err("이 창에서는 실행할 수 없습니다.".into());
    }
    let prefs = received::load_prefs(&received_prefs_file(&app)?);
    tauri::async_runtime::spawn_blocking(move || {
        let roots = received::effective_roots(&received::system_roots(), &prefs);
        let found = received::collect(&roots, limit.min(MAX_RECEIVED) as usize, received::MAX_VISIT);
        publish_received(&app, found, roots, Vec::new())
    })
    .await
    .map_err(|_| "받은 파일을 읽지 못했습니다.".to_string())
}

/// 골랐으면 참, 창을 닫았으면 거짓.
#[tauri::command]
async fn add_received_folder(app: AppHandle, window: tauri::WebviewWindow) -> Result<bool, String> {
    if !main_window(&window) {
        return Err("이 창에서는 실행할 수 없습니다.".into());
    }
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    use tauri_plugin_dialog::DialogExt;
    app.dialog().file().set_parent(&window).set_title("받은 파일을 볼 폴더").pick_folder(move |picked| {
        let _ = tx.send(picked);
    });
    let picked = tauri::async_runtime::spawn_blocking(move || rx.recv())
        .await
        .map_err(|_| "폴더를 고르지 못했습니다.".to_string())?
        .map_err(|_| "폴더를 고르지 못했습니다.".to_string())?;
    let Some(picked) = picked else {
        return Ok(false);
    };
    let dir = picked.into_path().map_err(|_| "폴더를 고르지 못했습니다.".to_string())?;
    let file = received_prefs_file(&app)?;
    let mut prefs = received::load_prefs(&file);
    received::add_folder(&mut prefs, &dir)?;
    received::save_prefs(&file, &prefs)?;
    Ok(true)
}

/// 목록에서만 뺀다. PC의 폴더는 지우지 않는다.
#[tauri::command]
fn remove_received_folder(app: AppHandle, window: tauri::WebviewWindow, id: String) -> Result<(), String> {
    if !main_window(&window) {
        return Err("이 창에서는 실행할 수 없습니다.".into());
    }
    let book = app.state::<path_grant::GrantBook>();
    let held = path_grant::view_launch(&book, &id).map_err(|_| "폴더를 찾지 못했습니다.".to_string())?;
    let file = received_prefs_file(&app)?;
    let mut prefs = received::load_prefs(&file);
    received::remove_folder(&mut prefs, &held.path);
    received::save_prefs(&file, &prefs)?;
    Ok(())
}

#[tauri::command]
fn halt_user_folder_find(halt: tauri::State<FolderWalkHalt>) {
    halt.0.store(true, Ordering::SeqCst);
}

const MAX_PC_URLS: usize = 400;
const MAX_URL_WALK_DEPTH: u32 = 6;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PcUrlItem {
    name: String,
    url: String,
    folder: String,
    launch_id: String,
    folder_id: String,
    #[serde(rename = "iconImage", skip_serializing_if = "Option::is_none")]
    icon_image: Option<String>,
    #[serde(skip)]
    parent: Option<PathBuf>,
}

fn favorites_dir() -> Result<PathBuf, String> {
    let profile = std::env::var("USERPROFILE").map_err(|_| "사용자 폴더를 찾지 못했습니다.")?;
    if profile.is_empty() || profile.contains('\0') {
        return Err("사용자 폴더가 올바르지 않습니다.".into());
    }
    Ok(PathBuf::from(profile).join("Favorites"))
}

fn path_inside(root: &Path, candidate: &Path) -> bool {
    let strip = |value: &Path| {
        value
            .to_string_lossy()
            .trim_start_matches("\\\\?\\")
            .replace('/', "\\")
            .to_ascii_lowercase()
    };
    let root_s = strip(root);
    let child = strip(candidate);
    child == root_s || child.starts_with(&(root_s.clone() + "\\"))
}

fn relative_folder(root: &Path, file: &Path) -> String {
    let Some(parent) = file.parent() else {
        return String::new();
    };
    let strip = |value: &Path| {
        value
            .to_string_lossy()
            .trim_start_matches("\\\\?\\")
            .replace('/', "\\")
    };
    let root_s = strip(root);
    let parent_s = strip(parent);
    parent_s
        .strip_prefix(&root_s)
        .unwrap_or("")
        .trim_start_matches('\\')
        .replace('\\', "/")
}

fn collect_pc_urls(root: &Path, dir: &Path, depth: u32, out: &mut Vec<PcUrlItem>) {
    if depth > MAX_URL_WALK_DEPTH || out.len() >= MAX_PC_URLS {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= MAX_PC_URLS {
            break;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            let Ok(canon) = fs::canonicalize(&path) else {
                continue;
            };
            if !path_inside(root, &canon) {
                continue;
            }
            collect_pc_urls(root, &canon, depth + 1, out);
            continue;
        }
        if !meta.is_file() || !is_url_shortcut_file(&path) || meta.len() > 16 * 1024 {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let contents = decode_shortcut_bytes(&bytes);
        let Some(url) = parse_url_from_shortcut(&contents) else {
            continue;
        };
        let folder = join_folder("Windows", &relative_folder(root, &path));
        let icon_image = shortcut_body_icon(&contents).or_else(|| local_file_icon(&path));
        out.push(PcUrlItem {
            name: shortcut_display_name(&path, &url),
            url,
            folder,
            launch_id: String::new(),
            folder_id: String::new(),
            icon_image,
            parent: path.parent().map(Path::to_path_buf),
        });
    }
}

fn join_folder(base: &str, name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return base.to_string();
    }
    if base.is_empty() {
        return trimmed.chars().take(80).collect();
    }
    let short: String = trimmed.chars().take(60).collect();
    format!("{base} / {short}")
}

fn map_text<'a>(map: &'a serde_json::Map<String, serde_json::Value>, key: &str) -> Option<&'a str> {
    map.get(key)
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn collect_json_urls(value: &serde_json::Value, folder: &str, out: &mut Vec<PcUrlItem>, depth: u32) {
    if depth > 12 || out.len() >= MAX_PC_URLS {
        return;
    }
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                collect_json_urls(item, folder, out, depth + 1);
            }
        }
        serde_json::Value::Object(map) => {
            if map.contains_key("children") {
                let name = map_text(map, "name").or_else(|| map_text(map, "title")).unwrap_or("");
                let next = join_folder(folder, name);
                if let Some(children) = map.get("children") {
                    collect_json_urls(children, &next, out, depth + 1);
                }
                return;
            }
            if let Some(raw) = map.get("url").and_then(|item| item.as_str()) {
                if is_http_url(raw) {
                    let label = map_text(map, "name")
                        .or_else(|| map_text(map, "title"))
                        .filter(|name| {
                            let lower = name.to_ascii_lowercase();
                            !lower.starts_with("http") && !name.contains("://") && !lower.starts_with("www.")
                        })
                        .map(|name| name.chars().take(80).collect::<String>())
                        .unwrap_or_else(|| host_label(raw));
                    out.push(PcUrlItem {
                        name: label,
                        url: raw.trim().to_string(),
                        folder: if folder.is_empty() {
                            "바로가기".into()
                        } else {
                            folder.to_string()
                        },
                        launch_id: String::new(),
                        folder_id: String::new(),
                        icon_image: None,
                        parent: None,
                    });
                }
                return;
            }
            for nested in map.values() {
                collect_json_urls(nested, folder, out, depth + 1);
            }
        }
        _ => {}
    }
}

fn read_bookmark_json(path: &Path, prefix: &str, out: &mut Vec<PcUrlItem>) {
    if out.len() >= MAX_PC_URLS {
        return;
    }
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if meta.file_type().is_symlink() || !meta.is_file() || meta.len() > 2 * 1024 * 1024 {
        return;
    }
    let Ok(bytes) = fs::read(path) else {
        return;
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return;
    };
    collect_json_urls(&value, prefix, out, 0);
}

fn collect_user_data_bookmarks(label: &str, user_data: &Path, out: &mut Vec<PcUrlItem>) {
    if !user_data.is_dir() {
        return;
    }
    let Ok(root) = fs::canonicalize(user_data) else {
        return;
    };
    let Ok(entries) = fs::read_dir(&root) else {
        return;
    };
    let mut profiles = 0usize;
    for entry in entries.flatten() {
        if profiles >= 8 || out.len() >= MAX_PC_URLS {
            break;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.is_dir() {
            continue;
        }
        let Ok(canon) = fs::canonicalize(&path) else {
            continue;
        };
        if !path_inside(&root, &canon) {
            continue;
        }
        let bookmarks = canon.join("Bookmarks");
        let Ok(file_meta) = fs::symlink_metadata(&bookmarks) else {
            continue;
        };
        if file_meta.file_type().is_symlink() || !file_meta.is_file() {
            continue;
        }
        if !path_inside(&root, &bookmarks) {
            continue;
        }
        profiles += 1;
        let profile = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Default");
        let prefix = if profile.eq_ignore_ascii_case("default") {
            label.to_string()
        } else {
            format!("{label} / {profile}")
        };
        read_bookmark_json(&bookmarks, &prefix, out);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PcUrlList {
    items: Vec<PcUrlItem>,
    batch: String,
}

fn publish_pc_urls(app: &AppHandle, mut items: Vec<PcUrlItem>) -> PcUrlList {
    let book = app.state::<path_grant::GrantBook>();
    let batch = book.begin_batch(path_grant::GrantOrigin::SearchUrl);
    let mut folders: Vec<(PathBuf, String)> = Vec::new();
    for item in &mut items {
        let url_path = PathBuf::from(&item.url);
        item.launch_id = path_grant::remember_launch(&book, path_grant::GrantOrigin::SearchUrl, batch, &url_path, "url")
            .unwrap_or_default();
        if let Some(parent) = item.parent.clone() {
            item.folder_id = if let Some((_, id)) = folders.iter().find(|(dir, _)| dir == &parent) {
                id.clone()
            } else {
                let id = path_grant::remember_launch(&book, path_grant::GrantOrigin::SearchUrl, batch, &parent, "place")
                    .unwrap_or_default();
                folders.push((parent, id.clone()));
                id
            };
        }
    }
    PcUrlList {
        items,
        batch: batch.to_string(),
    }
}

#[tauri::command]
fn list_pc_url_shortcuts(app: AppHandle, window: tauri::WebviewWindow) -> Result<PcUrlList, String> {
    if !main_window(&window) {
        return Err("이 창에서는 실행할 수 없습니다.".into());
    }
    let mut items = Vec::new();
    let root = favorites_dir()?;
    if root.is_dir() {
        if let Ok(canonical) = fs::canonicalize(&root) {
            collect_pc_urls(&canonical, &canonical, 0, &mut items);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.is_empty() && !local.contains('\0') {
            let base = PathBuf::from(local);
            collect_user_data_bookmarks("Edge", &base.join("Microsoft").join("Edge").join("User Data"), &mut items);
            collect_user_data_bookmarks("Chrome", &base.join("Google").join("Chrome").join("User Data"), &mut items);
        }
    }
    items.sort_by(|left, right| {
        left.folder
            .cmp(&right.folder)
            .then_with(|| left.name.cmp(&right.name))
    });
    Ok(publish_pc_urls(&app, items))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .on_page_load(|webview, payload| {
            if webview.label() == "main" && payload.event() == tauri::webview::PageLoadEvent::Started {
                file_desk::disarm(webview.app_handle(), true);
            }
        })
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            reveal_panel(app);
            emit_pack_paths(app, &pack_paths_from(argv.iter().cloned()));
            emit_url_paths(app, &url_paths_from(argv));
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name("AILauncher")
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        reveal_panel(app);
                    }
                })
                .build(),
        )
        .manage(PanelState {
            position: Mutex::new("bottom-right".to_string()),
            above: Mutex::new(false),
            shade: Mutex::new(1.0),
        })
        .manage(StartupPacks(Mutex::new(pack_paths_from(
            std::env::args().skip(1),
        ))))
        .manage(StartupUrls(Mutex::new(url_paths_from(
            std::env::args().skip(1),
        ))))
        .manage(RangeHalt(Arc::new(AtomicBool::new(false))))
        .manage(FolderWalkHalt(Arc::new(AtomicBool::new(false))))
        .manage(WorkMapFocus(Mutex::new(String::new())))
        .manage(MemoDraft(Mutex::new(String::new())))
        .manage(MemoPages(Mutex::new(MemoBoardBody {
            text: String::new(),
            notes: Vec::new(),
            selected: String::new(),
        })))
        .manage(NoteDrafts(Mutex::new(HashMap::new())))
        .manage(band_note::BandBoards::default())
        .manage(open_scan::AlertSlot::default())
        .manage(open_scan::AlertSource::default())
        .manage(open_scan::AlertPlace::default())
        .manage(file_desk::FileDesk::new())
        .manage(path_grant::GrantBook::new())
        .manage(window_pin::PinBook::new())
        .manage(desk_count::DeskWatch::new())
        .invoke_handler(tauri::generate_handler![
            probe_reference_site,
            search_reference_site,
            open_site_window,
            desk_count::set_desk_watch,
            desk_count::set_desk_flash,
            desk_count::set_desk_go,
            desk_count::request_desk_go,
            desk_count::desk_watch_sync,
            desk_count::desk_watch_place,
            desk_count::desk_script_note,
            window_pin::set_pin_skin,
            window_pin::list_pin_windows,
            window_pin::set_window_pin,
            window_pin::release_window_pins,
            window_pin::place_pin_words,
            window_pin::clear_pin_words,
            window_pin::reveal_pin_window,
            window_pin::place_pin_area,
            file_desk::privacy_enter,
            file_desk::privacy_leave,
            file_desk::privacy_reset,
            file_desk::privacy_pick,
            file_desk::privacy_pick_folder,
            file_desk::privacy_folder_begin,
            file_desk::privacy_folder_page,
            file_desk::privacy_scan,
            file_desk::privacy_stop,
            file_desk::privacy_preview,
            file_desk::privacy_reveal,
            hide_panel,
            hold_preview_frame,
            show_panel,
            show_panel_quiet,
            toggle_panel,
            set_launcher_position,
            read_panel_face,
            installed_font_names,
            place_panel_above,
            place_panel_shade,
            register_shortcut,
            open_work_map_window,
            work_map_root_id,
            open_memo_window,
            open_text_tool_window,
            open_update_window,
            release_history,
            memo_draft,
            set_memo_draft,
            publish_memo_board,
            memo_board,
            commit_memo_note,
            request_memo_note,
            request_memo_remove,
            memo_note_text,
            open_memo_note,
            place_memo_note,
            dismiss_memo_note,
            band_note::band_drop_point,
            band_note::band_open,
            band_note::band_publish,
            band_note::band_close,
            band_note::band_board,
            band_note::band_drag,
            band_note::band_release,
            band_note::band_tip_open,
            open_scan::scan_alert_peek,
            open_scan::scan_alert_hide,
            open_scan::scan_alert_detail,
            open_scan::scan_alert_resize,
            open_scan::scan_alert_select,
            open_scan::scan_alert_copy,
            open_scan::scan_alert_reveal_copy,
            band_note::band_tip_move,
            band_note::band_tip_close,
            band_note::band_fit,
            band_note::band_return,
            band_note::band_act,
            set_memo_window_size,
            reveal_topic,
            launch_tool,
            gone_saved_names,
            launch_result,
            open_folder_with_explorer,
            sync_launcher_tree,
            path_grant::clear_search_grants,
            run_shortcut_action,
            open_pc_panel,
            present_system_apps,
            open_ie_reset,
            read_open_source_notices,
            read_json_file,
            read_url_shortcut,
            dropped_path_info,
            bind_dropped_shortcut,
            path_grant::pick_save_file,
            path_grant::pick_open_files,
            path_grant::pick_tool_target,
            path_grant::pick_save_folder,
            path_grant::reveal_made_file,
            path_grant::clear_made_reveals,
            path_grant::forget_save_folder,
            write_json_file,
            write_csv_file,
            write_xlsx_file,
            build_url_mark,
            read_picture_file,
            write_png_file,
            read_privacy_picture,
            write_privacy_picture,
            privacy_find_caps,
            find_privacy_regions,
            stop_privacy_find,
            doc_picture_bytes,
            write_new_picture,
            excel_merge_glance,
            excel_merge_review,
            excel_merge_run,
            excel_join_look,
            excel_join_save,
            sheet_glance,
            pdf_sheet_look,
            pdf_sheet_save,
            pdf_glance,
            pdf_halt,
            pdf_merge,
            pdf_extract,
            pdf_arrange,
            photos_to_pdf,
            doc_search_folders,
            doc_search_add_folder,
            handover::pick_work_folder,
            handover::saved_work_folder,
            handover::work_cards,
            handover::run_work_cards,
            handover::halt_work_cards,
            handover::save_work_cards,
            handover::load_work_cards,
            handover::merge_work_cards,
            handover::open_work_file,
            handover::assist::list_local_models,
            handover::assist::check_local_model,
            handover::assist::assist_work_cards,
            handover::handover_box::handover_box_name,
            handover::handover_box::handover_privacy_spots,
            handover::handover_box::write_handover_box,
            handover::handover_box::read_handover_box,
            handover::handover_box::parse_handover_box,
            handover::handover_box::check_handover_file,
            handover::handover_box::local_target_present,
            handover::handover_box::expand_handover_path,
            handover::handover_box::handover_outside_paths,
            handover::ask::ask_handover,
            doc_search_remove_folder,
            doc_search_clear,
            doc_search_forget,
            start_launcher_uninstall,
            doc_search_status,
            doc_search_halt,
            doc_search_start,
            doc_search_query,
            take_startup_pack_paths,
            take_startup_url_paths,
            read_bookmark_html,
            read_site_list,
            read_file_urls,
            favicon_for_url,
            favicon_for_urls,
            admin_tools_query,
            admin_tools_enable,
            admin_tools_disable,
            this_pc_ipv4,
            lookup_public_ipv4,
            netcheck::begin_pc_link,
            netcheck::halt_pc_link,
            netcheck::open_pc_setting,
            printcheck::begin_pc_print,
            printcheck::carry_pc_print,
            printcheck::halt_pc_print,
            printcheck::open_print_view,
            securitycheck::begin_pc_security,
            securitycheck::halt_pc_security,
            securitycheck::open_security_setting,
            latest_release_tag,
            install_newer_release,
            org_policy_flags,
            knowledge_sign::verified_knowledge,
            knowledge_sign::refresh_verified_knowledge,
            scan_ipv4_range,
            scan_cctv_range,
            halt_range_check,
            find_user_folder_names,
            list_received_files,
            list_edited_files,
            add_received_folder,
            remove_received_folder,
            halt_user_folder_find,
            list_pc_url_shortcuts
        ])
        .setup(|app| {
            setup_tray(app)?;
            setup_window(app)?;
            setup_autostart(app);
            setup_edupack_association();
            setup_send_to_link();
            document_search::boot(app.handle());
            #[cfg(windows)]
            open_scan::watch_recent(app.handle());
            if let Ok(chord) = shortcut_chord("Ctrl+Alt+E") {
                let _ = app.global_shortcut().register(chord.as_str());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            // 트레이 종료와 업데이트 설치 모두 여기를 지난다.
            if let tauri::RunEvent::Exit = event {
                window_pin::dismiss_pin_words_now();
                window_pin::release_all_on_exit(&app.state::<window_pin::PinBook>());
            }
        });
}

#[cfg(test)]
mod pc_panel_rules {
    use super::{pc_panel_name, windows_builtin_path, BASIC_APP_IDS};

    #[test]
    fn only_listed_panel_names_open() {
        assert_eq!(pc_panel_name("display").unwrap(), "desk.cpl");
        assert_eq!(pc_panel_name("devices").unwrap(), "devmgmt.msc");
        assert_eq!(pc_panel_name("control-panel").unwrap(), "control.exe");
        assert_eq!(pc_panel_name(" task-manager ").unwrap(), "taskmgr.exe");
        assert!(pc_panel_name("pc-link").is_err());
        assert!(pc_panel_name("pc-sys:display").is_err());
        assert!(pc_panel_name(r"display\..\notepad.exe").is_err());
        assert!(pc_panel_name("desk.cpl").is_err());
        assert!(windows_builtin_path("calc").unwrap().ends_with("calc.exe"));
        assert!(windows_builtin_path("powershell").unwrap().ends_with("powershell.exe"));
        assert!(windows_builtin_path("explorer").unwrap().ends_with("explorer.exe"));
        assert!(windows_builtin_path("regedit").is_none());
        assert!(windows_builtin_path("wordpad").is_none());
        assert!(windows_builtin_path(r"calc\..\notepad").is_none());
        assert_eq!(BASIC_APP_IDS.len(), 13);
    }
}

#[cfg(test)]
mod shortcut_rules {
    use super::shortcut_chord;

    #[test]
    fn default_chord_stays_and_system_chords_are_refused() {
        assert_eq!(shortcut_chord("Ctrl+Alt+E").unwrap(), "Ctrl+Alt+E");
        assert_eq!(shortcut_chord("shift+ctrl+f5").unwrap(), "Ctrl+Shift+F5");
        assert!(shortcut_chord("Ctrl+C").is_err());
        assert!(shortcut_chord("Alt+F4").is_err());
        assert!(shortcut_chord("Win+L").is_err());
        assert!(shortcut_chord("Ctrl+Alt+Del").is_err());
        assert!(shortcut_chord("E").is_err());
        assert!(shortcut_chord("Ctrl+Alt").is_err());
    }
}

#[cfg(test)]
mod panel_shade_rules {
    use super::{panel_shade_byte, panel_shade_held};

    #[test]
    fn shade_stays_between_floor_and_solid() {
        assert_eq!(panel_shade_held(1.0), 1.0);
        assert_eq!(panel_shade_held(0.6), 0.6);
        assert_eq!(panel_shade_held(0.0), 0.6);
        assert_eq!(panel_shade_held(2.0), 1.0);
        assert_eq!(panel_shade_held(f64::NAN), 1.0);
        assert_eq!(panel_shade_byte(1.0), 255);
        assert_eq!(panel_shade_byte(0.6), 153);
        assert_eq!(panel_shade_byte(0.0), 153);
        assert_eq!(panel_shade_byte(f64::NAN), 255);
        assert_eq!(panel_shade_byte(f64::INFINITY), 255);
    }
}

#[cfg(all(test, windows))]
mod saved_disk {
    use super::{clip_saved_name, fixed_disk, kind_is_present};
    use std::path::Path;

    #[test]
    fn only_the_matching_kind_counts_as_present() {
        let file = std::env::temp_dir().join("edul-saved-disk-probe.txt");
        let _ = std::fs::write(&file, b"ok");
        assert!(kind_is_present("file", &file));
        assert!(kind_is_present("app", &file));
        assert!(!kind_is_present("folder", &file));
        assert!(kind_is_present("url", Path::new(r"C:\no\such\edul-saved-disk")));
        assert!(!kind_is_present("file", Path::new(r"C:\no\such\edul-saved-disk")));
        let _ = std::fs::remove_file(&file);
        assert_eq!(clip_saved_name("  예산 "), "예산");
        assert_eq!(clip_saved_name(" \u{0001} "), "항목");
        assert!(!fixed_disk(Path::new(r"\\server\share")));
        assert!(fixed_disk(Path::new(r"C:\")));
    }
}
