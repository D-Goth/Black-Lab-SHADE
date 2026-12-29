use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Duration;

use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::snip::Shot;
use shade_core::ui::{Box2, Brush};
use shade_win::panel::{Panel, Skin};
use shade_win::screen::{self, Monitor};
use shade_win::{bus, clip, look, police, sys};
use tiny_skia::Pixmap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::CF_DIB;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::SAVING;
use crate::fichiers::ops::{self, Job};
use crate::{fichiers, images};

const CLASS: PCWSTR = w!("ShadeCaptureNote");
const SAVED: u32 = WM_APP + 1;
const STAY: u32 = 6000;

static NOTE: AtomicIsize = AtomicIsize::new(0);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Open,
    Folder,
    Trash,
    Close,
}

struct Note {
    panel: Panel,
    brush: Brush,
    back: Option<Arc<Backdrop>>,
    monitor: Monitor,
    thumb: Option<Pixmap>,
    copied: bool,
    waits: bool,
    size: (i32, i32),
    path: Option<PathBuf>,
    hits: Vec<(Box2, Hit)>,
    hot: Option<Hit>,
}

thread_local! {
    static IT: RefCell<Option<Note>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Note) -> R) -> Option<R> {
    IT.with(|n| n.try_borrow_mut().ok().and_then(|mut n| n.as_mut().map(f)))
}

// [CAN-01]
pub fn hide() {
    let h = NOTE.load(Ordering::SeqCst);
    if h != 0 {
        unsafe {
            SendMessageTimeoutW(HWND(h as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 300, None);
            let _ = DwmFlush();
            let _ = DwmFlush();
        }
    }
}

// [CAN-02]
fn copy(owner: HWND, s: &Shot) -> bool {
    let bytes = s.dib();
    for _ in 0..12 {
        unsafe {
            if OpenClipboard(Some(owner)).is_ok() {
                let _ = EmptyClipboard();
                let r = clip::global(&bytes).and_then(|g| SetClipboardData(CF_DIB.0 as u32, Some(HANDLE(g.0))));
                let _ = CloseClipboard();
                return r.is_ok();
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    false
}

// [CAN-03]
pub fn finish(shot: Shot, m: &Monitor) {
    let c = look::config();
    let Some(mut n) = Note::new(&shot, m) else { return };
    let h = n.panel.hwnd;
    n.copied = c.captures.copier && copy(h, &shot);
    n.waits = c.captures.enregistrer;
    let failed = c.captures.copier && !n.copied;
    n.draw();
    n.panel.show(true);
    NOTE.store(h.0 as isize, Ordering::SeqCst);
    IT.with(|i| *i.borrow_mut() = Some(n));
    if c.captures.enregistrer {
        SAVING.fetch_add(1, Ordering::SeqCst);
        let to = h.0 as isize;
        std::thread::spawn(move || {
            let r = super::save(&shot);
            drop(shot);
            SAVING.fetch_sub(1, Ordering::SeqCst);
            match r {
                Ok(p) => {
                    bus::tell(bus::FILES);
                    let b = Box::into_raw(Box::new(p));
                    if !bus::post(to, SAVED, 0, b as isize) {
                        drop(unsafe { Box::from_raw(b) });
                    }
                }
                Err(e) => {
                    bus::post(to, WM_CLOSE, 0, 0);
                    sys::alert(&format!("La capture n’a pas pu être enregistrée.\n\n{e}"));
                }
            }
            crate::host::ended();
        });
    }
    unsafe {
        SetTimer(Some(h), 1, STAY, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    }
    let _ = NOTE.compare_exchange(h.0 as isize, 0, Ordering::SeqCst, Ordering::SeqCst);
    IT.with(|i| i.borrow_mut().take());
    if failed {
        sys::alert("Une autre application occupe le presse-papiers : la capture n’a pas pu y être copiée.");
    }
}

// [CAN-04]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    match m {
        SAVED => {
            let p = unsafe { Box::from_raw(l.0 as *mut PathBuf) };
            with(|n| {
                n.path = Some(*p);
                n.waits = false;
                n.draw();
            });
        }
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            unsafe {
                let _ = TrackMouseEvent(&mut t);
                let _ = KillTimer(Some(h), 1);
            }
            with(|n| n.over(n.under(at)));
        }
        WM_MOUSELEAVE => {
            unsafe { SetTimer(Some(h), 1, STAY / 2, None) };
            with(|n| n.over(None));
        }
        WM_LBUTTONUP => {
            if let Some((x, p)) = with(|n| n.under(at).map(|x| (x, n.path.clone()))).flatten() {
                press(h, x, p);
            }
        }
        WM_TIMER | WM_CLOSE => {
            let _ = unsafe { DestroyWindow(h) };
        }
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

fn press(h: HWND, x: Hit, p: Option<PathBuf>) {
    match (x, p) {
        (Hit::Close, _) => {}
        (_, None) => return,
        (Hit::Open, Some(p)) => images::open(p, Vec::new()),
        (Hit::Folder, Some(p)) => {
            if let Some(d) = p.parent() {
                fichiers::win::open(d.into(), false);
            }
        }
        (Hit::Trash, Some(p)) => ops::run(HWND::default(), Job::Trash(vec![p])),
    }
    let _ = unsafe { DestroyWindow(h) };
}

impl Note {
    fn new(shot: &Shot, m: &Monitor) -> Option<Self> {
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: GetModuleHandleW(None).ok()?.into(),
                lpszClassName: CLASS,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                ..Default::default()
            };
            RegisterClassW(&class);
        }
        let g = look::config().verre;
        let k = m.dpi;
        Some(Self {
            panel: Panel::new(CLASS, "Capture SHADE", WS_EX_NOACTIVATE).ok()?,
            brush: police::brush()?,
            back: g.actif.then(|| screen::shared(m, &screen::monitors(), g.flou)).flatten().map(|b| b.0),
            monitor: m.clone(),
            thumb: shot.small((276.0 * k) as u32, (156.0 * k) as u32),
            copied: false,
            waits: false,
            size: (shot.w, shot.h),
            path: None,
            hits: Vec::new(),
            hot: None,
        })
    }

    fn under(&self, p: (f32, f32)) -> Option<Hit> {
        self.hits.iter().find(|x| x.0.has(p.0, p.1)).map(|x| x.1)
    }

    fn over(&mut self, x: Option<Hit>) {
        if x != self.hot {
            self.hot = x;
            self.draw();
        }
    }

    // [CAN-05]
    fn draw(&mut self) {
        let k = self.monitor.dpi;
        let glass = look::config().verre;
        let ink = if text_is_dark(&glass, self.back.as_deref()) { Color::INK } else { Color::WHITE };
        let tall = self.thumb.as_ref().map_or(0.0, |t| t.height() as f32);
        let (w, h) = (300.0 * k, tall + 78.0 * k);
        let a = self.monitor.work;
        let at = [a.right - (w + 16.0 * k) as i32, a.bottom - (h + 16.0 * k) as i32, w as i32, h as i32];
        let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &glass, k, turn: 0 };
        self.panel.begin(at, glass.arrondi.min(18.0) * k, &skin);
        let (f, b) = (&mut self.panel.frame, &mut self.brush);
        self.hits.clear();
        if let Some(t) = &self.thumb {
            let r = Box2::new(((w - t.width() as f32) / 2.0).round(), 12.0 * k, t.width() as f32, tall);
            f.image(t, r.x, r.y);
            if self.hot == Some(Hit::Open) && self.path.is_some() {
                f.fill(r, Color::WHITE.alpha(0.12));
            }
            self.hits.push((r, Hit::Open));
        }
        let y = tall + 12.0 * k;
        let title = match (self.copied, self.waits, self.path.is_some()) {
            (true, false, true) => "Copiée et enregistrée",
            (true, _, false) => "Copiée",
            (false, true, _) => "Enregistrement…",
            (false, _, true) => "Enregistrée",
            _ => "Capture",
        };
        f.text(b, 14.0 * k, y + 27.0 * k, 14.0 * k, title, Align::Left, true, ink);
        let size = format!("{} × {}", self.size.0, self.size.1);
        f.text(b, 14.0 * k, y + 47.0 * k, 12.0 * k, &size, Align::Left, false, ink.alpha(0.65));
        let all = [(icons::CLOSE, Hit::Close), (icons::TRASH, Hit::Trash), (icons::FOLDER, Hit::Folder)];
        let some = if self.path.is_some() { 3 } else { 1 };
        for (n, (icon, x)) in all.into_iter().take(some).enumerate() {
            let r = Box2::new(w - (44.0 + n as f32 * 34.0) * k, y + 17.0 * k, 32.0 * k, 32.0 * k);
            if self.hot == Some(x) {
                f.round(b, r, 9.0 * k, ink.alpha(0.14));
            }
            f.icon(b, icon, r.x + 8.0 * k, r.y + 8.0 * k, 16.0 * k, ink.alpha(0.85), false);
            self.hits.push((r, x));
        }
        self.panel.present();
    }
}
