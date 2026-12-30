use std::sync::Mutex;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const LOOK: u32 = WM_APP + 40;
pub const VISIT: u32 = WM_APP + 41;
pub const PART: u32 = WM_APP + 42;
pub const FILES: u32 = WM_APP + 43;
pub const PREFS: u32 = WM_APP + 44;
pub const ACT: u32 = WM_APP + 45;
pub const WALL: u32 = WM_APP + 46;
pub const SHUT: u32 = WM_APP + 47;

static MEMBERS: Mutex<Vec<isize>> = Mutex::new(Vec::new());

// [BUS-01]
pub fn join(h: HWND) {
    if let Ok(mut m) = MEMBERS.lock() {
        m.push(h.0 as isize);
    }
}

pub fn leave(h: HWND) {
    if let Ok(mut m) = MEMBERS.lock() {
        m.retain(|v| *v != h.0 as isize);
    }
}

// [BUS-02]
pub fn post(h: isize, m: u32, w: usize, l: isize) -> bool {
    h != 0 && unsafe { PostMessageW(Some(HWND(h as *mut _)), m, WPARAM(w), LPARAM(l)) }.is_ok()
}

pub fn tell(m: u32) {
    let v = MEMBERS.lock().map(|m| m.clone()).unwrap_or_default();
    v.into_iter().for_each(|h| {
        post(h, m, 0, 0);
    });
}
