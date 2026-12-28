//! 이 사용자 계정의 탐색기 왼쪽에 런처 폴더 트리를 두거나 뺀다.
//! 폴더와 그 안의 파일은 지우지 않는다.

use std::fs;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, RegOpenKeyExW,
    RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_DWORD, REG_SZ, RRF_RT_REG_DWORD,
};
use windows::Win32::System::SystemServices::{
    SFGAO_BROWSABLE, SFGAO_FILESYSANCESTOR, SFGAO_FOLDER, SFGAO_HASSUBFOLDER, SFGAO_STORAGEANCESTOR,
};
use windows::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
use windows::core::PCWSTR;
use windows_core::GUID;

pub const PANE_CLASS: &str = "{8F4C2A91-6B37-4E15-9D80-C1A54E7B2F60}";
pub const PANE_GUID: GUID = GUID::from_u128(0x8F4C2A91_6B37_4E15_9D80_C1A54E7B2F60);
pub const ROOT_LABEL: &str = "런처";
const MARK: u16 = 0x7153;
const FOLDER_CAP: usize = 64;
const LIST_NAME: &str = "pane-folders.txt";
const RELEASE_MARK: &str = "quick-access-released";
const HIDE_ICONS_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\HideDesktopIcons\\NewStartPanel";

pub fn accept_folders(raw: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = Vec::new();
    for item in raw {
        if out.len() >= FOLDER_CAP {
            break;
        }
        let Some(path) = checked_dir(item) else {
            continue;
        };
        let text = path.to_string_lossy().replace('/', "\\");
        let key = folder_key(&text);
        if key.is_empty() || seen.iter().any(|have: &String| have == &key) {
            continue;
        }
        seen.push(key);
        out.push(text);
    }
    out
}

pub fn checked_dir(raw: &str) -> Option<PathBuf> {
    let trimmed = trim_dir(raw);
    if trimmed.is_empty() || trimmed.len() > 1024 || trimmed.chars().any(|ch| ch.is_control()) {
        return None;
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() || !path.is_dir() {
        return None;
    }
    Some(path)
}

pub fn item_bytes(path: &str) -> Option<Vec<u8>> {
    let text = trim_dir(path);
    if text.is_empty() || text.len() > 1024 || text.chars().any(|ch| ch.is_control()) {
        return None;
    }
    let raw = text.as_bytes();
    let mut size = 4 + raw.len();
    if size % 2 == 1 {
        size += 1;
    }
    if size > u16::MAX as usize {
        return None;
    }
    let mut buf = vec![0u8; size];
    buf[0..2].copy_from_slice(&(size as u16).to_le_bytes());
    buf[2..4].copy_from_slice(&MARK.to_le_bytes());
    buf[4..4 + raw.len()].copy_from_slice(raw);
    Some(buf)
}

pub fn path_from_item(bytes: &[u8]) -> Option<&str> {
    if bytes.len() < 5 || bytes.len() > u16::MAX as usize {
        return None;
    }
    let size = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    if size != bytes.len() {
        return None;
    }
    let mark = u16::from_le_bytes([bytes[2], bytes[3]]);
    if mark != MARK {
        return None;
    }
    let body = &bytes[4..];
    let end = body.iter().position(|byte| *byte == 0).unwrap_or(body.len());
    let text = std::str::from_utf8(&body[..end]).ok()?;
    if text.is_empty() || text.len() > 1024 || text.chars().any(|ch| ch.is_control()) {
        return None;
    }
    Some(text)
}

pub fn read_folders() -> Vec<String> {
    let Ok(path) = list_file() else {
        return Vec::new();
    };
    let Ok(meta) = fs::metadata(&path) else {
        return Vec::new();
    };
    if !meta.is_file() || meta.len() > 64 * 1024 {
        return Vec::new();
    }
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    accept_folders(
        &text
            .lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>(),
    )
}

pub fn release_pending() -> bool {
    marker_file().map(|path| !path.is_file()).unwrap_or(false)
}

pub fn mark_released() -> Result<(), &'static str> {
    let path = marker_file()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| "이전 고정을 끝내지 못했습니다.")?;
    }
    fs::write(&path, b"").map_err(|_| "이전 고정을 끝내지 못했습니다.")
}

/// `dll32`가 있으면 32비트 프로그램의 저장 창에도 같은 항목을 둔다.
pub fn apply(enabled: bool, raw: &[String], dll: &Path, dll32: Option<&Path>) -> Result<(), &'static str> {
    let folders = if enabled { accept_folders(raw) } else { Vec::new() };
    let next = folders.join("\n");
    let list = list_file()?;
    if let Some(parent) = list.parent() {
        fs::create_dir_all(parent).map_err(|_| "탐색기 항목을 두지 못했습니다.")?;
    }
    let previous = fs::read_to_string(&list).unwrap_or_default().replace("\r\n", "\n");
    let previous = previous.trim_end_matches(['\n', '\r']);
    let list_changed = previous != next;
    if list_changed {
        write_list(&list, &next)?;
    }
    let reg_changed = if enabled {
        own_dll(dll)?;
        let mut changed = ensure_registered(dll, false)?;
        if let Some(dll32) = dll32 {
            own_dll(dll32)?;
            changed |= ensure_registered(dll32, true)?;
        }
        changed
    } else {
        remove_registered()
    };
    if list_changed || reg_changed {
        notify();
    }
    Ok(())
}

fn trim_dir(raw: &str) -> &str {
    let trimmed = raw.trim();
    if trimmed.len() <= 3 {
        return trimmed;
    }
    trimmed.trim_end_matches(['\\', '/'])
}

fn folder_key(path: &str) -> String {
    trim_dir(path).to_lowercase()
}

fn data_dir() -> Result<PathBuf, &'static str> {
    let root = std::env::var_os("APPDATA").ok_or("탐색기 항목을 두지 못했습니다.")?;
    Ok(PathBuf::from(root).join("com.edulauncher.app"))
}

fn list_file() -> Result<PathBuf, &'static str> {
    Ok(data_dir()?.join(LIST_NAME))
}

fn marker_file() -> Result<PathBuf, &'static str> {
    Ok(data_dir()?.join(RELEASE_MARK))
}

fn write_list(path: &Path, body: &str) -> Result<(), &'static str> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, body).map_err(|_| "탐색기 항목을 두지 못했습니다.")?;
    let _ = fs::remove_file(path);
    if fs::rename(&tmp, path).is_err() {
        let _ = fs::remove_file(&tmp);
        return Err("탐색기 항목을 두지 못했습니다.");
    }
    Ok(())
}

fn own_dll(path: &Path) -> Result<(), &'static str> {
    let name = path.file_name().and_then(|item| item.to_str()).unwrap_or("");
    let known = name.eq_ignore_ascii_case("ailauncher_pane.dll") || name.eq_ignore_ascii_case("ailauncher_pane32.dll");
    if !path.is_absolute() || !known || !path.is_file() {
        return Err("탐색기 항목을 준비하지 못했습니다.");
    }
    Ok(())
}

/// 런처 항목에 보일 그림. DLL 옆에 설치된 런처 실행 파일의 아이콘을 쓴다.
fn icon_value(dll: &Path) -> Option<String> {
    let exe = dll.with_file_name("AILauncher.exe");
    exe.is_file().then(|| format!("{},0", exe.to_string_lossy().replace('/', "\\")))
}

// 32비트 프로그램은 Classes를 Wow6432Node 아래에서 읽는다. NameSpace 키는 함께 쓴다.
fn class_key(wow: bool) -> String {
    let view = if wow { "Wow6432Node\\" } else { "" };
    format!("Software\\Classes\\{view}CLSID\\{PANE_CLASS}")
}

fn server_key(wow: bool) -> String {
    format!("{}\\InProcServer32", class_key(wow))
}

fn shell_key(wow: bool) -> String {
    format!("{}\\ShellFolder", class_key(wow))
}

fn name_key() -> String {
    format!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Desktop\\NameSpace\\{PANE_CLASS}")
}

fn ensure_registered(dll: &Path, wow: bool) -> Result<bool, &'static str> {
    // NameSpace에 등록한 항목은 바탕화면에도 보여, 탐색기 왼쪽에만 남도록 숨긴다.
    // 이미 등록해 둔 PC에도 적용되게 아래의 이른 반환보다 앞에 둔다.
    let hidden = hide_on_desktop()?;
    let wanted = dll.to_string_lossy().replace('/', "\\");
    let current = read_sz(&server_key(wow));
    let icon_key = format!("{}\\DefaultIcon", class_key(wow));
    let icon = icon_value(dll);
    let same_icon = icon.is_none() || read_sz(&icon_key) == icon;
    if current.as_deref() == Some(wanted.as_str()) && same_icon && key_exists(&name_key()) {
        return Ok(hidden);
    }
    let attrs = root_attributes();
    write_sz(&class_key(wow), "", ROOT_LABEL)?;
    write_dword(&class_key(wow), "System.IsPinnedToNameSpaceTree", 1)?;
    write_sz(&server_key(wow), "", &wanted)?;
    write_sz(&server_key(wow), "ThreadingModel", "Apartment")?;
    write_dword(&shell_key(wow), "Attributes", attrs)?;
    if let Some(icon) = &icon {
        write_sz(&icon_key, "", icon)?;
    }
    write_sz(&name_key(), "", ROOT_LABEL)?;
    Ok(true)
}

fn root_attributes() -> u32 {
    SFGAO_FOLDER.0 | SFGAO_HASSUBFOLDER.0 | SFGAO_BROWSABLE.0 | SFGAO_FILESYSANCESTOR.0 | SFGAO_STORAGEANCESTOR.0
}

fn remove_registered() -> bool {
    let had = key_exists(&class_key(false)) || key_exists(&class_key(true)) || key_exists(&name_key());
    delete_key(&class_key(false));
    delete_key(&class_key(true));
    delete_key(&name_key());
    show_on_desktop();
    had
}

/// 새로 숨겼으면 true.
fn hide_on_desktop() -> Result<bool, &'static str> {
    let sub = utf16z(HIDE_ICONS_KEY);
    let name = utf16z(PANE_CLASS);
    let mut value = 0u32;
    let mut size = 4u32;
    let err = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(sub.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut size),
        )
    };
    if err == ERROR_SUCCESS && value == 1 {
        return Ok(false);
    }
    write_dword(HIDE_ICONS_KEY, PANE_CLASS, 1)?;
    Ok(true)
}

fn show_on_desktop() {
    let sub = utf16z(HIDE_ICONS_KEY);
    let name = utf16z(PANE_CLASS);
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, PCWSTR(sub.as_ptr()), PCWSTR(name.as_ptr()));
    }
}

fn notify() {
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
}

struct OpenKey(HKEY);

impl Drop for OpenKey {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn create_key(sub: &str) -> Result<OpenKey, &'static str> {
    let name = utf16z(sub);
    let mut key = HKEY::default();
    let err = unsafe { RegCreateKeyW(HKEY_CURRENT_USER, PCWSTR(name.as_ptr()), &mut key) };
    if err != ERROR_SUCCESS {
        return Err("탐색기 항목을 두지 못했습니다.");
    }
    Ok(OpenKey(key))
}

fn write_sz(sub: &str, name: &str, value: &str) -> Result<(), &'static str> {
    let key = create_key(sub)?;
    let wide_name = utf16z(name);
    let wide_value = utf16z(value);
    let bytes = unsafe {
        std::slice::from_raw_parts(wide_value.as_ptr() as *const u8, wide_value.len() * 2)
    };
    let err = unsafe {
        RegSetValueExW(
            key.0,
            PCWSTR(wide_name.as_ptr()),
            None,
            REG_SZ,
            Some(bytes),
        )
    };
    if err != ERROR_SUCCESS {
        return Err("탐색기 항목을 두지 못했습니다.");
    }
    Ok(())
}

fn write_dword(sub: &str, name: &str, value: u32) -> Result<(), &'static str> {
    let key = create_key(sub)?;
    let wide_name = utf16z(name);
    let bytes = value.to_le_bytes();
    let err = unsafe {
        RegSetValueExW(
            key.0,
            PCWSTR(wide_name.as_ptr()),
            None,
            REG_DWORD,
            Some(&bytes),
        )
    };
    if err != ERROR_SUCCESS {
        return Err("탐색기 항목을 두지 못했습니다.");
    }
    Ok(())
}

fn read_sz(sub: &str) -> Option<String> {
    let wide = utf16z(sub);
    let mut key = HKEY::default();
    let err = unsafe {
        RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(wide.as_ptr()), None, KEY_READ, &mut key)
    };
    if err != ERROR_SUCCESS {
        return None;
    }
    let opened = OpenKey(key);
    let empty = utf16z("");
    let mut kind = REG_SZ;
    let mut bytes = [0u8; 2048];
    let mut size = bytes.len() as u32;
    let err = unsafe {
        RegQueryValueExW(
            opened.0,
            PCWSTR(empty.as_ptr()),
            None,
            Some(&mut kind),
            Some(bytes.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if err != ERROR_SUCCESS || kind != REG_SZ || size < 2 {
        return None;
    }
    let count = ((size as usize) / 2).saturating_sub(1);
    let units = unsafe { std::slice::from_raw_parts(bytes.as_ptr() as *const u16, count.min(bytes.len() / 2)) };
    Some(String::from_utf16_lossy(units).trim_end_matches('\u{0}').to_string())
}

fn key_exists(sub: &str) -> bool {
    let wide = utf16z(sub);
    let mut key = HKEY::default();
    let err = unsafe {
        RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(wide.as_ptr()), None, KEY_READ, &mut key)
    };
    if err != ERROR_SUCCESS {
        return false;
    }
    unsafe {
        let _ = RegCloseKey(key);
    }
    true
}

fn delete_key(sub: &str) {
    let wide = utf16z(sub);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(wide.as_ptr()));
    }
}

fn utf16z(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::{accept_folders, class_key, icon_value, item_bytes, own_dll, path_from_item};

    #[test]
    fn drops_paths_that_are_not_folders() {
        let kept = accept_folders(&["".into(), "docs".into(), "C:\\no-such-launcher-folder".into()]);
        assert!(kept.is_empty());
    }

    #[test]
    fn keeps_a_real_directory() {
        let dir = std::env::temp_dir().join(format!("pane-tree-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let kept = accept_folders(&[dir.display().to_string(), "docs".into()]);
        let _ = std::fs::remove_dir(&dir);
        assert_eq!(kept.len(), 1);
    }

    #[test]
    fn item_roundtrip() {
        let bytes = item_bytes("C:\\Work").expect("bytes");
        assert_eq!(path_from_item(&bytes), Some("C:\\Work"));
        assert!(path_from_item(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn both_views_are_separate() {
        assert_ne!(class_key(false), class_key(true));
        assert!(class_key(true).starts_with("Software\\Classes\\Wow6432Node\\CLSID\\"));
    }

    #[test]
    fn accepts_the_32bit_dll_name() {
        let dir = std::env::temp_dir().join(format!("pane-dll-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dll = dir.join("ailauncher_pane32.dll");
        std::fs::write(&dll, b"").unwrap();
        let ok = own_dll(&dll).is_ok();
        let _ = std::fs::remove_file(&dll);
        let _ = std::fs::remove_dir(&dir);
        assert!(ok);
    }

    #[test]
    fn root_icon_is_the_launcher_beside_the_dll() {
        let dir = std::env::temp_dir().join(format!("pane-icon-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dll = dir.join("ailauncher_pane.dll");
        assert_eq!(icon_value(&dll), None);
        let exe = dir.join("AILauncher.exe");
        std::fs::write(&exe, b"").unwrap();
        let value = icon_value(&dll);
        let _ = std::fs::remove_file(&exe);
        let _ = std::fs::remove_dir(&dir);
        assert_eq!(value, Some(format!("{},0", exe.display())));
    }
}
