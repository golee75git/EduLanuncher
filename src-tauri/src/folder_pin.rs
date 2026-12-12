//! 런처에 넣어 둔 폴더를 이 PC의 빠른 액세스에 두거나 뺀다.
//! 폴더와 그 안의 파일은 지우지 않는다.

use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;

use windows::core::PCWSTR;
use windows::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_INVOKEIDLIST, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

const PLACE: &str = "pintohome\0";
const TAKE: &str = "unpinfromhome\0";

pub fn checked_dir(raw: &str) -> Result<PathBuf, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 1024 || trimmed.chars().any(|ch| ch.is_control()) {
        return Err("이 폴더는 빠른 액세스에 둘 수 없습니다.");
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() || !path.is_dir() {
        return Err("이 폴더는 빠른 액세스에 둘 수 없습니다.");
    }
    Ok(path)
}

pub fn set_save_place(raw: &str, keep: bool) -> Result<(), &'static str> {
    let folder = checked_dir(raw)?;
    let mut wide: Vec<u16> = folder.as_os_str().encode_wide().collect();
    wide.push(0);
    let verb: Vec<u16> = if keep { PLACE } else { TAKE }.encode_utf16().collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_INVOKEIDLIST | SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(wide.as_ptr()),
        nShow: SW_HIDE.0,
        ..SHELLEXECUTEINFOW::default()
    };
    unsafe {
        ShellExecuteExW(&mut info).map_err(|_| {
            if keep {
                "빠른 액세스에 두지 못했습니다."
            } else {
                "빠른 액세스에서 빼지 못했습니다."
            }
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::checked_dir;

    #[test]
    fn rejects_a_path_that_is_not_a_folder() {
        assert!(checked_dir("").is_err());
        assert!(checked_dir("docs").is_err());
        assert!(checked_dir("C:\\no-such-launcher-folder").is_err());
    }
}
