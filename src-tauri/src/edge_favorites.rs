//! 열려 있는 Edge 창에 Ctrl+Shift+B 를 보내 즐겨찾기 모음을 켜거나 끈다.
//! Edge의 설정 파일과 정책은 읽거나 바꾸지 않는다.

use std::thread;
use std::time::Duration;
use windows::core::{BOOL, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_B,
    VK_CONTROL, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetForegroundWindow, GetWindow, GetWindowLongPtrW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow, GWL_EXSTYLE, GW_OWNER,
    SW_RESTORE, WS_EX_TOOLWINDOW,
};

pub fn toggle() -> Result<(), String> {
    let hwnd = front_edge_window().ok_or("Edge를 먼저 열어 주세요.")?;
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
    // 다른 프로그램에 키가 가지 않게, Edge가 맨 앞에 온 것을 본 뒤에만 보낸다.
    for _ in 0..20 {
        if unsafe { GetForegroundWindow() } == hwnd {
            thread::sleep(Duration::from_millis(60));
            return press_ctrl_shift_b();
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err("Edge 창을 앞으로 가져오지 못했습니다.".into())
}

fn is_edge_window(class: &str, exe_path: &str, title: &str, side_window: bool) -> bool {
    let exe = exe_path.rsplit('\\').next().unwrap_or_default();
    !side_window && class == "Chrome_WidgetWin_1" && !title.is_empty() && exe.eq_ignore_ascii_case("msedge.exe")
}

/// EnumWindows는 위에 있는 창부터 주므로 첫 번째가 가장 최근에 쓴 Edge 창이다.
fn front_edge_window() -> Option<HWND> {
    unsafe extern "system" fn take(hwnd: HWND, found: LPARAM) -> BOOL {
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return true.into();
        }
        let owned = unsafe { GetWindow(hwnd, GW_OWNER) }.is_ok_and(|owner| !owner.is_invalid());
        let tool = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW.0 != 0;
        let mut class = [0_u16; 64];
        let class_len = unsafe { GetClassNameW(hwnd, &mut class) }.max(0) as usize;
        let mut title = [0_u16; 8];
        let title_len = unsafe { GetWindowTextW(hwnd, &mut title) }.max(0) as usize;
        if is_edge_window(
            &String::from_utf16_lossy(&class[..class_len]),
            &exe_of(hwnd),
            &String::from_utf16_lossy(&title[..title_len]),
            owned || tool,
        ) {
            unsafe { *(found.0 as *mut Option<HWND>) = Some(hwnd) };
            return false.into();
        }
        true.into()
    }

    let mut found: Option<HWND> = None;
    // 찾아서 멈추면 EnumWindows가 오류를 돌려주므로 결과는 found로 본다.
    let _ = unsafe { EnumWindows(Some(take), LPARAM(&mut found as *mut Option<HWND> as isize)) };
    found
}

fn exe_of(hwnd: HWND) -> String {
    let mut pid = 0_u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
        return String::new();
    };
    let mut buffer = [0_u16; 1024];
    let mut length = buffer.len() as u32;
    let asked =
        unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut length) };
    let _ = unsafe { CloseHandle(process) };
    match asked {
        Ok(()) => String::from_utf16_lossy(&buffer[..length as usize]),
        Err(_) => String::new(),
    }
}

fn press_ctrl_shift_b() -> Result<(), String> {
    let key = |code: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: code, dwFlags: flags, ..Default::default() },
        },
    };
    let down = KEYBD_EVENT_FLAGS(0);
    let inputs = [
        key(VK_CONTROL, down),
        key(VK_SHIFT, down),
        key(VK_B, down),
        key(VK_B, KEYEVENTF_KEYUP),
        key(VK_SHIFT, KEYEVENTF_KEYUP),
        key(VK_CONTROL, KEYEVENTF_KEYUP),
    ];
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        return Err("Edge에 키를 보내지 못했습니다.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_edge_window;

    const EDGE: &str = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";

    #[test]
    fn takes_only_edge_browser_window() {
        assert!(is_edge_window("Chrome_WidgetWin_1", EDGE, "업무 - Microsoft Edge", false));
        assert!(is_edge_window("Chrome_WidgetWin_1", &EDGE.to_uppercase(), "업무", false));
        assert!(!is_edge_window("Chrome_WidgetWin_1", r"C:\Apps\chrome.exe", "업무", false));
        assert!(!is_edge_window("Chrome_WidgetWin_1", r"C:\Apps\notmsedge.exe", "업무", false));
        assert!(!is_edge_window("Chrome_WidgetWin_0", EDGE, "업무", false));
        assert!(!is_edge_window("Chrome_WidgetWin_1", EDGE, "", false));
        assert!(!is_edge_window("Chrome_WidgetWin_1", EDGE, "업무", true));
    }
}
