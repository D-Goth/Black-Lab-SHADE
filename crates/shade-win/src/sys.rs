use std::path::PathBuf;

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCSTR, PCWSTR, w};

use crate::prompt;

pub const OURS: usize = 0x5AADE;
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

// [DAP-09]
pub fn tap(keys: &[(u16, bool)]) {
    let v: Vec<INPUT> = keys
        .iter()
        .map(|(k, press)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(*k),
                    dwFlags: if *press { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP },
                    dwExtraInfo: OURS,
                    ..Default::default()
                },
            },
        })
        .collect();
    unsafe { SendInput(&v, size_of::<INPUT>() as i32) };
}

// [SYS-01]
pub fn alert(text: &str) {
    if !prompt::tell(text) {
        crisis(text);
    }
}

pub fn crisis(text: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(text), w!("SHADE"), MB_OK | MB_ICONERROR) };
}

// [SYS-09]
pub fn confirm(title: &str, text: &str, yes: &str) -> bool {
    prompt::confirm(title, text, yes).unwrap_or_else(|| unsafe {
        MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_SETFOREGROUND) == IDYES
    })
}

// [SYS-02]
pub fn open(target: &str) {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL) };
}

// [SYS-03]
pub fn config_path() -> Option<PathBuf> {
    std::env::var_os("SHADE_REGLAGES").map(PathBuf::from).or_else(|| std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("SHADE").join("reglages.json")))
}

// [SYS-04]
pub fn reg_text(root: HKEY, key: &str, value: &str) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = (buf.len() * 2) as u32;
    let r = unsafe { RegGetValueW(root, &HSTRING::from(key), &HSTRING::from(value), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut len)) };
    (r == ERROR_SUCCESS).then(|| wide(&buf[..(len as usize / 2).min(buf.len())]))
}

// [SYS-05]
pub fn autostart(name: &str) -> bool {
    reg_text(HKEY_CURRENT_USER, "Software\\Microsoft\\Windows\\CurrentVersion\\Run", name).is_some()
}

pub fn set_autostart(name: &str, on: bool) {
    let n = HSTRING::from(name);
    let _ = unsafe {
        if on {
            let exe = std::env::current_exe().unwrap_or_default();
            let v: Vec<u16> = format!("\"{}\"", exe.display()).encode_utf16().chain([0]).collect();
            RegSetKeyValueW(HKEY_CURRENT_USER, RUN, &n, REG_SZ.0, Some(v.as_ptr().cast()), (v.len() * 2) as u32)
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, &n)
        }
    };
}

// [SYS-06]
pub fn wide(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]).trim().to_string()
}

// [SYS-08]
pub fn icon(big: bool) -> HICON {
    unsafe {
        let (x, y) = if big { (SM_CXICON, SM_CYICON) } else { (SM_CXSMICON, SM_CYSMICON) };
        let m = GetModuleHandleW(None).map(Into::into).ok();
        let r = LoadImageW(m, PCWSTR(std::ptr::without_provenance(1)), IMAGE_ICON, GetSystemMetrics(x), GetSystemMetrics(y), LR_SHARED);
        HICON(r.map(|h| h.0).unwrap_or_default())
    }
}

// [SYS-07]
pub fn dark_menus() {
    unsafe {
        let Ok(m) = LoadLibraryExW(w!("uxtheme.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else { return };
        if let Some(f) = GetProcAddress(m, PCSTR(135 as *const u8)) {
            let set: extern "system" fn(i32) -> i32 = std::mem::transmute(f);
            set(2);
        }
        if let Some(f) = GetProcAddress(m, PCSTR(136 as *const u8)) {
            let flush: extern "system" fn() = std::mem::transmute(f);
            flush();
        }
    }
}
