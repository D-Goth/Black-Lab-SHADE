mod choix;
mod note;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use shade_core::snip::{Area, Shot};
use shade_win::screen::{self, Monitor};
use shade_win::{look, sys};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmFlush, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{FOLDERID_Pictures, FOLDERID_Screenshots, KF_FLAG_CREATE, SHGetKnownFolderPath};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, Error, Result};

use crate::dock::taskbar::class;

const TURN: u32 = WM_APP + 1;

static ON: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);
static KEYS: AtomicU32 = AtomicU32::new(0);
static SAVING: AtomicUsize = AtomicUsize::new(0);

// [CAP-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Choose,
    Window,
    Screens,
}

pub struct Scene {
    pub shot: Shot,
    pub origin: (i32, i32),
    pub monitors: Vec<Monitor>,
    pub windows: Vec<Area>,
}

impl Scene {
    pub fn area(&self, r: &RECT) -> Area {
        Area::new(r.left - self.origin.0, r.top - self.origin.1, r.right - r.left, r.bottom - r.top)
    }

    pub fn monitor(&self, p: (i32, i32)) -> &Monitor {
        self.monitors.iter().find(|m| self.area(&m.rect).has(p)).unwrap_or(&self.monitors[0])
    }
}

pub fn busy() -> bool {
    BUSY.load(Ordering::SeqCst) || SAVING.load(Ordering::SeqCst) > 0
}

// [CAP-02]
pub fn watch() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    ON.store(look::config().captures.touche, Ordering::Relaxed);
    if !STARTED.swap(true, Ordering::Relaxed) {
        std::thread::spawn(listen);
    } else {
        let _ = unsafe { PostThreadMessageW(KEYS.load(Ordering::Relaxed), TURN, WPARAM(0), LPARAM(0)) };
    }
}

fn listen() {
    unsafe {
        KEYS.store(GetCurrentThreadId(), Ordering::Relaxed);
        let inst = GetModuleHandleW(None).map(Into::into).ok();
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), inst, 0);
        register();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            match m.message {
                TURN => register(),
                WM_HOTKEY => start(if m.wParam.0 == 2 { Mode::Window } else { Mode::Choose }),
                _ => {
                    DispatchMessageW(&m);
                }
            }
        }
        let _ = hook.map(|h| UnhookWindowsHookEx(h));
    }
}

fn register() {
    unsafe {
        for (id, with) in [(1, HOT_KEY_MODIFIERS(0)), (2, MOD_ALT)] {
            let _ = UnregisterHotKey(None, id);
            if ON.load(Ordering::Relaxed) {
                let _ = RegisterHotKey(None, id, with | MOD_NOREPEAT, VK_SNAPSHOT.0 as u32);
            }
        }
    }
}

// [CAP-03]
unsafe extern "system" fn keyboard(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let i = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
    if n == HC_ACTION as i32 && i.vkCode == VK_SNAPSHOT.0 as u32 && ON.load(Ordering::Relaxed) {
        let held = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
        if !held(VK_CONTROL) && !held(VK_SHIFT) {
            if matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
                nudge();
                start(if held(VK_LWIN) || held(VK_RWIN) {
                    Mode::Screens
                } else if held(VK_MENU) {
                    Mode::Window
                } else {
                    Mode::Choose
                });
            }
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, n, w, l) }
}

// [CAP-04]
pub fn nudge() {
    let v = [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP]
        .map(|f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, ..Default::default() } } });
    unsafe { SendInput(&v, size_of::<INPUT>() as i32) };
}

// [CAP-05]
pub fn start(mode: Mode) {
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let _ = unsafe { OleInitialize(None) };
        note::hide();
        let done = scene().map(|s| take(s, mode));
        BUSY.store(false, Ordering::SeqCst);
        match done {
            Ok(Some((shot, m))) => note::finish(shot, &m),
            Ok(None) => {}
            Err(e) => sys::alert(&format!("La capture n’a pas pu se faire.\n\n{}", e.message())),
        }
        crate::host::ended();
    });
}

fn take(s: Scene, mode: Mode) -> Option<(Shot, Monitor)> {
    let whole = s.shot.room();
    let area = match mode {
        Mode::Choose => return choix::pick(s),
        Mode::Screens => whole,
        Mode::Window => frame(unsafe { GetForegroundWindow() }).and_then(|r| s.area(&r).meet(whole)).unwrap_or(whole),
    };
    let m = s.monitor((area.x + area.w / 2, area.y + area.h / 2)).clone();
    s.shot.cut(area, &mut []).map(|c| (c, m))
}

// [CAP-06]
fn scene() -> Result<Scene> {
    let monitors = screen::monitors();
    if monitors.is_empty() {
        return Err(Error::from_thread());
    }
    unsafe {
        let _ = DwmFlush();
        let [x, y, w, h] = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|m| GetSystemMetrics(m));
        let shot = grab(x, y, w, h)?;
        let mut s = Scene { shot, origin: (x, y), monitors, windows: Vec::new() };
        let mut v: Vec<RECT> = Vec::new();
        let _ = EnumWindows(Some(each), LPARAM(&raw mut v as isize));
        s.windows = v.iter().filter_map(|r| s.area(r).meet(s.shot.room())).collect();
        Ok(s)
    }
}

unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
    if let Some(r) = visible(h).then(|| frame(h)).flatten() {
        unsafe { &mut *(out.0 as *mut Vec<RECT>) }.push(r);
    }
    true.into()
}

// [CAP-07]
fn visible(h: HWND) -> bool {
    unsafe {
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
        IsWindowVisible(h).as_bool()
            && !IsIconic(h).as_bool()
            && cloaked == 0
            && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 == 0
            && !matches!(class(h).as_str(), "Progman" | "WorkerW" | "ShadePlan")
    }
}

fn frame(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe {
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut r).cast(), size_of::<RECT>() as u32).is_err() {
            GetWindowRect(h, &mut r).ok()?;
        }
    }
    (r.right - r.left > 8 && r.bottom - r.top > 8).then_some(r)
}

// [CAP-08]
fn grab(x: i32, y: i32, w: i32, h: i32) -> Result<Shot> {
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let sky = GetDC(None);
        let dc = CreateCompatibleDC(Some(sky));
        let r = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).and_then(|b| {
            let old = SelectObject(dc, b.into());
            let ok = BitBlt(dc, 0, 0, w, h, Some(sky), x, y, SRCCOPY);
            let _ = GdiFlush();
            let px = std::slice::from_raw_parts(bits.cast::<u32>(), w as usize * h as usize).iter().map(|p| p | 0xFF00_0000).collect();
            SelectObject(dc, old);
            let _ = DeleteObject(b.into());
            ok.map(|_| Shot { w, h, px })
        });
        let _ = DeleteDC(dc);
        ReleaseDC(None, sky);
        r
    }
}

// [CAP-09]
pub fn folder() -> Option<PathBuf> {
    let d = look::config().captures.dossier;
    if !d.is_empty() {
        return Some(d.into());
    }
    [FOLDERID_Screenshots, FOLDERID_Pictures].iter().find_map(|id| unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_CREATE, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0.cast()));
        s.map(PathBuf::from)
    })
}

// [CAP-10]
fn save(shot: &Shot) -> std::io::Result<PathBuf> {
    let err = |t: &str| std::io::Error::other(t.to_string());
    let png = shot.png().ok_or_else(|| err("image trop grande"))?;
    let dir = folder().ok_or_else(|| err("dossier des captures introuvable"))?;
    std::fs::create_dir_all(&dir)?;
    let t = unsafe { GetLocalTime() };
    let name = format!("Capture {}-{:02}-{:02} {:02}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    for n in 1..1000 {
        let p = dir.join(if n == 1 { format!("{name}.png") } else { format!("{name} ({n}).png") });
        match std::fs::File::create_new(&p) {
            Ok(mut f) => {
                std::io::Write::write_all(&mut f, &png)?;
                return Ok(p);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(err("trop de captures à la même seconde"))
}
