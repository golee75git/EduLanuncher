use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

pub struct PictureAsk {
    kind: String,
    file_id: String,
    file_name: String,
    title: String,
}

pub struct PictureSlot(pub Mutex<PictureAsk>);

impl PictureSlot {
    pub fn empty() -> Self {
        Self(Mutex::new(PictureAsk {
            kind: String::new(),
            file_id: String::new(),
            file_name: String::new(),
            title: String::new(),
        }))
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PictureCard {
    pub kind: String,
    pub file_id: String,
    pub file_name: String,
    pub title: String,
    pub open: bool,
}

fn clip_text(raw: &str, max: usize) -> String {
    raw.chars().filter(|ch| !ch.is_control()).take(max).collect()
}

fn kind_of(raw: &str) -> Option<&'static str> {
    match raw.trim() {
        "photo-edit" | "tool-photo-edit" => Some("photo-edit"),
        "photo-caption" | "tool-photo-caption" => Some("photo-caption"),
        "privacy-mask" | "tool-privacy-mask" => Some("privacy-mask"),
        "url-mark" | "tool-url-mark" => Some("url-mark"),
        _ => None,
    }
}

fn file_id_of(raw: &str) -> String {
    let text = raw.trim();
    if text.len() == 16 && text.chars().all(|ch| ch.is_ascii_hexdigit()) {
        text.to_ascii_lowercase()
    } else {
        String::new()
    }
}

fn title_for(kind: &str, raw: &str) -> String {
    let given = clip_text(raw, 40);
    if !given.is_empty() {
        return given;
    }
    match kind {
        "photo-edit" => "사진 다듬기".into(),
        "photo-caption" => "사진에 글자".into(),
        "privacy-mask" => "사진 모자이크".into(),
        _ => "QR코드 넣기".into(),
    }
}

fn card_from(ask: &PictureAsk, open: bool) -> PictureCard {
    PictureCard {
        kind: ask.kind.clone(),
        file_id: ask.file_id.clone(),
        file_name: ask.file_name.clone(),
        title: ask.title.clone(),
        open,
    }
}

fn remember(app: &AppHandle, ask: PictureAsk) -> PictureCard {
    let card = card_from(&ask, true);
    if let Ok(mut slot) = app.state::<PictureSlot>().0.lock() {
        *slot = ask;
    }
    card
}

fn read_card(app: &AppHandle, open: bool) -> PictureCard {
    app.state::<PictureSlot>()
        .0
        .lock()
        .map(|ask| card_from(&ask, open))
        .unwrap_or(PictureCard {
            kind: String::new(),
            file_id: String::new(),
            file_name: String::new(),
            title: String::new(),
            open,
        })
}

pub fn hide_picture_desk(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("picture-desk") {
        let _ = window.hide();
    }
}

pub fn show_picture_desk(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("picture-desk") {
        let _ = window.unminimize();
        let _ = window.show();
    }
}

fn tell_main(app: &AppHandle, open: bool) {
    let card = read_card(app, open);
    let _ = app.emit_to("main", "picture-desk-state", &card);
}

struct DeskBox {
    width: f64,
    height: f64,
    x: i32,
    y: i32,
}

fn desk_box(panel: &WebviewWindow) -> DeskBox {
    let scale = panel.scale_factor().unwrap_or(1.0).max(0.5);
    let fallback = DeskBox { width: 960.0, height: 720.0, x: 32, y: 32 };
    let Some(monitor) = panel
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| panel.primary_monitor().ok().flatten())
    else {
        return fallback;
    };
    let work = monitor.work_area();
    let Some(pos) = panel.outer_position().ok() else {
        return fallback;
    };
    let Some(outer) = panel.outer_size().ok() else {
        return fallback;
    };
    let gap = 8i32;
    let work_left = work.position.x;
    let work_top = work.position.y;
    let work_right = work_left + work.size.width as i32;
    let work_bottom = work_top + work.size.height as i32;
    let left_free = pos.x - work_left - gap;
    let right_free = work_right - (pos.x + outer.width as i32) - gap;
    let min_px = (640.0 * scale).round() as i32;
    let (mut x, mut width_px) = if left_free >= right_free && left_free >= min_px {
        (pos.x - left_free, left_free)
    } else if right_free >= min_px {
        (pos.x + outer.width as i32 + gap, right_free)
    } else {
        let span = (work.size.width as i32 - gap * 2).max(1);
        (work_left + gap, span)
    };
    if x < work_left {
        x = work_left;
    }
    if x + width_px > work_right {
        width_px = (work_right - x).max(1);
    }
    let height_px = (work_bottom - work_top - gap * 2).max(1);
    let y = work_top + gap / 2;
    DeskBox {
        width: (width_px as f64 / scale).max(480.0),
        height: (height_px as f64 / scale).max(420.0),
        x,
        y,
    }
}

fn page_url(app: &AppHandle) -> WebviewUrl {
    if cfg!(dev) {
        match &app.config().build.dev_url {
            Some(dev_url) => WebviewUrl::External(dev_url.clone()),
            None => WebviewUrl::App("index.html".into()),
        }
    } else {
        WebviewUrl::App("index.html".into())
    }
}

#[tauri::command]
pub async fn open_picture_desk(
    window: WebviewWindow,
    app: AppHandle,
    kind: String,
    file_id: String,
    file_name: String,
    title: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 열 수 없습니다.".into());
    }
    let kind = kind_of(&kind).ok_or_else(|| "사진 창을 열 수 없습니다.".to_string())?;
    let card = remember(
        &app,
        PictureAsk {
            kind: kind.to_string(),
            file_id: file_id_of(&file_id),
            file_name: clip_text(&file_name, 80),
            title: title_for(kind, &title),
        },
    );
    if let Some(existing) = app.get_webview_window("picture-desk") {
        let _ = existing.set_title(&card.title);
        let _ = existing.emit("picture-desk-open", &card);
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        tell_main(&app, true);
        return Ok(());
    }
    let panel = app
        .get_webview_window("main")
        .ok_or_else(|| "패널을 열 수 없습니다.".to_string())?;
    let spot = desk_box(&panel);
    WebviewWindowBuilder::new(&app, "picture-desk", page_url(&app))
        .title(&card.title)
        .inner_size(spot.width, spot.height)
        .min_inner_size(640.0, 480.0)
        .resizable(true)
        .closable(true)
        .visible(false)
        .skip_taskbar(true)
        .build()
        .map_err(|err| err.to_string())?;
    if let Some(created) = app.get_webview_window("picture-desk") {
        let _ = created.set_size(Size::Logical(LogicalSize::new(spot.width, spot.height)));
        let _ = created.set_position(PhysicalPosition::new(spot.x, spot.y));
        let app_for_close = app.clone();
        created.on_window_event(move |event| {
            if let WindowEvent::Destroyed = event {
                tell_main(&app_for_close, false);
            }
        });
        let _ = created.emit("picture-desk-open", &card);
        let _ = created.show();
        let _ = created.set_focus();
    }
    tell_main(&app, true);
    Ok(())
}

#[tauri::command]
pub fn picture_desk_card(app: AppHandle) -> PictureCard {
    let open = app.get_webview_window("picture-desk").is_some();
    read_card(&app, open)
}

#[tauri::command]
pub fn close_picture_desk(window: WebviewWindow, app: AppHandle) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 닫을 수 없습니다.".into());
    }
    if let Some(desk) = app.get_webview_window("picture-desk") {
        let _ = desk.close();
    }
    Ok(())
}
