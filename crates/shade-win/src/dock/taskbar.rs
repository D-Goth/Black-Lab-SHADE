use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::Duration;

use shade_win::screen::{Monitor, monitors};
use shade_win::sys::wide;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows::Win32::System::Threading::{CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW, INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::Shell::{ABM_GETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowRect, IsWindowVisible, IsZoomed, SPI_SETWORKAREA, SPIF_SENDCHANGE, SWP_ASYNCWINDOWPOS, SWP_HIDEWINDOW, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetWindowPos, SystemParametersInfoW,
};
use windows::core::BOOL;

pub const GUARD: &str = "--gardien";

pub fn class(h: HWND) -> String {
    let mut b = [0u16; 128];
    unsafe { GetClassNameW(h, &mut b) };
    wide(&b)
}

// [BAR-01]
pub fn bars() -> Vec<(HWND, RECT)> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        if matches!(class(h).as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            let mut r = RECT::default();
            let _ = unsafe { GetWindowRect(h, &mut r) };
            unsafe { &mut *(out.0 as *mut Vec<(HWND, RECT)>) }.push((h, r));
        }
        true.into()
    }
    let mut v: Vec<(HWND, RECT)> = Vec::new();
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut v as isize)) };
    v
}

// [BAR-02]
pub fn show(on: bool) {
    for (h, _) in bars() {
        unsafe {
            if IsWindowVisible(h).as_bool() != on {
                let f = if on { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW };
                let _ = SetWindowPos(h, None, 0, 0, 0, 0, f | SWP_ASYNCWINDOWPOS | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
    }
}

// [BAR-03]
pub fn room(m: &Monitor, bars: &[(HWND, RECT)]) -> RECT {
    let mut a = m.rect;
    let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() };
    if unsafe { SHAppBarMessage(ABM_GETSTATE, &mut d) } as u32 & ABS_AUTOHIDE != 0 {
        return a;
    }
    for (_, r) in bars.iter().filter(|(_, r)| m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)) {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w >= h && r.top > m.rect.top {
            a.bottom = a.bottom.min(r.top);
        } else if w >= h {
            a.top = a.top.max(r.bottom);
        } else if r.left > m.rect.left {
            a.right = a.right.min(r.left);
        } else {
            a.left = a.left.max(r.right);
        }
    }
    a
}

// [BAR-04]
pub fn reserve(m: &Monitor, want: RECT, tell: bool) {
    if m.work == want {
        return;
    }
    let mut r = want;
    let f = if tell { SPIF_SENDCHANGE } else { SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0) };
    let _ = unsafe { SystemParametersInfoW(SPI_SETWORKAREA, 0, Some((&raw mut r).cast()), f) };
}

// [BAR-08]
pub fn refit(windows: &[isize], m: &Monitor, want: RECT) {
    for h in windows.iter().map(|h| HWND(*h as *mut _)) {
        let mut r = RECT::default();
        unsafe {
            if !IsZoomed(h).as_bool() || GetWindowRect(h, &mut r).is_err() || !m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2) {
                continue;
            }
            let edge = (want.left - r.left).clamp(0, 32);
            let bottom = want.bottom + edge;
            if r.bottom != bottom {
                let _ = SetWindowPos(h, None, 0, 0, r.right - r.left, bottom - r.top, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
            }
        }
    }
}

// [BAR-05]
pub fn give_back() {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    for _ in 0..40 {
        show(true);
        std::thread::sleep(Duration::from_millis(150));
        let b = bars();
        let left: Vec<_> = monitors().into_iter().map(|m| (room(&m, &b), m)).filter(|(r, m)| m.work != *r).collect();
        if !b.is_empty() && left.is_empty() && b.iter().all(|(h, _)| unsafe { IsWindowVisible(*h) }.as_bool()) {
            return;
        }
        left.iter().for_each(|(r, m)| reserve(m, *r, true));
    }
}

// [BAR-06]
pub fn start_guard() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let id = std::process::id().to_string();
    [CREATE_NO_WINDOW | CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW].iter().any(|f| Command::new(&exe).args([GUARD, &id]).creation_flags(f.0).spawn().is_ok())
}

// [BAR-07]
pub fn guard(pid: Option<u32>) {
    let Some(pid) = pid else { return };
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            WaitForSingleObject(p, INFINITE);
            let _ = CloseHandle(p);
        }
    }
    give_back();
}
