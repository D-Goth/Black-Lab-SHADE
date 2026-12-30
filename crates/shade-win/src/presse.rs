use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use shade_core::clips::{Clip, Clips, LARGE, What, ago, picture};
use shade_core::config::Glass;
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::ui::{Box2, Brush, Edit};
use shade_win::panel::{Panel, Skin};
use shade_win::screen::{self, Monitor};
use shade_win::{bus, clip, look, police, sys};
use tiny_skia::Pixmap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{CF_DIB, CF_HDROP, CF_UNICODETEXT};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::dock::app::tap;
use crate::focus::Focus;

const WATCH: PCWSTR = w!("ShadePresseVeille");
const CLASS: PCWSTR = w!("ShadePresse");
const WIDE: f32 = 440.0;
const TALL: f32 = 580.0;
const TOP: f32 = 108.0;
const FRESH: u32 = WM_APP + 1;
const EXTRA: usize = 2 << 20;

static STORE: LazyLock<Mutex<Clips>> = LazyLock::new(Mutex::default);
static WATCHER: AtomicIsize = AtomicIsize::new(0);
static ON: AtomicBool = AtomicBool::new(false);
static WINDOW: AtomicIsize = AtomicIsize::new(0);

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

fn now() -> u64 {
    unsafe { GetTickCount64() / 1000 }
}

// [PRS-01]
pub fn start() {
    if !look::config().presse_papiers || ON.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| unsafe {
        let Ok(inst) = GetModuleHandleW(None) else { return };
        let class = WNDCLASSW { lpfnWndProc: Some(hear), hInstance: inst.into(), lpszClassName: WATCH, ..Default::default() };
        RegisterClassW(&class);
        let Ok(h) = CreateWindowExW(WINDOW_EX_STYLE(0), WATCH, w!(""), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(inst.into()), None) else {
            ON.store(false, Ordering::SeqCst);
            return;
        };
        WATCHER.store(h.0 as isize, Ordering::SeqCst);
        let _ = AddClipboardFormatListener(h);
        listen(h);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
        WATCHER.store(0, Ordering::SeqCst);
        ON.store(false, Ordering::SeqCst);
    });
}

// [PRS-02]
pub fn stop() {
    bus::post(WATCHER.load(Ordering::SeqCst), WM_CLOSE, 0, 0);
    if let Ok(mut s) = STORE.lock() {
        s.clear(true);
    }
}

unsafe extern "system" fn hear(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_CLIPBOARDUPDATE => {
            unsafe { SetTimer(Some(h), 1, 180, None) };
        }
        WM_TIMER => {
            let _ = unsafe { KillTimer(Some(h), 1) };
            listen(h);
        }
        WM_CLOSE => unsafe {
            let _ = RemoveClipboardFormatListener(h);
            let _ = DestroyWindow(h);
        },
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

fn format(n: PCWSTR) -> u32 {
    unsafe { RegisterClipboardFormatW(n) }
}

fn has(f: u32) -> bool {
    unsafe { IsClipboardFormatAvailable(f) }.is_ok()
}

fn bytes(f: u32, most: usize) -> Option<Vec<u8>> {
    unsafe {
        let g = HGLOBAL(GetClipboardData(f).ok()?.0);
        let n = GlobalSize(g);
        if n == 0 || n > most {
            return None;
        }
        let p = GlobalLock(g).cast::<u8>();
        let v = (!p.is_null()).then(|| std::slice::from_raw_parts(p, n).to_vec());
        let _ = GlobalUnlock(g);
        v
    }
}

// [PRS-03]
fn secret() -> bool {
    if has(format(w!("ExcludeClipboardContentFromMonitorProcessing"))) || has(format(w!("Clipboard Viewer Ignore"))) {
        return true;
    }
    let f = format(w!("CanIncludeInClipboardHistory"));
    has(f) && bytes(f, 64).is_some_and(|b| b.iter().take(4).all(|x| *x == 0))
}

type Found = (What, String, Vec<(u32, Vec<u8>)>);

// [PRS-04]
fn grab() -> Option<Found> {
    if secret() {
        return None;
    }
    let (text, files, image) = (CF_UNICODETEXT.0 as u32, CF_HDROP.0 as u32, CF_DIB.0 as u32);
    if has(files) {
        let b = bytes(files, LARGE)?;
        let d = HDROP(unsafe { GetClipboardData(files) }.ok()?.0);
        let n = unsafe { DragQueryFileW(d, u32::MAX, None) };
        let name = |i: u32| {
            let mut b = [0u16; 1024];
            let k = unsafe { DragQueryFileW(d, i, Some(&mut b)) } as usize;
            let p = String::from_utf16_lossy(&b[..k.min(b.len())]);
            p.rsplit('\\').find(|s| !s.is_empty()).unwrap_or(&p).to_string()
        };
        let all: Vec<String> = (0..n.min(200)).map(name).collect();
        return Some((What::Files(n as usize), all.join(", "), vec![(files, b)]));
    }
    if has(text) {
        let b = bytes(text, LARGE)?;
        let t: Vec<u16> = b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
        let mut v = vec![(text, b)];
        for f in [format(w!("HTML Format")), format(w!("Rich Text Format"))] {
            v.extend(has(f).then(|| bytes(f, EXTRA)).flatten().map(|b| (f, b)));
        }
        return Some((What::Text, String::from_utf16_lossy(&t), v));
    }
    let b = has(image).then(|| bytes(image, LARGE)).flatten()?;
    let s = picture(&b)?;
    Some((What::Image(s.w, s.h), String::new(), vec![(image, b)]))
}

fn opened<R>(h: HWND, f: impl FnOnce() -> R) -> Option<R> {
    for _ in 0..12 {
        if unsafe { OpenClipboard(Some(h)) }.is_ok() {
            let r = f();
            let _ = unsafe { CloseClipboard() };
            return Some(r);
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    None
}

fn listen(h: HWND) {
    let Some(Some((what, text, data))) = opened(h, grab) else { return };
    if let Ok(mut s) = STORE.lock() {
        s.add(what, &text, data, now());
    }
    bus::post(WINDOW.load(Ordering::SeqCst), FRESH, 0, 0);
}

// [PRS-05]
fn put(h: HWND, c: &Clip) -> bool {
    opened(h, || unsafe {
        let _ = EmptyClipboard();
        c.data.iter().fold(false, |ok, (f, b)| clip::global(b).and_then(|g| SetClipboardData(*f, Some(HANDLE(g.0)))).is_ok() || ok)
    })
    .unwrap_or(false)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Row(usize),
    Pin(usize),
    Drop(usize),
    Clear,
    Switch,
}

struct Sheet {
    panel: Panel,
    brush: Brush,
    glass: Glass,
    back: Option<Arc<Backdrop>>,
    monitor: Monitor,
    k: f32,
    ink: Color,
    accent: Color,
    last: HWND,
    focus: Option<Focus>,
    query: Edit,
    ids: Vec<u64>,
    at: usize,
    scroll: f32,
    full: f32,
    hits: Vec<(Box2, Hit)>,
    hot: Option<Hit>,
    mouse: (f32, f32),
    thumbs: HashMap<u64, Option<Pixmap>>,
}

thread_local! {
    static IT: RefCell<Option<Sheet>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Sheet) -> R) -> Option<R> {
    IT.with(|p| p.try_borrow_mut().ok().and_then(|mut p| p.as_mut().map(f)))
}

// [PRS-06]
pub fn open() {
    let h = WINDOW.load(Ordering::SeqCst);
    if h != 0 {
        bus::post(h, WM_CLOSE, 0, 0);
        return;
    }
    let last = unsafe { GetForegroundWindow() }.0 as isize;
    std::thread::spawn(move || {
        if WINDOW.compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            return;
        }
        run(HWND(last as *mut _));
        WINDOW.store(0, Ordering::SeqCst);
    });
}

pub fn shown() -> bool {
    WINDOW.load(Ordering::SeqCst) != 0
}

pub fn close() {
    bus::post(WINDOW.load(Ordering::SeqCst), WM_CLOSE, 0, 0);
}

fn run(last: HWND) -> Option<()> {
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
    let mut s = Sheet::new(last)?;
    let h = s.panel.hwnd;
    s.search();
    s.panel.show(true);
    s.focus = Some(Focus::take(h));
    IT.with(|i| *i.borrow_mut() = Some(s));
    WINDOW.store(h.0 as isize, Ordering::SeqCst);
    unsafe {
        SetTimer(Some(h), 1, 80, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    IT.with(|i| i.borrow_mut().take());
    Some(())
}

// [PRS-07]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    match m {
        WM_TIMER => {
            if with(|s| s.focus.as_mut().is_some_and(|f| f.lost(&[]))) == Some(true) {
                let _ = unsafe { DestroyWindow(h) };
            }
        }
        FRESH => {
            with(Sheet::search);
        }
        WM_MOUSEMOVE => {
            with(|s| s.motion(at));
        }
        WM_MOUSEWHEEL => {
            with(|s| s.roll(-((w.0 >> 16) as i16 as f32) / 120.0 * 72.0));
        }
        WM_LBUTTONUP => {
            if let Some(Some(x)) = with(|s| s.under(at)) {
                press(h, x);
            }
        }
        WM_KEYDOWN => {
            let k = VIRTUAL_KEY(w.0 as u16);
            match k {
                VK_ESCAPE if with(|s| s.query.is_empty()) == Some(false) => {
                    with(|s| {
                        s.query = Edit::default();
                        s.search();
                    });
                }
                VK_ESCAPE => {
                    let _ = unsafe { DestroyWindow(h) };
                }
                VK_RETURN => press(h, Hit::Row(with(|s| s.at).unwrap_or(0))),
                k => {
                    with(|s| s.key(k));
                }
            }
        }
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32).filter(|c| !c.is_control()) {
                with(|s| {
                    s.query.insert(&c.to_string());
                    s.at = 0;
                    s.scroll = 0.0;
                    s.search();
                });
            }
        }
        bus::SHUT | WM_CLOSE => {
            let _ = unsafe { DestroyWindow(h) };
        }
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

fn press(h: HWND, x: Hit) {
    let id = |i: usize| with(|s| s.ids.get(i).copied()).flatten();
    match x {
        Hit::Row(i) => {
            let Some(c) = id(i).and_then(|n| STORE.lock().ok().and_then(|s| s.get(n).cloned())) else { return };
            let last = with(|s| s.last).unwrap_or_default();
            let ok = put(h, &c);
            let _ = unsafe { DestroyWindow(h) };
            if ok {
                paste(last);
            } else {
                sys::alert("Une autre application occupe le presse-papiers. Réessayez.");
            }
        }
        Hit::Pin(i) | Hit::Drop(i) => {
            if let (Some(n), Ok(mut s)) = (id(i), STORE.lock()) {
                if x == Hit::Pin(i) { s.pin(n) } else { s.remove(n) }
            }
            with(Sheet::search);
        }
        Hit::Clear => {
            if let Ok(mut s) = STORE.lock() {
                s.clear(false);
            }
            with(Sheet::search);
        }
        Hit::Switch => {
            look::change(|c| c.presse_papiers = !c.presse_papiers);
            apply();
            std::thread::sleep(Duration::from_millis(60));
            with(Sheet::search);
        }
    }
}

pub fn apply() {
    if look::config().presse_papiers { start() } else { stop() }
}

// [PRS-08]
fn paste(last: HWND) {
    unsafe {
        if !IsWindow(Some(last)).as_bool() {
            return;
        }
        let _ = SetForegroundWindow(last);
        let end = Instant::now() + Duration::from_millis(600);
        let held = || [VK_LWIN, VK_RWIN, VK_CONTROL, VK_SHIFT, VK_MENU, VK_RETURN].iter().any(|k| GetAsyncKeyState(k.0 as i32) < 0);
        while Instant::now() < end && (GetForegroundWindow() != last || held()) {
            std::thread::sleep(Duration::from_millis(15));
        }
        if GetForegroundWindow() != last || held() {
            return;
        }
    }
    std::thread::sleep(Duration::from_millis(40));
    let (c, v) = (VK_CONTROL.0, VK_V.0);
    tap(&[(c, true), (v, true), (v, false), (c, false)]);
}

// [PRS-09]
fn spot(last: HWND, all: &[Monitor], w: i32, h: i32) -> Option<([i32; 4], Monitor)> {
    let mut i = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    let mut p = POINT::default();
    let near = unsafe {
        let r = GetGUIThreadInfo(GetWindowThreadProcessId(last, None), &mut i).is_ok() && !i.hwndCaret.is_invalid() && i.rcCaret.bottom > i.rcCaret.top;
        p = if r { POINT { x: i.rcCaret.left, y: i.rcCaret.bottom + 8 } } else { p };
        r && ClientToScreen(i.hwndCaret, &mut p).as_bool()
    };
    if !near {
        let _ = unsafe { GetCursorPos(&mut p) };
    }
    let m = all.iter().find(|m| m.contains(p.x, p.y)).or(all.first())?.clone();
    let a = m.work;
    let (x, y) = if near { (p.x, if p.y + h > a.bottom { p.y - h - 40 } else { p.y }) } else { ((a.left + a.right - w) / 2, (a.top + a.bottom - h) / 2) };
    let (x, y) = (x.clamp(a.left + 8, (a.right - w - 8).max(a.left + 8)), y.clamp(a.top + 8, (a.bottom - h - 8).max(a.top + 8)));
    Some(([x, y, w, h], m))
}

impl Sheet {
    fn new(last: HWND) -> Option<Self> {
        let all = screen::monitors();
        let mut c = POINT::default();
        let _ = unsafe { GetCursorPos(&mut c) };
        let k = all.iter().find(|m| m.contains(c.x, c.y)).or(all.first())?.dpi;
        let (at, m) = spot(last, &all, (WIDE * k) as i32, (TALL * k) as i32)?;
        let glass = look::config().verre;
        let back = glass.actif.then(|| screen::shared(&m, &all, glass.flou)).flatten().map(|b| b.0);
        let mut panel = Panel::new(CLASS, "Presse-papiers SHADE", WINDOW_EX_STYLE(0)).ok()?;
        panel.at = at;
        Some(Self {
            ink: if text_is_dark(&glass, back.as_deref()) { Color::INK } else { Color::WHITE },
            accent: Color::hex(&glass.accent).unwrap_or(Color::WHITE),
            focus: None,
            panel,
            brush: police::brush()?,
            glass,
            back,
            k,
            monitor: m,
            last,
            query: Edit::default(),
            ids: Vec::new(),
            at: 0,
            scroll: 0.0,
            full: 0.0,
            hits: Vec::new(),
            hot: None,
            mouse: (-1.0, -1.0),
            thumbs: HashMap::new(),
        })
    }

    fn search(&mut self) {
        self.ids = STORE.lock().map(|s| s.find(&self.query.text())).unwrap_or_default();
        self.at = self.at.min(self.ids.len().saturating_sub(1));
        self.draw();
    }

    fn view(&self) -> Box2 {
        let [_, _, w, h] = self.panel.at;
        Box2::new(0.0, TOP * self.k, w as f32, h as f32 - (TOP + 12.0) * self.k)
    }

    fn under(&self, p: (f32, f32)) -> Option<Hit> {
        let v = self.view();
        let hit = self.hits.iter().rev().find(|x| x.0.has(p.0, p.1)).map(|x| x.1);
        hit.filter(|h| matches!(h, Hit::Clear | Hit::Switch) || v.has(p.0, p.1))
    }

    fn motion(&mut self, p: (f32, f32)) {
        if p == self.mouse {
            return;
        }
        self.mouse = p;
        let hot = self.under(p);
        if let Some(Hit::Row(i) | Hit::Pin(i) | Hit::Drop(i)) = hot {
            self.at = i;
        }
        if hot != self.hot {
            self.hot = hot;
            self.draw();
        }
    }

    fn roll(&mut self, by: f32) {
        self.scroll = (self.scroll + by * self.k).clamp(0.0, (self.full - self.view().h).max(0.0));
        self.draw();
    }

    // [PRS-10]
    fn key(&mut self, k: VIRTUAL_KEY) {
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        let id = self.ids.get(self.at).copied();
        match k {
            VK_UP => self.at = self.at.saturating_sub(1),
            VK_DOWN => self.at = (self.at + 1).min(self.ids.len().saturating_sub(1)),
            VK_HOME => self.at = 0,
            VK_END => self.at = self.ids.len().saturating_sub(1),
            VK_BACK => {
                self.query.erase(true, ctrl);
                self.search();
            }
            VK_DELETE => {
                if let (Some(n), Ok(mut s)) = (id, STORE.lock()) {
                    s.remove(n);
                }
                self.search();
            }
            VK_P if ctrl => {
                if let (Some(n), Ok(mut s)) = (id, STORE.lock()) {
                    s.pin(n);
                }
                self.search();
                self.at = self.ids.iter().position(|i| Some(*i) == id).unwrap_or(0);
            }
            _ => return,
        }
        let v = self.view();
        if let Some((b, _)) = self.rows().get(self.at) {
            self.scroll = self.scroll.clamp((b.y + b.h - v.h).max(0.0), b.y);
        }
        self.draw();
    }

    fn rows(&self) -> Vec<(Box2, u64)> {
        let (k, w) = (self.k, self.panel.at[2] as f32);
        let Ok(s) = STORE.lock() else { return Vec::new() };
        let mut y = 0.0;
        let mut v = Vec::new();
        for id in &self.ids {
            let tall = if s.get(*id).is_some_and(|c| matches!(c.what, What::Image(..))) { 116.0 } else { 70.0 } * k;
            v.push((Box2::new(12.0 * k, y, w - 24.0 * k, tall), *id));
            y += tall + 6.0 * k;
        }
        v
    }

    // [PRS-11]
    fn draw(&mut self) {
        let (k, at, on) = (self.k, self.panel.at, look::config().presse_papiers);
        let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: 1 };
        self.panel.begin(at, (self.glass.arrondi * k).min(24.0 * k), &skin);
        let (ink, accent, view) = (self.ink, self.accent, self.view());
        let shade = Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 1.0 };
        let rows = self.rows();
        self.full = rows.last().map_or(0.0, |r| r.0.y + r.0.h);
        self.scroll = self.scroll.clamp(0.0, (self.full - view.h).max(0.0));
        let (f, b, w) = (&mut self.panel.frame, &mut self.brush, at[2] as f32);
        self.hits.clear();
        f.fill(Box2::new(0.0, 0.0, w, at[3] as f32), shade.alpha(0.25));
        f.text(b, 20.0 * k, 33.0 * k, 16.0 * k, "Presse-papiers", Align::Left, true, ink);
        let s = Box2::new(w - 60.0 * k, 15.0 * k, 42.0 * k, 24.0 * k);
        f.round(b, s, 12.0 * k, if on { accent } else { ink.alpha(0.2) });
        f.round(b, Box2::new(s.x + if on { 21.0 } else { 3.0 } * k, s.y + 3.0 * k, 18.0 * k, 18.0 * k), 9.0 * k, Color::WHITE);
        self.hits.push((s, Hit::Switch));
        if on && !self.ids.is_empty() {
            let r = Box2::new(w - 104.0 * k, 11.0 * k, 32.0 * k, 32.0 * k);
            if self.hot == Some(Hit::Clear) {
                f.round(b, r, 9.0 * k, ink.alpha(0.14));
            }
            f.icon(b, icons::TRASH, r.x + 8.0 * k, r.y + 8.0 * k, 16.0 * k, ink.alpha(0.85), false);
            self.hits.push((r, Hit::Clear));
        }
        let find = Box2::new(12.0 * k, 54.0 * k, w - 24.0 * k, 40.0 * k);
        f.round(b, find, 12.0 * k, ink.alpha(0.09));
        f.icon(b, icons::SEARCH, find.x + 13.0 * k, find.y + 12.0 * k, 16.0 * k, ink.alpha(0.55), false);
        let t = self.query.text();
        let (tx, ty) = (find.x + 40.0 * k, find.y + 25.0 * k);
        if t.is_empty() {
            f.text(b, tx, ty, 13.5 * k, "Chercher", Align::Left, false, ink.alpha(0.5));
        } else {
            let t = b.elide(&t, 13.5 * k, false, find.w - 60.0 * k);
            let used = f.text(b, tx, ty, 13.5 * k, &t, Align::Left, false, ink);
            f.fill(Box2::new(tx + used + 1.0, find.y + 11.0 * k, 1.3 * k, 18.0 * k), ink);
        }
        if rows.is_empty() {
            let note = match (on, self.query.is_empty()) {
                (false, _) => {
                    "Activez l’historique pour retrouver ce que vous avez copié.\n\nIl reste en mémoire : rien n’est écrit sur le disque ni envoyé, et tout s’efface à la fermeture de SHADE.\n\nLes mots de passe signalés par votre gestionnaire de mots de passe sont ignorés."
                }
                (_, true) => "Rien pour l’instant. Ce que vous copiez apparaîtra ici.",
                _ => "Rien ne correspond.",
            };
            let lines = b.flow(note, 13.5 * k, w - 72.0 * k);
            for (i, l) in lines.iter().enumerate() {
                f.text(b, w / 2.0, view.y + (56.0 + i as f32 * 21.0) * k, 13.5 * k, l, Align::Center, false, ink.alpha(0.7));
            }
            return self.panel.present();
        }
        f.clip(Some(view));
        let Ok(store) = STORE.lock() else { return };
        for (i, (r, id)) in rows.iter().enumerate() {
            let r = Box2::new(r.x, r.y + view.y - self.scroll, r.w, r.h);
            let Some(c) = store.get(*id).filter(|_| r.y < view.y + view.h && r.y + r.h > view.y) else { continue };
            let picked = i == self.at;
            f.round(b, r, 12.0 * k, if picked { accent.alpha(0.28) } else { ink.alpha(0.06) });
            self.hits.push((r, Hit::Row(i)));
            let room = r.w - if picked { 96.0 } else { 34.0 } * k;
            let foot = r.y + r.h - 12.0 * k;
            if let What::Image(..) = c.what {
                let (tw, th) = ((r.w - 120.0 * k) as u32, (76.0 * k) as u32);
                let p = self.thumbs.entry(*id).or_insert_with(|| c.data.first().and_then(|d| picture(&d.1)).and_then(|s| s.small(tw, th)));
                match p {
                    Some(p) => f.image(p, r.x + 14.0 * k, r.y + 10.0 * k),
                    None => f.icon(b, icons::IMAGE, r.x + 14.0 * k, r.y + 24.0 * k, 32.0 * k, ink.alpha(0.6), false),
                }
            } else {
                let mut left = r.x + 14.0 * k;
                if let What::Files(_) = c.what {
                    f.icon(b, icons::FILE, left, r.y + 12.0 * k, 18.0 * k, accent, false);
                    left += 26.0 * k;
                }
                let one: String = c.text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(400).collect();
                let (x, y) = b.wrap(&one, 13.5 * k, room - (left - r.x - 14.0 * k));
                f.text(b, left, r.y + 24.0 * k, 13.5 * k, &x, Align::Left, false, ink);
                f.text(b, left, r.y + 42.0 * k, 13.5 * k, &y, Align::Left, false, ink);
            }
            let t = format!("{}  ·  {}", c.label(), ago(now().saturating_sub(c.at)));
            f.text(b, r.x + 14.0 * k, foot + 2.0 * k, 11.5 * k, &t, Align::Left, false, ink.alpha(0.5));
            let icons = [(icons::CLOSE, Hit::Drop(i)), (icons::PIN, Hit::Pin(i))];
            for (n, (d, h)) in icons.into_iter().enumerate().filter(|x| picked || x.0 == 1 && c.pinned) {
                let q = Box2::new(r.x + r.w - (38.0 + n as f32 * 32.0) * k, r.y + 8.0 * k, 30.0 * k, 30.0 * k);
                if self.hot == Some(h) {
                    f.round(b, q, 8.0 * k, ink.alpha(0.16));
                }
                let c = if n == 1 && c.pinned { accent } else { ink.alpha(0.8) };
                let c = if picked && n == 1 && c == accent { ink } else { c };
                f.icon(b, d, q.x + 8.0 * k, q.y + 8.0 * k, 14.0 * k, c, false);
                self.hits.push((q, h));
            }
        }
        drop(store);
        f.clip(None);
        if self.full > view.h {
            let tall = (view.h * view.h / self.full).max(30.0 * k);
            let y = view.y + (view.h - tall) * self.scroll / (self.full - view.h);
            f.round(b, Box2::new(w - 9.0 * k, y, 5.0 * k, tall), 2.5 * k, ink.alpha(0.3));
        }
        self.panel.present();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copie_relue() {
        let h = HWND::default();
        let t = format!("SHADE essai {}", std::process::id());
        clip::copy_text(h, &t).unwrap();
        let (what, text, data) = opened(h, grab).unwrap().unwrap();
        assert_eq!((what, text.as_str()), (What::Text, t.as_str()));
        let mut s = Clips::default();
        s.add(what, &text, data, 0);
        clip::copy_text(h, "autre").unwrap();
        assert!(put(h, &s.list()[0]));
        assert_eq!(clip::read_text(h).as_deref(), Some(t.as_str()));
        opened(h, || unsafe {
            let _ = EmptyClipboard();
            let f = format(w!("ExcludeClipboardContentFromMonitorProcessing"));
            let _ = SetClipboardData(f, Some(HANDLE(clip::global(&[0; 4]).unwrap().0)));
            let _ = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(clip::global(&[65, 0, 0, 0]).unwrap().0)));
        });
        assert!(opened(h, grab).unwrap().is_none());
    }
}
