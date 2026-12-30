use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VIRTUAL_KEY, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{GA_ROOT, GetAncestor, GetCursorPos, GetForegroundWindow, SetForegroundWindow, WindowFromPoint};

use crate::dock::{app, taskbar};
use shade_win::sys;

// [CLA-01]
pub struct Focus {
    hwnd: HWND,
    tries: u32,
    held: bool,
}

fn tapped(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) != 0 }
}

impl Focus {
    pub fn take(hwnd: HWND) -> Self {
        app::guard(hwnd);
        let _ = tapped(VK_LBUTTON) | tapped(VK_RBUTTON);
        sys::tap(&[(0xE8, true), (0xE8, false)]);
        let _ = unsafe { SetForegroundWindow(hwnd) };
        Self { hwnd, tries: 0, held: false }
    }

    // [CLA-02]
    pub fn lost(&mut self, family: &[HWND]) -> bool {
        let ours = |h: HWND| h == self.hwnd || family.contains(&h) || matches!(taskbar::class(h).as_str(), "ShadeMenu" | "ShadeSaisie");
        let front = unsafe { GetForegroundWindow() };
        let mut p = POINT::default();
        let under = unsafe {
            let _ = GetCursorPos(&mut p);
            GetAncestor(WindowFromPoint(p), GA_ROOT)
        };
        if (tapped(VK_LBUTTON) | tapped(VK_RBUTTON)) && !ours(under) || self.held && !front.is_invalid() && !ours(front) {
            return true;
        }
        if ours(front) {
            self.held = true;
        } else if self.tries < 6 {
            self.tries += 1;
            sys::tap(&[(0xE8, true), (0xE8, false)]);
            let _ = unsafe { SetForegroundWindow(self.hwnd) };
        }
        false
    }
}

impl Drop for Focus {
    fn drop(&mut self) {
        app::unguard(self.hwnd);
    }
}
