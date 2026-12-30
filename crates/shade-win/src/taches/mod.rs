pub mod agir;
mod demarrage;
mod dessin;
pub mod journal;
mod liens;
mod mesure;
mod pc;
mod services;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use shade_core::config::Glass;
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::history::{Day, Metric};
use shade_core::icons;
use shade_core::paint::Color;
use shade_core::tasks::{Col, Group, Proc, TasksConfig, Verb, groups, key_of};
use shade_core::ui::{Box2, Brush, Edit, Frame};
use shade_win::menu::{self, Place, Row};
use shade_win::screen::{self, Monitor};
use shade_win::{bus, clip, look, police, prompt, sys};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::System::Threading::PROCESS_CREATION_FLAGS;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::dock::{app::WAKE, apps, bar::Icons};
use crate::{depart, fichiers, host};
use demarrage::Entry;
pub use demarrage::repair;
use liens::Link;
use mesure::{Sampler, Series, State};
use services::Service;

pub const OPEN: &str = "--taches";
const CLASS: PCWSTR = w!("ShadeTaches");
const NEWS: u32 = WM_APP + 60;
const SHOW: u32 = WM_APP + 61;
const AGAIN: u32 = WM_APP + 62;
const ALONE: isize = 1;

const PROCS: usize = 0;
const PERF: usize = 1;
const START: usize = 2;
const SERVICES: usize = 3;
const LINKS: usize = 4;
const PAST: usize = 5;
const PC: usize = 6;
const PAGES: usize = 7;

static WINDOW: AtomicIsize = AtomicIsize::new(0);

// [GES-01]
pub fn open() {
    match WINDOW.compare_exchange(0, ALONE, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => {
            std::thread::spawn(|| {
                if let Err(e) = run() {
                    sys::alert(&format!("Le gestionnaire des tâches n’a pas pu s’ouvrir.\n\n{e}"));
                }
                WINDOW.store(0, Ordering::SeqCst);
                host::ended();
            });
        }
        Err(h) if h != ALONE => {
            bus::post(h, SHOW, 0, 0);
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

enum Ask {
    Services(Vec<Service>),
    Links,
    Start,
    Past(u32, u32),
    Pc(Box<State>),
}

enum News {
    State(Box<State>),
    Services(Vec<Service>),
    Links(Vec<Link>),
    Start(Vec<Entry>),
    Past(Box<Day>),
    Pc(Vec<pc::Card>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Do {
    End,
    Again,
    Folder,
    Rank,
    Service(Verb),
    Record,
    Erase,
    Keep,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Page(usize),
    Close,
    Shrink,
    Grow,
    Pin,
    Find,
    Wipe,
    Sort(usize),
    Row(usize),
    Fold(usize),
    Side(usize),
    Toggle(usize),
    Pause,
    Metric(usize),
    Span(usize),
    Graph,
    Do(Do),
}

#[derive(Debug, Clone, PartialEq)]
enum Line {
    Title(String),
    Group(usize),
    Child(usize, usize),
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Pick {
    key: String,
    one: Option<(u32, i64)>,
}

struct Past {
    day: Day,
    from: u32,
    to: u32,
    metric: Metric,
    span: usize,
    at: Option<u32>,
    asked: Instant,
}

const SPANS: [(&str, u32); 6] = [("5 min", 300), ("1 h", 3600), ("6 h", 21_600), ("24 h", 86_400), ("7 j", 604_800), ("30 j", 2_592_000)];

struct App {
    hwnd: HWND,
    frame: Frame,
    brush: Option<Brush>,
    glass: Glass,
    ink: Color,
    accent: Color,
    k: f32,
    back: Option<(Arc<Backdrop>, Monitor)>,
    base: Vec<u32>,
    based: Option<(i32, i32, i32, i32)>,
    cfg: TasksConfig,
    icons: Icons,
    state: State,
    fresh: bool,
    series: Series,
    page: usize,
    query: Edit,
    typing: bool,
    pause: bool,
    groups: Vec<Group>,
    lines: Vec<Line>,
    unfolded: HashSet<String>,
    pick: Pick,
    side: String,
    services: Vec<Service>,
    links: Vec<Link>,
    entries: Vec<Entry>,
    cards: Vec<pc::Card>,
    order: Vec<usize>,
    sorts: [(usize, bool); PAGES],
    chosen: Option<String>,
    past: Past,
    scroll: [f32; PAGES],
    view: Box2,
    full: f32,
    hits: Vec<(Box2, Hit)>,
    hot: Option<Hit>,
    mouse: (f32, f32),
    moved: Instant,
    bar: Option<(f32, f32)>,
    asks: Sender<Ask>,
    waiting: usize,
    rx: Receiver<News>,
    stop: Arc<AtomicBool>,
    held: Arc<AtomicBool>,
    turn: u32,
}

impl Drop for App {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

// [GES-02]
fn meter(h: isize, tx: Sender<News>, stop: Arc<AtomicBool>, held: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut s = Sampler::new();
        s.take();
        std::thread::sleep(Duration::from_millis(250));
        while !stop.load(Ordering::Relaxed) {
            let from = Instant::now();
            if !held.load(Ordering::Relaxed) && (tx.send(News::State(Box::new(s.take()))).is_err() || !bus::post(h, NEWS, 0, 0)) {
                return;
            }
            while from.elapsed() < Duration::from_millis(1000) && !stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    });
}

// [GES-03]
fn reader(h: isize, rx: Receiver<Ask>, tx: Sender<News>) {
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        while let Ok(a) = rx.recv() {
            let n = match a {
                Ask::Services(old) => News::Services(services::all(&old)),
                Ask::Links => News::Links(liens::all()),
                Ask::Start => News::Start(demarrage::all()),
                Ask::Past(a, b) => News::Past(Box::new(journal::dir().map(|d| shade_core::history::range(&d, a, b)).unwrap_or_default())),
                Ask::Pc(s) => News::Pc(pc::cards(&s)),
            };
            if tx.send(n).is_err() || !bus::post(h, NEWS, 0, 0) {
                return;
            }
        }
    });
}

// [GES-04]
fn run() -> Result<(), Box<dyn std::error::Error>> {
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
        let cfg = journal::config();
        let mut c = POINT::default();
        let _ = GetCursorPos(&mut c);
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains(c.x, c.y)).or(all.first()).ok_or("aucun écran")?;
        let (aw, ah) = (m.work.right - m.work.left, m.work.bottom - m.work.top);
        let (w, h) = (((1320.0 * m.dpi) as i32).min(aw - 16), ((840.0 * m.dpi) as i32).min(ah - 16));
        let kept = cfg.fenetre.filter(|r| all.iter().any(|m| m.contains(r[0] + r[2] / 2, r[1] + 20)));
        let [x, y, w, h] = kept.unwrap_or([m.work.left + (aw - w) / 2, m.work.top + (ah - h) / 2, w, h]);
        let ex = if cfg.epingle { WS_EX_TOPMOST } else { WINDOW_EX_STYLE(0) };
        let hwnd = CreateWindowExW(ex, CLASS, w!("Gestionnaire des tâches"), WS_OVERLAPPEDWINDOW, x, y, w, h, None, None, Some(inst.into()), None)?;
        fichiers::win::clear(hwnd);
        let big = cfg.agrandie;
        let app = App::new(hwnd, cfg)?;
        APP.with(|a| *a.borrow_mut() = Some(app));
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER);
        with(App::resize);
        bus::join(hwnd);
        WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
        let _ = ShowWindow(hwnd, if big { SW_SHOWMAXIMIZED } else { SW_SHOW });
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
        let (x, y) = (p.x as f32 / a.k, p.y as f32 / a.k);
        if y < 60.0 && a.under((x, y)).is_none() { HTCAPTION } else { HTCLIENT }
    });
    LRESULT(v.unwrap_or(HTCLIENT) as isize)
}

// [GES-05]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = with(|a| (l.0 as i16 as f32 / a.k, (l.0 >> 16) as i16 as f32 / a.k)).unwrap_or_default();
    match m {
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
        }
        WM_NCHITTEST => return zone(h, l),
        WM_NCACTIVATE | WM_ERASEBKGND => return LRESULT(1),
        WM_GETMINMAXINFO => {
            let k = unsafe { GetDpiForWindow(h) }.max(48) as f32 / 96.0;
            let i = unsafe { &mut *(l.0 as *mut MINMAXINFO) };
            i.ptMinTrackSize = POINT { x: (820.0 * k) as i32, y: (520.0 * k) as i32 };
        }
        WM_PAINT => {
            if with(App::paint).is_none() {
                let _ = unsafe { ValidateRect(Some(h), None) };
            }
        }
        WM_SIZE => {
            with(App::resize);
        }
        WM_MOVE => {
            with(App::moved);
        }
        WM_DPICHANGED => {
            let r = unsafe { *(l.0 as *const RECT) };
            with(|a| a.k = (w.0 & 0xFFFF) as f32 / 96.0);
            let _ = unsafe { SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE) };
        }
        WM_LBUTTONDOWN => {
            if let Some(Some(x)) = with(|a| a.down(at)) {
                press(h, x);
            }
        }
        WM_LBUTTONDBLCLK => {
            if let Some(Some(x)) = with(|a| a.double(at)) {
                press(h, x);
            }
        }
        WM_LBUTTONUP => {
            with(|a| {
                if a.bar.take().is_some() {
                    let _ = unsafe { ReleaseCapture() };
                }
            });
        }
        WM_RBUTTONUP => {
            if let Some(Some(x @ Hit::Row(_))) = with(|a| a.down(at)) {
                with(|a| a.go(x));
                options(h);
            }
        }
        WM_MOUSEMOVE => {
            with(|a| a.motion(at, w.0 & 1 != 0));
        }
        WM_MOUSELEAVE => {
            with(|a| {
                a.hot = None;
                a.mouse = (-1.0, -1.0);
                a.dirty();
            });
        }
        WM_MOUSEWHEEL => {
            with(|a| a.roll(-((w.0 >> 16) as i16 as f32) / 120.0 * 108.0));
        }
        WM_KEYDOWN => {
            if let Some(Some(x)) = with(|a| a.key(VIRTUAL_KEY(w.0 as u16))) {
                press(h, x);
            }
        }
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32).filter(|c| !c.is_control()) {
                with(|a| a.letter(c));
            }
        }
        WM_CONTEXTMENU => {}
        NEWS => {
            with(App::receive);
        }
        AGAIN => {
            with(App::refresh);
        }
        SHOW => unsafe {
            if IsIconic(h).as_bool() {
                let _ = ShowWindow(h, SW_RESTORE);
            }
            let _ = SetForegroundWindow(h);
        },
        WAKE => {
            with(|a| {
                if a.icons.receive() {
                    a.dirty();
                }
            });
        }
        bus::WALL => {
            with(App::reglass);
        }
        bus::LOOK => {
            with(|a| {
                if let Some(b) = &mut a.brush {
                    police::refresh(b);
                }
                a.reglass();
            });
        }
        WM_CLOSE => {
            with(App::keep);
            let _ = unsafe { DestroyWindow(h) };
        }
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

fn later(h: HWND, f: impl FnOnce() -> bool + Send + 'static) {
    let h = h.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if f() {
            bus::post(h, AGAIN, 0, 0);
        }
    });
}

// [GES-06]
fn press(h: HWND, x: Hit) {
    match x {
        Hit::Close => {
            bus::post(h.0 as isize, WM_CLOSE, 0, 0);
        }
        Hit::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Hit::Grow => {
            let _ = unsafe { ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }) };
        }
        Hit::Pin => {
            let on = with(|a| {
                a.cfg.epingle = !a.cfg.epingle;
                a.keep();
                a.dirty();
                a.cfg.epingle
            });
            let _ = unsafe { SetWindowPos(h, Some(if on == Some(true) { HWND_TOPMOST } else { HWND_NOTOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) };
        }
        Hit::Toggle(i) => toggle(h, i),
        Hit::Do(d) => act(h, d),
        x => {
            with(|a| a.go(x));
        }
    }
}

fn toggle(h: HWND, i: usize) {
    if i == usize::MAX {
        return later(h, || {
            depart::choose();
            true
        });
    }
    let Some(Some(e)) = with(|a| a.entries.get(i).cloned()) else { return };
    later(h, move || demarrage::set(&e, !e.on).is_ok() || agir::run(e.order(!e.on)));
}

struct Target {
    name: String,
    path: String,
    all: Vec<Proc>,
}

// [GES-07]
fn act(h: HWND, d: Do) {
    match d {
        Do::End | Do::Again => {
            let Some(Some(t)) = with(|a| a.target()) else { return };
            later(h, move || {
                let v: Vec<&Proc> = t.all.iter().collect();
                if d == Do::Again {
                    agir::relaunch(&t.name, &v, &t.path);
                    return true;
                }
                agir::finish(&t.name, &v)
            });
        }
        Do::Folder => {
            let p = with(|a| match a.page {
                START => a.chosen.as_ref().and_then(|c| a.entries.iter().find(|e| e.key == *c)).map(|e| e.path.clone()),
                _ => a.target().map(|t| t.path),
            });
            match p.flatten().map(PathBuf::from).filter(|p| p.is_file()) {
                Some(p) => fichiers::win::open(p, true),
                None => sys::alert("L’emplacement de ce programme est introuvable."),
            }
        }
        Do::Rank => {
            let Some(Some(t)) = with(|a| a.target()) else { return };
            let now = t.all.first().map_or("", |p| agir::rank(p.pid, p.start));
            let rows = agir::RANKS[..5].iter().map(|(n, f)| Row::new(n, *f).check(*n == now)).collect();
            if let Some(f) = menu::show(rows, Place::Cursor) {
                rank(&t, f);
            }
        }
        Do::Service(v) => {
            let Some(Some(s)) = with(|a| a.chosen.as_ref().and_then(|c| a.services.iter().find(|s| s.name == *c)).cloned()) else { return };
            later(h, move || agir::service(v, &s.name, &s.title));
        }
        Do::Record => {
            let on = with(|a| {
                a.cfg.historique = !a.cfg.historique;
                a.keep();
                a.cfg.historique
            });
            if on == Some(true) {
                journal::start()
            } else {
                journal::stop()
            }
            with(App::refresh);
        }
        Do::Erase => {
            if prompt::confirm("Effacer l’historique", "Toutes les mesures enregistrées sur ce PC seront supprimées.", "Effacer").unwrap_or(false) {
                journal::erase();
                journal::start();
                with(App::refresh);
            }
        }
        Do::Keep => {
            let now = with(|a| a.cfg.jours).unwrap_or(30);
            let rows = [1u32, 3, 7, 14, 30].map(|n| Row::new(&if n == 1 { "1 jour".into() } else { format!("{n} jours") }, n).check(n == now));
            if let Some(n) = menu::show(rows.into(), Place::Cursor) {
                with(|a| {
                    a.cfg.jours = n;
                    a.keep();
                    a.dirty();
                });
            }
        }
    }
}

fn rank(t: &Target, f: PROCESS_CREATION_FLAGS) {
    for p in &t.all {
        if let Err(e) = agir::set_rank(p.pid, p.start, f) {
            return sys::alert(&format!("La priorité n’a pas pu être changée.\n\n{}", e.message()));
        }
    }
    with(|a| a.dirty());
}

#[derive(Clone)]
enum Act {
    Do(Do),
    Rank(PROCESS_CREATION_FLAGS),
    Fold,
    Copy(String),
    Find(String),
    Toggle(usize),
}

// [GES-08]
fn options(h: HWND) {
    let rows = with(|a| a.menu()).unwrap_or_default();
    match menu::show(rows, Place::Cursor) {
        Some(Act::Do(d)) => act(h, d),
        Some(Act::Rank(f)) => {
            if let Some(Some(t)) = with(|a| a.target()) {
                rank(&t, f);
            }
        }
        Some(Act::Fold) => {
            with(|a| {
                let k = a.pick.key.clone();
                a.fold(&k);
            });
        }
        Some(Act::Copy(t)) => {
            let _ = clip::copy_text(h, &t);
        }
        Some(Act::Find(t)) => {
            with(|a| a.seek(&t));
        }
        Some(Act::Toggle(i)) => toggle(h, i),
        None => {}
    }
}

impl App {
    // [GES-09]
    fn new(hwnd: HWND, cfg: TasksConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let (tx, rx) = channel();
        let (asks, arx) = channel();
        let (stop, held): (Arc<AtomicBool>, Arc<AtomicBool>) = Default::default();
        let id = hwnd.0 as isize;
        reader(id, arx, tx.clone());
        meter(id, tx, stop.clone(), held.clone());
        let glass = look::config().verre;
        let mut a = Self {
            hwnd,
            frame: Frame::new(1, 1),
            brush: Some(police::brush().ok_or("police introuvable")?),
            ink: Color::WHITE,
            accent: Color::WHITE,
            glass,
            k: unsafe { GetDpiForWindow(hwnd) }.max(48) as f32 / 96.0,
            back: None,
            base: Vec::new(),
            based: None,
            cfg,
            icons: Icons::new(apps::painter(hwnd)),
            state: State::default(),
            fresh: false,
            series: HashMap::new(),
            page: PROCS,
            query: Edit::default(),
            typing: false,
            pause: false,
            groups: Vec::new(),
            lines: Vec::new(),
            unfolded: HashSet::new(),
            pick: Pick::default(),
            side: "cpu".into(),
            services: Vec::new(),
            links: Vec::new(),
            entries: Vec::new(),
            cards: Vec::new(),
            order: Vec::new(),
            sorts: [(0, false); PAGES],
            chosen: None,
            past: Past { day: Day::default(), from: 0, to: 1, metric: Metric::Cpu, span: 1, at: None, asked: Instant::now() },
            scroll: [0.0; PAGES],
            view: Box2::default(),
            full: 0.0,
            hits: Vec::new(),
            hot: None,
            mouse: (-1.0, -1.0),
            moved: Instant::now(),
            bar: None,
            asks,
            waiting: 0,
            rx,
            stop,
            held,
            turn: 0,
        };
        a.sorts[LINKS] = (4, false);
        a.reglass();
        Ok(a)
    }

    fn dirty(&self) {
        let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
    }

    fn keep(&mut self) {
        unsafe {
            let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            if GetWindowPlacement(self.hwnd, &mut p).is_ok() {
                self.cfg.agrandie = IsZoomed(self.hwnd).as_bool() || IsIconic(self.hwnd).as_bool() && p.flags.0 & WPF_RESTORETOMAXIMIZED.0 != 0;
                let mut r = p.rcNormalPosition;
                if !self.cfg.agrandie && !IsIconic(self.hwnd).as_bool() {
                    let _ = GetWindowRect(self.hwnd, &mut r);
                }
                self.cfg.fenetre = Some([r.left, r.top, r.right - r.left, r.bottom - r.top]);
            }
        }
        if let Some(p) = journal::config_path() {
            let _ = self.cfg.save(&p);
        }
    }

    // [GES-10]
    fn reglass(&mut self) {
        self.glass = look::config().verre;
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)).or(all.first()).cloned();
        self.back = m.filter(|_| self.glass.actif).and_then(|m| screen::shared(&m, &all, self.glass.flou).map(|b| (b.0, m)));
        self.ink = if text_is_dark(&self.glass, self.back.as_ref().map(|b| &*b.0)) { Color::INK } else { Color::WHITE };
        self.accent = Color::hex(&self.glass.accent).unwrap_or(Color::WHITE);
        self.based = None;
        self.dirty();
    }

    fn moved(&mut self) {
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        if self.back.as_ref().is_some_and(|b| !b.1.contains(x, y)) && screen::monitors().iter().any(|m| m.contains(x, y)) {
            return self.reglass();
        }
        self.dirty();
    }

    fn resize(&mut self) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        if r.right > 0 && r.bottom > 0 && (r.right != self.frame.w || r.bottom != self.frame.h) {
            self.frame = Frame::new(r.right, r.bottom);
            self.based = None;
        }
        self.dirty();
    }

    fn paint(&mut self) {
        let mut ps = PAINTSTRUCT::default();
        unsafe {
            let dc = BeginPaint(self.hwnd, &mut ps);
            self.backdrop();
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

    fn backdrop(&mut self) {
        let mut p = POINT::default();
        let _ = unsafe { ClientToScreen(self.hwnd, &mut p) };
        let key = Some((p.x, p.y, self.frame.w, self.frame.h));
        self.frame.clip(None);
        if self.based == key {
            return self.frame.px.copy_from_slice(&self.base);
        }
        let tint = Color::hex(&self.glass.teinte).unwrap_or(Color::INK);
        match &self.back {
            Some((b, m)) => b.cover(&mut self.frame, (p.x - m.rect.left, p.y - m.rect.top), tint, self.glass.durete / 100.0),
            None => {
                let (w, h) = (self.frame.w as f32, self.frame.h as f32);
                self.frame.fill(Box2::new(0.0, 0.0, w, h), tint);
            }
        }
        self.base.clone_from(&self.frame.px);
        self.based = key;
    }

    // [GES-11]
    fn receive(&mut self) {
        while let Ok(n) = self.rx.try_recv() {
            if !matches!(n, News::State(_)) {
                self.waiting = self.waiting.saturating_sub(1);
            }
            match n {
                News::State(s) => self.adopt(*s),
                News::Services(v) => {
                    self.services = v;
                    self.arrange();
                }
                News::Links(v) => {
                    self.links = v;
                    self.arrange();
                }
                News::Start(v) => {
                    self.entries = v;
                    self.arrange();
                }
                News::Past(d) => self.past.day = *d,
                News::Pc(v) => self.cards = v,
            }
        }
        self.dirty();
    }

    // [GES-12]
    fn adopt(&mut self, s: State) {
        self.turn += 1;
        let (disk, read, write) = s.disk();
        let (rx, tx) = s.net();
        let q = &mut self.series;
        let mut add = |k: &str, a: f32, b: f32| mesure::push(q, k, [a, b]);
        add("cpu", s.cpu, 0.0);
        add("mem", s.mem.part(), 0.0);
        add("disk", disk, (read + write) as f32);
        add("net", (rx + tx) as f32, 0.0);
        add("gpu", s.gpu(), 0.0);
        s.cores.iter().enumerate().for_each(|(i, c)| add(&format!("core{i}"), *c, 0.0));
        s.disks.iter().for_each(|d| {
            add(&format!("disk{}", d.index), d.active, 0.0);
            add(&format!("rate{}", d.index), d.read as f32, d.write as f32);
        });
        s.nets.iter().for_each(|n| add(&format!("net:{}", n.name), n.rx as f32, n.tx as f32));
        s.cards.iter().for_each(|c| {
            add(&format!("gpu:{}", c.luid), c.load, 0.0);
            add(&format!("vram:{}", c.luid), if c.total > 0 { c.used as f32 / c.total as f32 * 100.0 } else { 0.0 }, 0.0);
        });
        let mut sums: HashMap<String, (f32, f32)> = HashMap::new();
        for p in &s.procs {
            let e = sums.entry(format!("*{}", key_of(p))).or_default();
            *e = (e.0 + p.cpu, e.1 + p.memory as f32);
        }
        self.series.retain(|k, _| !k.starts_with('*') || sums.contains_key(k));
        for (k, (a, b)) in &sums {
            mesure::push(&mut self.series, k, [*a, *b]);
        }
        if let Some((pid, start)) = self.pick.one {
            let k = format!("*{pid}:{start}");
            if let Some(p) = s.procs.iter().find(|p| (p.pid, p.start) == (pid, start)) {
                mesure::push(&mut self.series, &k, [p.cpu, p.memory as f32]);
            }
        }
        self.state = s;
        self.fresh = true;
        if self.page == PROCS || self.pick.key.is_empty() {
            self.arrange();
        }
        if self.turn.is_multiple_of(3) && matches!(self.page, SERVICES | LINKS)
            || self.page == PAST && self.past.asked.elapsed().as_secs() >= [5, 5, 20, 60, 300, 600][self.past.span]
        {
            self.refresh();
        }
        if self.page == PC && self.cards.is_empty() && self.turn > 3 {
            self.refresh();
        }
    }

    // [GES-13]
    fn refresh(&mut self) {
        if self.waiting > 0 {
            return;
        }
        let a = match self.page {
            SERVICES => Ask::Services(self.services.clone()),
            LINKS => Ask::Links,
            START => Ask::Start,
            PC => Ask::Pc(Box::new(self.state.clone())),
            PAST => {
                self.past.asked = Instant::now();
                self.past.to = journal::now();
                self.past.from = self.past.to - SPANS[self.past.span].1;
                Ask::Past(self.past.from, self.past.to)
            }
            _ => return,
        };
        self.waiting += usize::from(self.asks.send(a).is_ok());
    }

    fn steady(&self) -> bool {
        self.page == PROCS && self.view.has(self.mouse.0, self.mouse.1) && self.moved.elapsed() < Duration::from_millis(2500)
    }

    // [GES-14]
    fn arrange(&mut self) {
        let q = self.query.text();
        let low = q.trim().to_lowercase();
        let has = |v: &[&str]| low.is_empty() || v.iter().any(|t| t.to_lowercase().contains(&low));
        let (by, down) = self.sorts[self.page];
        let turn = |o: std::cmp::Ordering| if down { o.reverse() } else { o };
        let fold = |t: &str| t.to_lowercase();
        match self.page {
            PROCS | PERF => {
                let mut v = groups(&self.state.procs, self.cfg.tri, self.cfg.decroissant, &q);
                if self.steady() {
                    let was: HashMap<&str, usize> = self.groups.iter().enumerate().map(|(i, g)| (g.key.as_str(), i)).collect();
                    v.sort_by_key(|g| (g.kind, was.get(g.key.as_str()).copied().unwrap_or(usize::MAX)));
                }
                self.groups = v;
                self.lines.clear();
                let mut kind = None;
                for (i, g) in self.groups.iter().enumerate() {
                    if kind != Some(g.kind) {
                        kind = Some(g.kind);
                        let n = self.groups.iter().filter(|x| x.kind == g.kind).count();
                        self.lines.push(Line::Title(format!("{}  ·  {n}", g.kind.label())));
                    }
                    self.lines.push(Line::Group(i));
                    if g.items.len() > 1 && self.unfolded.contains(&g.key) {
                        self.lines.extend(g.items.iter().map(|p| Line::Child(i, *p)));
                    }
                }
                if self.fresh && !self.pick.key.is_empty() && !self.state.procs.iter().any(|p| key_of(p) == self.pick.key) {
                    self.pick = Pick::default();
                }
                if let Some(one) = self.pick.one
                    && !self.state.procs.iter().any(|p| (p.pid, p.start) == one)
                {
                    self.pick.one = None;
                }
            }
            SERVICES => {
                let s = &self.services;
                self.order = (0..s.len()).filter(|i| has(&[&s[*i].title, &s[*i].name, &s[*i].about, &s[*i].pid.to_string()])).collect();
                self.order.sort_by(|a, b| {
                    let (a, b) = (&s[*a], &s[*b]);
                    let o = match by {
                        1 => fold(&a.name).cmp(&fold(&b.name)),
                        2 => a.pid.cmp(&b.pid),
                        3 => a.state().cmp(b.state()),
                        4 => a.start.cmp(b.start),
                        _ => fold(&a.title).cmp(&fold(&b.title)),
                    };
                    turn(o).then_with(|| fold(&a.title).cmp(&fold(&b.title)))
                });
            }
            LINKS => {
                let s = &self.links;
                let names: HashMap<u32, &Proc> = self.state.procs.iter().map(|p| (p.pid, p)).collect();
                let name = |l: &Link| names.get(&l.pid).map_or("", |p| p.name());
                self.order = (0..s.len())
                    .filter(|i| {
                        let l = &s[*i];
                        has(&[name(l), names.get(&l.pid).map_or("", |p| &p.file), &l.near, &l.far, l.kind, l.state()])
                            || [l.pid.to_string(), l.port.to_string(), l.to.to_string()].contains(&low)
                    })
                    .collect();
                self.order.sort_by(|a, b| {
                    let (a, b) = (&s[*a], &s[*b]);
                    let o = match by {
                        1 => a.pid.cmp(&b.pid),
                        2 => a.kind.cmp(b.kind),
                        3 => a.near.cmp(&b.near),
                        5 => a.far.cmp(&b.far),
                        6 => a.to.cmp(&b.to),
                        7 => a.state().cmp(b.state()),
                        0 => fold(name(a)).cmp(&fold(name(b))),
                        _ => a.port.cmp(&b.port),
                    };
                    turn(o).then(a.port.cmp(&b.port)).then(a.kind.cmp(b.kind))
                });
            }
            START => {
                let s = &self.entries;
                self.order = (0..s.len()).filter(|i| has(&[&s[*i].name, &s[*i].line])).collect();
            }
            _ => {}
        }
    }

    fn picked(&self) -> Option<&Group> {
        self.groups.iter().find(|g| g.key == self.pick.key)
    }

    // [GES-15]
    fn target(&self) -> Option<Target> {
        let all: Vec<Proc> = match self.pick.one {
            Some(o) => self.state.procs.iter().filter(|p| (p.pid, p.start) == o).cloned().collect(),
            None => self.state.procs.iter().filter(|p| key_of(p) == self.pick.key).cloned().collect(),
        };
        let p = all.first()?;
        Some(Target { name: p.name().to_string(), path: p.path.clone(), all })
    }

    fn fold(&mut self, k: &str) {
        if !self.unfolded.remove(k) {
            self.unfolded.insert(k.to_string());
        }
        self.arrange();
        self.dirty();
    }

    fn seek(&mut self, t: &str) {
        self.go(Hit::Page(PROCS));
        self.query = Edit::new(t);
        self.arrange();
        self.dirty();
    }

    // [GES-16]
    fn go(&mut self, x: Hit) {
        self.typing = x == Hit::Find;
        match x {
            Hit::Page(n) if n != self.page => {
                self.page = n;
                self.query = Edit::default();
                self.chosen = None;
                self.order.clear();
                self.refresh();
                self.arrange();
            }
            Hit::Wipe => {
                self.query = Edit::default();
                self.typing = true;
                self.arrange();
            }
            Hit::Sort(i) if self.page == PROCS => {
                let c = if i == 0 { Col::Nom } else { shade_core::tasks::COLS[i - 1].0 };
                self.cfg.decroissant = if self.cfg.tri == c { !self.cfg.decroissant } else { c != Col::Nom };
                self.cfg.tri = c;
                self.mouse = (-1.0, -1.0);
                self.arrange();
            }
            Hit::Sort(i) => {
                let s = &mut self.sorts[self.page];
                *s = (i, s.0 == i && !s.1);
                self.arrange();
            }
            Hit::Row(i) => self.choose(i),
            Hit::Fold(i) => {
                if let Some(Line::Group(g)) = self.lines.get(i) {
                    let k = self.groups[*g].key.clone();
                    self.fold(&k);
                }
            }
            Hit::Side(i) => {
                if let Some(s) = self.sides().get(i) {
                    self.side = s.0.clone();
                }
            }
            Hit::Pause => {
                self.pause = !self.pause;
                self.held.store(self.pause, Ordering::Relaxed);
            }
            Hit::Metric(i) => self.past.metric = [Metric::Cpu, Metric::Memory, Metric::Disk, Metric::Net, Metric::Gpu][i],
            Hit::Span(i) => {
                self.past.span = i;
                self.past.at = None;
                self.refresh();
            }
            _ => {}
        }
        self.dirty();
    }

    fn choose(&mut self, i: usize) {
        match self.page {
            PROCS => {
                self.pick = match self.lines.get(i) {
                    Some(Line::Group(g)) => Pick { key: self.groups[*g].key.clone(), one: None },
                    Some(Line::Child(g, p)) => {
                        let x = &self.state.procs[*p];
                        Pick { key: self.groups[*g].key.clone(), one: Some((x.pid, x.start)) }
                    }
                    _ => return,
                }
            }
            SERVICES => self.chosen = self.order.get(i).map(|n| self.services[*n].name.clone()),
            START => self.chosen = self.order.get(i).map(|n| self.entries[*n].key.clone()),
            LINKS => self.chosen = self.order.get(i).map(|n| dessin::link_key(&self.links[*n])),
            _ => {}
        }
    }

    fn under(&self, p: (f32, f32)) -> Option<Hit> {
        let i = self.hits.iter().rev().find(|x| x.0.has(p.0, p.1)).map(|x| x.1);
        i.filter(|h| !matches!(h, Hit::Row(_) | Hit::Fold(_) | Hit::Toggle(_)) || self.view.has(p.0, p.1))
    }

    // [GES-17]
    fn down(&mut self, p: (f32, f32)) -> Option<Hit> {
        let hit = self.under(p);
        if hit.is_none() && self.full > self.view.h && p.0 > self.view.x + self.view.w - 14.0 && self.view.has(p.0, p.1) {
            self.bar = Some((p.1, self.scroll[self.page]));
            unsafe { SetCapture(self.hwnd) };
        }
        if hit == Some(Hit::Graph) {
            self.point(p);
            return None;
        }
        if hit != Some(Hit::Find) && self.typing {
            self.typing = false;
            self.dirty();
        }
        hit
    }

    fn double(&mut self, p: (f32, f32)) -> Option<Hit> {
        let hit = self.under(p);
        match (hit, self.page) {
            (Some(Hit::Row(i)), PROCS) => match self.lines.get(i) {
                Some(Line::Group(g)) if self.groups[*g].items.len() > 1 => Some(Hit::Fold(i)),
                _ => hit,
            },
            (Some(Hit::Row(i)), LINKS) => {
                if let Some(l) = self.order.get(i).map(|n| self.links[*n].pid) {
                    self.seek(&l.to_string());
                }
                None
            }
            _ => self.down(p),
        }
    }

    fn point(&mut self, p: (f32, f32)) {
        if let Some((b, _)) = self.hits.iter().find(|h| h.1 == Hit::Graph) {
            let part = ((p.0 - b.x) / b.w).clamp(0.0, 1.0) as f64;
            self.past.at = Some(self.past.from + (part * (self.past.to - self.past.from) as f64) as u32);
            self.dirty();
        }
    }

    fn motion(&mut self, p: (f32, f32), held: bool) {
        if p == self.mouse {
            return;
        }
        (self.mouse, self.moved) = (p, Instant::now());
        if let Some((y, s)) = self.bar {
            self.scroll[self.page] = s + (p.1 - y) * self.full / self.view.h.max(1.0);
            return self.roll(0.0);
        }
        let hot = self.under(p);
        if held && hot == Some(Hit::Graph) {
            self.point(p);
        }
        if hot != self.hot || self.page == PAST {
            self.hot = hot;
            self.dirty();
        }
        unsafe {
            let shape = if hot == Some(Hit::Find) { IDC_IBEAM } else { IDC_ARROW };
            SetCursor(LoadCursorW(None, shape).ok());
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut t);
        }
    }

    fn roll(&mut self, by: f32) {
        let s = &mut self.scroll[self.page];
        *s = (*s + by).clamp(0.0, (self.full - self.view.h).max(0.0));
        self.dirty();
    }

    fn letter(&mut self, c: char) {
        if self.typing || !c.is_whitespace() && matches!(self.page, PROCS | START | SERVICES | LINKS) && unsafe { GetKeyState(VK_CONTROL.0 as i32) } >= 0 {
            self.typing = true;
            self.query.insert(&c.to_string());
            self.scroll[self.page] = 0.0;
            self.arrange();
            self.dirty();
        }
    }

    // [GES-18]
    fn key(&mut self, k: VIRTUAL_KEY) -> Option<Hit> {
        let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
        let page = |n: usize| Some(Hit::Page(n % PAGES));
        match k {
            VK_TAB if ctrl => return page(self.page + if shift { PAGES - 1 } else { 1 }),
            VK_F if ctrl => return Some(Hit::Find),
            VK_F5 => self.refresh(),
            VK_ESCAPE if !self.query.is_empty() || self.typing => {
                self.query = Edit::default();
                self.typing = false;
                self.arrange();
            }
            _ if self.typing && self.edit(k, ctrl, shift) => self.arrange(),
            VK_DELETE if self.page == PROCS && !self.pick.key.is_empty() => return Some(Hit::Do(Do::End)),
            VK_UP | VK_DOWN => self.walk(k == VK_DOWN),
            VK_LEFT | VK_RIGHT if self.page == PROCS => {
                let key = self.pick.key.clone();
                if self.unfolded.contains(&key) == (k == VK_LEFT) && self.picked().is_some_and(|g| g.items.len() > 1) {
                    self.pick.one = None;
                    self.fold(&key);
                }
            }
            VK_PRIOR => self.roll(-self.view.h),
            VK_NEXT => self.roll(self.view.h),
            VK_HOME => self.roll(-1e9),
            VK_END => self.roll(1e9),
            _ => {}
        }
        self.dirty();
        None
    }

    fn edit(&mut self, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
        let e = &mut self.query;
        match k {
            VK_LEFT => e.step(true, ctrl, shift),
            VK_RIGHT => e.step(false, ctrl, shift),
            VK_HOME => e.jump(0, shift),
            VK_END => e.jump(usize::MAX, shift),
            VK_BACK => e.erase(true, ctrl),
            VK_DELETE => e.erase(false, ctrl),
            VK_A if ctrl => e.all(),
            VK_C | VK_X if ctrl => {
                let _ = clip::copy_text(self.hwnd, &e.selected());
                if k == VK_X {
                    e.insert("");
                }
            }
            VK_V if ctrl => {
                if let Some(t) = clip::read_text(self.hwnd) {
                    e.insert(&t);
                }
            }
            VK_RETURN => self.typing = false,
            _ => return false,
        }
        true
    }

    // [GES-19]
    fn walk(&mut self, next: bool) {
        let real = |l: &Line| !matches!(l, Line::Title(_));
        let (n, now) = if self.page == PROCS {
            let me = |l: &Line| match l {
                Line::Group(g) => self.pick.one.is_none() && self.groups[*g].key == self.pick.key,
                Line::Child(_, p) => self.pick.one == Some((self.state.procs[*p].pid, self.state.procs[*p].start)),
                Line::Title(_) => false,
            };
            (self.lines.len(), self.lines.iter().position(me))
        } else {
            (self.order.len(), self.order.iter().position(|i| self.name_at(*i) == self.chosen))
        };
        let mut i = match now {
            Some(i) => i as isize,
            None => -1,
        };
        loop {
            i += if next { 1 } else { -1 };
            if i < 0 || i as usize >= n {
                return;
            }
            if self.page != PROCS || real(&self.lines[i as usize]) {
                break;
            }
        }
        self.typing = false;
        self.choose(i as usize);
        let (top, tall) = self.row_at(i as usize);
        let s = &mut self.scroll[self.page];
        *s = s.clamp((top + tall - self.view.h).max(0.0), top.max(0.0));
    }

    fn name_at(&self, i: usize) -> Option<String> {
        match self.page {
            SERVICES => self.services.get(i).map(|s| s.name.clone()),
            START => self.entries.get(i).map(|s| s.key.clone()),
            LINKS => self.links.get(i).map(dessin::link_key),
            _ => None,
        }
    }

    // [GES-20]
    fn menu(&self) -> Vec<Row<Act>> {
        let copy = |n: &str, t: String| (!t.is_empty()).then(|| Row::new(n, Act::Copy(t)));
        let mut v = Vec::new();
        match self.page {
            PROCS => {
                let (Some(t), Some(g)) = (self.target(), self.picked()) else { return v };
                let now = t.all.first().map_or("", |p| agir::rank(p.pid, p.start));
                if g.items.len() > 1 && self.pick.one.is_none() {
                    v.push(Row::new(if self.unfolded.contains(&g.key) { "Replier" } else { "Déplier" }, Act::Fold).icon(icons::CHEVRON));
                    v.push(Row::Line);
                }
                v.push(Row::new("Fin de tâche\tSuppr", Act::Do(Do::End)).icon(icons::CLOSE));
                v.push(Row::new("Redémarrer", Act::Do(Do::Again)).icon(icons::REFRESH).when(!t.path.is_empty()));
                v.push(Row::sub("Priorité", agir::RANKS[..5].iter().map(|(n, f)| Row::new(n, Act::Rank(*f)).check(*n == now)).collect()).icon(icons::TREND));
                v.push(Row::Line);
                v.push(Row::new("Ouvrir l’emplacement", Act::Do(Do::Folder)).icon(icons::FOLDER).when(!t.path.is_empty()));
                let ids = t.all.iter().map(|p| p.pid.to_string()).collect::<Vec<_>>().join(", ");
                v.push(Row::sub("Copier", [copy("Nom", t.name), copy("PID", ids), copy("Chemin", t.path)].into_iter().flatten().collect()).icon(icons::COPY));
            }
            SERVICES => {
                let Some(s) = self.chosen.as_ref().and_then(|c| self.services.iter().find(|s| s.name == *c)) else { return v };
                v.extend(service_rows(s));
                v.push(Row::Line);
                if s.pid != 0 {
                    v.push(Row::new("Voir son processus", Act::Find(s.pid.to_string())).icon(icons::ROWS));
                }
                v.extend(copy("Copier le nom", s.name.clone()));
            }
            LINKS => {
                let Some(l) = self.chosen.as_ref().and_then(|c| self.links.iter().find(|l| dessin::link_key(l) == *c)) else { return v };
                v.push(Row::new("Voir son processus", Act::Find(l.pid.to_string())).icon(icons::ROWS));
                v.push(Row::Line);
                v.extend(copy("Copier l’adresse locale", format!("{}:{}", l.near, l.port)));
                v.extend(copy("Copier l’adresse distante", if l.far.is_empty() { String::new() } else { format!("{}:{}", l.far, l.to) }));
            }
            START => {
                let Some((i, e)) = self.chosen.as_ref().and_then(|c| self.entries.iter().enumerate().find(|e| e.1.key == *c)) else { return v };
                v.push(Row::new(if e.on { "Désactiver" } else { "Activer" }, Act::Toggle(i)).icon(icons::POWER));
                v.push(Row::new("Ouvrir l’emplacement", Act::Do(Do::Folder)).icon(icons::FOLDER).when(!e.missing));
                v.extend(copy("Copier la commande", e.line.clone()));
            }
            _ => {}
        }
        v
    }

    fn trend(&self, k: &str) -> Option<&VecDeque<[f32; 2]>> {
        self.series.get(k)
    }
}

fn service_rows(s: &Service) -> Vec<Row<Act>> {
    let on = s.state == 4;
    vec![
        Row::new("Démarrer", Act::Do(Do::Service(Verb::Start))).icon(icons::PLAY).when(s.state == 1 && s.start != "Désactivé"),
        Row::new("Arrêter", Act::Do(Do::Service(Verb::Stop))).icon(icons::SQUARE).when(on),
        Row::new("Relancer", Act::Do(Do::Service(Verb::Again))).icon(icons::REFRESH).when(on),
    ]
}
