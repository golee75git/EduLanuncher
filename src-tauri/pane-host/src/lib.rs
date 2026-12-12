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
use windows::Win32::System::SystemServices::{SFGAO_BROWSABLE, SFGAO_FOLDER, SFGAO_HASSUBFOLDER, SFGAO_STORAGE};
use windows::Win32::UI::Shell::Common::{ITEMIDLIST, STRRET, STRRET_0, STRRET_WSTR};
use windows::Win32::UI::Shell::{
    IEnumIDList, IEnumIDList_Impl, IPersistFolder, IPersistFolder_Impl, IShellFolder, IShellFolder_Impl,
    SHGetDesktopFolder, SHParseDisplayName, SHCONTF_FOLDERS, SHCONTF_NONFOLDERS, SHGDN_FORPARSING,
};
use windows::core::{implement, Interface, OutRef, PCWSTR, Ref, GUID, HRESULT, PWSTR};

const CHILD_ATTR: u32 = SFGAO_FOLDER.0 | SFGAO_HASSUBFOLDER.0 | SFGAO_BROWSABLE.0 | SFGAO_STORAGE.0;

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
        _bind: Ref<'_, IBindCtx>,
        riid: *const GUID,
        result: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        guard(|| open_real(pidl, riid, result))
    }

    fn BindToStorage(
        &self,
        pidl: *const ITEMIDLIST,
        _bind: Ref<'_, IBindCtx>,
        riid: *const GUID,
        result: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        guard(|| open_real(pidl, riid, result))
    }

    fn CompareIDs(&self, _param: windows::Win32::Foundation::LPARAM, left: *const ITEMIDLIST, right: *const ITEMIDLIST) -> HRESULT {
        let left_name = display_name(left).unwrap_or_default();
        let right_name = display_name(right).unwrap_or_default();
        let order = left_name.to_lowercase().cmp(&right_name.to_lowercase());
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
        _hwnd: HWND,
        _count: u32,
        _items: *const *const ITEMIDLIST,
        _riid: *const GUID,
        _reserved: *const u32,
        result: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        if !result.is_null() {
            unsafe { *result = std::ptr::null_mut() };
        }
        Err(E_NOINTERFACE.into())
    }

    fn GetDisplayNameOf(&self, pidl: *const ITEMIDLIST, flags: windows::Win32::UI::Shell::SHGDNF, name: *mut STRRET) -> windows_core::Result<()> {
        guard(|| {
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

fn open_real(pidl: *const ITEMIDLIST, riid: *const GUID, result: *mut *mut c_void) -> windows_core::Result<()> {
    if result.is_null() || riid.is_null() {
        return Err(E_INVALIDARG.into());
    }
    unsafe { *result = std::ptr::null_mut() };
    let path = path_text(pidl).ok_or_else(|| windows_core::Error::from(E_INVALIDARG))?;
    if find_folder(&path).is_none() {
        return Err(E_INVALIDARG.into());
    }
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut parsed = std::ptr::null_mut();
    unsafe { SHParseDisplayName(PCWSTR(wide.as_ptr()), None, &mut parsed, 0, None)? };
    let desktop = unsafe { SHGetDesktopFolder()? };
    let bound: windows_core::IUnknown = unsafe { desktop.BindToObject(parsed, None)? };
    unsafe { windows::Win32::UI::Shell::ILFree(Some(parsed)) };
    unsafe { bound.query(riid, result).ok() }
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
