//! 이미 열려 있는 엑셀 파일의 셀을 선택해 보여 준다.
//! 실행 중인 엑셀에 붙어서 통합 문서 안의 셀을 고르기만 한다. 내용을 고치거나 저장하지 않고, 엑셀을 새로 띄우지 않는다.
//! 윈도우가 정한 표준 연결 방식(COM 자동화)만 쓰고 새 패키지는 쓰지 않는다.

use std::path::Path;

/// 선택 결과. note는 사용자에게 그대로 보여 줄 한 줄이다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub ok: bool,
    pub note: String,
}

impl Outcome {
    fn done(note: impl Into<String>) -> Self {
        Self { ok: true, note: note.into() }
    }

    fn fail(note: impl Into<String>) -> Self {
        Self { ok: false, note: note.into() }
    }
}

/// 한 번에 고를 수 있는 칸 수. 주소 문자열이 엑셀의 길이 제한(255자)을 넘지 않게 한다.
pub const MAX_CELLS: usize = 40;

/// 열 번호(1부터)를 A, B, ... Z, AA처럼 바꾼다.
fn column_letters(mut col: u32) -> String {
    let mut letters = Vec::new();
    while col > 0 {
        let rest = (col - 1) % 26;
        letters.push((b'A' + rest as u8) as char);
        col = (col - 1) / 26;
    }
    letters.iter().rev().collect()
}

/// (행, 열) 목록을 엑셀 주소(E3,E4)로 만든다.
fn address_of(cells: &[(u32, u32)]) -> String {
    cells.iter().take(MAX_CELLS).map(|(row, col)| format!("{}{}", column_letters(*col), row)).collect::<Vec<_>>().join(",")
}

fn same_file(left: &str, right: &Path) -> bool {
    fn norm(text: &str) -> String {
        text.trim_start_matches(r"\\?\").replace('/', "\\").to_lowercase()
    }
    norm(left) == norm(&right.to_string_lossy())
}

#[cfg(windows)]
pub fn excel_available() -> bool {
    use windows::core::w;
    use windows::Win32::System::Com::CLSIDFromProgID;
    unsafe { CLSIDFromProgID(w!("Excel.Application")).is_ok() }
}

#[cfg(not(windows))]
pub fn excel_available() -> bool {
    false
}

/// 열려 있는 엑셀에서 path 통합 문서의 시트(sheet_name)의 cells(행, 열)를 고른다.
#[cfg(windows)]
pub fn select_cells(path: &Path, sheet_name: &str, cells: &[(u32, u32)]) -> Outcome {
    if cells.is_empty() {
        return Outcome::fail("선택할 칸이 없습니다.");
    }
    let _com = win::ComScope::enter();
    match win::select(path, sheet_name, cells) {
        Ok(outcome) => outcome,
        Err(note) => Outcome::fail(note),
    }
}

#[cfg(not(windows))]
pub fn select_cells(_path: &Path, _sheet_name: &str, _cells: &[(u32, u32)]) -> Outcome {
    Outcome::fail("이 PC에서는 엑셀 칸 선택을 쓸 수 없습니다.")
}

#[cfg(windows)]
mod win {
    use super::{address_of, same_file, Outcome};
    use std::path::Path;
    use windows::core::{w, BSTR, GUID, HSTRING, PCWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CLSIDFromProgID, CoInitializeEx, CoUninitialize, CreateFileMoniker, GetRunningObjectTable, IDispatch, COINIT_APARTMENTTHREADED,
        DISPATCH_FLAGS, DISPATCH_METHOD, DISPATCH_PROPERTYGET, DISPPARAMS, EXCEPINFO,
    };
    use windows::Win32::System::Ole::GetActiveObject;
    use windows::Win32::System::Variant::{VARIANT, VT_DISPATCH};
    use windows::Win32::UI::WindowsAndMessaging::{IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE};

    /// 이 스레드의 COM 사용 범위. 끝나면 정리한다.
    pub struct ComScope(bool);

    impl ComScope {
        pub fn enter() -> Self {
            Self(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() })
        }
    }

    impl Drop for ComScope {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    /// 이름으로 속성을 읽고 메서드를 부르는 얇은 겉포장.
    struct Obj(IDispatch);

    impl Obj {
        fn id_of(&self, name: &str) -> Result<i32, ()> {
            let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let names = [PCWSTR(wide.as_ptr())];
            let mut id = 0i32;
            unsafe { self.0.GetIDsOfNames(&GUID::zeroed(), names.as_ptr(), 1, 0x0800, &mut id) }.map_err(|_| ())?;
            Ok(id)
        }

        fn invoke(&self, name: &str, flags: DISPATCH_FLAGS, args: Vec<VARIANT>) -> Result<VARIANT, ()> {
            let id = self.id_of(name)?;
            // 인자는 뒤에서부터 넘긴다.
            let mut reversed: Vec<VARIANT> = args.into_iter().rev().collect();
            let params = DISPPARAMS {
                rgvarg: if reversed.is_empty() { std::ptr::null_mut() } else { reversed.as_mut_ptr() },
                rgdispidNamedArgs: std::ptr::null_mut(),
                cArgs: reversed.len() as u32,
                cNamedArgs: 0,
            };
            let mut result = VARIANT::default();
            let mut excep = EXCEPINFO::default();
            unsafe { self.0.Invoke(id, &GUID::zeroed(), 0x0800, flags, &params, Some(&mut result), Some(&mut excep), None) }.map_err(|_| ())?;
            Ok(result)
        }

        fn get(&self, name: &str) -> Result<VARIANT, ()> {
            self.invoke(name, DISPATCH_PROPERTYGET, Vec::new())
        }

        fn call(&self, name: &str, args: Vec<VARIANT>) -> Result<VARIANT, ()> {
            self.invoke(name, DISPATCH_METHOD | DISPATCH_PROPERTYGET, args)
        }

        fn object(&self, name: &str, args: Vec<VARIANT>) -> Result<Obj, ()> {
            as_object(&self.call(name, args)?)
        }
    }

    fn as_object(value: &VARIANT) -> Result<Obj, ()> {
        unsafe {
            let inner = &*value.Anonymous.Anonymous;
            if inner.vt != VT_DISPATCH {
                return Err(());
            }
            (*inner.Anonymous.pdispVal).clone().map(Obj).ok_or(())
        }
    }

    fn as_text(value: &VARIANT) -> String {
        BSTR::try_from(value).map(|text| text.to_string()).unwrap_or_default()
    }

    fn as_number(value: &VARIANT) -> i32 {
        i32::try_from(value).unwrap_or(0)
    }

    fn running_excel() -> Option<Obj> {
        unsafe {
            let clsid = CLSIDFromProgID(w!("Excel.Application")).ok()?;
            let mut unknown = None;
            GetActiveObject(&clsid, None, &mut unknown).ok()?;
            let dispatch: IDispatch = windows::core::Interface::cast(&unknown?).ok()?;
            Some(Obj(dispatch))
        }
    }

    /// 엑셀이 열어 둔 파일은 실행 중인 객체 목록에 파일 이름으로 올라 있다. 그 이름으로 통합 문서를 바로 찾는다.
    /// 엑셀 프로그램 자체는 사용자가 한 번 만져야 목록에 오르기도 해서, 파일 이름으로 찾는 쪽이 더 확실하다.
    fn workbook_by_file_name(path: &Path) -> Option<Obj> {
        unsafe {
            let table = GetRunningObjectTable(0).ok()?;
            let text = path.to_string_lossy().trim_start_matches(r"\\?\").replace('/', "\\");
            let moniker = CreateFileMoniker(&HSTRING::from(text)).ok()?;
            let unknown = table.GetObject(&moniker).ok()?;
            let dispatch: IDispatch = windows::core::Interface::cast(&unknown).ok()?;
            Some(Obj(dispatch))
        }
    }

    /// 목록에서 못 찾았을 때를 위한 예비 길: 실행 중인 엑셀에 붙어 열린 통합 문서를 훑는다.
    fn workbook_by_scan(app: &Obj, path: &Path) -> Option<Obj> {
        let books = app.object("Workbooks", Vec::new()).ok()?;
        let count = books.get("Count").map(|value| as_number(&value)).unwrap_or(0);
        for index in 1..=count {
            let Ok(item) = books.object("Item", vec![VARIANT::from(index)]) else {
                continue;
            };
            let Ok(full) = item.get("FullName") else {
                continue;
            };
            if same_file(&as_text(&full), path) {
                return Some(item);
            }
        }
        None
    }

    pub fn select(path: &Path, sheet_name: &str, cells: &[(u32, u32)]) -> Result<Outcome, String> {
        let app = running_excel();
        let found = workbook_by_file_name(path).or_else(|| app.as_ref().and_then(|app| workbook_by_scan(app, path)));
        let Some(book) = found else {
            let protected = app
                .as_ref()
                .and_then(|app| app.object("ProtectedViewWindows", Vec::new()).ok())
                .and_then(|windows| windows.get("Count").ok())
                .map(|value| as_number(&value))
                .unwrap_or(0);
            return Err(if protected > 0 {
                "제한된 보기에서는 선택할 수 없습니다. 엑셀에서 '편집 허용'을 누른 뒤 다시 눌러 주세요.".into()
            } else {
                "엑셀에서 이 파일이 열려 있지 않습니다. 열려 있다면 제한된 보기일 수 있으니 '편집 허용'을 누른 뒤 다시 눌러 주세요.".into()
            });
        };
        let app = match app {
            Some(app) => app,
            None => book.object("Application", Vec::new()).map_err(|_| "엑셀 프로그램에 연결하지 못했습니다.".to_string())?,
        };
        let sheets = book.object("Worksheets", Vec::new()).map_err(|_| "시트 목록을 읽지 못했습니다.".to_string())?;
        let sheet = sheets
            .object("Item", vec![VARIANT::from(sheet_name)])
            .map_err(|_| "엑셀에서 해당 시트를 찾지 못했습니다.".to_string())?;
        // -1은 보이는 시트다.
        if sheet.get("Visible").map(|value| as_number(&value)).unwrap_or(-1) != -1 {
            return Err("숨겨진 시트라 선택할 수 없습니다.".into());
        }
        sheet.call("Activate", Vec::new()).map_err(|_| "시트를 열지 못했습니다. 엑셀에서 입력 중이면 끝낸 뒤 다시 눌러 주세요.".to_string())?;
        let range = sheet
            .object("Range", vec![VARIANT::from(address_of(cells).as_str())])
            .map_err(|_| "칸 위치를 찾지 못했습니다.".to_string())?;
        range
            .call("Select", Vec::new())
            .map_err(|_| "숨겨진 행·열이거나 보호된 시트라 선택하지 못했습니다.".to_string())?;
        if let Ok(hwnd) = app.get("Hwnd") {
            let handle = HWND(as_number(&hwnd) as isize as *mut core::ffi::c_void);
            unsafe {
                if IsIconic(handle).as_bool() {
                    let _ = ShowWindow(handle, SW_RESTORE);
                }
                let _ = SetForegroundWindow(handle);
            }
        }
        let shown = cells.len().min(super::MAX_CELLS);
        Ok(Outcome::done(format!("엑셀에서 {shown}칸을 선택했습니다.")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_are_lettered_like_excel() {
        assert_eq!(column_letters(1), "A");
        assert_eq!(column_letters(26), "Z");
        assert_eq!(column_letters(27), "AA");
        assert_eq!(column_letters(52), "AZ");
        assert_eq!(column_letters(703), "AAA");
    }

    #[test]
    fn address_lists_cells_and_stays_short() {
        assert_eq!(address_of(&[(3, 5), (4, 5), (12, 28)]), "E3,E4,AB12");
        let many: Vec<(u32, u32)> = (1..=100).map(|row| (row, 27)).collect();
        let address = address_of(&many);
        assert_eq!(address.split(',').count(), MAX_CELLS);
        assert!(address.len() < 255, "{}", address.len());
    }

    #[test]
    fn same_file_ignores_case_slashes_and_long_path_prefix() {
        assert!(same_file(r"C:\Docs\명단.xlsx", Path::new("c:/docs/명단.XLSX")));
        assert!(same_file(r"\\?\C:\Docs\a.xlsx", Path::new(r"C:\Docs\a.xlsx")));
        assert!(!same_file(r"C:\Docs\a.xlsx", Path::new(r"C:\Other\a.xlsx")));
    }

    /// 실제 엑셀에서 칸을 고르는 수동 시험. 엑셀에 EDU_EXCEL_TEST_PATH 파일을 열어 둔 상태에서 돌린다.
    #[test]
    #[ignore]
    fn real_excel_selects_cells() {
        let Ok(path) = std::env::var("EDU_EXCEL_TEST_PATH") else {
            eprintln!("EDU_EXCEL_TEST_PATH가 없어 건너뜁니다.");
            return;
        };
        let sheet = std::env::var("EDU_EXCEL_TEST_SHEET").unwrap_or_else(|_| "Sheet1".into());
        let outcome = select_cells(Path::new(&path), &sheet, &[(2, 2), (3, 2), (4, 2)]);
        eprintln!("excel-select-test ok={} note={}", outcome.ok, outcome.note);
        assert!(outcome.ok, "{}", outcome.note);
    }
}
