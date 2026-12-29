mod lire;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use shade_core::config::Glass;
use shade_core::files::{FilesConfig, natural, weight};
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::ui::{Box2, Brush, Frame};
use shade_core::viewer::{Shown, View, viewable};
use shade_win::menu::{self, Place, Row};
use shade_win::screen::{self, Monitor};
use shade_win::{bus, look, police, sys};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::fichiers::ops::{self, Job};
use crate::fichiers::outils::{self, Tool};
use crate::{fichiers, host};
use lire::Loaded;

const CLASS: PCWSTR = w!("ShadeImages");
const TOP: f32 = 46.0;
const SHOW: u32 = WM_APP + 1;
const NEWS: u32 = WM_APP + 2;
const HIDE: usize = 1;
const REEL: usize = 2;
const PLAY: usize = 3;
const TURN: &str = "M 21 12 C 21 16.97 16.97 21 12 21 C 7.03 21 3 16.97 3 12 C 3 7.03 7.03 3 12 3 C 14.52 3 16.93 4 18.74 5.74 L 21 8 M 21 3 L 21 8 L 16 8";

static WINDOW: AtomicIsize = AtomicIsize::new(0);
const ALONE: isize = 1;

type Call = (PathBuf, Vec<PathBuf>);

// [VIF-05]
pub fn open(p: PathBuf, all: Vec<PathBuf>) {
    match WINDOW.compare_exchange(0, ALONE, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => {
            std::thread::spawn(move || {
                if let Err(e) = run((p, all)) {
                    sys::alert(&format!("La visionneuse n’a pas pu s’ouvrir.\n\n{e}"));
                }
                WINDOW.store(0, Ordering::SeqCst);
                host::ended();
            });
        }
        Err(h) if h != ALONE => {
            let b = Box::into_raw(Box::new((p, all)));
            if !bus::post(h, SHOW, 0, b as isize) {
                drop(unsafe { Box::from_raw(b) });
            }
        }
        Err(_) => {}
    }
}

pub fn shown() -> bool {
    WINDOW.load(Ordering::SeqCst) != 0
}

pub fn close() {
    let h = WINDOW.load(Ordering::SeqCst);
    if h > ALONE {
        bus::post(h, WM_CLOSE, 0, 0);
    }
}

pub fn accepts(p: &Path) -> bool {
    p.file_name().is_some_and(|n| viewable(&n.to_string_lossy()))
}

pub fn wanted(p: &Path) -> bool {
    let c = sys::config_path().map(|p| FilesConfig::load(&p.with_file_name("fichiers.json"))).unwrap_or_default();
    c.visionneuse && accepts(p)
}

struct Ask {
    path: PathBuf,
    room: Option<(u32, u32)>,
}

struct Reply {
    path: PathBuf,
    data: Result<Loaded, String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Prev,
    Next,
    Less,
    More,
    Scale,
    Turn,
    Full,
    Trash,
    Menu,
    Rename,
    Shrink,
    Grow,
    Close,
}

#[derive(Clone, Copy)]
enum Act {
    Copy,
    With,
    Tool(Tool),
    Folder,
    Properties,
    Play,
    Rename,
}

struct Kept {
    path: PathBuf,
    frames: Vec<(Shown, u32)>,
    size: (u32, u32),
    whole: bool,
}

struct App {
    hwnd: HWND,
    frame: Frame,
    brush: Brush,
    glass: Glass,
    ink: Color,
    accent: Color,
    k: f32,
    back: Option<(Arc<Backdrop>, Monitor)>,
    all: Vec<PathBuf>,
    at: usize,
    kept: Vec<Kept>,
    failed: Option<(PathBuf, String)>,
    ask: Sender<Ask>,
    waits: Vec<(PathBuf, bool)>,
    rx: Receiver<Reply>,
    view: View,
    reel: usize,
    hits: Vec<(Box2, Hit)>,
    hot: Option<Hit>,
    press: Option<((f32, f32), (f32, f32))>,
    mouse: (f32, f32),
    moved: Instant,
    bars: bool,
    full: Option<WINDOWPLACEMENT>,
    play: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

// [VIF-06]
fn siblings(p: &Path) -> Vec<PathBuf> {
    let name = |p: &PathBuf| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut v: Vec<PathBuf> =
        p.parent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| accepts(p)).collect();
    v.sort_by(|a, b| natural(&name(a), &name(b)));
    v
}

// [VIF-07]
fn worker(hwnd: isize, rx: Receiver<Ask>, tx: Sender<Reply>) {
    let _ = unsafe { OleInitialize(None) };
    while let Ok(a) = rx.recv() {
        let data = lire::read(&a.path, a.room).map_err(|e| e.message());
        if tx.send(Reply { path: a.path, data }).is_err() || !bus::post(hwnd, NEWS, 0, 0) {
            return;
        }
    }
}

// [VIF-08]
fn run(first: Call) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        OleInitialize(None)?;
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            hIcon: sys::icon(true),
            hIconSm: sys::icon(false),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&class);
        let mut c = POINT::default();
        let _ = GetCursorPos(&mut c);
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains(c.x, c.y)).or(all.first()).ok_or("aucun écran")?;
        let (aw, ah) = (m.work.right - m.work.left, m.work.bottom - m.work.top);
        let (w, h) = ((aw as f32 * 0.78) as i32, (ah as f32 * 0.86) as i32);
        let (x, y) = (m.work.left + (aw - w) / 2, m.work.top + (ah - h) / 2);
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, w!("SHADE Images"), WS_OVERLAPPEDWINDOW, x, y, w, h, None, None, Some(inst.into()), None)?;
        fichiers::win::clear(hwnd);
        let app = App::new(hwnd)?;
        APP.with(|a| *a.borrow_mut() = Some(app));
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER);
        with(|a| {
            a.resize();
            a.show(first);
        });
        bus::join(hwnd);
        WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        bus::leave(hwnd);
        APP.with(|a| a.borrow_mut().take());
    }
    Ok(())
}

fn zone(h: HWND, l: LPARAM) -> LRESULT {
    let mut p = POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 };
    let mut r = RECT::default();
    unsafe {
        let _ = ScreenToClient(h, &mut p);
        let _ = GetClientRect(h, &mut r);
    }
    let v = with(|a| {
        if a.full.is_some() {
            return HTCLIENT;
        }
        if !unsafe { IsZoomed(h) }.as_bool() {
            let e = (6.0 * a.k) as i32;
            let c = match (p.x < e, p.y < e, p.x >= r.right - e, p.y >= r.bottom - e) {
                (true, true, ..) => HTTOPLEFT,
                (_, true, true, _) => HTTOPRIGHT,
                (true, _, _, true) => HTBOTTOMLEFT,
                (_, _, true, true) => HTBOTTOMRIGHT,
                (true, ..) => HTLEFT,
                (_, _, true, _) => HTRIGHT,
                (_, true, ..) => HTTOP,
                (.., true) => HTBOTTOM,
                _ => 0,
            };
            if c != 0 {
                return c;
            }
        }
        let (x, y) = (p.x as f32, p.y as f32);
        if y < TOP * a.k && !a.hits.iter().any(|(b, _)| b.has(x, y)) { HTCAPTION } else { HTCLIENT }
    });
    LRESULT(v.unwrap_or(HTCLIENT) as isize)
}

// [VIF-09]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let hit = match m {
        WM_NCCALCSIZE if w.0 != 0 => {
            if unsafe { IsZoomed(h) }.as_bool() {
                let p = unsafe { &mut *(l.0 as *mut NCCALCSIZE_PARAMS) };
                let d = unsafe { GetDpiForWindow(h) };
                let e = unsafe { GetSystemMetricsForDpi(SM_CXFRAME, d) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, d) };
                p.rgrc[0].left += e;
                p.rgrc[0].right -= e;
                p.rgrc[0].top += e;
                p.rgrc[0].bottom -= e;
            }
            None
        }
        WM_NCHITTEST => return zone(h, l),
        WM_NCACTIVATE | WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            if with(App::paint).is_none() {
                let _ = unsafe { ValidateRect(Some(h), None) };
            }
            None
        }
        WM_SIZE => {
            with(App::resize);
            None
        }
        WM_MOVE => {
            with(App::moved);
            None
        }
        WM_DPICHANGED => {
            let r = unsafe { *(l.0 as *const RECT) };
            with(|a| a.k = (w.0 & 0xFFFF) as f32 / 96.0);
            let _ = unsafe { SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE) };
            None
        }
        WM_LBUTTONDOWN => with(|a| a.down(at)).flatten(),
        WM_LBUTTONUP => with(|a| a.up(at)).flatten(),
        WM_LBUTTONDBLCLK => with(|a| if a.under(at).is_some() { a.down(at) } else { Some(Hit::Full) }).flatten(),
        WM_RBUTTONUP => Some(Hit::Menu),
        WM_MOUSEMOVE => {
            with(|a| a.motion(at));
            None
        }
        WM_MOUSELEAVE => {
            with(|a| a.hot = None);
            None
        }
        WM_MOUSEWHEEL => {
            let mut p = POINT { x: at.0 as i32, y: at.1 as i32 };
            let _ = unsafe { ScreenToClient(h, &mut p) };
            let up = (w.0 >> 16) as i16 > 0;
            with(|a| {
                let r = a.room();
                a.view.step(up, (p.x as f32 - r.x, p.y as f32 - r.y));
                a.refine();
            });
            None
        }
        WM_XBUTTONUP => Some(if (w.0 >> 16) & 1 != 0 { Hit::Prev } else { Hit::Next }),
        WM_KEYDOWN => with(|a| a.key(VIRTUAL_KEY(w.0 as u16))).flatten(),
        WM_TIMER => {
            with(|a| a.timer(w.0));
            None
        }
        NEWS => {
            with(App::receive);
            None
        }
        SHOW => {
            let c = unsafe { Box::from_raw(l.0 as *mut Call) };
            with(|a| a.show(*c));
            unsafe {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindow(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
            }
            None
        }
        bus::WALL => {
            with(App::reglass);
            None
        }
        bus::LOOK => {
            with(|a| {
                police::refresh(&mut a.brush);
                a.reglass();
            });
            None
        }
        bus::FILES => {
            with(App::prune);
            None
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            None
        }
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    };
    if let Some(x) = hit {
        press(h, x, m == WM_RBUTTONUP);
    }
    LRESULT(0)
}

// [VIF-10]
fn press(h: HWND, x: Hit, mouse: bool) {
    match x {
        Hit::Close => {
            let _ = unsafe { DestroyWindow(h) };
        }
        Hit::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Hit::Grow => {
            let _ = unsafe { ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }) };
        }
        Hit::Full => full(h),
        Hit::Trash => {
            if let Some(p) = with(|a| a.path()).flatten() {
                ops::run(h, Job::Trash(vec![p]));
            }
        }
        Hit::Menu => options(h, mouse),
        Hit::Rename => {
            if let Some(p) = with(|a| a.path()).flatten() {
                rename(h, &p);
            }
        }
        x => {
            with(|a| a.go(x));
        }
    }
}

// [VIF-11]
fn full(h: HWND) {
    let Some(old) = with(|a| a.full.take()) else { return };
    unsafe {
        let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
        match old {
            Some(p) => {
                SetWindowLongPtrW(h, GWL_STYLE, (style | WS_OVERLAPPEDWINDOW.0) as isize);
                let _ = SetWindowPlacement(h, &p);
                let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
            }
            None => {
                let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
                let _ = GetWindowPlacement(h, &mut p);
                let mut r = RECT::default();
                let _ = GetWindowRect(h, &mut r);
                let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
                let all = screen::monitors();
                let Some(m) = all.iter().find(|m| m.contains(x, y)).or(all.first()) else { return };
                with(|a| a.full = Some(p));
                SetWindowLongPtrW(h, GWL_STYLE, (style & !WS_OVERLAPPEDWINDOW.0) as isize);
                let (w, t) = m.size();
                let _ = SetWindowPos(h, Some(HWND_TOP), m.rect.left, m.rect.top, w, t, SWP_FRAMECHANGED);
            }
        }
    }
    with(App::resize);
}

// [VIF-12]
fn options(h: HWND, mouse: bool) {
    let Some((Some(p), play, at)) = with(|a| {
        let b = a.hits.iter().find(|x| x.1 == Hit::Menu).map(|x| x.0).unwrap_or_default();
        (a.path(), a.play, (b.x + b.w / 2.0, b.y))
    }) else {
        return;
    };
    let one = [p.clone()];
    let mut v = vec![
        Row::new("Copier\tCtrl+C", Act::Copy).icon(icons::COPY),
        Row::new("Renommer…\tF2", Act::Rename).icon(icons::PENCIL),
        Row::new("Diaporama\tF5", Act::Play).icon(icons::PLAY).check(play),
        Row::Line,
        Row::new("Ouvrir avec…", Act::With).icon(icons::APP),
        Row::new("Afficher dans son dossier", Act::Folder).icon(icons::FOLDER),
    ];
    v.extend(outils::rows(&one, Act::Tool));
    v.extend([Row::Line, Row::new("Propriétés", Act::Properties).icon(icons::INFO)]);
    let place = if mouse {
        Place::Cursor
    } else {
        let mut q = POINT { x: at.0 as i32, y: at.1 as i32 };
        let _ = unsafe { ClientToScreen(h, &mut q) };
        Place::Above(q.x, q.y)
    };
    match menu::show(v, place) {
        Some(Act::Copy) => copy(h, &p),
        Some(Act::Rename) => rename(h, &p),
        Some(Act::Play) => {
            with(App::slides);
        }
        Some(Act::With) => ops::launch(h, &p, w!("openas"), None, None),
        Some(Act::Folder) => fichiers::win::open(p, false),
        Some(Act::Tool(t)) => outils::run(h, &one, t),
        Some(Act::Properties) => ops::launch(h, &p, w!("properties"), None, None),
        None => {}
    }
}

fn copy(h: HWND, p: &Path) {
    if let Err(e) = ops::copy(h, &[p.to_path_buf()], false) {
        sys::alert(&e.message());
    }
}

fn rename(h: HWND, p: &Path) {
    let old = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let Some(n) = shade_win::prompt::ask("Renommer", "", &old, false).map(|n| n.trim().to_string()).filter(|n| *n != old) else { return };
    if let Err(e) = shade_core::files::valid_name(&n) {
        return sys::alert(e);
    }
    let to = p.with_file_name(&n);
    with(|a| {
        if let Some(x) = a.all.get_mut(a.at) {
            x.clone_from(&to);
        }
        a.kept.iter_mut().filter(|k| k.path == *p).for_each(|k| k.path.clone_from(&to));
        a.named();
    });
    ops::run(h, Job::Rename(p.to_path_buf(), n));
}

impl App {
    fn new(hwnd: HWND) -> Result<Self, Box<dyn std::error::Error>> {
        let (ask, asked) = channel();
        let (tx, rx) = channel();
        let h = hwnd.0 as isize;
        std::thread::spawn(move || worker(h, asked, tx));
        let mut a = Self {
            hwnd,
            frame: Frame::new(1, 1),
            brush: police::brush().ok_or("police introuvable")?,
            glass: look::config().verre,
            ink: Color::WHITE,
            accent: Color::WHITE,
            k: unsafe { GetDpiForWindow(hwnd) }.max(48) as f32 / 96.0,
            back: None,
            all: Vec::new(),
            at: 0,
            kept: Vec::new(),
            failed: None,
            ask,
            waits: Vec::new(),
            rx,
            view: View::default(),
            reel: 0,
            hits: Vec::new(),
            hot: None,
            press: None,
            mouse: (-1.0, -1.0),
            moved: Instant::now(),
            bars: true,
            full: None,
            play: false,
        };
        a.reglass();
        Ok(a)
    }

    fn dirty(&self) {
        let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
    }

    fn path(&self) -> Option<PathBuf> {
        self.all.get(self.at).cloned()
    }

    fn reglass(&mut self) {
        self.glass = look::config().verre;
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)).or(all.first()).cloned();
        self.back = m.filter(|_| self.glass.actif).and_then(|m| screen::shared(&m, &all, self.glass.flou).map(|b| (b.0, m)));
        self.ink = if text_is_dark(&self.glass, self.back.as_ref().map(|b| &*b.0)) { Color::INK } else { Color::WHITE };
        self.accent = Color::hex(&self.glass.accent).unwrap_or(Color::WHITE);
        self.dirty();
    }

    fn moved(&mut self) {
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        if self.back.as_ref().is_some_and(|b| !b.1.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)) {
            self.reglass();
        }
        self.dirty();
    }

    // [VIF-13]
    fn room(&self) -> Box2 {
        let (w, h) = (self.frame.w as f32, self.frame.h as f32);
        if self.full.is_some() { Box2::new(0.0, 0.0, w, h) } else { Box2::new(0.0, TOP * self.k, w, (h - TOP * self.k).max(1.0)) }
    }

    fn resize(&mut self) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        if r.right <= 0 || r.bottom <= 0 {
            return;
        }
        if (r.right, r.bottom) != (self.frame.w, self.frame.h) {
            self.frame = Frame::new(r.right, r.bottom);
        }
        let room = self.room();
        self.view.room = (room.w, room.h);
        self.view.settle();
        self.refine();
    }

    // [VIF-14]
    fn show(&mut self, (p, all): Call) {
        let all = if all.len() > 1 { all } else { siblings(&p) };
        self.at = all.iter().position(|x| *x == p).unwrap_or(0);
        self.all = if all.contains(&p) { all } else { vec![p] };
        self.kept.clear();
        self.turn_to(self.at);
    }

    fn named(&self) {
        let n = self.path().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
        let _ = unsafe { SetWindowTextW(self.hwnd, &HSTRING::from(if n.is_empty() { "SHADE Images".into() } else { n })) };
    }

    fn turn_to(&mut self, n: usize) {
        self.at = n;
        self.reel = 0;
        self.failed = None;
        self.view = View { room: self.view.room, ..Default::default() };
        self.named();
        let near = |d: isize| self.all.get((n as isize + d).rem_euclid(self.all.len().max(1) as isize) as usize).cloned();
        let keep: Vec<PathBuf> = [0, 1, -1].into_iter().filter_map(near).collect();
        self.kept.retain(|k| keep.contains(&k.path));
        self.waits.retain(|w| keep.contains(&w.0));
        self.adopt();
        for p in keep {
            if !self.kept.iter().any(|k| k.path == p) {
                self.fetch(p, false);
            }
        }
        self.refine();
    }

    fn fetch(&mut self, p: PathBuf, whole: bool) {
        if self.waits.iter().any(|w| w.0 == p && (w.1 || !whole)) {
            return;
        }
        let room = (!whole).then(|| (self.view.room.0.max(64.0) as u32, self.view.room.1.max(64.0) as u32));
        self.waits.push((p.clone(), whole));
        let _ = self.ask.send(Ask { path: p, room });
    }

    fn adopt(&mut self) {
        let Some(k) = self.path().and_then(|p| self.kept.iter().find(|k| k.path == p)) else { return };
        self.view.size = (k.size.0 as f32, k.size.1 as f32);
        self.view.settle();
        let wait = k.frames.get(self.reel).filter(|_| k.frames.len() > 1).map(|f| f.1);
        unsafe {
            let _ = KillTimer(Some(self.hwnd), REEL);
            if let Some(ms) = wait {
                SetTimer(Some(self.hwnd), REEL, ms, None);
            }
        }
    }

    // [VIF-15]
    fn refine(&mut self) {
        self.dirty();
        let Some(k) = self.path().and_then(|p| self.kept.iter().find(|k| k.path == p)) else { return };
        let have = k.frames.first().map_or(0, |f| f.0.size().0) as f32;
        if !k.whole && k.size.0 as f32 * self.view.zoom > have * 1.02 {
            let p = k.path.clone();
            self.fetch(p, true);
        }
    }

    fn receive(&mut self) {
        while let Ok(r) = self.rx.try_recv() {
            let Some(i) = self.waits.iter().position(|w| w.0 == r.path) else { continue };
            self.waits.remove(i);
            let here = self.path().as_ref() == Some(&r.path);
            match r.data {
                Ok(l) => {
                    self.kept.retain(|k| k.path != r.path);
                    let frames = l.frames.into_iter().map(|(p, d)| (Shown::new(p), d)).collect();
                    self.kept.push(Kept { path: r.path, frames, size: l.size, whole: l.whole });
                    if here {
                        self.adopt();
                    }
                }
                Err(e) if here => self.failed = Some((r.path, e)),
                Err(_) => {}
            }
        }
        self.refine();
    }

    // [VIF-16]
    fn prune(&mut self) {
        let Some(p) = self.path().filter(|p| !p.exists()) else { return };
        self.all.retain(|x| *x != p);
        self.kept.retain(|k| k.path != p);
        if self.all.is_empty() {
            let _ = unsafe { PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
            return;
        }
        self.turn_to(self.at.min(self.all.len() - 1));
    }

    fn go(&mut self, x: Hit) {
        let n = self.all.len();
        let mid = (self.view.room.0 / 2.0, self.view.room.1 / 2.0);
        match x {
            Hit::Prev if n > 1 => return self.turn_to((self.at + n - 1) % n),
            Hit::Next if n > 1 => return self.turn_to((self.at + 1) % n),
            Hit::Less => self.view.step(false, mid),
            Hit::More => self.view.step(true, mid),
            Hit::Scale if self.view.fit && (self.view.zoom - 1.0).abs() > 0.001 => self.view.zoom_to(1.0, mid),
            Hit::Scale => {
                self.view.fit = true;
                self.view.settle();
            }
            Hit::Turn => self.view.rotate(true),
            _ => {}
        }
        self.refine();
    }

    fn slides(&mut self) {
        self.play = !self.play;
        unsafe {
            let _ = KillTimer(Some(self.hwnd), PLAY);
            if self.play {
                SetTimer(Some(self.hwnd), PLAY, 4000, None);
            }
        }
        self.dirty();
    }

    // [VIF-17]
    fn key(&mut self, k: VIRTUAL_KEY) -> Option<Hit> {
        let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
        let n = self.all.len();
        match k {
            VK_ESCAPE if self.full.is_some() => return Some(Hit::Full),
            VK_ESCAPE => return Some(Hit::Close),
            VK_F11 | VK_F => return Some(Hit::Full),
            VK_LEFT | VK_PRIOR | VK_BACK => return Some(Hit::Prev),
            VK_RIGHT | VK_NEXT | VK_SPACE => return Some(Hit::Next),
            VK_HOME if n > 0 => self.turn_to(0),
            VK_END if n > 0 => self.turn_to(n - 1),
            VK_ADD | VK_OEM_PLUS | VK_UP => return Some(Hit::More),
            VK_SUBTRACT | VK_OEM_MINUS | VK_DOWN => return Some(Hit::Less),
            VK_0 | VK_NUMPAD0 => {
                self.view.fit = true;
                self.view.settle();
                self.refine();
            }
            VK_1 | VK_NUMPAD1 => {
                self.view.zoom_to(1.0, (self.view.room.0 / 2.0, self.view.room.1 / 2.0));
                self.refine();
            }
            VK_R => {
                self.view.rotate(!shift);
                self.refine();
            }
            VK_F5 => self.slides(),
            VK_DELETE => return Some(Hit::Trash),
            VK_APPS => return Some(Hit::Menu),
            VK_F2 => return Some(Hit::Rename),
            VK_C if ctrl => {
                if let Some(p) = self.path() {
                    copy(self.hwnd, &p);
                }
            }
            _ => {}
        }
        None
    }

    fn timer(&mut self, id: usize) {
        match id {
            HIDE => {
                let _ = unsafe { KillTimer(Some(self.hwnd), HIDE) };
                if self.full.is_some() && self.hot.is_none() && self.moved.elapsed() > Duration::from_millis(1800) {
                    self.bars = false;
                    unsafe { SetCursor(None) };
                    self.dirty();
                }
            }
            REEL => {
                let n = self.path().and_then(|p| self.kept.iter().find(|k| k.path == p)).map_or(0, |k| k.frames.len());
                if n > 1 {
                    self.reel = (self.reel + 1) % n;
                    self.adopt();
                    self.dirty();
                }
            }
            PLAY => self.go(Hit::Next),
            _ => {}
        }
    }

    fn under(&self, p: (f32, f32)) -> Option<Hit> {
        self.hits.iter().find(|x| x.0.has(p.0, p.1)).map(|x| x.1)
    }

    // [VIF-18]
    fn down(&mut self, p: (f32, f32)) -> Option<Hit> {
        if self.under(p).is_none() {
            self.press = Some((p, self.view.at));
            unsafe { SetCapture(self.hwnd) };
        }
        None
    }

    fn up(&mut self, p: (f32, f32)) -> Option<Hit> {
        if self.press.take().is_some() {
            let _ = unsafe { ReleaseCapture() };
            return None;
        }
        self.under(p)
    }

    fn motion(&mut self, p: (f32, f32)) {
        if p == self.mouse {
            return;
        }
        self.mouse = p;
        self.moved = Instant::now();
        if let Some((from, at)) = self.press {
            self.view.at = (at.0 + p.0 - from.0, at.1 + p.1 - from.1);
            self.view.settle();
            return self.dirty();
        }
        let hot = self.under(p);
        let show = !self.bars;
        if show || hot != self.hot {
            (self.bars, self.hot) = (true, hot);
            self.dirty();
        }
        unsafe {
            let shape = if hot.is_none() && self.view.loose() && self.room().has(p.0, p.1) { IDC_SIZEALL } else { IDC_ARROW };
            SetCursor(LoadCursorW(None, shape).ok());
            SetTimer(Some(self.hwnd), HIDE, 2000, None);
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut t);
        }
    }

    fn paint(&mut self) {
        let mut ps = PAINTSTRUCT::default();
        unsafe {
            let dc = BeginPaint(self.hwnd, &mut ps);
            self.draw();
            let i = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: self.frame.w,
                    biHeight: -self.frame.h,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let (w, h) = (self.frame.w as u32, self.frame.h as u32);
            SetDIBitsToDevice(dc, 0, 0, w, h, 0, 0, 0, h, self.frame.px.as_ptr().cast(), &i, DIB_RGB_COLORS);
            let _ = EndPaint(self.hwnd, &ps);
        }
    }

    // [VIF-19]
    fn draw(&mut self) {
        self.fill();
        if self.full.is_none() {
            let big = unsafe { IsZoomed(self.hwnd) }.as_bool();
            let r = if big { 0.0 } else { self.glass.arrondi.min(32.0) * self.k };
            self.frame.outline(r, if big { 0.0 } else { 1.0 }, self.ink.alpha(0.2));
        }
    }

    fn fill(&mut self) {
        let k = self.k;
        let (wide, tall) = (self.frame.w as f32, self.frame.h as f32);
        let whole = Box2::new(0.0, 0.0, wide, tall);
        let tint = Color::hex(&self.glass.teinte).unwrap_or(Color::INK);
        let full = self.full.is_some();
        self.frame.clip(None);
        match &self.back {
            _ if full => self.frame.fill(whole, Color { r: 0, g: 0, b: 0, a: 1.0 }),
            Some((b, m)) => {
                let mut p = POINT::default();
                let _ = unsafe { ClientToScreen(self.hwnd, &mut p) };
                b.cover(&mut self.frame, (p.x - m.rect.left, p.y - m.rect.top), tint, self.glass.durete / 100.0);
            }
            None => self.frame.fill(whole, tint),
        }
        let ink = if full { Color::WHITE } else { self.ink };
        let shade = Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 1.0 };
        let accent = self.accent;
        let room = self.room();
        if !full {
            self.frame.fill(room, shade.alpha(0.22));
        }
        let path = self.path();
        let mut d = self.view.dest();
        (d.x, d.y) = (d.x + room.x, d.y + room.y);
        let mut about = String::new();
        let turn = self.view.turn;
        let reel = self.reel;
        let mid = (room.x + room.w / 2.0, room.y + room.h / 2.0);
        if let Some(x) = path.as_ref().and_then(|p| self.kept.iter_mut().find(|x| x.path == *p)) {
            about = format!("{} × {}", x.size.0, x.size.1);
            if let Some(s) = x.frames.get_mut(reel) {
                s.0.draw(&mut self.frame, room, d, turn);
            }
        } else {
            let t = match &self.failed {
                Some((_, e)) => format!("Image illisible : {}", e.trim()),
                None => "Chargement…".into(),
            };
            let t = self.brush.elide(&t, 14.0 * k, false, room.w - 60.0 * k);
            self.frame.text(&mut self.brush, mid.0, mid.1, 14.0 * k, &t, Align::Center, false, ink.alpha(0.7));
        }
        self.hits.clear();
        let (f, b) = (&mut self.frame, &mut self.brush);
        let hot = self.hot;
        if !full {
            for (n, (icon, x)) in [(icons::CLOSE, Hit::Close), (icons::SQUARE, Hit::Grow), (icons::MINUS, Hit::Shrink)].into_iter().enumerate() {
                let r = Box2::new(wide - (42.0 + n as f32 * 38.0) * k, 7.0 * k, 32.0 * k, 32.0 * k);
                if hot == Some(x) {
                    f.round(b, r, 9.0 * k, if n == 0 { accent.alpha(0.6) } else { ink.alpha(0.14) });
                }
                f.icon(b, icon, r.x + 8.0 * k, r.y + 8.0 * k, 16.0 * k, ink.alpha(0.85), false);
                self.hits.push((r, x));
            }
            let name = path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let bytes = path.as_ref().and_then(|p| std::fs::metadata(p).ok()).map(|m| weight(m.len())).unwrap_or_default();
            let more = [about, bytes].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("  ·  ");
            let side = b.width(&more, 12.0 * k, false);
            let name = b.elide(&name, 14.0 * k, true, (wide - 190.0 * k - side).max(40.0));
            let used = f.text(b, 18.0 * k, 29.0 * k, 14.0 * k, &name, Align::Left, true, ink);
            f.text(b, 18.0 * k + used + 14.0 * k, 29.0 * k, 12.0 * k, &more, Align::Left, false, ink.alpha(0.6));
        }
        if full && !self.bars {
            return;
        }
        let zoom = format!("{:.0} %", self.view.zoom * 100.0);
        let place = format!("{} / {}", self.at + 1, self.all.len());
        let buttons: [(&'static str, Hit); 9] = [
            (icons::LEFT, Hit::Prev),
            (icons::RIGHT, Hit::Next),
            (icons::MINUS, Hit::Less),
            ("", Hit::Scale),
            (icons::PLUS, Hit::More),
            (TURN, Hit::Turn),
            (if full { icons::RESTORE } else { icons::MONITOR }, Hit::Full),
            (icons::TRASH, Hit::Trash),
            (icons::MORE, Hit::Menu),
        ];
        let count = b.width(&place, 12.5 * k, false) + 22.0 * k;
        let w = 8.0 * 38.0 * k + 62.0 * k + count + 16.0 * k;
        let bar = Box2::new((wide - w) / 2.0, tall - 62.0 * k, w, 46.0 * k);
        f.round(b, bar, 16.0 * k, Color { r: 12, g: 14, b: 18, a: 0.72 });
        let paper = Color::WHITE;
        let mut x = bar.x + 8.0 * k;
        for (icon, h) in buttons {
            let r = Box2::new(x, bar.y + 5.0 * k, if h == Hit::Scale { 62.0 } else { 38.0 } * k, 36.0 * k);
            if hot == Some(h) {
                f.round(b, r, 11.0 * k, paper.alpha(0.16));
            }
            if h == Hit::Scale {
                f.text(b, r.x + r.w / 2.0, r.y + 23.0 * k, 13.0 * k, &zoom, Align::Center, false, paper);
            } else {
                f.icon(b, icon, r.x + 10.0 * k, r.y + 9.0 * k, 18.0 * k, paper.alpha(0.9), false);
            }
            self.hits.push((r, h));
            x += r.w;
            if h == Hit::Next {
                f.text(b, x + count / 2.0, r.y + 23.0 * k, 12.5 * k, &place, Align::Center, false, if self.play { accent } else { paper.alpha(0.75) });
                x += count;
            }
        }
        if self.play {
            f.fill(Box2::new(bar.x + 18.0 * k, bar.y + bar.h - 3.0 * k, bar.w - 36.0 * k, 2.0 * k), accent);
        }
    }
}
