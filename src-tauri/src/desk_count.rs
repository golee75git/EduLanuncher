//! 이 PC의 127.0.0.1 에서만 결재 건수 한 줄을 받는다.
//! 페이지 글, 쿠키, 주소는 받지 않는다.

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

const PORT: u16 = 49221;
const BODY_CAP: usize = 160;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeskLine {
    pub side: String,
    pub ready: bool,
    pub n: u32,
    pub gate: String,
}

#[derive(Debug, Deserialize)]
struct DeskBody {
    side: String,
    ready: bool,
    n: Option<u64>,
    gate: Option<String>,
}

pub fn parse_desk_body(bytes: &[u8]) -> Option<DeskLine> {
    if bytes.is_empty() || bytes.len() > BODY_CAP {
        return None;
    }
    let body: DeskBody = serde_json::from_slice(bytes).ok()?;
    if body.side != "fine" && body.side != "neis" && body.side != "data" && body.side != "move" {
        return None;
    }
    let gate = body.gate.unwrap_or_default();
    if !gate_shape(&gate) {
        return None;
    }
    if !body.ready {
        return Some(DeskLine {
            side: body.side,
            ready: false,
            n: 0,
            gate,
        });
    }
    let n = body.n?;
    if n > 99_999 {
        return None;
    }
    Some(DeskLine {
        side: body.side,
        ready: true,
        n: n as u32,
        gate,
    })
}

pub fn gate_shape(gate: &str) -> bool {
    gate.len() == 32 && gate.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn gate_same(got: &str, expect: &str) -> bool {
    gate_shape(got) && gate_shape(expect) && got.eq_ignore_ascii_case(expect)
}

/// 건수 칸에서 업무 화면의 메뉴까지 여는 요청. 메뉴 글자는 런처가 정하고 확장은 받아서 쓴다.
#[derive(Debug, Deserialize)]
struct GoBody {
    side: String,
    gate: Option<String>,
    done: Option<bool>,
    note: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct GoAsk {
    pub side: String,
    pub gate: String,
    pub done: bool,
    /// 확장이 알리는 진행 상황 코드. 정해 둔 것만 받는다.
    pub note: Option<&'static str>,
}

/// 확장이 알릴 수 있는 상황. 화면 내용은 담지 않는다.
const GO_NOTES: [&str; 5] = ["ask", "pressed", "covered", "missing", "stale"];

fn go_note(raw: &str) -> Option<&'static str> {
    GO_NOTES.iter().copied().find(|code| *code == raw)
}

/// 요청이 살아 있는 시간. 지나면 버린다.
const GO_LIFE: Duration = Duration::from_secs(25);

pub fn parse_go_body(bytes: &[u8]) -> Option<GoAsk> {
    if bytes.is_empty() || bytes.len() > BODY_CAP {
        return None;
    }
    let body: GoBody = serde_json::from_slice(bytes).ok()?;
    go_text(&body.side)?;
    let gate = body.gate.unwrap_or_default();
    if !gate_shape(&gate) {
        return None;
    }
    let note = match body.note.as_deref() {
        Some(raw) => Some(go_note(raw)?),
        None => None,
    };
    Some(GoAsk {
        side: body.side,
        gate,
        done: body.done == Some(true),
        note,
    })
}

/// 눌러도 되는 메뉴 글자. 시험으로 열리는 것을 확인한 것만 둔다. 여기 없는 쪽은 열지 않는다.
/// K-에듀파인 결재(긴급)은 주소로 바로 열려서 메뉴를 누르지 않는다.
pub fn go_text(side: &str) -> Option<&'static str> {
    match side {
        "neis" => Some("미결/협조함"),
        _ => None,
    }
}

struct GoWish {
    side: String,
    at: Instant,
}

pub fn host_ok(value: &str) -> bool {
    let host = value.trim();
    host.eq_ignore_ascii_case("127.0.0.1") || host.eq_ignore_ascii_case("127.0.0.1:49221")
}

struct Watch {
    stop: Arc<AtomicBool>,
}

#[derive(Clone, Copy)]
struct Marks {
    fine_ready: bool,
    fine_n: u32,
    neis_ready: bool,
    neis_n: u32,
    data_ready: bool,
    data_n: u32,
    move_ready: bool,
    move_n: u32,
    seen_fine: u32,
    seen_neis: u32,
    seen_data: u32,
    seen_move: u32,
}

fn shown_count(ready: bool, n: u32) -> u32 {
    if ready { n } else { 0 }
}

impl Marks {
    fn blank() -> Self {
        Self {
            fine_ready: false,
            fine_n: 0,
            neis_ready: false,
            neis_n: 0,
            data_ready: false,
            data_n: 0,
            move_ready: false,
            move_n: 0,
            seen_fine: 0,
            seen_neis: 0,
            seen_data: 0,
            seen_move: 0,
        }
    }

    fn apply(&mut self, line: &DeskLine) {
        if line.side == "fine" {
            self.fine_ready = line.ready;
            self.fine_n = line.n;
        } else if line.side == "data" {
            self.data_ready = line.ready;
            self.data_n = line.n;
        } else if line.side == "move" {
            self.move_ready = line.ready;
            self.move_n = line.n;
        } else {
            self.neis_ready = line.ready;
            self.neis_n = line.n;
        }
    }

    fn note_open(&mut self) {
        self.seen_fine = shown_count(self.fine_ready, self.fine_n);
        self.seen_neis = shown_count(self.neis_ready, self.neis_n);
        self.seen_data = shown_count(self.data_ready, self.data_n);
        self.seen_move = shown_count(self.move_ready, self.move_n);
    }

    fn grew(&self) -> bool {
        shown_count(self.fine_ready, self.fine_n) > self.seen_fine
            || shown_count(self.neis_ready, self.neis_n) > self.seen_neis
            || shown_count(self.data_ready, self.data_n) > self.seen_data
            || shown_count(self.move_ready, self.move_n) > self.seen_move
    }
}

pub struct DeskWatch {
    inner: Mutex<Option<Watch>>,
    marks: Arc<Mutex<Marks>>,
    scripts_reloaded: AtomicBool,
    /// 건수가 늘면 작업표시줄 단추를 깜빡일지. 설정에서 끌 수 있고 기본은 켜짐.
    flash: AtomicBool,
    /// 건수 칸에서 메뉴까지 열기. 설정에서 켜야 하고 기본은 꺼짐.
    go_on: AtomicBool,
    go: Mutex<Option<GoWish>>,
}

impl DeskWatch {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
            marks: Arc::new(Mutex::new(Marks::blank())),
            scripts_reloaded: AtomicBool::new(false),
            flash: AtomicBool::new(true),
            go_on: AtomicBool::new(false),
            go: Mutex::new(None),
        }
    }
}

pub fn wants_blink(
    fine_ready: bool,
    fine_n: u32,
    neis_ready: bool,
    neis_n: u32,
    data_ready: bool,
    data_n: u32,
    move_ready: bool,
    move_n: u32,
    seen_fine: u32,
    seen_neis: u32,
    seen_data: u32,
    seen_move: u32,
    panel_open: bool,
) -> bool {
    if panel_open {
        return false;
    }
    shown_count(fine_ready, fine_n) > seen_fine
        || shown_count(neis_ready, neis_n) > seen_neis
        || shown_count(data_ready, data_n) > seen_data
        || shown_count(move_ready, move_n) > seen_move
}

fn panel_open(app: &AppHandle) -> bool {
    app.get_webview_window("main")
        .map(|window| window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false))
        .unwrap_or(false)
}

fn loopback(addr: IpAddr) -> bool {
    addr == IpAddr::V4(Ipv4Addr::LOCALHOST)
}

fn header_host(raw: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(raw);
    let head = text.split("\r\n\r\n").next()?;
    for line in head.split("\r\n").skip(1) {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.eq_ignore_ascii_case("host") {
            return Some(value.trim().to_string());
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    Line,
    Go,
}

fn read_request(stream: &mut TcpStream) -> Option<(Route, Vec<u8>)> {
    let mut buf = [0_u8; 1024];
    let mut got = Vec::new();
    loop {
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        got.extend_from_slice(&buf[..n]);
        if got.len() > 2048 {
            return None;
        }
        if got.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    let text = String::from_utf8_lossy(&got);
    let mut lines = text.split("\r\n");
    let start = lines.next()?;
    let mut parts = start.split(' ');
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let route = match path.as_str() {
        "/desk-line" => Route::Line,
        "/desk-go" => Route::Go,
        _ => return None,
    };
    if method != "POST" {
        return None;
    }
    let header_end = got.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    let body = got[header_end..].to_vec();
    if body.len() > BODY_CAP {
        return None;
    }
    let host = header_host(&got)?;
    if !host_ok(&host) {
        return None;
    }
    Some((route, body))
}

fn reply_text(stream: &mut TcpStream, text: &str) {
    let body = format!(r#"{{"text":"{text}"}}"#);
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.shutdown(Shutdown::Both);
}

fn reply(stream: &mut TcpStream, code: u16) {
    let text = if code == 204 {
        "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    } else {
        "HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    };
    let _ = stream.write_all(text.as_bytes());
    let _ = stream.shutdown(Shutdown::Both);
}

fn paint_taskbar(app: &AppHandle, pending: bool) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            FlashWindowEx, FLASHWINFO, FLASHW_STOP, FLASHW_TIMERNOFG, FLASHW_TRAY,
        };
        let Some(window) = app.get_webview_window("main") else {
            return;
        };
        let open = window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false);
        let Some(hwnd) = super::panel_hwnd(&window) else {
            return;
        };
        let allowed = app
            .try_state::<DeskWatch>()
            .map(|watch| watch.flash.load(Ordering::Relaxed))
            .unwrap_or(true);
        let flags = if pending && !open && allowed {
            FLASHW_TRAY | FLASHW_TIMERNOFG
        } else {
            FLASHW_STOP
        };
        let info = FLASHWINFO {
            cbSize: std::mem::size_of::<FLASHWINFO>() as u32,
            hwnd,
            dwFlags: flags,
            uCount: 0,
            dwTimeout: 0,
        };
        unsafe {
            let _ = FlashWindowEx(&info);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (app, pending);
    }
}

fn remember(app: &AppHandle, marks: &Arc<Mutex<Marks>>, line: &DeskLine) -> bool {
    let Ok(mut slot) = marks.lock() else {
        return false;
    };
    slot.apply(line);
    let open = panel_open(app);
    if open {
        slot.note_open();
    }
    slot.grew() && !open
}

pub fn sync_taskbar(app: &AppHandle) {
    let Some(gate) = app.try_state::<DeskWatch>() else {
        return;
    };
    let open = panel_open(app);
    let pending = gate
        .marks
        .lock()
        .map(|mut slot| {
            if open {
                slot.note_open();
            }
            slot.grew() && !open
        })
        .unwrap_or(false);
    paint_taskbar(app, pending);
}

#[derive(Clone, Serialize)]
struct GoNotePayload {
    side: String,
    code: String,
}

/// 확장이 알린 진행 상황을 화면에 전한다. 기능을 켜 둔 때만 받는다.
fn tell_go(app: &AppHandle, side: &str, code: &str) {
    let on = app
        .try_state::<DeskWatch>()
        .map(|watch| watch.go_on.load(Ordering::Relaxed))
        .unwrap_or(false);
    if !on {
        return;
    }
    let _ = app.emit(
        "desk-go-note",
        GoNotePayload {
            side: side.to_string(),
            code: code.to_string(),
        },
    );
}

/// 확장이 물었을 때 눌러야 할 메뉴 글자를 돌려준다. 요청은 한 번만 쓰이고 오래되면 버린다.
fn answer_go(app: &AppHandle, ask: &GoAsk) -> Option<&'static str> {
    let watch = app.try_state::<DeskWatch>()?;
    if !watch.go_on.load(Ordering::Relaxed) {
        return None;
    }
    let mut slot = watch.go.lock().ok()?;
    let live = matches!(slot.as_ref(), Some(wish) if wish.side == ask.side && wish.at.elapsed() <= GO_LIFE);
    if !live {
        if matches!(slot.as_ref(), Some(wish) if wish.at.elapsed() > GO_LIFE) {
            *slot = None;
        }
        return None;
    }
    if ask.done {
        *slot = None;
        return None;
    }
    go_text(&ask.side)
}

fn serve(app: AppHandle, listener: TcpListener, marks: Arc<Mutex<Marks>>, stop: Arc<AtomicBool>, gate: String) {
    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let _ = listener.set_nonblocking(true);
        match listener.accept() {
            Ok((mut stream, peer)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
                if !loopback(peer.ip()) {
                    reply(&mut stream, 400);
                    continue;
                }
                match read_request(&mut stream) {
                    Some((Route::Go, body)) => match parse_go_body(&body) {
                        Some(ask) if gate_same(&ask.gate, &gate) => {
                            if let Some(code) = ask.note {
                                tell_go(&app, &ask.side, code);
                                reply(&mut stream, 204);
                            } else {
                                match answer_go(&app, &ask) {
                                    Some(text) => reply_text(&mut stream, text),
                                    None => reply(&mut stream, 204),
                                }
                            }
                        }
                        _ => reply(&mut stream, 400),
                    },
                    Some((Route::Line, body)) => match parse_desk_body(&body) {
                        Some(line) if gate_same(&line.gate, &gate) => {
                            let pending = remember(&app, &marks, &line);
                            paint_taskbar(&app, pending);
                            let _ = app.emit(
                                "desk-line",
                                DeskPayload {
                                    side: line.side,
                                    ready: line.ready,
                                    n: line.n,
                                },
                            );
                            reply(&mut stream, 204);
                        }
                        _ => reply(&mut stream, 400),
                    },
                    None => reply(&mut stream, 400),
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(200));
            }
            Err(_) => thread::sleep(Duration::from_millis(200)),
        }
    }
}

#[derive(Clone, Serialize)]
struct DeskPayload {
    side: String,
    ready: bool,
    n: u32,
}

pub fn set_running(app: &AppHandle, on: bool) -> Result<(), String> {
    let gate = app.state::<DeskWatch>();
    let mut slot = gate.inner.lock().map_err(|_| "결재 건수 받기를 바꾸지 못했습니다.".to_string())?;
    if !on {
        if let Some(watch) = slot.take() {
            watch.stop.store(true, Ordering::Relaxed);
        }
        drop(slot);
        if let Ok(mut marks) = gate.marks.lock() {
            *marks = Marks::blank();
        }
        paint_taskbar(app, false);
        return Ok(());
    }
    if slot.is_some() {
        return Ok(());
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, PORT))
        .map_err(|_| "결재 건수 받기를 시작하지 못했습니다.".to_string())?;
    let shared = load_gate(app)?;
    let stop = Arc::new(AtomicBool::new(false));
    let app_handle = app.clone();
    let flag = stop.clone();
    let marks = gate.marks.clone();
    thread::Builder::new()
        .name("desk-line".into())
        .spawn(move || serve(app_handle, listener, marks, flag, shared))
        .map_err(|_| "결재 건수 받기를 시작하지 못했습니다.".to_string())?;
    *slot = Some(Watch { stop });
    Ok(())
}

const SCRIPT_NAMES: [&str; 3] = ["manifest.json", "page.js", "relay.js"];
const GATE_FILE: &str = "count-gate.txt";

fn copy_named(from: &std::path::Path, to: &std::path::Path, name: &str) -> Result<bool, String> {
    let src = from.join(name);
    let dest = to.join(name);
    let meta = std::fs::metadata(&src).map_err(|_| "결재 건수 확장을 찾지 못했습니다.".to_string())?;
    if !meta.is_file() || meta.len() > 64 * 1024 {
        return Err("결재 건수 확장을 열지 못했습니다.".into());
    }
    let bundled = std::fs::read(&src).map_err(|_| "결재 건수 확장을 열지 못했습니다.".to_string())?;
    if std::fs::read(&dest).ok().as_ref() == Some(&bundled) {
        return Ok(false);
    }
    std::fs::write(&dest, &bundled).map_err(|_| "결재 건수 확장을 두지 못했습니다.".to_string())?;
    Ok(true)
}

fn hex_16(bytes: &[u8; 16]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(32);
    for byte in bytes {
        out.push(H[(byte >> 4) as usize] as char);
        out.push(H[(byte & 0x0f) as usize] as char);
    }
    out
}

fn fresh_gate() -> Result<String, String> {
    #[cfg(windows)]
    {
        let mut bytes = [0_u8; 16];
        use windows::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
        let status = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
        if status.is_err() {
            return Err("결재 건수 확인 값을 만들지 못했습니다.".to_string());
        }
        return Ok(hex_16(&bytes));
    }
    #[cfg(not(windows))]
    {
        Err("결재 건수 확인 값을 만들지 못했습니다.".to_string())
    }
}

fn gate_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let dest_root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "결재 건수 확장 위치를 만들지 못했습니다.".to_string())?;
    let dest = dest_root.join("desk-count");
    std::fs::create_dir_all(&dest).map_err(|_| "결재 건수 확장 위치를 만들지 못했습니다.".to_string())?;
    Ok(dest)
}

fn load_gate(app: &AppHandle) -> Result<String, String> {
    let path = gate_dir(app)?.join(GATE_FILE);
    if let Ok(text) = std::fs::read_to_string(&path) {
        let gate = text.trim();
        if gate_shape(gate) {
            return Ok(gate.to_ascii_lowercase());
        }
    }
    let gate = fresh_gate()?;
    std::fs::write(&path, &gate).map_err(|_| "결재 건수 확인 값을 두지 못했습니다.".to_string())?;
    Ok(gate)
}

pub fn place_extension(app: &AppHandle) -> Result<(String, bool), String> {
    let root = app
        .path()
        .resource_dir()
        .map_err(|_| "결재 건수 확장 위치를 찾지 못했습니다.".to_string())?;
    let bundled = root.join("desk-count");
    let dest = gate_dir(app)?;
    let mut changed = false;
    for name in SCRIPT_NAMES {
        if copy_named(&bundled, &dest, name)? {
            changed = true;
        }
    }
    let _ = load_gate(app)?;
    if changed {
        if let Some(watch) = app.try_state::<DeskWatch>() {
            watch.scripts_reloaded.store(true, Ordering::Relaxed);
        }
        let _ = app.emit("desk-scripts", serde_json::json!({ "reload": true }));
    }
    Ok((dest.to_string_lossy().into_owned(), changed))
}

#[derive(Serialize)]
pub struct DeskPlace {
    pub folder: String,
    pub edge: bool,
    pub changed: bool,
}

#[tauri::command]
pub fn set_desk_watch(app: AppHandle, on: bool) -> Result<(), String> {
    set_running(&app, on)
}

/// 작업표시줄 깜빡임을 켜고 끈다. 끄면 지금 깜빡이는 것도 멈춘다.
#[tauri::command]
pub fn set_desk_flash(app: AppHandle, on: bool) {
    if let Some(watch) = app.try_state::<DeskWatch>() {
        watch.flash.store(on, Ordering::Relaxed);
    }
    if !on {
        paint_taskbar(&app, false);
    }
}

/// 건수 칸에서 메뉴까지 여는 기능을 켜고 끈다. 끄면 기다리는 요청도 지운다.
#[tauri::command]
pub fn set_desk_go(app: AppHandle, on: bool) {
    if let Some(watch) = app.try_state::<DeskWatch>() {
        watch.go_on.store(on, Ordering::Relaxed);
        if !on {
            if let Ok(mut slot) = watch.go.lock() {
                *slot = None;
            }
        }
    }
}

/// 건수 칸을 눌렀을 때 그 사이트에서 메뉴를 한 번 눌러 달라고 맡긴다. 글자는 런처가 정한다.
#[tauri::command]
pub fn request_desk_go(app: AppHandle, side: String) {
    if go_text(&side).is_none() {
        return;
    }
    if let Some(watch) = app.try_state::<DeskWatch>() {
        if !watch.go_on.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(mut slot) = watch.go.lock() {
            *slot = Some(GoWish {
                side,
                at: Instant::now(),
            });
        }
    }
}

#[tauri::command]
pub fn desk_watch_sync(app: AppHandle) -> Result<bool, String> {
    place_extension(&app).map(|(_, changed)| changed)
}

#[tauri::command]
pub fn desk_script_note(app: AppHandle) -> bool {
    app.state::<DeskWatch>()
        .scripts_reloaded
        .load(Ordering::Relaxed)
}

#[tauri::command]
pub fn desk_watch_place(app: AppHandle) -> Result<DeskPlace, String> {
    let (folder, changed) = place_extension(&app)?;
    Ok(DeskPlace {
        folder,
        edge: false,
        changed,
    })
}

#[cfg(test)]
mod tests {
    use super::{gate_same, gate_shape, go_text, host_ok, parse_desk_body, parse_go_body, GoAsk};

    const GATE: &str = "0123456789abcdef0123456789abcdef";

    fn with_gate(body: &str) -> Vec<u8> {
        let mut text = body.trim_end_matches('}').to_string();
        text.push_str(&format!(r#","gate":"{GATE}"}}"#));
        text.into_bytes()
    }

    #[test]
    fn accepts_a_ready_count() {
        let line = parse_desk_body(&with_gate(r#"{"side":"fine","ready":true,"n":3}"#)).unwrap();
        assert_eq!(line.side, "fine");
        assert!(line.ready);
        assert_eq!(line.n, 3);
        assert!(gate_same(&line.gate, GATE));
    }

    #[test]
    fn closed_line_drops_the_count() {
        let line = parse_desk_body(&with_gate(r#"{"side":"neis","ready":false,"n":4}"#)).unwrap();
        assert_eq!(line.side, "neis");
        assert!(!line.ready);
        assert_eq!(line.n, 0);
    }

    #[test]
    fn rejects_unknown_side_and_large_body() {
        assert!(parse_desk_body(&with_gate(r#"{"side":"other","ready":true,"n":1}"#)).is_none());
        assert!(parse_desk_body(&[b'x'; 200]).is_none());
        assert!(parse_desk_body(&with_gate(r#"{"side":"fine","ready":true,"n":100000}"#)).is_none());
        assert!(parse_desk_body(br#"{"side":"fine","ready":true,"n":3}"#).is_none());
        assert!(!gate_shape("short"));
        assert!(!gate_same(GATE, "ffffffffffffffffffffffffffffffff"));
        assert!(host_ok("127.0.0.1:49221"));
        assert!(host_ok("127.0.0.1"));
        assert!(!host_ok("127.0.0.1:80"));
        assert!(!host_ok("example.test"));
    }

    #[test]
    fn blinks_only_when_a_count_grows_while_closed() {
        assert!(!super::wants_blink(true, 3, true, 0, true, 0, false, 0, 3, 0, 0, 0, false));
        assert!(super::wants_blink(true, 4, true, 0, true, 0, false, 0, 3, 0, 0, 0, false));
        assert!(!super::wants_blink(true, 2, true, 0, false, 0, false, 0, 3, 0, 0, 0, false));
        assert!(super::wants_blink(true, 0, false, 0, true, 1, false, 0, 0, 0, 0, 0, false));
        assert!(super::wants_blink(true, 3, true, 0, true, 0, true, 2, 3, 0, 0, 1, false));
        assert!(!super::wants_blink(true, 4, true, 1, true, 2, true, 2, 3, 0, 0, 1, true));
    }

    #[test]
    fn go_text_only_for_checked_menus() {
        assert_eq!(go_text("neis"), Some("미결/협조함"));
        assert_eq!(go_text("move"), None);
        assert_eq!(go_text("fine"), None);
        assert_eq!(go_text("data"), None);
        assert_eq!(go_text("../x"), None);
    }

    #[test]
    fn parses_go_body_with_gate_only() {
        let ok = format!(r#"{{"side":"neis","gate":"{GATE}"}}"#);
        assert_eq!(
            parse_go_body(ok.as_bytes()),
            Some(GoAsk { side: "neis".into(), gate: GATE.into(), done: false, note: None })
        );
        let done = format!(r#"{{"side":"neis","gate":"{GATE}","done":true}}"#);
        assert_eq!(parse_go_body(done.as_bytes()).map(|ask| ask.done), Some(true));
        let noted = format!(r#"{{"side":"neis","gate":"{GATE}","note":"pressed"}}"#);
        assert_eq!(parse_go_body(noted.as_bytes()).and_then(|ask| ask.note), Some("pressed"));
        let bad_note = format!(r#"{{"side":"neis","gate":"{GATE}","note":"<script>"}}"#);
        assert_eq!(parse_go_body(bad_note.as_bytes()), None);
        assert_eq!(parse_go_body(br#"{"side":"neis"}"#), None);
        assert_eq!(parse_go_body(br#"{"side":"neis","gate":"short"}"#), None);
        let other = format!(r#"{{"side":"move","gate":"{GATE}"}}"#);
        assert_eq!(parse_go_body(other.as_bytes()), None);
        let big = format!(r#"{{"side":"neis","gate":"{GATE}","x":"{}"}}"#, "a".repeat(200));
        assert_eq!(parse_go_body(big.as_bytes()), None);
    }
}
