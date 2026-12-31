//! 「컴퓨터 이름/도메인 변경」 창만 보이게 연다. 이름을 적거나 저장하는 일은 하지 않는다.
//! 시스템 속성은 관리자 권한 창이라, 권한을 올린 런처 자신이 열고 [변경] 단추를 한 번 누른다.

use std::path::Path;
use std::thread;
use std::time::Duration;
use windows::core::{w, BOOL, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GetClassNameW, GetWindow, GetWindowTextW, GetWindowThreadProcessId, IsWindow,
    IsWindowVisible, PostMessageW, SetForegroundWindow, ShowWindow, BM_CLICK, GW_OWNER, SW_HIDE, SW_SHOWNORMAL,
    WM_CLOSE,
};

pub const HELPER_FLAG: &str = "--rename-pc-dialog";
const PROPERTIES: &str = r"C:\Windows\System32\SystemPropertiesComputerName.exe";

/// 권한 확인 창(UAC)을 띄워 도우미를 실행한다. 사용자가 취소하면 false.
pub fn request(exe: &Path) -> bool {
    let file = HSTRING::from(exe.as_os_str());
    let flag = HSTRING::from(HELPER_FLAG);
    let shown = unsafe { ShellExecuteW(None, w!("runas"), &file, &flag, PCWSTR::null(), SW_SHOWNORMAL) };
    // ShellExecuteW는 32보다 큰 값이면 성공이다.
    shown.0 as isize > 32
}

/// 권한이 올라간 도우미가 할 일. 정해진 Windows 프로그램 하나를 열고 [변경]을 누른다.
pub fn run_helper() {
    let Ok(child) = std::process::Command::new(PROPERTIES).spawn() else {
        return;
    };
    for _ in 0..100 {
        thread::sleep(Duration::from_millis(100));
        let Some((sheet, button)) = change_button(child.id()) else {
            continue;
        };
        unsafe {
            let _ = SetForegroundWindow(sheet);
            let _ = PostMessageW(Some(button), BM_CLICK, WPARAM(0), LPARAM(0));
        }
        show_only_change_dialog(sheet);
        return;
    }
}

/// 변경 창이 뜨면 뒤의 시스템 속성을 숨기고, 변경 창이 닫히면 시스템 속성도 닫는다.
/// 변경 창이 뜨지 않으면 숨기지 않는다. 보이지 않는 창이 남지 않게 하기 위해서다.
fn show_only_change_dialog(sheet: HWND) {
    let Some(dialog) = (0..50).find_map(|_| {
        thread::sleep(Duration::from_millis(100));
        owned_by(sheet)
    }) else {
        return;
    };
    let _ = unsafe { ShowWindow(sheet, SW_HIDE) };
    let _ = unsafe { SetForegroundWindow(dialog) };
    while unsafe { IsWindow(Some(dialog)) }.as_bool() && unsafe { IsWindowVisible(dialog) }.as_bool() {
        thread::sleep(Duration::from_millis(200));
    }
    // 이름을 바꿨다면 닫을 때 Windows가 다시 시작할지 묻는다.
    let _ = unsafe { PostMessageW(Some(sheet), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}

fn owned_by(owner: HWND) -> Option<HWND> {
    unsafe extern "system" fn take(hwnd: HWND, data: LPARAM) -> BOOL {
        let seek = unsafe { &mut *(data.0 as *mut (HWND, Option<HWND>)) };
        if unsafe { IsWindowVisible(hwnd) }.as_bool() && unsafe { GetWindow(hwnd, GW_OWNER) }.is_ok_and(|found| found == seek.0) {
            seek.1 = Some(hwnd);
            return false.into();
        }
        true.into()
    }
    let mut seek: (HWND, Option<HWND>) = (owner, None);
    let _ = unsafe { EnumWindows(Some(take), LPARAM(&mut seek as *mut (HWND, Option<HWND>) as isize)) };
    seek.1
}

fn is_change_label(text: &str) -> bool {
    let plain = text.replace('&', "");
    plain.starts_with("변경") || plain.starts_with("Change")
}

struct Seek {
    pid: u32,
    sheet: HWND,
    button: Option<HWND>,
}

fn change_button(pid: u32) -> Option<(HWND, HWND)> {
    unsafe extern "system" fn child(hwnd: HWND, seek: LPARAM) -> BOOL {
        let seek = unsafe { &mut *(seek.0 as *mut Seek) };
        let mut class = [0_u16; 16];
        let class_len = unsafe { GetClassNameW(hwnd, &mut class) }.max(0) as usize;
        let mut text = [0_u16; 32];
        let text_len = unsafe { GetWindowTextW(hwnd, &mut text) }.max(0) as usize;
        if String::from_utf16_lossy(&class[..class_len]).eq_ignore_ascii_case("Button")
            && unsafe { IsWindowVisible(hwnd) }.as_bool()
            && is_change_label(&String::from_utf16_lossy(&text[..text_len]))
        {
            seek.button = Some(hwnd);
            return false.into();
        }
        true.into()
    }
    unsafe extern "system" fn top(hwnd: HWND, data: LPARAM) -> BOOL {
        let seek = unsafe { &mut *(data.0 as *mut Seek) };
        let mut owner = 0_u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut owner)) };
        if owner == seek.pid && unsafe { IsWindowVisible(hwnd) }.as_bool() {
            seek.sheet = hwnd;
            let _ = unsafe { EnumChildWindows(Some(hwnd), Some(child), data) };
        }
        seek.button.is_none().into()
    }

    let mut seek = Seek { pid, sheet: HWND::default(), button: None };
    // 찾아서 멈추면 오류를 돌려주므로 결과는 seek으로 본다.
    let _ = unsafe { EnumWindows(Some(top), LPARAM(&mut seek as *mut Seek as isize)) };
    seek.button.map(|button| (seek.sheet, button))
}

#[cfg(test)]
mod tests {
    use super::is_change_label;

    #[test]
    fn presses_only_the_change_button() {
        assert!(is_change_label("변경(&C)..."));
        assert!(is_change_label("&Change..."));
        assert!(!is_change_label("네트워크 ID(&N)..."));
        assert!(!is_change_label("확인"));
    }
}
