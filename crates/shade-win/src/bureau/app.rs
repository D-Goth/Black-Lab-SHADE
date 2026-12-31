use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use shade_core::buddy::{self, Pose, RATE, Sprites, Sway, sway};
use shade_core::config::{Config, Kind, Placement, Style};
use shade_core::feeds::Headline;
use shade_core::glass::Backdrop;
use shade_core::layout::{Area, Item, arrange, snap};
use shade_core::modules::{Look, Moment, Remote, Snapshot, animated, base, beat, draw, gliding, ink, row, size};
use shade_core::paint::{Canvas, Color, Font};
use shade_core::spectrum::Levels;
use shade_core::watch::{Health, Probe, probe};
use tiny_skia::{Pixmap, Transform};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, SetCapture, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, w};

use shade_win::audio::{Meter, Source, Volume};
use shade_win::screen::{self, Monitor};
use shade_win::surface::Surface;
use shade_win::tempo::{self, Tempo};
use shade_win::{assist, bus, look, police, shell, sys};

use super::menu::{self, Action};
use super::{Life, forms, sensors, services};
use crate::{host, reglages, session};

const PULSE: u32 = WM_APP + 2;
const CLOCK: usize = 1;

// [APP-02]
struct Module {
    hwnd: HWND,
    index: usize,
    screen: usize,
    scale: f32,
    at: (i32, i32),
    glass: Pixmap,
    ink: Color,
    shown: Levels,
    sway: Sway,
    late: bool,
}

// [APP-03]
struct Drag {
    hwnd: HWND,
    from: POINT,
    offset: (i32, i32),
    moved: bool,
}

// [APP-04]
// [APP-37]
#[derive(Default)]
struct Robe {
    asked: Option<(Pose, u32)>,
    done: Option<Sprites>,
}

fn dress(slot: &mut Option<Sprites>, robe: &Arc<Mutex<Robe>>, pose: Pose, size: u32) {
    let size = size.clamp(16, 1024);
    let Ok(mut r) = robe.lock() else { return };
    if let Some(s) = r.done.take() {
        r.asked = None;
        *slot = Some(s);
    }
    if slot.is_none() {
        return Sprites::fresh(slot, pose, size);
    }
    if r.asked.is_some() || slot.as_ref().is_some_and(|s| s.pose == pose && s.size == size) {
        return;
    }
    r.asked = Some((pose, size));
    let robe = robe.clone();
    std::thread::spawn(move || {
        let s = Sprites::load(pose, size);
        if let Ok(mut r) = robe.lock() {
            if s.is_none() {
                r.asked = None;
            }
            r.done = s;
        }
    });
}

struct App {
    root: HWND,
    watch: assist::Watch,
    path: PathBuf,
    stamp: Option<SystemTime>,
    cfg: Config,
    shared: Arc<Mutex<Config>>,
    snap: Arc<Mutex<Snapshot>>,
    monitors: Vec<Monitor>,
    backs: Vec<Option<Arc<Backdrop>>>,
    modules: Vec<Module>,
    font: Font,
    look: Look,
    surface: Surface,
    output: Meter,
    input: Meter,
    drag: Option<Drag>,
    raised: bool,
    want: Arc<AtomicBool>,
    idle: Arc<AtomicBool>,
    drives: usize,
    robe: Arc<Mutex<Robe>>,
    still: bool,
    second: u32,
    frame: u64,
    born: Instant,
    last: Instant,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

// [APP-05]
fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

// [APP-06]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        tempo::ahead();
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            lpszClassName: w!("ShadeModule"),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        RegisterClassW(&class);
        let root = CreateWindowExW(WS_EX_TOOLWINDOW, w!("ShadeModule"), w!("SHADE"), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst.into()), None)?;
        let app = App::new(root)?;
        APP.with(|a| *a.borrow_mut() = Some(app));
        with(App::rebuild);
        host::root(host::Part::Modules, root);
        bus::join(root);
        SetTimer(Some(root), CLOCK, 100, None);
        if let Some((want, idle)) = with(|a| (a.want.clone(), a.idle.clone())) {
            pace(root, want, idle);
        }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        bus::leave(root);
        Life::end();
        APP.with(|a| a.borrow_mut().take());
    }
    Ok(())
}

fn font_of(name: &str) -> Font {
    let safe = || Font::doto().ok().map(|f| f.with_fallback(shell::fallback));
    police::find(name).or_else(safe).unwrap_or_else(|| unreachable!("polices intégrées vérifiées par les tests"))
}

fn moment() -> Moment {
    let t = unsafe { GetLocalTime() };
    Moment {
        year: t.wYear as i32,
        month: t.wMonth as u32,
        day: t.wDay as u32,
        weekday: t.wDayOfWeek as u32,
        hour: t.wHour as u32,
        minute: t.wMinute as u32,
        second: t.wSecond as u32,
    }
}

impl App {
    // [APP-08]
    fn new(root: HWND) -> Result<Self, Box<dyn std::error::Error>> {
        let path = sys::config_path().ok_or("dossier des réglages introuvable")?;
        let cfg = match Config::load(&path) {
            Ok(c) => c,
            Err(e) => {
                let old = path.with_extension("json.illisible");
                std::fs::rename(&path, &old)?;
                sys::alert(&format!("{e}\n\nVos anciens réglages sont conservés dans :\n{}", old.display()));
                Config::default()
            }
        };
        if !path.exists() {
            cfg.save(&path)?;
        }
        let snap = Arc::new(Mutex::new(Snapshot { now: moment(), ..Default::default() }));
        let shared = Arc::new(Mutex::new(cfg.clone()));
        let want = Arc::new(AtomicBool::new(false));
        let life = Life::next();
        sensors::start(snap.clone(), shared.clone(), life);
        services::start(snap.clone(), shared.clone(), life);
        Ok(Self {
            root,
            watch: Default::default(),
            stamp: stamp(&path),
            path,
            font: font_of(&cfg.police),
            cfg,
            shared,
            snap,
            monitors: Vec::new(),
            backs: Vec::new(),
            modules: Vec::new(),
            look: Look::new(host::FIOLE),
            surface: Surface::new(),
            output: Meter::start(Source::Output, want.clone()),
            input: Meter::start(Source::Input, want.clone()),
            drag: None,
            raised: false,
            want,
            idle: Arc::new(AtomicBool::new(true)),
            drives: 0,
            robe: Arc::default(),
            still: false,
            second: 99,
            frame: 0,
            born: Instant::now(),
            last: Instant::now(),
        })
    }

    // [APP-09]
    fn save(&mut self) {
        if let Err(e) = self.cfg.save(&self.path) {
            sys::alert(&e.to_string());
        }
        self.stamp = stamp(&self.path);
        self.share();
    }

    fn share(&self) {
        if let Ok(mut s) = self.shared.lock() {
            s.clone_from(&self.cfg);
        }
    }

    // [APP-10]
    fn rebuild(&mut self) {
        let monitors = screen::monitors();
        let bare = self.cfg.modules.iter().any(|p| p.visible && self.cfg.bare(p));
        self.backs =
            monitors.iter().map(|m| (self.cfg.verre.actif || bare).then(|| screen::shared(m, &monitors, self.cfg.verre.flou)).flatten().map(|b| b.0)).collect();
        self.monitors = monitors;
        self.layout();
    }

    fn home(&self, p: &Placement) -> usize {
        let named = p.ecran.as_ref().and_then(|n| self.monitors.iter().position(|m| m.name == *n));
        named.unwrap_or_else(|| if p.ecran.is_none() { self.monitors.len().saturating_sub(1) } else { 0 })
    }

    fn many(&self, k: Kind) -> usize {
        if k == Kind::Stocks { self.cfg.bourse.valeurs.len() } else { self.drives }
    }

    // [APP-11]
    fn layout(&mut self) {
        self.drives = self.snap.lock().map(|s| s.drives.len()).unwrap_or(0);
        self.look.accent = Color::hex(&self.cfg.verre.accent).unwrap_or(Color::WHITE);
        let on: Vec<usize> = (0..self.cfg.modules.len()).filter(|i| self.cfg.modules[*i].visible).collect();
        while self.modules.len() > on.len() {
            if let Some(m) = self.modules.pop() {
                let _ = unsafe { DestroyWindow(m.hwnd) };
            }
        }
        let mut spots = vec![(0, 1.0f32, (0, 0)); on.len()];
        for (s, m) in self.monitors.iter().enumerate() {
            let here: Vec<usize> = (0..on.len()).filter(|i| self.home(&self.cfg.modules[on[*i]]) == s).collect();
            let k = m.dpi * self.cfg.taille / 100.0;
            let items: Vec<Item> = here
                .iter()
                .map(|i| {
                    let p = &self.cfg.modules[on[*i]];
                    let style = self.cfg.style_of(p);
                    let (w, h) = size(p.module, style, self.many(p.module));
                    Item { kind: p.module, style, w: w * k, h: h * k }
                })
                .collect();
            let area = Area { w: (m.work.right - m.work.left) as f32, h: (m.work.bottom - m.work.top) as f32 };
            for ((i, it), auto) in here.iter().zip(&items).zip(arrange(area, &items)) {
                let (x, y) = match self.cfg.modules[on[*i]].position {
                    Some((x, y)) => (m.rect.left as f32 + x * m.dpi, m.rect.top as f32 + y * m.dpi),
                    None => (m.work.left as f32 + auto.0, m.work.top as f32 + auto.1),
                };
                let x = x.min(m.rect.right as f32 - it.w).max(m.rect.left as f32);
                let y = y.min(m.rect.bottom as f32 - it.h).max(m.rect.top as f32);
                spots[*i] = (s, k, (x.round() as i32, y.round() as i32));
            }
        }
        for (n, (index, (screen, scale, at))) in on.iter().zip(spots).enumerate() {
            if n >= self.modules.len() {
                let Some(hwnd) = window() else { continue };
                let Some(glass) = Pixmap::new(1, 1) else { continue };
                self.modules.push(Module {
                    hwnd,
                    index: *index,
                    screen,
                    scale,
                    at,
                    glass,
                    ink: Color::WHITE,
                    shown: Levels::default(),
                    sway: Sway::default(),
                    late: false,
                });
            }
            let m = &mut self.modules[n];
            (m.index, m.screen, m.scale, m.at) = (*index, screen, scale, at);
            self.glaze(n);
            self.paint(n);
        }
        for m in &self.modules {
            let _ = unsafe { ShowWindow(m.hwnd, SW_SHOWNOACTIVATE) };
        }
        self.raised = true;
        self.sink();
        self.listen();
        let hz = self.modules.iter().filter_map(|m| self.monitors.get(m.screen)).map(screen::refresh).max().unwrap_or(60);
        BEAT.store(beat(hz), Ordering::Relaxed);
    }

    // [APP-12]
    fn listen(&self) {
        let on = |k: Kind| self.cfg.modules.iter().any(|p| p.visible && p.module == k);
        self.output.active.store(on(Kind::Media), Ordering::Relaxed);
        self.input.active.store(on(Kind::Mic), Ordering::Relaxed);
    }

    // [APP-13]
    fn glaze(&mut self, n: usize) {
        let many = self.many(self.cfg.modules[self.modules[n].index].module);
        let m = &mut self.modules[n];
        let p = &self.cfg.modules[m.index];
        let (style, bare) = (self.cfg.style_of(p), self.cfg.bare(p));
        let (w, h) = size(p.module, style, many);
        let Some(mut pix) = Pixmap::new((w * m.scale).ceil() as u32, (h * m.scale).ceil() as u32) else { return };
        let r = self.monitors.get(m.screen).map(|s| s.rect).unwrap_or_default();
        let origin = ((m.at.0 - r.left) as f32, (m.at.1 - r.top) as f32);
        let back = self.backs.get(m.screen).and_then(Option::as_deref);
        base(&mut pix, back, origin, p.module, style, many, bare, &self.cfg.verre, m.scale);
        m.ink = ink(bare, back, (origin.0, origin.1, pix.width() as f32, pix.height() as f32), &self.cfg.verre);
        m.glass = pix;
    }

    // [APP-14]
    fn paint(&mut self, n: usize) {
        let m = &mut self.modules[n];
        m.late = false;
        let p = &self.cfg.modules[m.index];
        let mut pix = m.glass.clone();
        (self.look.fg, self.look.bare) = (m.ink, self.cfg.bare(p));
        let Ok(mut s) = self.snap.lock().map(|s| s.clone()) else { return };
        s.phase = self.born.elapsed().as_secs_f32() % 3600.0;
        s.drives.resize_with(self.drives, Default::default);
        s.tickers = self.cfg.bourse.valeurs.len();
        s.media = self.output.levels(Source::Output, p.variante);
        s.mic = self.input.levels(Source::Input, p.variante);
        m.shown = if p.module == Kind::Mic { s.mic } else { s.media };
        if p.module == Kind::Buddy {
            let tall = buddy::tall(self.cfg.style_of(p), p.variante) * m.scale;
            dress(&mut self.look.buddy, &self.robe, buddy::mood(&s).0, tall.round() as u32);
            m.sway = self.look.buddy.as_ref().map(|b| sway(b.pose, (s.phase * RATE) as u32)).unwrap_or_default();
        }
        let mut c = Canvas { pix: &mut pix, font: &mut self.font, t: Transform::from_scale(m.scale, m.scale) };
        draw(&mut c, p.module, self.cfg.style_of(p), p.variante, &s, &self.look);
        let _ = self.surface.present(m.hwnd, &pix, m.at);
    }

    // [APP-15]
    fn tick(&mut self) {
        self.frame += 1;
        let now = moment();
        let fresh = now.second != self.second;
        if fresh {
            self.second = now.second;
            self.each_second(now);
        }
        if self.frame.is_multiple_of(2) {
            self.sink();
        }
        if fresh {
            let cfg = &self.cfg;
            self.modules
                .iter_mut()
                .for_each(|m| m.late = !gliding(cfg.modules[m.index].module, cfg.style_of(&cfg.modules[m.index]), cfg.modules[m.index].variante));
        }
    }

    // [APP-30]
    fn pulse(&mut self) {
        self.follow();
        let mut live = self.drag.is_some();
        let hidden: Vec<bool> = self.monitors.iter().map(covered).collect();
        let glide = self.last.elapsed().as_millis() >= 22;
        if glide {
            self.last = Instant::now();
        }
        for n in 0..self.modules.len() {
            let m = &self.modules[n];
            let p = &self.cfg.modules[m.index];
            let show = !hidden.get(m.screen).copied().unwrap_or(false);
            if animated(p.module) {
                let l = if p.module == Kind::Mic { self.input.levels(Source::Input, p.variante) } else { self.output.levels(Source::Output, p.variante) };
                live |= !l.silent() && show;
                if show && l != m.shown {
                    self.paint(n);
                }
            } else if p.module == Kind::Buddy {
                if show && self.robe.try_lock().is_ok_and(|r| r.done.is_some()) {
                    self.paint(n);
                    continue;
                }
                let step = (self.born.elapsed().as_secs_f32() % 3600.0 * RATE) as u32;
                if show && !self.still && self.look.buddy.as_ref().is_some_and(|b| sway(b.pose, step) != m.sway) {
                    self.paint(n);
                }
            } else if glide && show && gliding(p.module, self.cfg.style_of(p), p.variante) {
                self.paint(n);
            }
        }
        self.catch_up();
        self.want.store(live, Ordering::Relaxed);
        self.idle.store(true, Ordering::Release);
    }

    // [APP-16]
    fn each_second(&mut self, now: Moment) {
        let secs = self.born.elapsed().as_secs();
        let out = Volume::read(Source::Output);
        let mic = Volume::read(Source::Input);
        let still = calm();
        self.still = still;
        let count = self.snap.lock().map(|mut s| {
            s.now = now;
            s.news_at = (secs / 8) as usize;
            s.clock = assist::now();
            s.copying = crate::fichiers::copie::busy();
            s.still = still;
            if self.watch.poll() {
                s.usage = if self.watch.on { Remote::Ready(self.watch.usage.clone()) } else { Remote::Unset };
            }
            if let Some((v, m)) = out {
                (s.volume, s.muted) = (v, m);
            }
            s.mic_muted = mic.is_some_and(|m| m.1);
            s.drives.len()
        });
        if count.is_ok_and(|c| c != self.drives) {
            self.layout();
        }
        if secs.is_multiple_of(5) && stamp(&self.path) != self.stamp {
            bus::tell(bus::LOOK);
        }
    }

    // [APP-38]
    fn stacked(&self, desk: HWND) -> bool {
        let mut h = desk;
        self.modules.iter().all(|_| {
            h = unsafe { GetWindow(h, GW_HWNDPREV) }.unwrap_or_default();
            self.modules.iter().any(|m| m.hwnd == h)
        })
    }

    // [APP-36]
    fn catch_up(&mut self) {
        let clock = |a: &Self, m: &Module| !matches!(a.cfg.modules[m.index].module, Kind::Clock | Kind::Date);
        for _ in 0..2 {
            let late = self.modules.iter().enumerate().filter(|(_, m)| m.late).min_by_key(|(_, m)| clock(self, m)).map(|(n, _)| n);
            match late {
                Some(n) => self.paint(n),
                None => return,
            }
        }
    }

    // [APP-17]
    fn reload(&mut self) {
        let s = stamp(&self.path);
        if let Ok(c) = Config::load(&self.path) {
            if c.police != self.cfg.police {
                self.font = font_of(&c.police);
            }
            self.cfg = c;
            self.share();
            self.rebuild();
        }
        self.stamp = s;
    }

    // [APP-33]
    fn settle(&self) {
        let class = |h: HWND| {
            let mut b = [0u16; 32];
            let n = unsafe { GetClassNameW(h, &mut b) }.max(0) as usize;
            String::from_utf16_lossy(&b[..n])
        };
        let Ok(desk) = (unsafe { FindWindowW(w!("ShadePlan"), None) }) else { return };
        for m in &self.modules {
            let mut h = m.hwnd;
            let low = loop {
                let Ok(n) = (unsafe { GetWindow(h, GW_HWNDNEXT) }) else { break false };
                h = n;
                match class(h).as_str() {
                    "ShadePlan" => break true,
                    "ShadeModule" => {}
                    _ if !unsafe { IsWindowVisible(h) }.as_bool() => {}
                    _ => break false,
                }
            };
            if !low {
                let after = unsafe { GetWindow(desk, GW_HWNDPREV) }.unwrap_or(HWND_TOP);
                if after != m.hwnd {
                    let _ = unsafe { SetWindowPos(m.hwnd, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
                }
            }
        }
    }

    // [APP-18]
    fn sink(&mut self) {
        if session::alone() {
            return self.settle();
        }
        let raised = desktop_raised();
        if self.raised == raised.is_some() && self.frame > 0 && raised.is_none() {
            return;
        }
        self.raised = raised.is_some();
        if raised.is_some_and(|d| self.stacked(d)) {
            return;
        }
        for m in &self.modules {
            let after = match raised {
                Some(d) => unsafe { GetWindow(d, GW_HWNDPREV) }.unwrap_or(HWND_TOP),
                None => HWND_BOTTOM,
            };
            if after != m.hwnd {
                let _ = unsafe { SetWindowPos(m.hwnd, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOSENDCHANGING) };
            }
        }
    }

    fn find(&self, h: HWND) -> Option<usize> {
        self.modules.iter().position(|m| m.hwnd == h)
    }

    // [APP-19]
    fn drag_to(&mut self, h: HWND, p: POINT) {
        let Some(d) = self.drag.as_mut().filter(|d| d.hwnd == h) else { return };
        if !d.moved && (p.x - d.from.x).abs() < 5 && (p.y - d.from.y).abs() < 5 {
            return;
        }
        d.moved = true;
        let off = d.offset;
        let Some(n) = self.find(h) else { return };
        let Some(s) = self.monitors.iter().position(|m| m.contains(p.x, p.y)) else { return };
        let r = self.monitors[s].work;
        let (w, t) = (self.modules[n].glass.width() as f32, self.modules[n].glass.height() as f32);
        let near: Vec<RECT> = self
            .modules
            .iter()
            .filter(|m| m.hwnd != h && m.screen == s)
            .map(|m| RECT {
                left: m.at.0 - r.left,
                top: m.at.1 - r.top,
                right: m.at.0 - r.left + m.glass.width() as i32,
                bottom: m.at.1 - r.top + m.glass.height() as i32,
            })
            .collect();
        let xs: Vec<_> = near.iter().map(|r| (r.left as f32, r.right as f32)).collect();
        let ys: Vec<_> = near.iter().map(|r| (r.top as f32, r.bottom as f32)).collect();
        let x = snap((p.x - off.0 - r.left) as f32, w, (r.right - r.left) as f32, &xs);
        let y = snap((p.y - off.1 - r.top) as f32, t, (r.bottom - r.top) as f32, &ys);
        let m = &mut self.modules[n];
        m.at = (r.left + x.round() as i32, r.top + y.round() as i32);
        m.screen = s;
        let k = self.monitors[s].dpi * self.cfg.taille / 100.0;
        m.scale = k;
        self.glaze(n);
        self.paint(n);
    }

    // [APP-29]
    fn follow(&mut self) {
        let Some(h) = self.drag.as_ref().map(|d| d.hwnd) else { return };
        if unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0 {
            let mut p = POINT::default();
            if unsafe { GetCursorPos(&mut p) }.is_ok() {
                self.drag_to(h, p);
            }
        } else if self.drag.as_ref().is_some_and(|d| d.moved) {
            self.drop_at(h);
        }
    }

    // [APP-20]
    fn drop_at(&mut self, h: HWND) -> Option<usize> {
        let d = self.drag.take().filter(|d| d.hwnd == h)?;
        let n = self.find(h)?;
        if !d.moved {
            return Some(self.modules[n].index);
        }
        let (m, s) = (&self.modules[n], &self.monitors[self.modules[n].screen]);
        let p = &mut self.cfg.modules[m.index];
        p.ecran = Some(s.name.clone());
        p.position = Some(((m.at.0 - s.rect.left) as f32 / s.dpi, (m.at.1 - s.rect.top) as f32 / s.dpi));
        self.save();
        None
    }

    // [APP-21]
    fn apply(&mut self, index: Option<usize>, a: Action) {
        let c = &mut self.cfg;
        let own = index.and_then(|i| c.modules.get_mut(i));
        match a {
            Action::Variant(v) => own.into_iter().for_each(|p| p.variante = v),
            Action::ModuleStyle(s) => index.into_iter().for_each(|i| c.dress(i, s)),
            Action::ModuleBack(b) => own.into_iter().for_each(|p| p.fond = b),
            Action::Back(b) => {
                c.fond = b;
                c.modules.iter_mut().for_each(|p| p.fond = None);
            }
            Action::Hide => own.into_iter().for_each(|p| p.visible = false),
            Action::Send(s) => own.into_iter().for_each(|p| (p.ecran, p.position) = (Some(s.clone()), None)),
            Action::Style(s) => {
                c.wear(s);
                self.font = font_of(&c.police);
            }
            Action::Toggle(k) => {
                let on = c.modules.iter().any(|p| p.module == k && p.visible);
                c.modules.iter_mut().filter(|p| p.module == k).for_each(|p| p.visible = !on);
            }
            Action::Size(v) => c.taille = v,
            Action::Font(v) => {
                self.font = font_of(&v);
                c.police = v;
            }
            Action::PublicIp => c.ip_externe = !c.ip_externe,
            Action::Reset => c.tidy(),
            _ => return,
        }
        self.save();
        self.rebuild();
    }

    // [APP-22]
    fn click(&mut self, index: usize) {
        match self.cfg.modules[index].module {
            Kind::Volume => Volume::toggle(Source::Output),
            Kind::Mic => Volume::toggle(Source::Input),
            Kind::Media => sensors::toggle_play(),
            Kind::Rss => {
                let link = self.snap.lock().ok().and_then(|s| match &s.news {
                    Remote::Ready(v) if !v.is_empty() => v[s.news_at % v.len()].link.clone(),
                    _ => None,
                });
                link.iter().for_each(|l| sys::open(l));
            }
            Kind::Usage | Kind::Buddy => sys::open(assist::HOME),
            _ => {}
        }
        self.second = 99;
    }

    // [APP-23]
    fn headline(&self, index: usize, y: f32) -> Option<Headline> {
        let p = self.cfg.modules.get(index)?;
        let at = row(p.module, self.cfg.style_of(p), y).filter(|_| p.module == Kind::Rss)?;
        let s = self.snap.lock().ok()?;
        match &s.news {
            Remote::Ready(v) if !v.is_empty() => v.get((s.news_at + at) % v.len()).cloned(),
            _ => None,
        }
    }

    // [APP-34]
    fn site(&self, index: usize, y: f32) -> Option<String> {
        let p = self.cfg.modules.get(index).filter(|p| p.module == Kind::Sites)?;
        let s = self.snap.lock().ok()?;
        let Remote::Ready(v) = &s.sites else { return None };
        let n = match self.cfg.style_of(p) {
            Style::Orbit | Style::Capsule => v.iter().position(|s| s.health == Health::Down).unwrap_or(0),
            style => {
                let at = row(Kind::Sites, style, y).filter(|n| *n < v.len())?;
                if v.len() > 4 { (s.news_at + at) % v.len() } else { at }
            }
        };
        match probe(&v.get(n)?.target)? {
            Probe::Web(u) => Some(u),
            Probe::Port(..) => None,
        }
    }
}

fn stamp(p: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

// [APP-35]
fn calm() -> bool {
    let mut on = BOOL(1);
    let r = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    r.is_ok() && !on.as_bool()
}

// [APP-24]
fn window() -> Option<HWND> {
    unsafe {
        let inst = GetModuleHandleW(None).ok()?;
        let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        CreateWindowExW(ex, w!("ShadeModule"), w!("SHADE"), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst.into()), None).ok()
    }
}

// [APP-25]
fn covered(m: &Monitor) -> bool {
    unsafe {
        let h = GetForegroundWindow();
        let mut r = RECT::default();
        if h.is_invalid() || screen::ghost(h) || GetWindowRect(h, &mut r).is_err() || !screen::covers(m, &r, IsZoomed(h).as_bool()) {
            return false;
        }
        let mut b = [0u16; 32];
        let n = GetClassNameW(h, &mut b).max(0) as usize;
        !matches!(String::from_utf16_lossy(&b[..n]).as_str(), "Progman" | "WorkerW" | "ShadePlan")
    }
}

static BEAT: AtomicU32 = AtomicU32::new(16_667);

// [APP-31]
fn pace(root: HWND, want: Arc<AtomicBool>, idle: Arc<AtomicBool>) {
    let h = root.0 as isize;
    std::thread::spawn(move || {
        tempo::ahead();
        let t = Tempo::default();
        let mut next = Instant::now();
        loop {
            let beat = Duration::from_micros(if want.load(Ordering::Relaxed) { BEAT.load(Ordering::Relaxed) } else { 33_000 } as u64);
            let now = Instant::now();
            next = (next + beat).max(now).min(now + beat);
            t.wait(next - now);
            if idle.swap(false, Ordering::Acquire) && unsafe { PostMessageW(Some(HWND(h as *mut _)), PULSE, WPARAM(0), LPARAM(0)) }.is_err() {
                return;
            }
        }
    });
}

// [APP-26]
fn desktop_raised() -> Option<HWND> {
    struct Walk {
        desk: Option<HWND>,
        raised: bool,
    }
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let w = unsafe { &mut *(l.0 as *mut Walk) };
        if !unsafe { IsWindowVisible(h) }.as_bool() {
            return true.into();
        }
        let mut b = [0u16; 32];
        let n = unsafe { GetClassNameW(h, &mut b) }.max(0) as usize;
        let class = String::from_utf16_lossy(&b[..n]);
        if matches!(class.as_str(), "WorkerW" | "Progman") {
            w.desk = w.desk.or(Some(h));
            return true.into();
        }
        let tool = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW.0 != 0;
        if w.desk.is_some() && !tool && !unsafe { IsIconic(h) }.as_bool() && class != "Shell_TrayWnd" {
            w.raised = true;
            return false.into();
        }
        true.into()
    }
    let mut w = Walk { desk: None, raised: false };
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut w as isize)) };
    w.desk.filter(|_| w.raised)
}

// [APP-27]
fn open_menu(h: HWND) {
    let data = with(|a| {
        let i = a.find(h);
        (a.cfg.clone(), i.map(|i| a.modules[i].index), a.monitors.clone(), i.and_then(|i| a.monitors.get(a.modules[i].screen)).map(|m| m.name.clone()))
    });
    let Some((cfg, index, monitors, at)) = data else { return };
    let Some(a) = menu::show(&cfg, index, &monitors, at.as_deref()) else { return };
    match a {
        Action::Quit => host::enable(host::Part::Modules, false),
        Action::Look(l) => look::apply(l),
        Action::Follow => {
            assist::toggle();
            look::change(|c| c.modules.iter_mut().filter(|p| p.module == Kind::Usage).for_each(|p| p.visible = true));
        }
        Action::OpenConfig => {
            if let Some(p) = with(|a| a.path.display().to_string()) {
                sys::open(&p);
            }
        }
        Action::City => forms::city(),
        Action::Rss => forms::rss(),
        Action::Stocks => forms::stocks(),
        Action::Sites => forms::sites(),
        Action::Disks => forms::disks(),
        Action::Center => reglages::open(),
        a => {
            with(|app| app.apply(index, a));
        }
    }
}

// [APP-28]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let cursor = || {
        let mut p = POINT::default();
        let _ = unsafe { GetCursorPos(&mut p) };
        p
    };
    let root = with(|a| a.root == h).unwrap_or(false);
    match m {
        PULSE => {
            with(App::pulse);
        }
        WM_TIMER if w.0 == CLOCK => {
            with(App::tick);
        }
        bus::WALL if root => {
            with(App::rebuild);
        }
        bus::LOOK if root => {
            with(App::reload);
        }
        WM_RBUTTONUP if !root => open_menu(h),
        WM_LBUTTONDOWN if !root => {
            let p = cursor();
            with(|a| {
                if let Some(n) = a.find(h) {
                    let at = a.modules[n].at;
                    a.want.store(true, Ordering::Relaxed);
                    a.drag = Some(Drag { hwnd: h, from: p, offset: (p.x - at.0, p.y - at.1), moved: false });
                }
            });
            unsafe { SetCapture(h) };
        }
        WM_MOUSEMOVE if !root => {
            with(|a| a.drag_to(h, cursor()));
        }
        WM_LBUTTONUP if !root => {
            let _ = unsafe { ReleaseCapture() };
            let y = (l.0 >> 16) as i16 as f32;
            with(|a| {
                if let Some(i) = a.drop_at(h) {
                    let k = a.find(h).map(|n| a.modules[n].scale).unwrap_or(1.0);
                    match (a.headline(i, y / k), a.site(i, y / k)) {
                        (Some(n), _) => n.link.iter().for_each(|l| sys::open(l)),
                        (_, Some(l)) => sys::open(&l),
                        _ => a.click(i),
                    }
                }
            });
        }
        WM_MOUSEWHEEL if !root => {
            let up = (w.0 >> 16) as i16 > 0;
            with(|a| {
                let k = a.find(h).map(|n| a.cfg.modules[a.modules[n].index].module);
                if k == Some(Kind::Volume) {
                    Volume::step(Source::Output, if up { 0.04 } else { -0.04 });
                    a.second = 99;
                }
            });
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE if root => {
            unsafe { SetTimer(Some(h), 2, 400, None) };
        }
        WM_TIMER if w.0 == 2 => {
            let _ = unsafe { KillTimer(Some(h), 2) };
            with(App::rebuild);
        }
        WM_DESTROY if root => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}
