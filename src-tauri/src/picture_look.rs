use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LOOK_LABEL: &str = "picture-look";
const MAX_PNG_CHARS: usize = 4_000_000;

pub struct PictureLook(pub Mutex<LookBody>);

struct LookBody {
    title: String,
    png: String,
}

impl PictureLook {
    pub fn empty() -> Self {
        Self(Mutex::new(LookBody {
            title: String::new(),
            png: String::new(),
        }))
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LookCard {
    pub title: String,
    pub png: String,
}

fn clip_title(raw: &str) -> String {
    let title: String = raw.chars().filter(|ch| !ch.is_control()).take(40).collect();
    if title.is_empty() {
        "미리보기".to_string()
    } else {
        title
    }
}

fn checked_png(raw: &str) -> Result<String, String> {
    let text = raw.trim();
    let Some(body) = text.strip_prefix("data:image/png;base64,") else {
        return Err("미리보기를 열지 못했습니다.".into());
    };
    if text.len() > MAX_PNG_CHARS || body.is_empty() || !body.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '+' || ch == '/' || ch == '=') {
        return Err("미리보기가 너무 커서 크게 보기를 열지 못했습니다.".into());
    }
    Ok(text.to_string())
}

fn remember(app: &AppHandle, title: String, png: String) -> LookCard {
    if let Ok(mut slot) = app.state::<PictureLook>().0.lock() {
        slot.title = title;
        slot.png = png;
        return LookCard {
            title: slot.title.clone(),
            png: slot.png.clone(),
        };
    }
    LookCard { title, png }
}

fn read_card(app: &AppHandle) -> LookCard {
    app.state::<PictureLook>()
        .0
        .lock()
        .map(|slot| LookCard {
            title: slot.title.clone(),
            png: slot.png.clone(),
        })
        .unwrap_or(LookCard {
            title: String::new(),
            png: String::new(),
        })
}

pub fn hide_picture_look(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LOOK_LABEL) {
        let _ = window.hide();
    }
}

pub fn show_picture_look(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LOOK_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
    }
}

fn clear_picture(app: &AppHandle) {
    if let Ok(mut slot) = app.state::<PictureLook>().0.lock() {
        slot.png.clear();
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

fn place_beside(panel: &WebviewWindow, look: &WebviewWindow, width: f64, height: f64) {
    let scale = panel.scale_factor().unwrap_or(1.0).max(0.5);
    let outer_w = (width * scale).round().max(1.0) as u32;
    let Some(pos) = panel.outer_position().ok() else {
        return;
    };
    let x = crate::map_end_x(panel, outer_w).unwrap_or(pos.x);
    let _ = look.set_size(Size::Logical(LogicalSize::new(width, height)));
    let _ = look.set_position(PhysicalPosition::new(x, pos.y));
}

#[tauri::command]
pub async fn open_picture_look(window: WebviewWindow, app: AppHandle, title: String, png: String) -> Result<(), String> {
    if window.label() != "main" {
        return Err("이 창에서는 열 수 없습니다.".into());
    }
    let title = clip_title(&title);
    let png = checked_png(&png)?;
    let card = remember(&app, title.clone(), png);
    if let Some(existing) = app.get_webview_window(LOOK_LABEL) {
        let panel = app
            .get_webview_window("main")
            .ok_or_else(|| "패널을 열 수 없습니다.".to_string())?;
        let (width, height) = crate::panel_inner_logical(&panel);
        let _ = existing.set_title(&title);
        place_beside(&panel, &existing, width, height);
        let _ = existing.emit("picture-look", &card);
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }
    let panel = app
        .get_webview_window("main")
        .ok_or_else(|| "패널을 열 수 없습니다.".to_string())?;
    let (width, height) = crate::panel_inner_logical(&panel);
    WebviewWindowBuilder::new(&app, LOOK_LABEL, page_url(&app))
        .title(&title)
        .inner_size(width, height)
        .min_inner_size(320.0, 320.0)
        .resizable(true)
        .closable(true)
        .visible(false)
        .skip_taskbar(true)
        .build()
        .map_err(|err| err.to_string())?;
    if let Some(created) = app.get_webview_window(LOOK_LABEL) {
        place_beside(&panel, &created, width, height);
        let app_for_close = app.clone();
        created.on_window_event(move |event| {
            if let tauri::WindowEvent::Destroyed = event {
                clear_picture(&app_for_close);
            }
        });
        let _ = created.emit("picture-look", &card);
        let _ = created.show();
        let _ = created.set_focus();
    }
    Ok(())
}

#[tauri::command]
pub fn picture_look_image(window: WebviewWindow, app: AppHandle) -> Result<LookCard, String> {
    let label = window.label();
    if label != "main" && label != LOOK_LABEL {
        return Err("이 창에서는 열 수 없습니다.".into());
    }
    Ok(read_card(&app))
}
