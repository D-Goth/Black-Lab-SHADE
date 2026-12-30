use std::collections::HashMap;

use shade_core::dock::Task;
use shade_win::sys::wide;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, PROPERTYKEY};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, WS_EX_APPWINDOW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, GUID, PWSTR};

use super::app::HERE;
use super::taskbar::class;

const APP_ID: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3), pid: 5 };

// [TSK-01]
pub fn shown(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() {
            return false;
        }
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        let app = ex & WS_EX_APPWINDOW.0 != 0;
        if !app && (ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 || GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid())) {
            return false;
        }
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4).is_err() || cloaked == 0
    }
}

pub fn title(h: HWND) -> String {
    let mut b = [0u16; 512];
    unsafe { GetWindowTextW(h, &mut b) };
    wide(&b)
}

// [TSK-04]
pub fn program(h: HWND) -> String {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let mut exe = String::new();
        if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let (mut b, mut n) = ([0u16; 1024], 1024);
            if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok() {
                exe = String::from_utf16_lossy(&b[..n as usize]);
            }
            let _ = CloseHandle(p);
        }
        exe
    }
}

// [TSK-02]
fn identity(h: HWND) -> (String, String) {
    unsafe {
        let exe = program(h);
        let id = SHGetPropertyStoreForWindow::<IPropertyStore>(h).and_then(|s| s.GetValue(&APP_ID)).map(|v| v.to_string()).unwrap_or_default();
        (exe, id)
    }
}

// [TSK-03]
#[derive(Default)]
pub struct Tasks {
    known: HashMap<isize, (String, String)>,
}

impl Tasks {
    pub fn list(&mut self) -> Vec<Task> {
        unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
            if shown(h) {
                unsafe { &mut *(out.0 as *mut Vec<isize>) }.push(h.0 as isize);
            }
            true.into()
        }
        let mut v: Vec<isize> = Vec::new();
        let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut v as isize)) };
        self.known.retain(|h, _| v.contains(h));
        v.into_iter()
            .filter_map(|n| {
                let h = HWND(n as *mut _);
                let title = title(h);
                if title.is_empty() {
                    return None;
                }
                let (exe, appid) =
                    self.known.entry(n).or_insert_with(|| if class(h) == "ShadeFichiers" { (String::new(), HERE.into()) } else { identity(h) }).clone();
                (!exe.ends_with("\\TextInputHost.exe")).then_some(Task { hwnd: n, title, exe, appid })
            })
            .collect()
    }
}
