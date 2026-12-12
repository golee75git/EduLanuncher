//! 탐색기가 이 사용자 계정에서 불러 런처 아래 폴더를 보여 준다.
//! 항목을 지워도 PC의 폴더와 파일은 지우지 않는다.

#![allow(non_snake_case)]

use std::cell::Cell;
use std::ffi::c_void;

use pane_tree::{item_bytes, path_from_item, read_folders, PANE_GUID, ROOT_LABEL};
use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_FAIL, E_INVALIDARG, E_NOINTERFACE, E_NOTIMPL,
    HWND, S_FALSE,
};
use windows::Win32::System::Com::{CoTaskMemAlloc, IBindCtx, IClassFactory, IClassFactory_Impl, IPersist_Impl};
use windows::Win32::System::SystemServices::{
    SFGAO_BROWSABLE, SFGAO_FILESYSANCESTOR, SFGAO_FILESYSTEM, SFGAO_FOLDER, SFGAO_HASSUBFOLDER, SFGAO_STORAGE,
};
use windows::Win32::UI::Shell::Common::{ITEMIDLIST, STRRET, STRRET_0, STRRET_WSTR};
use windows::Win32::UI::Shell::{
    IEnumIDList, IEnumIDList_Impl, IExtractIconA, IExtractIconW, IPersistFolder, IPersistFolder_Impl, IShellFolder, IShellFolder_Impl,
    ILFree, SHBindToParent, SHGetDesktopFolder, SHParseDisplayName, StrRetToBufW, SHCONTF_FOLDERS, SHCONTF_NONFOLDERS,
    SHGDNF, SHGDN_FORPARSING,
};
use windows::core::{implement, Interface, OutRef, PCWSTR, Ref, GUID, HRESULT, PWSTR};

// 저장·열기 창은 파일 시스템 표시가 없는 항목을 트리에서 뺀다.
const CHILD_ATTR: u32 = SFGAO_FOLDER.0
    | SFGAO_HASSUBFOLDER.0
    | SFGAO_BROWSABLE.0
    | SFGAO_STORAGE.0
    | SFGAO_FILESYSTEM.0
    | SFGAO_FILESYSANCESTOR.0;

#[implement(IClassFactory)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<'_, windows_core::IUnknown>,
        riid: *const GUID,
        result: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let root: windows_core::IUnknown = Root.into();
        unsafe { root.query(riid, result).ok() }
    }

    fn LockServer(&self, _lock: windows_core::BOOL) -> windows_core::Result<()> {
        Ok(())
    }
}

#[implement(IShellFolder, IPersistFolder)]
struct Root;

impl IPersist_Impl for Root_Impl {
    fn GetClassID(&self) -> windows_core::Result<GUID> {
        Ok(PANE_GUID)
    }
}

impl IPersistFolder_Impl for Root_Impl {
    fn Initialize(&self, _pidl: *const ITEMIDLIST) -> windows_core::Result<()> {
        Ok(())
    }
}

impl IShellFolder_Impl for Root_Impl {
    fn ParseDisplayName(
        &self,
        _hwnd: HWND,
        _bind: Ref<'_, IBindCtx>,
        name: &PCWSTR,
        _eaten: *const u32,
        pidl: *mut *mut ITEMIDLIST,
        attributes: *mut u32,
    ) -> windows_core::Result<()> {
        guard(|| {
            if pidl.is_null() || name.is_null() {
                return Err(E_INVALIDARG.into());
            }
            unsafe { *pidl = std::ptr::null_mut() };
            let text = unsafe { name.to_string() }.map_err(|_| windows_core::Error::from(E_INVALIDARG))?;
            let folder = find_folder(&text).ok_or_else(|| windows_core::Error::from(E_INVALIDARG))?;
            unsafe { *pidl = alloc_item(&folder)? };
            if !attributes.is_null() {
                unsafe { *attributes = CHILD_ATTR };
            }
            Ok(())
        })
    }

    fn EnumObjects(&self, _hwnd: HWND, flags: u32, out: OutRef<'_, IEnumIDList>) -> HRESULT {
        let folders = SHCONTF_FOLDERS.0 as u32;
        let files = SHCONTF_NONFOLDERS.0 as u32;
        let want_folders = flags == 0 || flags & folders != 0;
        let only_files = flags & files != 0 && flags & folders == 0;
        let names = if want_folders && !only_files { read_folders() } else { Vec::new() };
        let list: IEnumIDList = Listing { names, at: Cell::new(0) }.into();
        match out.write(Some(list)) {
            Ok(()) => HRESULT(0),
            Err(err) => err.into(),
        }
    }

    fn BindToObject(
        &self,
        pidl: *const ITEMIDLIST,
        bind: Ref<'_, IBindCtx>,
        riid: *const GUID,
        result: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        guard(|| open_real(pidl, bind.as_ref(), false, riid, result))
    }

    fn BindToStorage(
        &self,
        pidl: *const ITEMIDLIST,
        bind: Ref<'_, IBindCtx>,
        riid: *const GUID,
        result: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        guard(|| open_real(pidl, bind.as_ref(), true, riid, result))
    }

    fn CompareIDs(&self, param: windows::Win32::Foundation::LPARAM, left: *const ITEMIDLIST, right: *const ITEMIDLIST) -> HRESULT {
        // 첫 단계(넣어 둔 폴더)를 이름, 경로 순으로 견주고 같으면 그 아래 단계를 견준다.
        let key = |pidl| {
            (
                display_name(pidl).unwrap_or_default().to_lowercase(),
                path_text(pidl).unwrap_or_default().to_lowercase(),
            )
        };
        let order = key(left).cmp(&key(right)).then_with(|| rest(left).is_some().cmp(&rest(right).is_some()));
        if order.is_eq() {
            if let (Some(below_left), Some(below_right)) = (rest(left), rest(right)) {
                return match open_added(left) {
                    Ok(folder) => unsafe { folder.CompareIDs(param, below_left, below_right) },
                    Err(err) => err.into(),
                };
            }
        }
        let code: u32 = match order {
            std::cmp::Ordering::Less => 0xFFFF,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        };
        HRESULT(code as i32)
    }

    fn CreateViewObject(&self, _hwnd: HWND, _riid: *const GUID, result: *mut *mut c_void) -> windows_core::Result<()> {
        if !result.is_null() {
            unsafe { *result = std::ptr::null_mut() };
        }
        Err(E_NOTIMPL.into())
    }

    fn GetAttributesOf(&self, count: u32, items: *const *const ITEMIDLIST, flags: *mut u32) -> windows_core::Result<()> {
        if flags.is_null() || (count > 0 && items.is_null()) {
            return Err(E_INVALIDARG.into());
        }
        let ask = unsafe { *flags };
        let mask = if ask == 0 { u32::MAX } else { ask };
        unsafe { *flags = mask & CHILD_ATTR };
        Ok(())
    }

    fn GetUIObjectOf(
        &self,
        hwnd: HWND,
        count: u32,
        items: *const *const ITEMIDLIST,
        riid: *const GUID,
        _reserved: *const u32,
        result: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        guard(|| {
            if result.is_null() {
                return Err(E_INVALIDARG.into());
            }
            unsafe { *result = std::ptr::null_mut() };
            // 아이콘만 넘긴다. 메뉴나 끌어놓기를 넘기면 실제 폴더를 지우거나 옮길 수 있다.
            let icon = !riid.is_null() && [IExtractIconA::IID, IExtractIconW::IID].contains(&unsafe { *riid });
            if count != 1 || items.is_null() || !icon {
                return Err(E_NOINTERFACE.into());
            }
            real_icon(hwnd, unsafe { *items }, riid, result)
        })
    }

    fn GetDisplayNameOf(&self, pidl: *const ITEMIDLIST, flags: SHGDNF, name: *mut STRRET) -> windows_core::Result<()> {
        guard(|| {
            if let Some(below) = rest(pidl) {
                return write_name(&name_below(&open_added(pidl)?, below, flags)?, name);
            }
            let text = if pidl.is_null() || item_size(pidl) == 0 {
                ROOT_LABEL.to_string()
            } else if flags.0 & SHGDN_FORPARSING.0 != 0 {
                path_text(pidl).ok_or_else(|| windows_core::Error::from(E_INVALIDARG))?
            } else {
                display_name(pidl).ok_or_else(|| windows_core::Error::from(E_INVALIDARG))?
            };
            write_name(&text, name)
        })
    }

    fn SetNameOf(
        &self,
        _hwnd: HWND,
        _pidl: *const ITEMIDLIST,
        _name: &PCWSTR,
        _flags: windows::Win32::UI::Shell::SHGDNF,
        renamed: *mut *mut ITEMIDLIST,
    ) -> windows_core::Result<()> {
        if !renamed.is_null() {
            unsafe { *renamed = std::ptr::null_mut() };
        }
        Err(E_NOTIMPL.into())
    }
}

#[implement(IEnumIDList)]
struct Listing {
    names: Vec<String>,
    at: Cell<usize>,
}

impl IEnumIDList_Impl for Listing_Impl {
    fn Next(&self, count: u32, items: *mut *mut ITEMIDLIST, fetched: *mut u32) -> HRESULT {
        if items.is_null() || count == 0 {
            return E_INVALIDARG;
        }
        let mut made = 0u32;
        while made < count {
            let index = self.at.get();
            if index >= self.names.len() {
                break;
            }
            self.at.set(index + 1);
            let Some(bytes) = item_bytes(&self.names[index]) else {
                continue;
            };
            match alloc_item(&self.names[index]) {
                Ok(pidl) => {
                    let _ = bytes;
                    unsafe { *items.add(made as usize) = pidl };
                    made += 1;
                }
                Err(_) => return E_FAIL,
            }
        }
        if !fetched.is_null() {
            unsafe { *fetched = made };
        }
        if made == count { HRESULT(0) } else { S_FALSE }
    }

    fn Skip(&self, count: u32) -> HRESULT {
        let next = self.at.get().saturating_add(count as usize);
        if next > self.names.len() {
            self.at.set(self.names.len());
            return S_FALSE;
        }
        self.at.set(next);
        HRESULT(0)
    }

    fn Reset(&self) -> HRESULT {
        self.at.set(0);
        HRESULT(0)
    }

    fn Clone(&self, out: OutRef<'_, IEnumIDList>) -> HRESULT {
        let copy: IEnumIDList = Listing {
            names: self.names.clone(),
            at: Cell::new(self.at.get()),
        }
        .into();
        match out.write(Some(copy)) {
            Ok(()) => HRESULT(0),
            Err(err) => err.into(),
        }
    }
}

fn guard(body: impl FnOnce() -> windows_core::Result<()>) -> windows_core::Result<()> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(result) => result,
        Err(_) => Err(E_FAIL.into()),
    }
}

fn find_folder(text: &str) -> Option<String> {
    let want = text.trim().trim_end_matches(['\\', '/']).to_lowercase();
    if want.is_empty() {
        return None;
    }
    read_folders().into_iter().find(|path| {
        let whole = path.to_lowercase();
        let short = path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(path)
            .to_lowercase();
        whole == want || short == want
    })
}

/// 넣어 둔 폴더를 열고, 그 아래 단계가 남아 있으면 실제 폴더에 이어서 맡긴다.
fn open_real(
    pidl: *const ITEMIDLIST,
    bind: Option<&IBindCtx>,
    storage: bool,
    riid: *const GUID,
    result: *mut *mut c_void,
) -> windows_core::Result<()> {
    if result.is_null() || riid.is_null() {
        return Err(E_INVALIDARG.into());
    }
    unsafe { *result = std::ptr::null_mut() };
    let folder = open_added(pidl)?;
    let Some(below) = rest(pidl) else {
        return unsafe { folder.query(riid, result).ok() };
    };
    let table = Interface::vtable(&folder);
    let call = if storage { table.BindToStorage } else { table.BindToObject };
    let bind = bind.map_or(std::ptr::null_mut(), |ctx| ctx.as_raw());
    unsafe { call(folder.as_raw(), below, bind, riid, result).ok() }
}

/// 첫 단계가 가리키는 폴더. 목록에 있는 것만 연다.
fn open_added(pidl: *const ITEMIDLIST) -> windows_core::Result<IShellFolder> {
    let path = path_text(pidl).ok_or_else(|| windows_core::Error::from(E_INVALIDARG))?;
    if find_folder(&path).is_none() {
        return Err(E_INVALIDARG.into());
    }
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut parsed = std::ptr::null_mut();
    unsafe { SHParseDisplayName(PCWSTR(wide.as_ptr()), None, &mut parsed, 0, None)? };
    let bound = unsafe { SHGetDesktopFolder().and_then(|desktop| desktop.BindToObject::<_, IShellFolder>(parsed, None)) };
    unsafe { ILFree(Some(parsed)) };
    bound
}

/// 넣어 둔 폴더의 아이콘을 그 폴더가 있는 곳에 물어본다.
fn real_icon(hwnd: HWND, pidl: *const ITEMIDLIST, riid: *const GUID, result: *mut *mut c_void) -> windows_core::Result<()> {
    let path = path_text(pidl).ok_or_else(|| windows_core::Error::from(E_INVALIDARG))?;
    if find_folder(&path).is_none() {
        return Err(E_INVALIDARG.into());
    }
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut parsed = std::ptr::null_mut();
    unsafe { SHParseDisplayName(PCWSTR(wide.as_ptr()), None, &mut parsed, 0, None)? };
    let mut child = std::ptr::null_mut();
    let done = unsafe { SHBindToParent::<IShellFolder>(parsed, Some(&mut child)) }.and_then(|parent| unsafe {
        let table = Interface::vtable(&parent);
        let items = [child as *const ITEMIDLIST];
        (table.GetUIObjectOf)(parent.as_raw(), hwnd, 1, items.as_ptr(), riid, std::ptr::null(), result).ok()
    });
    unsafe { ILFree(Some(parsed)) };
    done
}

fn rest(pidl: *const ITEMIDLIST) -> Option<*const ITEMIDLIST> {
    let size = item_size(pidl);
    if size == 0 {
        return None;
    }
    let next = unsafe { (pidl as *const u8).add(size) };
    let more = unsafe { std::ptr::read_unaligned(next as *const u16) };
    (more != 0).then_some(next as *const ITEMIDLIST)
}

fn name_below(folder: &IShellFolder, below: *const ITEMIDLIST, flags: SHGDNF) -> windows_core::Result<String> {
    let mut raw = STRRET::default();
    let mut buf = [0u16; 1024];
    unsafe {
        folder.GetDisplayNameOf(below, flags, &mut raw)?;
        StrRetToBufW(&mut raw, Some(below), &mut buf)?;
    }
    let end = buf.iter().position(|unit| *unit == 0).unwrap_or(buf.len());
    Ok(String::from_utf16_lossy(&buf[..end]))
}

fn path_text(pidl: *const ITEMIDLIST) -> Option<String> {
    let size = item_size(pidl);
    if size < 5 {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(pidl as *const u8, size) };
    path_from_item(bytes).map(|text| text.to_string())
}

fn display_name(pidl: *const ITEMIDLIST) -> Option<String> {
    let path = path_text(pidl)?;
    Some(path.rsplit(['\\', '/']).next().unwrap_or(&path).to_string())
}

fn item_size(pidl: *const ITEMIDLIST) -> usize {
    if pidl.is_null() {
        return 0;
    }
    let size = unsafe { std::ptr::read_unaligned(pidl as *const u16) } as usize;
    if size > 2048 { 0 } else { size }
}

fn alloc_item(path: &str) -> windows_core::Result<*mut ITEMIDLIST> {
    let bytes = item_bytes(path).ok_or_else(|| windows_core::Error::from(E_INVALIDARG))?;
    let total = bytes.len() + 2;
    let mem = unsafe { CoTaskMemAlloc(total) } as *mut u8;
    if mem.is_null() {
        return Err(E_FAIL.into());
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), mem, bytes.len());
        std::ptr::write_unaligned(mem.add(bytes.len()) as *mut u16, 0);
    }
    Ok(mem as *mut ITEMIDLIST)
}

fn write_name(text: &str, out: *mut STRRET) -> windows_core::Result<()> {
    if out.is_null() {
        return Err(E_INVALIDARG.into());
    }
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let mem = unsafe { CoTaskMemAlloc(wide.len() * 2) } as *mut u16;
    if mem.is_null() {
        return Err(E_FAIL.into());
    }
    unsafe {
        std::ptr::copy_nonoverlapping(wide.as_ptr(), mem, wide.len());
        std::ptr::write(
            out,
            STRRET {
                uType: STRRET_WSTR.0 as u32,
                Anonymous: STRRET_0 { pOleStr: PWSTR(mem) },
            },
        );
    }
    Ok(())
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(class: *const GUID, riid: *const GUID, result: *mut *mut c_void) -> HRESULT {
    if result.is_null() {
        return E_INVALIDARG;
    }
    unsafe { *result = std::ptr::null_mut() };
    if class.is_null() || unsafe { *class } != PANE_GUID {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = Factory.into();
    unsafe { factory.query(riid, result) }
}

#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

#[no_mangle]
pub extern "system" fn DllMain(_module: *mut c_void, _reason: u32, _reserved: *mut c_void) -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, MutexGuard};
    use windows::Win32::Foundation::LPARAM;
    use windows::Win32::UI::Shell::IContextMenu;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{ILCombine, SHGDN_NORMAL};

    static ENV: Mutex<()> = Mutex::new(());

    /// 임시 APPDATA에 폴더 하나를 넣은 런처 항목. 안에 `가\잎`와 `나\`가 있다.
    struct Fixture {
        temp: PathBuf,
        root: IShellFolder,
        top: *mut ITEMIDLIST,
        old: Option<std::ffi::OsString>,
        _lock: MutexGuard<'static, ()>,
    }

    impl Fixture {
        fn new(tag: &str) -> Self {
            let lock = ENV.lock().unwrap_or_else(|poison| poison.into_inner());
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            let temp = std::env::temp_dir().join(format!("pane-host-{tag}-{}", std::process::id()));
            let base = temp.join("base");
            std::fs::create_dir_all(base.join("가")).unwrap();
            std::fs::create_dir_all(base.join("나")).unwrap();
            std::fs::write(base.join("가").join("잎"), b"").unwrap();
            let data = temp.join("appdata").join("com.edulauncher.app");
            std::fs::create_dir_all(&data).unwrap();
            std::fs::write(data.join("pane-folders.txt"), path_str(&base)).unwrap();
            let old = std::env::var_os("APPDATA");
            std::env::set_var("APPDATA", temp.join("appdata"));
            let top = alloc_item(path_str(&base)).unwrap();
            Fixture { temp, root: Root.into(), top, old, _lock: lock }
        }

        fn real(&self) -> IShellFolder {
            unsafe { self.root.BindToObject(self.top, None) }.unwrap()
        }

        /// 런처 항목부터 `name`까지의 여러 단계 PIDL.
        fn deep(&self, name: &str) -> *mut ITEMIDLIST {
            let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let mut sub = std::ptr::null_mut();
            let mut attrs = 0u32;
            unsafe {
                self.real()
                    .ParseDisplayName(HWND::default(), None, PCWSTR(wide.as_ptr()), None, &mut sub, &mut attrs)
                    .unwrap();
                ILCombine(Some(self.top), Some(sub))
            }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            unsafe { ILFree(Some(self.top)) };
            match self.old.take() {
                Some(value) => std::env::set_var("APPDATA", value),
                None => std::env::remove_var("APPDATA"),
            }
            let _ = std::fs::remove_dir_all(&self.temp);
        }
    }

    fn path_str(path: &Path) -> &str {
        path.to_str().unwrap()
    }

    fn shown_name(folder: &IShellFolder, pidl: *const ITEMIDLIST) -> String {
        let mut raw = STRRET::default();
        let mut buf = [0u16; 1024];
        unsafe {
            folder.GetDisplayNameOf(pidl, SHGDN_NORMAL, &mut raw).unwrap();
            StrRetToBufW(&mut raw, Some(pidl), &mut buf).unwrap();
        }
        let end = buf.iter().position(|unit| *unit == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    }

    fn children(folder: &IShellFolder) -> Vec<String> {
        let flags = (SHCONTF_FOLDERS.0 | SHCONTF_NONFOLDERS.0) as u32;
        let mut list = None;
        unsafe { folder.EnumObjects(HWND::default(), flags, &mut list) }.ok().unwrap();
        let mut names = Vec::new();
        if let Some(list) = list {
            let mut item = [std::ptr::null_mut()];
            while unsafe { list.Next(&mut item, None) } == HRESULT(0) {
                names.push(shown_name(folder, item[0]));
                unsafe { ILFree(Some(item[0])) };
            }
        }
        names.sort();
        names
    }

    /// 저장·열기 창은 파일 시스템 표시가 없는 항목을 트리에서 뺀다.
    #[test]
    fn added_folders_pass_the_file_dialog_filter() {
        let fixture = Fixture::new("filter");
        let want = SFGAO_FILESYSTEM.0 | SFGAO_FILESYSANCESTOR.0;
        let mut flags = want;
        let items = [fixture.top as *const ITEMIDLIST];
        unsafe { fixture.root.GetAttributesOf(&items, &mut flags) }.unwrap();
        assert_eq!(flags & want, want);
    }

    /// 아이콘은 실제 폴더 것을 쓰고, 오른쪽 클릭 메뉴는 넘기지 않는다.
    #[test]
    fn added_folders_give_an_icon_but_no_menu() {
        let fixture = Fixture::new("icon");
        let items = [fixture.top as *const ITEMIDLIST];
        let icon = unsafe { fixture.root.GetUIObjectOf::<IExtractIconW>(HWND::default(), &items, None) };
        assert!(icon.is_ok());
        // 저장·열기 창의 트리는 예전 방식(IExtractIconA)으로 묻는다.
        let old = unsafe { fixture.root.GetUIObjectOf::<IExtractIconA>(HWND::default(), &items, None) };
        assert!(old.is_ok());
        let menu = unsafe { fixture.root.GetUIObjectOf::<IContextMenu>(HWND::default(), &items, None) };
        assert!(menu.is_err());
    }

    #[test]
    fn opens_the_subfolder_not_its_parent() {
        let fixture = Fixture::new("bind");
        let deep = fixture.deep("가");
        let bound: IShellFolder = unsafe { fixture.root.BindToObject(deep, None) }.unwrap();
        assert_eq!(children(&bound), ["잎"]);
    }

    #[test]
    fn different_subfolders_are_not_equal() {
        let fixture = Fixture::new("compare");
        let (first, second) = (fixture.deep("가"), fixture.deep("나"));
        let compare = |left, right| unsafe { fixture.root.CompareIDs(LPARAM(0), left, right) }.0 as u16;
        assert_ne!(compare(first, second), 0);
        assert_eq!(compare(first, first), 0);
        assert_ne!(compare(fixture.top, first), 0);
    }

    #[test]
    fn names_the_last_step_of_a_deep_item() {
        let fixture = Fixture::new("name");
        let deep = fixture.deep("나");
        assert_eq!(shown_name(&fixture.root, deep), "나");
    }
}
