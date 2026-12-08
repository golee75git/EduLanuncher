//! 이 PC의 127.0.0.1 에서만 결재 건수 한 줄을 받는다.
//! 페이지 글, 쿠키, 주소는 받지 않는다.

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

const PORT: u16 = 49221;
const BODY_CAP: usize = 160;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeskLine {
    pub side: String,
    pub ready: bool,
    pub n: u32,
}

#[derive(Debug, Deserialize)]
struct DeskBody {
    side: String,
    ready: bool,
    n: Option<u64>,
}

pub fn parse_desk_body(bytes: &[u8]) -> Option<DeskLine> {
    if bytes.is_empty() || bytes.len() > BODY_CAP {
        return None;
    }
    let body: DeskBody = serde_json::from_slice(bytes).ok()?;
    if body.side != "fine" && body.side != "neis" {
        return None;
    }
    if !body.ready {
        return Some(DeskLine {
            side: body.side,
            ready: false,
            n: 0,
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
    })
}

struct Watch {
    stop: Arc<AtomicBool>,
}

pub struct DeskWatch {
    inner: Mutex<Option<Watch>>,
}

impl DeskWatch {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
        }
    }
}

fn loopback(addr: IpAddr) -> bool {
    addr == IpAddr::V4(Ipv4Addr::LOCALHOST)
}

fn read_request(stream: &mut TcpStream) -> Option<(String, Vec<u8>)> {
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
    if method != "POST" || path != "/desk-line" {
        return None;
    }
    let header_end = got.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    let body = got[header_end..].to_vec();
    if body.len() > BODY_CAP {
        return None;
    }
    Some((path, body))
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

fn serve(app: AppHandle, listener: TcpListener, stop: Arc<AtomicBool>) {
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
                    Some((_, body)) => match parse_desk_body(&body) {
                        Some(line) => {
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
                        None => reply(&mut stream, 400),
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
        return Ok(());
    }
    if slot.is_some() {
        return Ok(());
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, PORT))
        .map_err(|_| "결재 건수 받기를 시작하지 못했습니다.".to_string())?;
    let stop = Arc::new(AtomicBool::new(false));
    let app_handle = app.clone();
    let flag = stop.clone();
    thread::Builder::new()
        .name("desk-line".into())
        .spawn(move || serve(app_handle, listener, flag))
        .map_err(|_| "결재 건수 받기를 시작하지 못했습니다.".to_string())?;
    *slot = Some(Watch { stop });
    Ok(())
}

fn copy_named(from: &std::path::Path, to: &std::path::Path, name: &str) -> Result<(), String> {
    let src = from.join(name);
    let dest = to.join(name);
    let meta = std::fs::metadata(&src).map_err(|_| "결재 건수 확장을 찾지 못했습니다.".to_string())?;
    if !meta.is_file() || meta.len() > 64 * 1024 {
        return Err("결재 건수 확장을 열지 못했습니다.".into());
    }
    std::fs::copy(&src, &dest).map_err(|_| "결재 건수 확장을 두지 못했습니다.".to_string())?;
    Ok(())
}

pub fn place_extension(app: &AppHandle) -> Result<String, String> {
    let root = app
        .path()
        .resource_dir()
        .map_err(|_| "결재 건수 확장 위치를 찾지 못했습니다.".to_string())?;
    let bundled = root.join("desk-count");
    let dest_root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "결재 건수 확장 위치를 만들지 못했습니다.".to_string())?;
    let dest = dest_root.join("desk-count");
    std::fs::create_dir_all(&dest).map_err(|_| "결재 건수 확장 위치를 만들지 못했습니다.".to_string())?;
    for name in ["manifest.json", "page.js", "relay.js"] {
        copy_named(&bundled, &dest, name)?;
    }
    Ok(dest.to_string_lossy().into_owned())
}

fn edge_exe() -> Option<PathBuf> {
    for path in [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    ] {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

#[derive(Serialize)]
pub struct DeskPlace {
    pub folder: String,
    pub edge: bool,
}

#[tauri::command]
pub fn set_desk_watch(app: AppHandle, on: bool) -> Result<(), String> {
    set_running(&app, on)
}

#[tauri::command]
pub fn desk_watch_place(app: AppHandle) -> Result<DeskPlace, String> {
    let folder = place_extension(&app)?;
    let edge = if let Some(exe) = edge_exe() {
        std::process::Command::new(exe)
            .arg("edge://extensions/")
            .spawn()
            .is_ok()
    } else {
        false
    };
    Ok(DeskPlace { folder, edge })
}

#[cfg(test)]
mod tests {
    use super::parse_desk_body;

    #[test]
    fn accepts_a_ready_count() {
        let line = parse_desk_body(br#"{"side":"fine","ready":true,"n":3}"#).unwrap();
        assert_eq!(line.side, "fine");
        assert!(line.ready);
        assert_eq!(line.n, 3);
    }

    #[test]
    fn closed_line_drops_the_count() {
        let line = parse_desk_body(br#"{"side":"neis","ready":false,"n":4}"#).unwrap();
        assert_eq!(line.side, "neis");
        assert!(!line.ready);
        assert_eq!(line.n, 0);
    }

    #[test]
    fn rejects_unknown_side_and_large_body() {
        assert!(parse_desk_body(br#"{"side":"other","ready":true,"n":1}"#).is_none());
        assert!(parse_desk_body(&[b'x'; 200]).is_none());
        assert!(parse_desk_body(br#"{"side":"fine","ready":true,"n":100000}"#).is_none());
    }
}
