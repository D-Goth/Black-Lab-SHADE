use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant, SystemTime};

use shade_core::config::{Config, Glass, Kind};
use shade_core::dock::{self, App, Click, DockConfig, Item, Pin, WinTap};
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::paint::Font;
use shade_core::ui::{Box2, Brush, Edit};
use shade_win::audio::{Source, Volume};
use shade_win::screen::{self, Monitor, Wallpaper};
use shade_win::{prompt, shell, sys};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::SetSuspendState;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::apps;
use crate::bar::{Icons, Spot, down};
use crate::launcher::{self, Launcher};
use crate::panel::Panel;
use crate::status::{self, Status};
use crate::taskbar;
use crate::tasks::Tasks;

pub const WAKE: u32 = WM_APP + 1;
const NEXT: u32 = WM_APP + 2;
const OPEN: u32 = WM_APP + 3;
const TICK: usize = 1;
const OURS: usize = 0x5AADE;
const CLASS: PCWSTR = w!("ShadeDock");

static DIRTY: AtomicBool = AtomicBool::new(true);
static KEY: AtomicBool = AtomicBool::new(false);
static ROOT: AtomicIsize = AtomicIsize::new(0);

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
    Menu(Vec<Row>, i32),
    Launch(String),
    Command(String),
    Show(isize),
    Toggle,
    CloseStart,
    Keys(VIRTUAL_KEY),
}

pub enum Row {
    Item(String, bool, Act),
    Line,
    Sub(String, Vec<Row>),
}

#[derive(Debug, Clone)]
pub enum Act {
    Show(isize),
    Launch(String),
    Close(Vec<isize>),
    Pin(usize),
    Unpin(usize),
    EditAi,
    Module(Kind),
    Modules,
    Replace,
    WinKey,
    Size(f32),
    Autostart,
    Power(Power),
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
    pub edge: i32,
    pub back: Option<Backdrop>,
    pub glass: Glass,
    pub dark_text: bool,
    pub turn: u32,
    pub cfg: DockConfig,
    pub brush: Brush,
    pub bar: Panel,
    pub start: Panel,
    pub tip: Panel,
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
    wall: Wallpaper,
    order: Vec<String>,
    tasks: Tasks,
    status_rx: Receiver<Status>,
    apps_rx: Option<Receiver<Vec<App>>>,
    ticks: u32,
    tries: HashMap<String, (RECT, u32)>,
    peek: Option<u32>,
    closed: Instant,
    pressed: Option<Spot>,
    windows: Vec<isize>,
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
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _lock = CreateMutexW(None, false, w!("BlackLabShadeDock"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Ok(());
        }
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
        if !taskbar::start_guard() {
            return Err("le gardien qui rétablit la barre de Windows n’a pas démarré".into());
        }
        let root = dock.bar.hwnd;
        ROOT.store(root.0 as isize, Ordering::Relaxed);
        DOCK.with(|a| *a.borrow_mut() = Some(dock));
        with(|d| {
            d.place();
            d.refresh_apps();
            d.bar.show(true);
        });
        let hook = |a: u32, b: u32| SetWinEventHook(a, b, None, Some(event), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        for (a, b) in [
            (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
            (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
            (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
            (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
        ] {
            hook(a, b);
        }
        let _ = RegisterShellHookWindow(root);
        SetTimer(Some(root), TICK, 100, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        taskbar::give_back();
    }
    Ok(())
}

// [DAP-06]
unsafe extern "system" fn event(_: HWINEVENTHOOK, _: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == 0 && !h.is_invalid() {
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
        let win = matches!(VIRTUAL_KEY(i.vkCode as u16), VK_LWIN | VK_RWIN);
        let press = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        if TAP.with_borrow_mut(|t| t.key(win, press)) {
            tap(&[(0xE8, true), (0xE8, false), (i.vkCode as u16, false)]);
            let _ = unsafe { PostMessageW(Some(HWND(ROOT.load(Ordering::Relaxed) as *mut _)), OPEN, WPARAM(0), LPARAM(0)) };
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, n, w, l) }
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

// [DAP-09]
fn tap(keys: &[(u16, bool)]) {
    let v: Vec<INPUT> = keys
        .iter()
        .map(|(k, press)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(*k),
                    dwFlags: if *press { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP },
                    dwExtraInfo: OURS,
                    ..Default::default()
                },
            },
        })
        .collect();
    unsafe { SendInput(&v, size_of::<INPUT>() as i32) };
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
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
            edge: monitor.rect.bottom,
            monitor,
            back: None,
            dark_text: false,
            glass,
            turn: 0,
            brush: Brush::new(Font::sans()?.with_fallback(shell::fallback)),
            start: Panel::new(CLASS, "Menu SHADE", WINDOW_EX_STYLE(0))?,
            tip: Panel::new(CLASS, "", WS_EX_NOACTIVATE | WS_EX_TRANSPARENT)?,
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
            wall: Wallpaper::default(),
            order: Vec::new(),
            tasks: Tasks::default(),
            status_rx: status::start(bar.hwnd),
            bar,
            apps_rx: None,
            ticks: 0,
            tries: HashMap::new(),
            peek: None,
            closed: Instant::now(),
            pressed: None,
            windows: Vec::new(),
            cfg,
        };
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
        self.wall = screen::wallpaper(&m);
        self.back = self.glass.actif.then(|| screen::backdrop(&m, &all, &self.wall, self.glass.flou)).flatten();
        self.dark_text = text_is_dark(&self.glass, self.back.as_ref());
        self.turn += 1;
        self.k = m.dpi;
        self.monitor = m;
        self.tries.clear();
        watch_key(self.cfg.remplacer_barre && self.cfg.touche_windows);
        self.keep();
        self.refresh();
        self.keep();
        if self.open {
            self.paint_launcher();
        }
    }

    // [DAP-12]
    fn keep(&mut self) {
        let bars = taskbar::bars();
        let replace = self.cfg.remplacer_barre;
        if self.peek.is_none() {
            taskbar::show(!replace);
        }
        for m in screen::monitors() {
            let mut want = if replace { m.rect } else { taskbar::room(&m, &bars) };
            if m.name == self.monitor.name {
                let edge = want.bottom;
                if edge != self.edge {
                    self.edge = edge;
                    self.paint_bar();
                }
                if self.bar.at[1] > m.rect.top {
                    want.bottom = self.bar.at[1] - (8.0 * self.k) as i32;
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
            (self.over, self.drag) = (None, None);
        }
        self.items = v;
        self.ease();
        self.paint_bar();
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
        while let Ok(s) = self.status_rx.try_recv() {
            self.status = s;
            any = true;
        }
        if let Some(v) = self.apps_rx.as_ref().and_then(|r| r.try_recv().ok()) {
            self.apps_rx = None;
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
        let f = unsafe { GetForegroundWindow() };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(f, Some(&mut pid)) };
        let mine = pid == std::process::id();
        if !mine && f.0 as isize != self.front {
            self.front = f.0 as isize;
            self.flash.remove(&self.front);
            DIRTY.store(true, Ordering::Relaxed);
        }
        if self.drag.is_none() && DIRTY.swap(false, Ordering::Relaxed) {
            self.refresh();
        }
        self.peeking();
        self.bar.show(self.peek.is_none() && (mine || !self.fullscreen(f)));
        if self.ticks.is_multiple_of(10) {
            let s = stamp(&self.look);
            if s != self.stamp {
                self.stamp = s;
                if let Ok(c) = Config::load(&self.look)
                    && c.verre != self.glass
                {
                    self.glass = c.verre;
                    self.place();
                }
            }
            self.keep();
            if crate::bar::clock().0 != self.shown_time {
                self.paint_bar();
            }
        }
        if self.ticks.is_multiple_of(50) && screen::wallpaper(&self.monitor) != self.wall {
            self.place();
        }
    }

    // [DAP-17]
    fn fullscreen(&self, f: HWND) -> bool {
        let mut r = RECT::default();
        let m = self.monitor.rect;
        let full =
            !f.is_invalid() && unsafe { GetWindowRect(f, &mut r) }.is_ok() && r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom;
        full && !matches!(
            taskbar::class(f).as_str(),
            "Progman" | "WorkerW" | "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "ForegroundStaging" | "Windows.UI.Core.CoreWindow"
        )
    }

    // [DAP-18]
    fn peeking(&mut self) {
        let Some(n) = self.peek else { return };
        let p = cursor();
        let near = self.monitor.contains(p.x, p.y) && p.y > self.monitor.rect.bottom - (420.0 * self.k) as i32;
        self.peek = if near { Some(0) } else { (n < 10).then_some(n + 1) };
        if self.peek.is_none() {
            taskbar::show(false);
        }
    }

    // [DAP-19]
    fn motion(&mut self, x: f32, y: f32) {
        if let Some(d) = &mut self.drag {
            d.x = x;
            d.moved |= (x - d.from).abs() > 7.0 * self.k;
            if d.moved {
                self.paint_bar();
                self.paint_tip();
                return;
            }
        }
        let s = self.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1);
        if s != self.over {
            self.over = s;
            self.paint_tip();
            self.next();
        }
    }

    // [DAP-20]
    fn next(&mut self) {
        let on = self.ease();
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
        let mid = self.hits.iter().find(|h| Some(h.1) == s).map(|h| self.bar.at[0] + (h.0.x + h.0.w / 2.0) as i32).unwrap_or(0);
        match s {
            Some(Spot::Start) => Then::Toggle,
            Some(Spot::App(i)) => self.click(i, mid),
            Some(Spot::Ai) => Then::Menu(self.ai(), mid),
            Some(Spot::Drawer) => Then::Menu(self.drawer(), mid),
            Some(Spot::Tray) => {
                self.peek = Some(0);
                taskbar::show(true);
                self.tip.show(false);
                Then::Nothing
            }
            Some(Spot::Volume) => {
                Volume::toggle(Source::Output);
                self.volume();
                Then::Nothing
            }
            Some(Spot::Net | Spot::Battery) => Then::Keys(VK_A),
            Some(Spot::Clock) => Then::Keys(VK_N),
            None => Then::Nothing,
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

    fn windows_of(&self, i: usize) -> Vec<Row> {
        let short = |t: &str| if t.chars().count() > 70 { t.chars().take(69).chain(['…']).collect() } else { t.to_string() };
        self.items[i].windows.iter().map(|(h, t)| Row::Item(short(t), *h == self.front, Act::Show(*h))).collect()
    }

    // [DAP-24]
    fn context(&self, s: Option<Spot>) -> Vec<Row> {
        let Some(Spot::App(i)) = s.filter(|s| matches!(s, Spot::App(i) if *i < self.items.len())) else {
            return match s {
                Some(Spot::Ai) => self.ai(),
                Some(Spot::Drawer) => self.drawer(),
                _ => self.settings(),
            };
        };
        let it = &self.items[i];
        let mut v = self.windows_of(i);
        if !v.is_empty() {
            v.push(Row::Line);
        }
        v.push(Row::Item(if it.windows.is_empty() { "Ouvrir" } else { "Nouvelle fenêtre" }.into(), false, Act::Launch(it.pin.cible.clone())));
        v.push(match it.pinned {
            Some(p) => Row::Item("Détacher de la barre".into(), false, Act::Unpin(p)),
            None => Row::Item("Épingler à la barre".into(), false, Act::Pin(i)),
        });
        if !it.windows.is_empty() {
            let n = if it.windows.len() > 1 { "Fermer toutes les fenêtres" } else { "Fermer la fenêtre" };
            v.extend([Row::Line, Row::Item(n.into(), false, Act::Close(it.windows.iter().map(|w| w.0).collect()))]);
        }
        v
    }

    // [DAP-25]
    fn ai(&self) -> Vec<Row> {
        let mut v: Vec<Row> = self.cfg.ia.iter().map(|p| Row::Item(p.nom.clone(), false, Act::Launch(p.cible.clone()))).collect();
        v.extend([Row::Line, Row::Item("Modifier la liste…".into(), false, Act::EditAi)]);
        v
    }

    // [DAP-26]
    fn drawer(&self) -> Vec<Row> {
        if unsafe { FindWindowW(w!("ShadeModule"), None) }.is_err() {
            return vec![Row::Item("Lancer les modules de bureau".into(), false, Act::Modules)];
        }
        let c = Config::load(&self.look).unwrap_or_default();
        Kind::ALL.iter().map(|k| Row::Item(k.label().into(), c.modules.iter().any(|m| m.module == *k && m.visible), Act::Module(*k))).collect()
    }

    // [DAP-27]
    pub fn settings(&self) -> Vec<Row> {
        let mut v = vec![Row::Item("Remplacer la barre de Windows".into(), self.cfg.remplacer_barre, Act::Replace)];
        if self.cfg.remplacer_barre {
            v.push(Row::Item("Touche Windows : ouvrir le menu SHADE".into(), self.cfg.touche_windows, Act::WinKey));
        }
        let sizes = [24.0, 28.0, 32.0, 36.0, 42.0, 48.0, 56.0];
        v.extend([
            Row::Sub("Taille des icônes".into(), sizes.iter().map(|s| Row::Item(format!("{s:.0} px"), self.cfg.taille == *s, Act::Size(*s))).collect()),
            Row::Item("Démarrer avec Windows".into(), sys::autostart("SHADE Barre"), Act::Autostart),
            Row::Line,
            Row::Item("Gestionnaire des tâches".into(), false, Act::Launch("taskmgr.exe".into())),
            Row::Item("Paramètres de Windows".into(), false, Act::Launch("ms-settings:".into())),
            Row::Line,
            Row::Item("Quitter la barre SHADE".into(), false, Act::Quit),
        ]);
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
        self.paint_bar();
        self.paint_tip();
        tap(&[(0xE8, true), (0xE8, false)]);
        let _ = unsafe { SetForegroundWindow(self.start.hwnd) };
    }

    fn close_start(&mut self) {
        if self.open {
            self.open = false;
            self.closed = Instant::now();
            self.start.show(false);
            self.paint_bar();
        }
    }

    fn volume(&mut self) {
        self.status.volume = Volume::read(Source::Output).map(|(v, m)| ((v * 100.0).round() as u32, m));
        self.paint_bar();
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
            Act::Size(s) => {
                self.cfg.taille = s;
                self.paint_bar();
                self.keep();
            }
            _ => return,
        }
        self.save();
        self.refresh();
    }

    fn start_menu(&self, x: f32, y: f32) -> Option<Vec<Row>> {
        let Some(launcher::Spot::App(i)) = self.launcher.hit(x, y) else { return None };
        let a = self.launcher.apps.get(*self.launcher.found.get(i)?)?;
        Some(vec![
            Row::Item("Ouvrir".into(), false, Act::Launch(apps::path_of(&a.id))),
            Row::Item("Épingler à la barre".into(), false, Act::Pin(usize::MAX - i)),
        ])
    }

    fn pin_found(&mut self, i: usize) {
        let Some(p) = self.launcher.found.get(i).and_then(|i| self.launcher.apps.get(*i)).map(apps::pin_of) else { return };
        if let Some(v) = self.cfg.epingles.as_mut().filter(|v| v.iter().all(|o: &Pin| o.cible != p.cible)) {
            v.push(p);
            self.save();
            self.refresh();
        }
    }
}

// [DAP-30]
fn popup(rows: Vec<Row>, at: Option<i32>) -> Option<Act> {
    fn fill(m: HMENU, rows: Vec<Row>, acts: &mut Vec<Act>) {
        for r in rows {
            let _ = unsafe {
                match r {
                    Row::Item(t, on, a) => {
                        acts.push(a);
                        AppendMenuW(m, if on { MF_STRING | MF_CHECKED } else { MF_STRING }, acts.len(), &HSTRING::from(t.replace('&', "&&")))
                    }
                    Row::Line => AppendMenuW(m, MF_SEPARATOR, 0, None),
                    Row::Sub(t, v) => CreatePopupMenu().and_then(|s| {
                        fill(s, v, acts);
                        AppendMenuW(m, MF_POPUP, s.0 as usize, &HSTRING::from(t))
                    }),
                }
            };
        }
    }
    let (owner, top) = with(|d| {
        d.tip.show(false);
        (d.bar.hwnd, d.bar.at[1])
    })?;
    let mut acts = Vec::new();
    unsafe {
        let m = CreatePopupMenu().ok()?;
        fill(m, rows, &mut acts);
        let p = cursor();
        let (x, y, flags) = match at {
            Some(x) => (x, top - 6, TPM_CENTERALIGN | TPM_BOTTOMALIGN),
            None => (p.x, p.y, TPM_LEFTALIGN | TPM_TOPALIGN),
        };
        let before = GetForegroundWindow();
        let _ = SetForegroundWindow(owner);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | flags, x, y, None, owner, None);
        let _ = DestroyMenu(m);
        if r.0 == 0 {
            let _ = SetForegroundWindow(before);
        }
        (r.0 as usize).checked_sub(1).and_then(|i| acts.into_iter().nth(i))
    }
}

// [DAP-31]
fn launch(t: &str) {
    let p = Path::new(t);
    if p.is_absolute() {
        shell::launch(HWND::default(), p, PCWSTR::null(), None, None);
    } else {
        sys::open(t);
    }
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
fn reveal(h: isize) {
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
            let now = with(|d| dock::pins_to_text(&d.cfg.ia)).unwrap_or_default();
            if let Some(t) = prompt::ask("Assistants IA", "Un assistant par ligne : nom = adresse web ou programme.", &now, true) {
                with(|d| {
                    d.cfg.ia = dock::pins_from_text(&t);
                    d.save();
                });
            }
        }
        Act::Modules => {
            if let Ok(p) = std::env::current_exe() {
                let p = p.with_file_name("shade.exe");
                if p.exists() {
                    launch(&p.to_string_lossy());
                } else {
                    sys::alert("Placez shade.exe dans le même dossier que shade-dock.exe pour utiliser les modules.");
                }
            }
        }
        Act::Module(k) => {
            let Some(p) = with(|d| d.look.clone()) else { return };
            let r = Config::load(&p).and_then(|mut c| {
                c.modules.iter_mut().filter(|m| m.module == k).for_each(|m| m.visible = !m.visible);
                c.save(&p)
            });
            if let Err(e) = r {
                sys::alert(&e.to_string());
            }
        }
        Act::Autostart => sys::set_autostart("SHADE Barre", !sys::autostart("SHADE Barre")),
        Act::Power(p) => power(p),
        Act::Quit => unsafe { PostQuitMessage(0) },
        Act::Pin(i) if i > usize::MAX / 2 => {
            with(|d| d.pin_found(usize::MAX - i));
        }
        a => {
            with(|d| d.act(a));
        }
    }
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
        Then::Show(h) => reveal(h),
        Then::Toggle => {
            with(Dock::toggle);
        }
        Then::CloseStart => {
            with(Dock::close_start);
        }
        Then::Keys(k) => tap(&[(VK_LWIN.0, true), (k.0, true), (k.0, false), (VK_LWIN.0, false)]),
    }
}

fn point(l: LPARAM) -> (f32, f32) {
    (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32)
}

// [DAP-37]
fn start_message(m: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let (x, y) = point(l);
    match m {
        WM_ACTIVATE if w.0 & 0xFFFF == 0 => {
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
                l.top = l.top.saturating_add_signed(-step).min(l.found.len().saturating_sub(launcher::ROWS));
                l.at = l.at.clamp(l.top, l.top + launcher::ROWS - 1).min(l.found.len().saturating_sub(1));
                d.paint_launcher();
            });
        }
        WM_LBUTTONUP => {
            let hit = with(|d| d.launcher.hit(x, y)).flatten();
            match hit {
                Some(launcher::Spot::App(i)) => then(with(|d| {
                    d.launcher.at = i;
                    d.launcher_open()
                })),
                Some(launcher::Spot::Run) => then(with(Dock::launcher_open)),
                Some(launcher::Spot::Settings) => {
                    if let Some(a) = with(|d| d.settings()).and_then(|v| popup(v, None)) {
                        perform(a);
                    }
                }
                Some(launcher::Spot::Power) => {
                    let row = |t: &str, p| Row::Item(t.into(), false, Act::Power(p));
                    let v = vec![
                        row("Verrouiller", Power::Lock),
                        row("Mettre en veille", Power::Sleep),
                        row("Fermer la session", Power::LogOut),
                        Row::Line,
                        row("Redémarrer", Power::Restart),
                        row("Arrêter", Power::Off),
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

// [DAP-38]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if h.0 as isize != ROOT.load(Ordering::Relaxed) {
        if with(|d| h == d.start.hwnd).unwrap_or(false)
            && let Some(r) = start_message(m, w, l)
        {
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
        NEXT => {
            let _ = unsafe { DwmFlush() };
            with(Dock::next);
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
                _ => None,
            });
            then(t.flatten());
        }
        WM_RBUTTONUP => {
            let v = with(|d| d.context(d.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1)));
            let px = cursor().x;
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
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            with(Dock::place);
        }
        WM_ENDSESSION if w.0 != 0 => taskbar::give_back(),
        WM_CLOSE => unsafe { PostQuitMessage(0) },
        _ if m == *HOOK.get_or_init(|| unsafe { RegisterWindowMessageW(w!("SHELLHOOK")) }) => {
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
