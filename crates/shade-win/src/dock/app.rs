use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant, SystemTime};

use shade_core::assist::{ago, span};
use shade_core::config::{Config, Glass, Kind};
use shade_core::dock::{self, App, Click, DockConfig, Item, Layer, MenuSize, Pin, Side, WinTap};
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::net;
use shade_core::tray::{Bubble, Icon, Touch};
use shade_core::ui::{Box2, Brush, Edit};
use shade_win::audio::{self, Source, Volume};
use shade_win::look::{self, Look};
use shade_win::menu::{self, Place, Row};
use shade_win::screen::{self, Monitor};
use shade_win::{assist, bus, image, police, prompt, shell, sys};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmFlush, DwmGetWindowAttribute};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::apps;
use super::bar::{Icons, Spot, down};
use super::center::{Center, Page};
use super::launcher::{self, Launcher};
use super::previews::Previews;
use super::status::{self, Status};
use super::taskbar;
use super::tasks::{self, Tasks};
use super::tray::{self, Zone};
use crate::{calcul, fichiers, host, maj, presse, reglages, session, taches, trace, vue};
use shade_win::panel::Panel;
use shade_win::sys::{OURS, tap};

pub const WAKE: u32 = WM_APP + 1;
const NEXT: u32 = WM_APP + 2;
const OPEN: u32 = WM_APP + 3;
const HEARD: u32 = WM_APP + 4;
const KEYS: [VIRTUAL_KEY; 14] = [VK_E, VK_R, VK_D, VK_I, VK_X, VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_S, VK_A, VK_N, VK_V, VK_TAB];
pub const HERE: &str = "shade:fichiers";
pub const SUMS: &str = "shade:calculatrice";
const TRASH: &str = "shade:corbeille";
const TICK: usize = 1;
const CLASS: PCWSTR = w!("ShadeDock");

static DIRTY: AtomicBool = AtomicBool::new(true);
static LONE: AtomicBool = AtomicBool::new(false);
static KEY: AtomicBool = AtomicBool::new(false);
static ROOT: AtomicIsize = AtomicIsize::new(0);
static MENU: AtomicIsize = AtomicIsize::new(0);

// [DAP-02]
#[derive(Debug, Clone, Copy)]
pub struct Drag {
    pub item: usize,
    pub from: f32,
    pub x: f32,
    pub moved: bool,
}

// [DAP-03]
pub enum Then {
    Nothing,
    Menu(Vec<Row<Act>>, i32),
    Launch(String),
    Command(String),
    Show(isize),
    Toggle,
    CloseStart,
    Key(String),
    Sum(String),
}

#[derive(Debug, Clone)]
pub enum Act {
    Say(String, String),
    Center,
    Tasks,
    Clips,
    Windows,
    Show(isize),
    Launch(String),
    Bin,
    Level,
    Fav(String, String),
    FavMove(usize, bool),
    Empty,
    Close(Vec<isize>),
    Pin(usize),
    Unpin(usize),
    EditAi,
    Follow,
    Journal,
    Module(Kind),
    Modules,
    Replace,
    WinKey,
    Trial,
    Zone(String),
    Size(f32),
    Side(Side),
    Hide,
    Height(MenuSize),
    Sums,
    Autostart,
    Look(Look),
    Power(Power),
    Update,
    Quit,
}

#[derive(Debug, Clone, Copy)]
pub enum Power {
    Lock,
    Sleep,
    LogOut,
    Restart,
    Off,
}

// [DAP-04]
pub struct Dock {
    pub k: f32,
    pub monitor: Monitor,
    pub area: [i32; 4],
    pub tuck: f32,
    hidden: bool,
    left: Option<Instant>,
    pub back: Option<Arc<Backdrop>>,
    pub glass: Glass,
    pub dark_text: bool,
    pub turn: u32,
    pub cfg: DockConfig,
    pub brush: Brush,
    pub bar: Panel,
    pub start: Panel,
    pub tip: Panel,
    pub view: Panel,
    pub gauge: Panel,
    pub heard: Option<Instant>,
    pub previews: Previews,
    pub rest: Panel,
    pub rest_open: bool,
    pub rest_over: Option<usize>,
    pub rest_hits: Vec<(Box2, usize)>,
    pub center: Center,
    pub toast: Panel,
    pub bubble: Option<(Bubble, Instant)>,
    pub zone: Vec<Icon>,
    host: Option<Zone>,
    since: Instant,
    tapped: Option<(usize, Instant)>,
    pub icons: Icons,
    pub items: Vec<Item>,
    pub status: Status,
    pub hits: Vec<(Box2, Spot)>,
    pub over: Option<Spot>,
    pub open: bool,
    pub front: isize,
    pub flash: HashSet<isize>,
    pub lift: Vec<f32>,
    pub drag: Option<Drag>,
    pub target: usize,
    pub shown_time: String,
    pub launcher: Launcher,
    path: PathBuf,
    look: PathBuf,
    stamp: Option<SystemTime>,
    order: Vec<String>,
    tasks: Tasks,
    status_rx: Receiver<Status>,
    apps_rx: Option<Receiver<Vec<App>>>,
    pub watch: assist::Watch,
    trace: Option<trace::Trace>,
    ticks: u32,
    tries: HashMap<String, (RECT, u32)>,
    closed: Instant,
    pressed: Option<Spot>,
    windows: Vec<isize>,
    laid: Vec<isize>,
    held: u32,
}

thread_local! {
    static DOCK: RefCell<Option<Dock>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Dock) -> R) -> Option<R> {
    DOCK.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

// [DAP-05]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None)?.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        RegisterClassW(&class);
        let dock = Dock::new()?;
        if !host::start_guard() {
            return Err("le gardien qui rétablit la barre de Windows n’a pas démarré".into());
        }
        let root = dock.bar.hwnd;
        ROOT.store(root.0 as isize, Ordering::Relaxed);
        host::root(host::Part::Bar, root);
        bus::join(root);
        DOCK.with(|a| *a.borrow_mut() = Some(dock));
        with(|d| {
            d.place();
            d.refresh_apps();
            d.bar.show(true);
        });
        audio::overhear(root.0 as isize, HEARD);
        let mut hooks = Vec::new();
        let hook = |a: u32, b: u32| SetWinEventHook(a, b, None, Some(event), 0, 0, WINEVENT_OUTOFCONTEXT);
        for (a, b) in [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
            (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
            (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
        ] {
            hooks.push(hook(a, b));
        }
        let _ = RegisterShellHookWindow(root);
        SetTimer(Some(root), TICK, 100, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        hooks.into_iter().for_each(|h| {
            let _ = UnhookWinEvent(h);
        });
        watch_key(false);
        bus::leave(root);
        ROOT.store(0, Ordering::Relaxed);
        if let Some(d) = DOCK.with(|d| d.borrow_mut().take()) {
            [d.bar.hwnd, d.start.hwnd, d.tip.hwnd, d.view.hwnd, d.gauge.hwnd, d.rest.hwnd, d.toast.hwnd, d.center.panel.hwnd].into_iter().for_each(|h| {
                let _ = DestroyWindow(h);
            });
        }
        taskbar::give_back();
    }
    Ok(())
}

// [DAP-06]
unsafe extern "system" fn event(_: HWINEVENTHOOK, _: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == 0 && !h.is_invalid() && !matches!(taskbar::class(h).as_str(), "ShadeDock" | "ShadeMenu" | "ShadeModule" | "ShadePlan") {
        DIRTY.store(true, Ordering::Relaxed);
    }
}

// [DAP-07]
unsafe extern "system" fn keyboard(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    thread_local! {
        static TAP: RefCell<WinTap> = RefCell::default();
    }
    let i = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
    if n == HC_ACTION as i32 && KEY.load(Ordering::Relaxed) && i.dwExtraInfo != OURS {
        let menu = MENU.load(Ordering::Relaxed);
        if menu != 0 && i.vkCode == VK_ESCAPE.0 as u32 && w.0 as u32 == WM_KEYDOWN && unsafe { GetForegroundWindow() }.0 as isize != menu {
            bus::post(menu, bus::SHUT, 0, 0);
            return LRESULT(1);
        }
        let win = matches!(VIRTUAL_KEY(i.vkCode as u16), VK_LWIN | VK_RWIN);
        let press = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let key = KEYS
            .iter()
            .position(|k| k.0 as u32 == i.vkCode)
            .filter(|n| (session::alone() || KEYS[*n] == VK_V && presse::on()) && TAP.with_borrow(WinTap::held));
        let lone = TAP.with_borrow_mut(|t| t.key(win, press));
        if let Some(n) = key {
            if press {
                tap(&[(0xE8, true), (0xE8, false)]);
                bus::post(ROOT.load(Ordering::Relaxed), WM_HOTKEY, n + 1, 0);
            }
            return LRESULT(1);
        }
        if lone && LONE.load(Ordering::Relaxed) {
            tap(&[(0xE8, true), (0xE8, false), (i.vkCode as u16, false)]);
            let _ = unsafe { PostMessageW(Some(HWND(ROOT.load(Ordering::Relaxed) as *mut _)), OPEN, WPARAM(0), LPARAM(0)) };
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, n, w, l) }
}

pub fn guard(h: HWND) {
    MENU.store(h.0 as isize, Ordering::Relaxed);
}

pub fn unguard(h: HWND) {
    let _ = MENU.compare_exchange(h.0 as isize, 0, Ordering::Relaxed, Ordering::Relaxed);
}

// [DAP-08]
fn watch_key(on: bool) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    KEY.store(on, Ordering::Relaxed);
    if on && !STARTED.swap(true, Ordering::Relaxed) {
        std::thread::spawn(|| unsafe {
            let inst = GetModuleHandleW(None).map(Into::into).ok();
            if SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), inst, 0).is_err() {
                return;
            }
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {
                DispatchMessageW(&m);
            }
        });
    }
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
}

fn framed(h: HWND) -> bool {
    unsafe { IsZoomed(h).as_bool() && GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_THICKFRAME.0 != 0 }
}

fn stamp(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

impl Dock {
    // [DAP-10]
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let look = sys::config_path().ok_or("dossier des réglages introuvable")?;
        let path = look.with_file_name("dock.json");
        let cfg = match DockConfig::load(&path) {
            Ok(c) => c,
            Err(e) => {
                let old = path.with_extension("json.illisible");
                std::fs::rename(&path, &old)?;
                sys::alert(&format!("{e}\n\nVos anciens réglages sont conservés dans :\n{}", old.display()));
                DockConfig::default()
            }
        };
        let glass = Config::load(&look).map(|c| c.verre).unwrap_or_default();
        let monitor = screen::monitors().into_iter().next().ok_or("aucun écran")?;
        let bar = Panel::new(CLASS, "Barre SHADE", WS_EX_NOACTIVATE)?;
        let icons = Icons::new(apps::painter(bar.hwnd));
        let mut d = Self {
            k: monitor.dpi,
            area: monitor.sides(),
            tuck: 0.0,
            hidden: false,
            left: None,
            monitor,
            back: None,
            dark_text: false,
            glass,
            turn: 0,
            brush: police::brush().ok_or("police introuvable")?,
            start: Panel::new(CLASS, "Menu SHADE", WINDOW_EX_STYLE(0))?,
            tip: Panel::new(CLASS, "", WS_EX_NOACTIVATE | WS_EX_TRANSPARENT)?,
            view: Panel::new(CLASS, "Aperçus SHADE", WS_EX_NOACTIVATE)?,
            previews: Previews::default(),
            gauge: Panel::new(CLASS, "Volume SHADE", WS_EX_NOACTIVATE | WS_EX_TRANSPARENT)?,
            heard: None,
            rest: Panel::new(CLASS, "Icônes SHADE", WS_EX_NOACTIVATE)?,
            rest_open: false,
            rest_over: None,
            rest_hits: Vec::new(),
            center: Center::new(Panel::new(CLASS, "Centre SHADE", WS_EX_NOACTIVATE)?, bar.hwnd),
            toast: Panel::new(CLASS, "Message SHADE", WS_EX_NOACTIVATE)?,
            bubble: None,
            zone: Vec::new(),
            host: None,
            since: Instant::now(),
            tapped: None,
            icons,
            items: Vec::new(),
            status: Status::default(),
            hits: Vec::new(),
            over: None,
            open: false,
            front: 0,
            flash: HashSet::new(),
            lift: Vec::new(),
            drag: None,
            target: 0,
            shown_time: String::new(),
            launcher: Launcher::default(),
            stamp: stamp(&look),
            path,
            look,
            order: Vec::new(),
            tasks: Tasks::default(),
            status_rx: status::start(bar.hwnd),
            bar,
            apps_rx: None,
            watch: Default::default(),
            trace: session::alone().then(trace::Trace::new),
            ticks: 0,
            tries: HashMap::new(),
            closed: Instant::now(),
            pressed: None,
            windows: Vec::new(),
            laid: Vec::new(),
            held: 0,
            cfg,
        };
        for p in d.cfg.epingles.iter_mut().flatten().filter(|p| p.cible.ends_with("shade-fichiers.exe")) {
            *p = apps::own_pin();
        }
        if d.cfg.epingles.is_none() {
            d.cfg.epingles = Some(apps::windows_pins());
            d.save();
        }
        Ok(d)
    }

    pub fn save(&self) {
        if let Err(e) = self.cfg.save(&self.path) {
            sys::alert(&e.to_string());
        }
    }

    // [DAP-11]
    fn place(&mut self) {
        let all = screen::monitors();
        let Some(m) = all.first().cloned() else { return };
        self.back = self.glass.actif.then(|| screen::shared(&m, &all, self.glass.flou)).flatten().map(|b| b.0);
        self.dark_text = text_is_dark(&self.glass, self.back.as_deref());
        self.turn += 1;
        self.k = m.dpi;
        self.monitor = m;
        self.tries.clear();
        LONE.store(self.replacing() && self.cfg.touche_windows, Ordering::Relaxed);
        self.keys();
        self.notify();
        self.keep();
        self.refresh();
        self.keep();
        if self.open {
            self.paint_launcher();
        }
        if self.rest_open {
            self.paint_rest();
        }
        if self.center.page.is_some() {
            self.paint_center();
        }
    }

    // [DAP-12]
    fn keep(&mut self) {
        let bars = taskbar::bars();
        let replace = self.replacing();
        taskbar::show(!replace);
        for m in screen::monitors() {
            let mut want = if replace { m.rect } else { taskbar::room(&m, &bars) };
            if m.name == self.monitor.name {
                let area = [want.left, want.top, want.right, want.bottom];
                if area != self.area {
                    self.area = area;
                    self.paint_bar();
                }
                if self.bar.at[2] > 0 && !self.cfg.cacher {
                    let [left, top, right, bottom] = dock::left_free(self.cfg.cote, area, self.bar.at, (8.0 * self.k) as i32);
                    want = RECT { left, top, right, bottom };
                }
            }
            let t = self.tries.entry(m.name.clone()).or_insert((want, 0));
            if t.0 != want {
                *t = (want, 0);
            }
            if m.work == want {
                t.1 = 0;
                taskbar::refit(&self.windows, &m, want);
            } else if t.1 < 4 {
                t.1 += 1;
                taskbar::reserve(&m, want, false);
            }
        }
    }

    // [DAP-13]
    fn refresh(&mut self) {
        let t = self.tasks.list();
        self.flash.retain(|h| t.iter().any(|t| t.hwnd == *h));
        self.windows = t.iter().map(|t| t.hwnd).collect();
        let pins = self.cfg.epingles.as_deref().unwrap_or_default();
        let v = dock::merge(pins, &t, &mut self.order);
        if v.len() != self.items.len() {
            self.close_previews();
            (self.over, self.drag) = (None, None);
        }
        self.items = v;
        self.ease();
        self.paint_bar();
        if let Some(i) = self.previews.item {
            self.paint_previews(i);
        }
    }

    // [DAP-14]
    fn refresh_apps(&mut self) {
        let (tx, rx) = channel();
        let h = self.bar.hwnd.0 as isize;
        std::thread::spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            if let Ok(v) = apps::all() {
                let _ = tx.send(v);
                let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
            }
        });
        self.apps_rx = Some(rx);
    }

    // [DAP-15]
    fn wake(&mut self) {
        let mut any = self.icons.receive();
        any |= self.notify();
        let (news, note) = self.center.receive();
        if news {
            any = true;
            if self.center.page.is_some() {
                self.paint_center();
            }
        }
        if let Some(n) = note.filter(|_| session::alone() && self.center.page != Some(Page::Notes)) {
            self.bubble = Some((Bubble { hwnd: 0, uid: 0, title: n.title, text: n.body }, Instant::now()));
            self.paint_bubble();
        }
        while let Ok(s) = self.status_rx.try_recv() {
            self.status = s;
            any = true;
        }
        if let Some(v) = self.apps_rx.as_ref().and_then(|r| r.try_recv().ok()) {
            self.apps_rx = None;
            let mut v = v;
            v.push(App::new("Calculatrice SHADE", SUMS));
            if v != self.launcher.apps {
                self.launcher.apps = v;
                if self.open {
                    self.search();
                }
            }
        }
        if any {
            self.paint_bar();
            if self.open {
                self.paint_launcher();
            }
            self.paint_tip();
        }
    }

    // [DAP-16]
    fn tick(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
        self.keep_start();
        if let Some(t) = &mut self.trace {
            t.tick(&self.windows);
        }
        let f = unsafe { GetForegroundWindow() };
        let mine = unsafe { GetWindowThreadProcessId(f, None) == GetCurrentThreadId() } || taskbar::class(f) == "ShadeMenu";
        if !mine && f.0 as isize != self.front {
            self.front = f.0 as isize;
            self.flash.remove(&self.front);
            DIRTY.store(true, Ordering::Relaxed);
        }
        if self.drag.is_none() && DIRTY.swap(false, Ordering::Relaxed) {
            self.refresh();
        }
        self.hovering();
        if taskbar::class(f) != "ShadeCapture" {
            self.conceal(mine);
            self.bar.show(self.tuck < 1.0 && (mine || !self.fullscreen(f) && !self.buried(f)));
        }
        if self.ticks.is_multiple_of(10) {
            if stamp(&self.look) != self.stamp {
                bus::tell(bus::LOOK);
            }
            self.keep();
            if self.watch.poll() | (super::bar::clock().0 != self.shown_time) {
                self.paint_bar();
            }
        }
    }

    // [DAP-39]
    fn relook(&mut self) {
        let s = stamp(&self.look);
        if s != self.stamp {
            self.stamp = s;
            self.keys();
            let g = look::config().verre;
            if police::refresh(&mut self.brush) | (g != self.glass) {
                self.glass = g;
                self.place();
            }
        }
    }

    fn keys(&self) {
        watch_key(session::alone() || look::config().presse_papiers || self.replacing() && self.cfg.touche_windows);
    }

    // [DAP-17]
    fn fullscreen(&self, f: HWND) -> bool {
        let mut r = RECT::default();
        let m = self.monitor.rect;
        let full = !f.is_invalid()
            && !screen::ghost(f)
            && unsafe { GetWindowRect(f, &mut r) }.is_ok()
            && r.left <= m.left
            && r.top <= m.top
            && r.right >= m.right
            && r.bottom >= m.bottom
            && !(r.left < m.left && r.top < m.top && framed(f));
        full && !matches!(
            taskbar::class(f).as_str(),
            "Progman" | "WorkerW" | "ShadePlan" | "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "ForegroundStaging" | "Windows.UI.Core.CoreWindow"
        )
    }

    // [DAP-55]
    fn conceal(&mut self, mine: bool) {
        let p = cursor();
        let side = self.cfg.cote;
        let m = self.monitor.sides();
        let edge = || dock::at_edge(side, m, self.bar.at, (p.x, p.y), (3.0 * self.k) as i32);
        let [x, y, w, h] = self.bar.at;
        let e = (10.0 * self.k) as i32;
        let near = p.x >= x - e && p.y >= y - e && p.x < x + w + e && p.y < y + h + e;
        let pressed = [VK_LBUTTON, VK_RBUTTON].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0);
        let busy =
            mine || self.open || self.rest_open || self.center.page.is_some() || self.previews.item.is_some() || self.drag.is_some() || menu::roof().is_some();
        let want = !self.cfg.cacher || busy || edge() && !(self.hidden && pressed) || !self.hidden && near;
        let hide = if want {
            self.left = None;
            false
        } else {
            self.hidden || self.left.get_or_insert_with(Instant::now).elapsed().as_millis() > 500
        };
        if hide != self.hidden {
            self.hidden = hide;
            if self.tuck == 0.0 || self.tuck == 1.0 {
                self.next();
            }
        }
    }

    // [DAP-56]
    fn slide(&mut self) -> bool {
        let to = if self.hidden { 1.0 } else { 0.0 };
        if self.tuck == to {
            return false;
        }
        let d = to - self.tuck;
        self.tuck = if d.abs() < 0.02 { to } else { self.tuck + d * 0.22 };
        if self.tuck == 1.0 {
            self.bar.show(false);
            self.paint_tip();
        } else if !self.hidden && !self.bar.visible() {
            let f = unsafe { GetForegroundWindow() };
            self.bar.show(self.open || !self.fullscreen(f) && !self.buried(f));
        }
        self.tuck != to
    }

    // [DAP-53]
    fn buried(&self, f: HWND) -> bool {
        if matches!(taskbar::class(f).as_str(), "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "ForegroundStaging" | "Windows.UI.Core.CoreWindow") {
            return false;
        }
        let mut next = unsafe { GetTopWindow(None) }.ok();
        let stack = std::iter::from_fn(|| {
            let h = next?;
            next = unsafe { GetWindow(h, GW_HWNDNEXT) }.ok();
            Some(h)
        });
        dock::buried(stack.take(2000).filter_map(|h| self.layer(h)))
    }

    // [DAP-54]
    fn layer(&self, h: HWND) -> Option<Layer> {
        if !unsafe { IsWindowVisible(h) }.as_bool() || unsafe { IsIconic(h) }.as_bool() {
            return None;
        }
        let class = taskbar::class(h);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "ShadePlan") {
            return Some(Layer::Desktop);
        }
        if class == "Windows.UI.Core.CoreWindow" || !tasks::shown(h) || screen::ghost(h) {
            return None;
        }
        let mut r = RECT::default();
        unsafe { GetWindowRect(h, &mut r) }.ok()?;
        if !self.monitor.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2) {
            return None;
        }
        let x = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32;
        Some(if self.fullscreen(h) && x & WS_EX_LAYERED.0 == 0 {
            Layer::Full
        } else if x & WS_EX_TOPMOST.0 != 0 || self.fullscreen(h) {
            Layer::Above
        } else {
            Layer::Window
        })
    }

    // [DAP-40]
    pub fn replacing(&self) -> bool {
        self.cfg.remplacer_barre || session::alone()
    }

    // [DAP-41]
    fn notify(&mut self) -> bool {
        let on = self.replacing();
        if on && self.host.is_none() {
            self.host = Zone::start(self.bar.hwnd);
        } else if !on {
            self.host = None;
            self.rest_open = false;
        }
        if on && self.cfg.zone.is_none() {
            self.cfg.zone = Some(tray::promoted());
            self.save();
        }
        let size = (18.0 * self.k).round() as u32;
        let (v, b) = tray::read(|t| (t.icons.clone(), t.bubbles.drain(..).next_back())).unwrap_or_default();
        let zone: Vec<Icon> = v
            .into_iter()
            .map(|mut i| {
                i.picture = i.picture.and_then(|p| image::fit(p, size, size, false));
                i
            })
            .collect();
        let new = zone != self.zone;
        self.zone = zone;
        if let Some(b) = b {
            tray::answer(b.hwnd, b.uid, 0x402);
            self.bubble = Some((b, Instant::now()));
            self.paint_bubble();
        }
        if new {
            self.paint_rest();
        }
        new
    }

    // [DAP-18]
    fn hovering(&mut self) {
        let p = cursor();
        let within = |a: [i32; 4], e: i32| p.x >= a[0] - e && p.y >= a[1] - e && p.x < a[0] + a[2] + e && p.y < a[1] + a[3] + e;
        let pressed = [VK_LBUTTON, VK_RBUTTON].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0);
        if self.center.page.is_some() && self.center.slide.is_none() && pressed && !within(self.center.panel.at, 0) && !within(self.bar.at, 0) {
            self.show_center(None);
        }
        if self.rest_open && pressed && !within(self.rest.at, 0) && !within(self.bar.at, 0) {
            self.rest_open = false;
            self.paint_rest();
        }
        if self.bubble.as_ref().is_some_and(|b| b.1.elapsed().as_secs() >= 6) {
            if let Some((b, _)) = self.bubble.take() {
                tray::answer(b.hwnd, b.uid, 0x404);
            }
            self.paint_bubble();
        }
        if self.heard.is_some_and(|t| t.elapsed().as_millis() > 1400) {
            self.heard = None;
            self.gauge.show(false);
        }
        let still = self.since.elapsed().as_millis();
        match (self.over, self.previews.item) {
            _ if self.open || self.drag.is_some() || pressed && !within(self.view.at, 0) => self.close_previews(),
            (Some(Spot::App(i)), now) if now != Some(i) => {
                if still >= if now.is_some() { 180 } else { 350 } {
                    if self.items.get(i).is_some_and(|t| !t.windows.is_empty()) {
                        self.paint_previews(i);
                    } else {
                        self.close_previews();
                    }
                }
            }
            (_, Some(i)) => {
                let on = self.over == Some(Spot::App(i)) || within(self.view.at, (10.0 * self.k) as i32) || menu::roof().is_some();
                self.previews.away = if on { 0 } else { self.previews.away + 1 };
                if self.previews.away > 3 {
                    self.close_previews();
                }
            }
            _ => {}
        }
    }

    // [DAP-19]
    fn motion(&mut self, x: f32, y: f32) {
        let main = if self.cfg.cote.flat() { x } else { y };
        if let Some(d) = &mut self.drag {
            d.x = main;
            d.moved |= (main - d.from).abs() > 7.0 * self.k;
            if d.moved {
                self.paint_bar();
                self.paint_tip();
                return;
            }
        }
        let s = self.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1);
        if s != self.over {
            self.over = s;
            self.since = Instant::now();
            self.paint_tip();
            self.next();
        }
    }

    // [DAP-20]
    fn next(&mut self) {
        let on = self.slide() | self.ease();
        self.paint_bar();
        if on {
            let _ = unsafe { PostMessageW(Some(self.bar.hwnd), NEXT, WPARAM(0), LPARAM(0)) };
        }
    }

    // [DAP-21]
    fn press(&mut self, x: f32, y: f32) {
        self.pressed = self.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1);
        if let Some(Spot::App(i)) = self.pressed
            && self.items.get(i).is_some_and(|i| i.pinned.is_some())
        {
            let x = if self.cfg.cote.flat() { x } else { y };
            self.drag = Some(Drag { item: i, from: x, x, moved: false });
        }
    }

    // [DAP-22]
    fn release(&mut self, x: f32, y: f32) -> Then {
        if let Some(d) = self.drag.take().filter(|d| d.moved) {
            if let (Some(p), Some(v)) = (self.items.get(d.item).and_then(|i| i.pinned), &mut self.cfg.epingles) {
                dock::reorder(v, p, self.target);
                self.save();
            }
            self.pressed = None;
            self.refresh();
            return Then::Nothing;
        }
        let s = self.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1);
        if s.is_none() || s != self.pressed.take() {
            return Then::Nothing;
        }
        let mid = self.hits.iter().find(|h| Some(h.1) == s).map(|h| self.middle(h.0)).unwrap_or(0);
        match s {
            Some(Spot::Start) => Then::Toggle,
            Some(Spot::App(i)) => self.click(i, mid),
            Some(Spot::Ai) => Then::Menu(self.ai(), mid),
            Some(Spot::Drawer) => Then::Menu(self.drawer(), mid),
            Some(Spot::Bin) => Then::Launch(TRASH.into()),
            Some(Spot::Tray) => {
                self.rest_open = !self.rest_open;
                self.tip.show(false);
                self.paint_rest();
                Then::Nothing
            }
            Some(Spot::Notice(i)) => {
                self.notice(i, Touch::Left);
                Then::Nothing
            }
            Some(s @ (Spot::Volume | Spot::Net | Spot::Blue | Spot::Battery | Spot::Clock)) => {
                self.show_center(Some(match s {
                    Spot::Volume => Page::Sound,
                    Spot::Blue => Page::Blue,
                    Spot::Clock => Page::Notes,
                    _ => Page::Net,
                }));
                Then::Nothing
            }
            None => Then::Nothing,
        }
    }

    // [DAP-42]
    fn notice(&mut self, i: usize, t: Touch) {
        let twice = t == Touch::Left && self.tapped.is_some_and(|p| p.0 == i && p.1.elapsed().as_millis() < unsafe { GetDoubleClickTime() } as u128);
        self.tapped = (t == Touch::Left && !twice).then(|| (i, Instant::now()));
        if let Some(z) = self.zone.get(i) {
            tray::touch(z, if twice { Touch::Double } else { t });
        }
    }

    // [DAP-23]
    fn click(&mut self, i: usize, mid: i32) -> Then {
        let Some(it) = self.items.get(i) else { return Then::Nothing };
        if down(0x10) {
            return Then::Launch(it.pin.cible.clone());
        }
        let h = |n: isize| HWND(n as *mut _);
        match dock::click(&it.windows, self.front, unsafe { IsIconic(h(self.front)) }.as_bool()) {
            Click::Launch => Then::Launch(it.pin.cible.clone()),
            Click::Show(w) => Then::Show(w),
            Click::Minimize(w) => {
                let _ = unsafe { ShowWindowAsync(h(w), SW_MINIMIZE) };
                Then::Nothing
            }
            Click::Choose => Then::Menu(self.windows_of(i), mid),
        }
    }

    fn windows_of(&self, i: usize) -> Vec<Row<Act>> {
        let short = |t: &str| if t.chars().count() > 70 { t.chars().take(69).chain(['…']).collect() } else { t.to_string() };
        self.items[i].windows.iter().map(|(h, t)| Row::new(&short(t), Act::Show(*h)).check(*h == self.front)).collect()
    }

    // [DAP-24]
    fn context(&self, s: Option<Spot>) -> Vec<Row<Act>> {
        let Some(Spot::App(i)) = s.filter(|s| matches!(s, Spot::App(i) if *i < self.items.len())) else {
            return match s {
                Some(Spot::Ai) => self.ai(),
                Some(Spot::Drawer) => self.drawer(),
                Some(Spot::Bin) => vec![
                    Row::new("Ouvrir la corbeille", Act::Launch(TRASH.into())).icon(icons::EXTERNAL),
                    Row::new("Vider la corbeille…", Act::Empty).icon(icons::TRASH),
                    Row::Line,
                    Row::new("Afficher dans la barre", Act::Bin).check(true),
                ],
                _ => self.settings(),
            };
        };
        let it = &self.items[i];
        let mut v = self.windows_of(i);
        if !v.is_empty() {
            v.push(Row::Line);
        }
        v.push(Row::new(if it.windows.is_empty() { "Ouvrir" } else { "Nouvelle fenêtre" }, Act::Launch(it.pin.cible.clone())).icon(icons::EXTERNAL));
        v.push(match it.pinned {
            Some(p) => Row::new("Détacher de la barre", Act::Unpin(p)).icon(icons::PIN),
            None => Row::new("Épingler à la barre", Act::Pin(i)).icon(icons::PIN),
        });
        if !it.windows.is_empty() {
            let n = if it.windows.len() > 1 { "Fermer toutes les fenêtres" } else { "Fermer la fenêtre" };
            v.extend([Row::Line, Row::new(n, Act::Close(it.windows.iter().map(|w| w.0).collect())).icon(icons::CLOSE)]);
        }
        v
    }

    // [DAP-25]
    fn ai(&self) -> Vec<Row<Act>> {
        let mut v: Vec<Row<Act>> = self.cfg.ia.iter().map(|p| Row::new(&p.nom, Act::Launch(p.cible.clone())).icon(icons::SPARK)).collect();
        let (t, u) = (assist::now(), &self.watch.usage);
        let mut top: Vec<Row<Act>> = Vec::new();
        if self.watch.on {
            top.extend(u.phrase(t).map(|p| Row::new(&p, Act::Follow).when(false)));
            for (n, g) in [("5 heures", u.cinq_heures), ("7 jours", u.sept_jours)] {
                let s = match g.and_then(|g| Some((g.live(t)?, g.fin - t))) {
                    Some((p, left)) => format!("{n} : {p:.0} %\tencore {}", span(left)),
                    None => format!("{n} : pas de relevé"),
                };
                top.push(Row::new(&s, Act::Follow).when(false));
            }
            if u.releve > 0 {
                top.push(Row::new(&format!("Relevé {}", ago(u.releve, t)), Act::Follow).when(false));
            }
            top.push(Row::Line);
        }
        v.splice(0..0, top);
        v.extend([
            Row::Line,
            Row::new("Suivre l’usage de Claude Code", Act::Follow).check(self.watch.on),
            Row::new("Modifier la liste…", Act::EditAi).icon(icons::PENCIL),
        ]);
        v
    }

    // [DAP-26]
    fn drawer(&self) -> Vec<Row<Act>> {
        let on = host::running(host::Part::Modules);
        let c = look::config();
        let mut v = vec![Row::new("Modules de bureau", Act::Modules).check(on), Row::Line];
        v.extend(Kind::ALL.iter().map(|k| Row::new(k.label(), Act::Module(*k)).check(on && c.modules.iter().any(|m| m.module == *k && m.visible))));
        v
    }

    // [DAP-27]
    pub fn settings(&self) -> Vec<Row<Act>> {
        let mut v = vec![Row::new("Centre de commande…", Act::Center).icon(icons::SETTINGS), Row::Line];
        if !session::alone() {
            v.push(Row::new("Remplacer la barre de Windows", Act::Replace).check(self.cfg.remplacer_barre));
            v.push(Row::new("Essayer sans l’Explorateur de Windows…", Act::Trial).icon(icons::DESKTOP));
        }
        if trace::path().is_some_and(|p| p.is_file()) {
            v.push(Row::new("Journal de l’essai sans l’Explorateur", Act::Journal).icon(icons::FILE_TEXT));
        }
        if self.replacing() {
            v.push(Row::new("Touche Windows : menu SHADE", Act::WinKey).check(self.cfg.touche_windows));
        }
        if self.replacing() {
            let mut names: Vec<(String, String)> =
                self.zone.iter().filter(|z| !z.program.is_empty()).map(|z| (z.program.clone(), z.tip.lines().next().unwrap_or("").to_string())).collect();
            names.sort();
            names.dedup_by(|a, b| a.0 == b.0);
            let on = self.cfg.zone.clone().unwrap_or_default();
            let rows = names
                .into_iter()
                .map(|(p, t)| Row::new(&if t.is_empty() { p.clone() } else { format!("{t}\t{p}") }, Act::Zone(p.clone())).check(on.contains(&p)));
            v.push(Row::sub("Icônes toujours visibles", rows.collect()));
        }
        let sizes = [24.0, 28.0, 32.0, 36.0, 42.0, 48.0, 56.0];
        v.extend([
            look::rows(&self.glass, Act::Look),
            Row::sub("Taille des icônes", sizes.iter().map(|s| Row::new(&format!("{s:.0} px"), Act::Size(*s)).check(self.cfg.taille == *s)).collect()),
            Row::sub("Position de la barre", Side::ALL.map(|s| Row::new(s.label(), Act::Side(s)).check(self.cfg.cote == s)).into()),
            Row::new("Cacher la barre automatiquement", Act::Hide).check(self.cfg.cacher),
            Row::sub("Hauteur du menu", MenuSize::ALL.map(|s| Row::new(s.label(), Act::Height(s)).check(self.cfg.menu == s)).into()),
            Row::new("Démarrer avec Windows", Act::Autostart).check(sys::autostart("SHADE")),
            Row::Line,
            Row::new("Toutes les fenêtres\tWin+Tab", Act::Windows).icon(icons::TILES),
            Row::new("Presse-papiers\tWin+V", Act::Clips).icon(icons::COPY),
            Row::new("Gestionnaire des tâches", Act::Tasks).icon(icons::TREND),
            Row::new("Calculatrice", Act::Sums).icon(icons::CALC),
            Row::new("Paramètres de Windows", Act::Launch("ms-settings:".into())).icon(icons::SETTINGS),
            windows_tools(),
            Row::sub(
                "Corbeille",
                vec![
                    Row::new("Ouvrir", Act::Launch(TRASH.into())).icon(icons::EXTERNAL),
                    Row::new("Vider…", Act::Empty).icon(icons::TRASH),
                    Row::Line,
                    Row::new("Afficher dans la barre", Act::Bin).check(self.cfg.corbeille),
                ],
            )
            .icon(icons::TRASH),
            Row::Line,
            Row::new(host::quit_name(), Act::Quit).icon(icons::POWER),
        ]);
        if let Some(t) = maj::invitation() {
            v.insert(v.len() - 1, Row::new(&t, Act::Update).icon(icons::DOWNLOAD));
        }
        v
    }

    // [DAP-28]
    fn toggle(&mut self) {
        if self.open || self.closed.elapsed() < Duration::from_millis(200) {
            return self.close_start();
        }
        self.open = true;
        self.launcher.query = Edit::default();
        self.launcher.over = None;
        self.refresh_apps();
        self.search();
        self.start.show(true);
        guard(self.start.hwnd);
        self.held = 0;
        unsafe {
            GetAsyncKeyState(VK_LBUTTON.0 as i32);
            GetAsyncKeyState(VK_RBUTTON.0 as i32);
        }
        self.paint_bar();
        self.paint_tip();
        tap(&[(0xE8, true), (0xE8, false)]);
        let _ = unsafe { SetForegroundWindow(self.start.hwnd) };
    }

    // [DAP-52]
    fn keep_start(&mut self) {
        if !self.open || self.launcher.grab.is_some() {
            return;
        }
        let front = unsafe { GetForegroundWindow() };
        let ours = |h: HWND| h == self.start.hwnd || h == self.bar.hwnd || taskbar::class(h) == "ShadeMenu";
        let tapped = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } != 0;
        let pressed = tapped(VK_LBUTTON) | tapped(VK_RBUTTON);
        let away = pressed && !ours(unsafe { GetAncestor(WindowFromPoint(cursor()), GA_ROOT) });
        if away || self.held == u32::MAX && !ours(front) && !front.is_invalid() {
            return self.close_start();
        }
        if front == self.start.hwnd {
            self.held = u32::MAX;
        } else if self.held < 5 {
            self.held += 1;
            tap(&[(0xE8, true), (0xE8, false)]);
            let _ = unsafe { SetForegroundWindow(self.start.hwnd) };
        }
    }

    // [DAP-47]
    fn desktop(&mut self) {
        let h = |n: isize| HWND(n as *mut _);
        let up: Vec<isize> = self.windows.iter().copied().filter(|n| !unsafe { IsIconic(h(*n)) }.as_bool()).collect();
        if up.is_empty() {
            self.laid.drain(..).rev().for_each(|n| {
                let _ = unsafe { ShowWindowAsync(h(n), SW_SHOWNOACTIVATE) };
            });
        } else {
            for n in &up {
                let _ = unsafe { ShowWindowAsync(h(*n), SW_SHOWMINNOACTIVE) };
            }
            self.laid = up;
        }
    }

    fn close_start(&mut self) {
        if self.open {
            self.open = false;
            self.launcher.grab = None;
            unguard(self.start.hwnd);
            self.closed = Instant::now();
            self.start.show(false);
            self.paint_bar();
        }
    }

    pub fn volume(&mut self) {
        self.status.volume = Volume::read(Source::Output).map(|(v, m)| ((v * 100.0).round() as u32, m));
        self.paint_bar();
        self.paint_tip();
    }

    // [DAP-51]
    fn hear(&mut self, level: u32, muted: bool) {
        self.status.volume = Some((level, muted));
        self.paint_bar();
        if self.cfg.bulle_son && self.center.page != Some(Page::Sound) && (session::alone() || audio::ours()) {
            self.heard = Some(Instant::now());
            self.paint_gauge(level, muted);
        }
        self.paint_tip();
    }

    // [DAP-29]
    fn act(&mut self, a: Act) {
        match a {
            Act::Pin(i) => {
                if let (Some(it), Some(v)) = (self.items.get(i), &mut self.cfg.epingles) {
                    let mut p = it.pin.clone();
                    if let Some(n) = self.icons.names.get(&it.key) {
                        p.nom = n.clone();
                    }
                    v.push(p);
                }
            }
            Act::Unpin(p) => {
                if let Some(v) = self.cfg.epingles.as_mut().filter(|v| p < v.len()) {
                    v.remove(p);
                }
            }
            Act::Replace => {
                self.cfg.remplacer_barre = !self.cfg.remplacer_barre;
                self.place();
            }
            Act::WinKey => {
                self.cfg.touche_windows = !self.cfg.touche_windows;
                self.place();
            }
            Act::Zone(p) => {
                let v = self.cfg.zone.get_or_insert_default();
                match v.iter().position(|n| *n == p) {
                    Some(i) => {
                        v.remove(i);
                    }
                    None => v.push(p),
                }
            }
            Act::Size(s) => {
                self.cfg.taille = s;
                self.paint_bar();
                self.keep();
            }
            Act::Side(s) => {
                self.cfg.cote = s;
                self.close_previews();
                self.show_center(None);
                self.place();
            }
            Act::Hide => {
                self.cfg.cacher = !self.cfg.cacher;
                self.keep();
            }
            Act::Height(s) => {
                self.cfg.menu = s;
                if self.open {
                    self.paint_launcher();
                }
            }
            _ => return,
        }
        self.save();
        self.refresh();
    }

    fn start_menu(&self, x: f32, y: f32) -> Option<Vec<Row<Act>>> {
        let hit = self.launcher.hit(x, y);
        if let Some(launcher::Spot::Fav(i)) = hit {
            let p = self.cfg.favoris.get(i)?;
            return Some(vec![
                Row::new("Ouvrir", Act::Launch(apps::path_of(&p.cible))).icon(icons::EXTERNAL),
                Row::new("Retirer des favoris", Act::Fav(p.nom.clone(), p.cible.clone())).icon(icons::STAR),
                Row::Line,
                Row::new("Déplacer vers la gauche", Act::FavMove(i, false)).icon(icons::LEFT).when(i > 0),
                Row::new("Déplacer vers la droite", Act::FavMove(i, true)).icon(icons::RIGHT).when(i + 1 < self.cfg.favoris.len()),
            ]);
        }
        let Some(launcher::Spot::App(i)) = hit else { return None };
        let a = self.launcher.apps.get(*self.launcher.found.get(i)?)?;
        Some(vec![
            Row::new("Ouvrir", Act::Launch(apps::path_of(&a.id))).icon(icons::EXTERNAL),
            Row::new(
                if self.cfg.favoris.iter().any(|p| p.cible == a.id) { "Retirer des favoris" } else { "Ajouter aux favoris" },
                Act::Fav(a.name.clone(), a.id.clone()),
            )
            .icon(icons::STAR),
            Row::new("Épingler à la barre", Act::Pin(usize::MAX - i)).icon(icons::PIN),
        ])
    }

    fn pin_found(&mut self, i: usize) {
        let Some(p) =
            self.launcher.found.get(i).and_then(|i| self.launcher.apps.get(*i)).map(|a| if a.id == SUMS { Pin::new(&a.name, SUMS) } else { apps::pin_of(a) })
        else {
            return;
        };
        if let Some(v) = self.cfg.epingles.as_mut().filter(|v| v.iter().all(|o: &Pin| o.cible != p.cible)) {
            v.push(p);
            self.save();
            self.refresh();
        }
    }
}

// [DAP-30]
fn popup(rows: Vec<Row<Act>>, at: Option<i32>) -> Option<Act> {
    let place = with(|d| {
        d.tip.show(false);
        let [x, y, w, h] = d.bar.at;
        at.map(|p| match d.cfg.cote {
            Side::Bas => Place::Above(p, y),
            Side::Haut => Place::Drop(p, y + h),
            Side::Gauche => Place::Right(x + w, p),
            Side::Droite => Place::Left(x, p),
        })
    })?;
    with(Dock::close_previews);
    let r = menu::show(rows, place.unwrap_or(Place::Cursor));
    with(|d| {
        d.close_previews();
        d.since = Instant::now();
    });
    r
}

// [DAP-31]
fn launch(t: &str) {
    if t == TRASH {
        return fichiers::win::open(PathBuf::from(net::BIN), true);
    }
    if t == SUMS || t.ends_with("\\shade:calculatrice") {
        return calcul::open(None);
    }
    if t == HERE {
        return fichiers::win::open(PathBuf::new(), true);
    }
    if let Some(id) = t.strip_prefix("shell:AppsFolder\\").filter(|_| session::alone()) {
        return apps::start(id);
    }
    let p = Path::new(t);
    if p.is_absolute() {
        shell::launch(HWND::default(), p, PCWSTR::null(), None, None);
    } else {
        sys::open(t);
    }
}

// [DAP-49]
fn windows_tools() -> Row<Act> {
    let v = [
        ("Terminal", "cmd.exe"),
        ("Applications installées", "ms-settings:appsfeatures"),
        ("Capture d’écran", "ms-screenclip:"),
        ("", ""),
        ("Gestion des disques", "diskmgmt.msc"),
        ("Gestionnaire de périphériques", "devmgmt.msc"),
        ("Services", "services.msc"),
        ("Observateur d’événements", "eventvwr.msc"),
        ("Gestionnaire des tâches de Windows", "taskmgr.exe"),
        ("Moniteur de ressources", "resmon.exe"),
        ("Planificateur de tâches", "taskschd.msc"),
        ("Éditeur du Registre", "regedit.exe"),
        ("Informations système", "msinfo32.exe"),
    ];
    Row::sub("Outils de Windows", v.map(|(n, c)| if n.is_empty() { Row::Line } else { Row::new(n, Act::Launch(c.into())) }).into()).icon(icons::RUN)
}

// [DAP-32]
fn command(t: &str) {
    if Path::new(t).exists() || t.contains("://") || t.starts_with("ms-") || t.starts_with("shell:") {
        return launch(t);
    }
    let (p, a) = match t.strip_prefix('"').and_then(|r| r.split_once('"')) {
        Some((p, a)) => (p, a.trim()),
        None => t.split_once(' ').unwrap_or((t, "")),
    };
    shell::launch(HWND::default(), Path::new(p), PCWSTR::null(), Some(a), std::env::var_os("USERPROFILE").as_deref().map(Path::new));
}

// [DAP-33]
pub fn reveal(h: isize) {
    let h = HWND(h as *mut _);
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindowAsync(h, SW_RESTORE);
        }
        let _ = SetForegroundWindow(h);
    }
}

// [DAP-34]
fn power(p: Power) {
    let run = |f: &str, a: &[&str]| {
        let _ = Command::new(f).args(a).spawn();
    };
    match p {
        Power::Lock => run("rundll32.exe", &["user32.dll,LockWorkStation"]),
        Power::Sleep => {
            unsafe { SetSuspendState(false, false, false) };
        }
        Power::LogOut => run("shutdown.exe", &["/l"]),
        Power::Restart => run("shutdown.exe", &["/r", "/t", "0"]),
        Power::Off => run("shutdown.exe", &["/s", "/hybrid", "/t", "0"]),
    }
}

// [DAP-35]
fn perform(a: Act) {
    match a {
        Act::Show(h) => reveal(h),
        Act::Launch(t) => launch(&t),
        Act::Close(v) => v.into_iter().for_each(|h| {
            let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }),
        Act::EditAi => {
            if let Some(t) = with(|d| d.cfg.clone()).and_then(|c| ask_ai(&c)) {
                with(|d| {
                    d.cfg.ia = dock::pins_from_text(&t);
                    d.save();
                });
            }
        }
        Act::Center => reglages::open(),
        Act::Tasks => taches::open(),
        Act::Sums => calcul::open(None),
        Act::Clips => presse::open(),
        Act::Windows => vue::open(),
        Act::Say(title, text) => {
            with(|d| {
                d.bubble = Some((Bubble { hwnd: 0, uid: 0, title, text }, Instant::now()));
                d.paint_bubble();
            });
        }
        Act::Follow => assist::toggle(),
        Act::Journal => trace::path().iter().for_each(|p| sys::open(&p.display().to_string())),
        Act::Modules => host::enable(host::Part::Modules, !host::running(host::Part::Modules)),
        Act::Module(k) => {
            let on = host::running(host::Part::Modules);
            let r = look::edit(|c| c.modules.iter_mut().filter(|m| m.module == k).for_each(|m| m.visible = !on || !m.visible));
            if let Err(e) = r {
                sys::alert(&e.to_string());
            }
            if !on {
                host::enable(host::Part::Modules, true);
            }
        }
        Act::Autostart => sys::set_autostart("SHADE", !sys::autostart("SHADE")),
        Act::Look(l) => look::apply(l),
        Act::Power(p) => power(p),
        Act::Trial => {
            std::thread::spawn(session::propose);
        }
        Act::Update => maj::restart(),
        Act::Quit => host::quit(),
        Act::Empty => fichiers::corbeille::empty(),
        a @ (Act::Fav(..) | Act::FavMove(..)) => {
            with(|d| {
                match a {
                    Act::Fav(n, id) => d.cfg.favourite(&n, &id),
                    Act::FavMove(i, right) => d.cfg.shift(i, right),
                    _ => {}
                }
                d.save();
                if d.open {
                    d.paint_launcher();
                }
            });
        }
        Act::Bin => {
            with(|d| {
                d.cfg.corbeille = !d.cfg.corbeille;
                d.save();
                d.refresh();
            });
        }
        Act::Level => {
            with(|d| {
                d.cfg.bulle_son = !d.cfg.bulle_son;
                d.save();
            });
        }
        Act::Pin(i) if i > usize::MAX / 2 => {
            with(|d| d.pin_found(usize::MAX - i));
        }
        a => {
            with(|d| d.act(a));
        }
    }
}

// [DAP-50]
pub fn send(a: Act) {
    if host::running(host::Part::Bar) {
        let b = Box::into_raw(Box::new(a));
        if !bus::post(ROOT.load(Ordering::Relaxed), bus::ACT, 0, b as isize) {
            drop(unsafe { Box::from_raw(b) });
        }
        return;
    }
    let Some(p) = sys::config_path().map(|p| p.with_file_name("dock.json")) else { return };
    let r = DockConfig::load(&p).and_then(|mut c| {
        match a {
            Act::Replace => c.remplacer_barre = !c.remplacer_barre,
            Act::WinKey => c.touche_windows = !c.touche_windows,
            Act::Bin => c.corbeille = !c.corbeille,
            Act::Level => c.bulle_son = !c.bulle_son,
            Act::Size(s) => c.taille = s,
            Act::Side(s) => c.cote = s,
            Act::Hide => c.cacher = !c.cacher,
            Act::Height(s) => c.menu = s,
            Act::EditAi => {
                if let Some(t) = ask_ai(&c) {
                    c.ia = dock::pins_from_text(&t);
                }
            }
            _ => {}
        }
        c.save(&p)
    });
    if let Err(e) = r {
        sys::alert(&e.to_string());
    }
    bus::tell(bus::PREFS);
}

fn ask_ai(c: &DockConfig) -> Option<String> {
    prompt::ask("Assistants IA", "Un assistant par ligne : nom = adresse web ou programme.", &dock::pins_to_text(&c.ia), true)
}

// [DAP-36]
fn then(t: Option<Then>) {
    match t.unwrap_or(Then::Nothing) {
        Then::Nothing => {}
        Then::Menu(v, x) => {
            if let Some(a) = popup(v, Some(x)) {
                perform(a);
            }
        }
        Then::Launch(t) => {
            with(Dock::close_start);
            launch(&t);
        }
        Then::Command(t) => {
            with(Dock::close_start);
            command(&t);
        }
        Then::Sum(t) => {
            with(Dock::close_start);
            calcul::open(Some(t));
        }
        Then::Show(h) => reveal(h),
        Then::Toggle => {
            with(Dock::toggle);
        }
        Then::CloseStart => {
            with(Dock::close_start);
        }
        Then::Key(s) => {
            if let Some(k) = prompt::secret(
                "Connexion Wi-Fi",
                &format!("Clé de sécurité du réseau « {s} ».\nElle est confiée à Windows, SHADE ne la garde pas."),
                "Se connecter",
            ) {
                with(|d| d.join(s, Some(k)));
            }
        }
    }
}

fn point(l: LPARAM) -> (f32, f32) {
    (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32)
}

// [DAP-37]
fn start_message(m: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let (x, y) = point(l);
    match m {
        WM_ACTIVATE if w.0 & 0xFFFF == 0 && taskbar::class(HWND(l.0 as *mut _)) != "ShadeMenu" => {
            with(Dock::close_start);
        }
        bus::SHUT => {
            with(Dock::close_start);
        }
        WM_KEYDOWN => then(with(|d| d.launcher_key(VIRTUAL_KEY(w.0 as u16)))),
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32).filter(|c| !c.is_control()) {
                with(|d| {
                    d.launcher.query.insert(&c.to_string());
                    d.search();
                });
            }
        }
        WM_MOUSEMOVE => {
            with(|d| {
                if d.carry(x, y) {
                    return;
                }
                let o = d.launcher.hit(x, y);
                if o != d.launcher.over {
                    d.launcher.over = o;
                    d.paint_launcher();
                }
            });
        }
        WM_MOUSEWHEEL => {
            with(|d| {
                let l = &mut d.launcher;
                let step = (w.0 >> 16) as i16 as isize / 40;
                l.top = l.top.saturating_add_signed(-step).min(l.found.len().saturating_sub(l.rows));
                l.at = l.at.clamp(l.top, l.top + l.rows - 1).min(l.found.len().saturating_sub(1));
                d.paint_launcher();
            });
        }
        WM_LBUTTONDOWN => {
            if let Some(h) = with(|d| d.grab(x, y)).flatten() {
                unsafe { SetCapture(h) };
            }
        }
        WM_CAPTURECHANGED => {
            with(Dock::let_go);
        }
        WM_LBUTTONUP => {
            let dropped = with(Dock::drop_favourite).unwrap_or(false);
            let _ = unsafe { ReleaseCapture() };
            if dropped {
                return Some(LRESULT(0));
            }
            let hit = with(|d| d.launcher.hit(x, y)).flatten();
            match hit {
                Some(launcher::Spot::App(i)) => then(with(|d| {
                    d.launcher.at = i;
                    d.launcher_open()
                })),
                Some(launcher::Spot::Fav(i)) => then(with(|d| d.favourite_open(i))),
                Some(launcher::Spot::Run | launcher::Spot::Sum) => then(with(Dock::launcher_open)),
                Some(launcher::Spot::Settings) => {
                    if let Some(a) = with(|d| d.settings()).and_then(|v| popup(v, None)) {
                        perform(a);
                    }
                }
                Some(launcher::Spot::Power) => {
                    let row = |t: &str, d, p| Row::new(t, Act::Power(p)).icon(d);
                    let v = vec![
                        row("Verrouiller", icons::LOCK, Power::Lock),
                        row("Mettre en veille", icons::MOON, Power::Sleep),
                        row("Fermer la session", icons::LOGOUT, Power::LogOut),
                        Row::Line,
                        row("Redémarrer", icons::REFRESH, Power::Restart),
                        row("Arrêter", icons::POWER, Power::Off),
                    ];
                    if let Some(a) = popup(v, None) {
                        perform(a);
                    }
                }
                None => {}
            }
        }
        WM_RBUTTONUP => {
            if let Some(a) = with(|d| d.start_menu(x, y)).flatten().and_then(|v| popup(v, None)) {
                perform(a);
            }
        }
        _ => return None,
    }
    Some(LRESULT(0))
}

// [DAP-43]
fn side_message(n: usize, m: u32, l: LPARAM) -> Option<LRESULT> {
    let (x, y) = point(l);
    match (n, m) {
        (1, WM_MOUSEMOVE) => {
            with(|d| {
                let o = d.previews.cards.iter().position(|c| c.0.has(x, y));
                if o != d.previews.over {
                    d.previews.over = o;
                    if let Some(i) = d.previews.item {
                        d.paint_previews(i);
                    }
                }
            });
        }
        (1, WM_LBUTTONUP | WM_MBUTTONUP) => {
            let c = with(|d| d.previews.cards.iter().find(|c| c.0.has(x, y)).copied()).flatten();
            if let Some((_, close, h)) = c {
                if m == WM_MBUTTONUP || close.has(x, y) {
                    bus::post(h, WM_CLOSE, 0, 0);
                } else {
                    with(Dock::close_previews);
                    reveal(h);
                }
            }
        }
        (2, WM_MOUSEMOVE) => {
            with(|d| {
                let o = d.rest_hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1);
                if o != d.rest_over {
                    d.rest_over = o;
                    d.paint_rest();
                }
            });
        }
        (2, WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP) => {
            let t = match m {
                WM_LBUTTONUP => Touch::Left,
                WM_RBUTTONUP => Touch::Right,
                _ => Touch::Middle,
            };
            with(|d| {
                if let Some(i) = d.rest_hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1) {
                    d.notice(i, t);
                    d.rest_open = t == Touch::Left;
                    d.paint_rest();
                }
            });
        }
        (3, WM_LBUTTONUP) => {
            with(|d| {
                if let Some((b, _)) = d.bubble.take() {
                    if b.hwnd == 0 {
                        d.show_center(Some(Page::Notes));
                    } else {
                        tray::answer(b.hwnd, b.uid, 0x405);
                    }
                }
                d.paint_bubble();
            });
        }
        _ => return None,
    }
    Some(LRESULT(0))
}

// [DAP-48]
fn center_message(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let (x, y) = point(l);
    match m {
        WM_MOUSEMOVE => {
            with(|d| d.center_move(x, y));
        }
        WM_LBUTTONDOWN => {
            unsafe { SetCapture(h) };
            with(|d| d.center_down(x, y));
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
            then(with(|d| d.center_up(x, y)));
        }
        WM_MOUSEWHEEL => {
            with(|d| d.center_wheel((w.0 >> 16) as i16 as f32 / 120.0));
        }
        _ => return None,
    }
    Some(LRESULT(0))
}

// [DAP-44]
fn shortcut(k: VIRTUAL_KEY) {
    match k {
        VK_E => fichiers::win::open(PathBuf::new(), true),
        VK_R | VK_S => {
            with(Dock::toggle);
        }
        VK_I => sys::open("ms-settings:"),
        VK_X => {
            if let Some(a) = with(|d| d.settings()).and_then(|v| popup(v, None)) {
                perform(a);
            }
        }
        VK_D => {
            with(Dock::desktop);
        }
        VK_A => {
            with(|d| d.show_center(Some(Page::Sound)));
        }
        VK_N => {
            with(|d| d.show_center(Some(Page::Notes)));
        }
        VK_V => presse::open(),
        VK_TAB => vue::open(),
        k => snap(k),
    }
}

// [DAP-45]
fn snap(k: VIRTUAL_KEY) {
    unsafe {
        let h = GetForegroundWindow();
        let mut r = RECT::default();
        let style = GetWindowLongW(h, GWL_STYLE) as u32;
        if GetWindowRect(h, &mut r).is_err() || style & WS_THICKFRAME.0 == 0 {
            return;
        }
        let full = IsZoomed(h).as_bool();
        let to = match k {
            VK_UP => Some(SW_MAXIMIZE),
            VK_DOWN if full => Some(SW_RESTORE),
            VK_DOWN => Some(SW_MINIMIZE),
            _ => None,
        };
        if let Some(s) = to {
            let _ = ShowWindowAsync(h, s);
            return;
        }
        if full {
            let _ = ShowWindow(h, SW_RESTORE);
            let _ = GetWindowRect(h, &mut r);
        }
        let c = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        let Some(w) = screen::monitors().into_iter().find(|m| m.contains(c.0, c.1)).map(|m| m.work) else { return };
        let mut f = r;
        let _ = DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut f).cast(), size_of::<RECT>() as u32);
        let (a, b, e) = (f.left - r.left, r.right - f.right, r.bottom - f.bottom);
        let half = (w.right - w.left) / 2;
        let x = if k == VK_LEFT { w.left } else { w.left + half };
        let _ = SetWindowPos(h, None, x - a, w.top, half + a + b, w.bottom - w.top + e, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
    }
}

// [DAP-46]
fn command_key(l: LPARAM) {
    match l.0 >> 16 & 0xFFF {
        8 => Volume::toggle(Source::Output),
        9 => Volume::step(Source::Output, -0.02),
        10 => Volume::step(Source::Output, 0.02),
        14 | 46 | 47 => crate::bureau::sensors::toggle_play(),
        _ => return,
    }
    with(Dock::volume);
}

// [DAP-38]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if h.0 as isize != ROOT.load(Ordering::Relaxed) {
        let which = with(|d| [d.start.hwnd, d.view.hwnd, d.rest.hwnd, d.toast.hwnd, d.center.panel.hwnd].iter().position(|p| *p == h)).flatten();
        let r = match which {
            Some(0) => start_message(m, w, l),
            Some(4) => center_message(h, m, w, l),
            Some(n) => side_message(n, m, l),
            None => None,
        };
        if let Some(r) = r {
            return r;
        }
        return unsafe { DefWindowProcW(h, m, w, l) };
    }
    static HOOK: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    let (x, y) = point(l);
    match m {
        WM_TIMER if w.0 == TICK => {
            with(Dock::tick);
        }
        WAKE => {
            with(Dock::wake);
        }
        HEARD => {
            with(|d| d.hear(w.0 as u32, l.0 != 0));
        }
        NEXT => {
            let _ = unsafe { DwmFlush() };
            with(Dock::next);
        }
        WM_HOTKEY => {
            if let Some(k) = KEYS.get(w.0.wrapping_sub(1)) {
                shortcut(*k);
            }
        }
        OPEN => {
            with(Dock::toggle);
        }
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            let _ = unsafe { TrackMouseEvent(&mut t) };
            with(|d| d.motion(x, y));
        }
        WM_MOUSELEAVE => {
            with(|d| {
                d.over = None;
                d.paint_tip();
                d.next();
            });
        }
        WM_LBUTTONDOWN => {
            unsafe { SetCapture(h) };
            with(|d| d.press(x, y));
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
            then(with(|d| d.release(x, y)));
        }
        WM_MBUTTONUP => {
            let t = with(|d| match d.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1) {
                Some(Spot::App(i)) => d.items.get(i).map(|i| Then::Launch(i.pin.cible.clone())),
                Some(Spot::Notice(i)) => {
                    d.notice(i, Touch::Middle);
                    None
                }
                Some(Spot::Volume) => {
                    Volume::toggle(Source::Output);
                    d.volume();
                    None
                }
                _ => None,
            });
            then(t.flatten());
        }
        WM_RBUTTONUP
            if with(|d| {
                if let Some(Spot::Notice(i)) = d.over {
                    d.notice(i, Touch::Right);
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false) => {}
        WM_RBUTTONUP => {
            let v = with(|d| d.context(d.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1)));
            let p = cursor();
            let px = if with(|d| d.cfg.cote.flat()) == Some(false) { p.y } else { p.x };
            then(v.map(|v| Then::Menu(v, px)));
        }
        WM_MOUSEWHEEL => {
            with(|d| {
                if d.over == Some(Spot::Volume) {
                    Volume::step(Source::Output, (w.0 >> 16) as i16 as f32 / 120.0 * 0.02);
                    d.volume();
                }
            });
        }
        bus::ACT => {
            perform(*unsafe { Box::from_raw(l.0 as *mut Act) });
            bus::tell(bus::PREFS);
        }
        bus::WALL => {
            with(Dock::place);
        }
        bus::LOOK => {
            with(|d| {
                d.stamp = None;
                d.relook();
            });
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            with(Dock::place);
        }
        WM_ENDSESSION if w.0 != 0 => taskbar::give_back(),
        WM_CLOSE => unsafe { PostQuitMessage(0) },
        _ if m == *HOOK.get_or_init(|| unsafe { RegisterWindowMessageW(w!("SHELLHOOK")) }) => {
            if w.0 == 12 && session::alone() {
                command_key(l);
            }
            if w.0 as u32 == HSHELL_REDRAW | HSHELL_HIGHBIT {
                with(|d| {
                    if d.front != l.0 && d.flash.insert(l.0) {
                        d.paint_bar();
                    }
                });
            }
        }
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}
