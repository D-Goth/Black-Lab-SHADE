use std::path::{Path, PathBuf};

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, IPersistFile, STGM_READ};
use windows::Win32::UI::Shell::{IShellLinkW, SEE_MASK_ASYNCOK, SEE_MASK_INVOKEIDLIST, SHELLEXECUTEINFOW, ShellExecuteExW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, Interface, PCWSTR};

use crate::sys;

// [OPE-11]
pub fn launch(owner: HWND, p: &Path, verb: PCWSTR, args: Option<&str>, dir: Option<&Path>) {
    let (f, a) = (HSTRING::from(p.as_os_str()), args.map(HSTRING::from));
    let d = dir.or(p.parent()).map(|d| HSTRING::from(d.as_os_str()));
    let mut i = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_INVOKEIDLIST | SEE_MASK_ASYNCOK,
        hwnd: owner,
        lpVerb: verb,
        lpFile: PCWSTR(f.as_ptr()),
        lpParameters: a.as_ref().map(|a| PCWSTR(a.as_ptr())).unwrap_or(PCWSTR::null()),
        lpDirectory: d.as_ref().map(|a| PCWSTR(a.as_ptr())).unwrap_or(PCWSTR::null()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    let _ = unsafe { ShellExecuteExW(&mut i) };
}

// [OPE-12]
pub fn target(lnk: &Path) -> Option<PathBuf> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk.as_os_str()), STGM_READ).ok()?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?;
        let s = sys::wide(&b);
        (!s.is_empty()).then(|| PathBuf::from(s))
    }
}

// [OPE-16]
pub fn fallback(c: char) -> Option<Vec<u8>> {
    let dir = std::env::var_os("WINDIR").map(PathBuf::from)?.join("Fonts");
    let n = match c as u32 {
        0x3000..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF => "msyh.ttc",
        0xAC00..=0xD7AF => "malgun.ttf",
        0x2190..=0x2BFF | 0x1F000..=0x1FFFF => "seguisym.ttf",
        _ => "segoeui.ttf",
    };
    std::fs::read(dir.join(n)).ok()
}
