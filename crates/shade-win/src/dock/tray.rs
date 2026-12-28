use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};

use shade_core::tray::{Icon, Notice, Touch, Tray, parse};
use shade_win::{bus, image, sys};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_DWORD, RegCloseKey, RegEnumKeyW, RegGetValueW, RegOpenKeyExW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use super::app::WAKE;
use super::{taskbar, tasks};

const CLASS: PCWSTR = w!("Shell_TrayWnd");

struct Shared {
    tray: Mutex<Tray>,
    dock: AtomicIsize,
    hwnd: AtomicIsize,
}

static SHARED: Shared = Shared { tray: Mutex::new(Tray { icons: Vec::new(), bubbles: Vec::new() }), dock: AtomicIsize::new(0), hwnd: AtomicIsize::new(0) };
static ON: AtomicBool = AtomicBool::new(false);

// [ZNT-01]
pub struct Zone(Arc<()>);

impl Zone {
    pub fn start(dock: HWND) -> Option<Self> {
        SHARED.dock.store(dock.0 as isize, Ordering::Relaxed);
        if ON.swap(true, Ordering::Relaxed) {
            return None;
        }
        std::thread::spawn(|| {
            let _ = run();
            SHARED.hwnd.store(0, Ordering::Relaxed);
            if let Ok(mut t) = SHARED.tray.lock() {
                *t = Tray::default();
            }
            ON.store(false, Ordering::Relaxed);
        });
        Some(Self(Arc::default()))
    }
}

impl Drop for Zone {
    fn drop(&mut self) {
        if Arc::strong_count(&self.0) == 1 {
            bus::post(SHARED.hwnd.load(Ordering::Relaxed), WM_CLOSE, 0, 0);
        }
    }
}

pub fn read<R>(f: impl FnOnce(&mut Tray) -> R) -> Option<R> {
    SHARED.tray.lock().ok().map(|mut t| f(&mut t))
}

fn wake() {
    bus::post(SHARED.dock.load(Ordering::Relaxed), WAKE, 0, 0);
}

// [ZNT-02]
fn run() -> windows::core::Result<()> {
    unsafe {
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst.into(), lpszClassName: CLASS, ..Default::default() };
        RegisterClassW(&class);
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT;
        let h = CreateWindowExW(ex, CLASS, PCWSTR::null(), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst.into()), None)?;
        SHARED.hwnd.store(h.0 as isize, Ordering::Relaxed);
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        SetTimer(Some(h), 1, 250, None);
        let _ = SendNotifyMessageW(HWND_BROADCAST, created(), WPARAM(0), LPARAM(0));
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
        let _ = SendNotifyMessageW(HWND_BROADCAST, created(), WPARAM(0), LPARAM(0));
    }
    Ok(())
}

pub fn created() -> u32 {
    unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }
}

fn explorer() -> Option<HWND> {
    taskbar::bars().into_iter().map(|b| b.0).find(|h| taskbar::class(*h) == "Shell_TrayWnd")
}

// [ZNT-03]
fn relay(m: u32, w: WPARAM, l: LPARAM) -> Option<isize> {
    let h = explorer()?;
    let mut r = 0usize;
    let ok = unsafe { SendMessageTimeoutW(h, m, w, l, SMTO_ABORTIFHUNG, 4000, Some(&mut r)) };
    (ok.0 != 0).then_some(r as isize)
}

fn handle(n: &Notice) -> bool {
    let picture = (n.flags & 2 != 0 && n.icon != 0).then(|| image::of_icon(HICON(n.icon as i32 as isize as *mut _), 32)).flatten();
    let shown = explorer().is_none();
    let ok = read(|t| {
        let ok = t.apply(n, picture, || {
            let p = tasks::program(HWND(n.hwnd as i32 as isize as *mut _));
            Path::new(&p).file_name().map(|f| f.to_string_lossy().to_lowercase()).unwrap_or_default()
        });
        if !shown {
            t.bubbles.clear();
        }
        ok
    });
    wake();
    ok.unwrap_or(false)
}

// [ZNT-04]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_COPYDATA => {
            let far = relay(m, w, l);
            let d = unsafe { &*(l.0 as *const COPYDATASTRUCT) };
            if d.dwData != 1 || d.lpData.is_null() {
                return LRESULT(far.unwrap_or(0));
            }
            let b = unsafe { std::slice::from_raw_parts(d.lpData.cast::<u8>(), d.cbData as usize) };
            let ours = parse(b).is_some_and(|n| handle(&n));
            LRESULT((ours || far.unwrap_or(0) != 0) as isize)
        }
        WM_TIMER => {
            if unsafe { FindWindowW(CLASS, None) }.is_ok_and(|f| f != h) {
                let _ = unsafe { SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
            }
            let gone = read(|t| {
                let n = t.icons.len();
                t.icons.retain(|i| unsafe { IsWindow(Some(owner(i))) }.as_bool());
                n != t.icons.len()
            });
            if gone == Some(true) {
                wake();
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = unsafe { DestroyWindow(h) };
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ if (WM_USER..0xC000).contains(&m) => LRESULT(relay(m, w, l).unwrap_or(0)),
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

fn owner(i: &Icon) -> HWND {
    HWND(i.hwnd as i32 as isize as *mut _)
}

// [ZNT-05]
pub fn touch(i: &Icon, t: Touch) {
    let mut p = Default::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    let h = owner(i);
    unsafe {
        if t != Touch::Over {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
        }
        for (w, l) in i.calls(t, p.x, p.y) {
            let _ = SendNotifyMessageW(h, i.callback, WPARAM(w), LPARAM(l));
        }
    }
}

pub fn answer(hwnd: u32, uid: u32, event: u32) {
    if let Some(Some(i)) = read(|t| t.icons.iter().find(|i| i.hwnd == hwnd && i.uid == uid).cloned()) {
        let (w, l) = if i.version >= 4 { (0, (event | (uid & 0xFFFF) << 16) as i32 as isize) } else { (uid as usize, event as isize) };
        let _ = unsafe { SendNotifyMessageW(owner(&i), i.callback, WPARAM(w), LPARAM(l)) };
    }
}

// [ZNT-06]
pub fn promoted() -> Vec<String> {
    let mut v = Vec::new();
    let root = "Control Panel\\NotifyIconSettings";
    let mut k = HKEY::default();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(root), None, KEY_READ, &mut k).is_err() {
            return v;
        }
        for i in 0.. {
            let mut b = [0u16; 256];
            if RegEnumKeyW(k, i, Some(&mut b)).is_err() {
                break;
            }
            let sub = format!("{root}\\{}", sys::wide(&b));
            let (mut on, mut n) = (0u32, 4u32);
            let r = RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(&sub), w!("IsPromoted"), RRF_RT_REG_DWORD, None, Some((&raw mut on).cast()), Some(&mut n));
            if r.is_ok()
                && on == 1
                && let Some(p) = sys::reg_text(HKEY_CURRENT_USER, &sub, "ExecutablePath")
                && let Some(f) = p.rsplit('\\').next().filter(|f| !f.is_empty())
            {
                v.push(f.to_lowercase());
            }
        }
        let _ = RegCloseKey(k);
    }
    v
}
