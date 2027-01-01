mod pages;

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use shade_core::config::{Glass, Kind, Style};
use shade_core::dock::{MenuSize, Side};
use shade_core::files::FilesConfig;
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::ui::{Box2, Brush};
use shade_win::menu::{self, Place, Row};
use shade_win::panel::{Panel, Skin};
use shade_win::screen::{self, Monitor};
use shade_win::{assist, bus, fond, look, police, prompt, sys};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::bureau::forms;
use crate::dock::app::Act;
use crate::fichiers::ops;
use crate::lecteur::defaut;
use crate::{capture, depart, dock, host, maj, presse, session, taches, trace};
use pages::{Cmd, Ctl, Flag, Go, Knob, List, PAGES, Section, State};

const CLASS: PCWSTR = w!("ShadeReglages");
const WIDE: f32 = 940.0;
const TALL: f32 = 690.0;
const SIDE: f32 = 212.0;
const TOP: f32 = 66.0;
const SHOW: u32 = WM_APP + 1;
const ALONE: isize = 1;

static WINDOW: AtomicIsize = AtomicIsize::new(0);

static START: AtomicUsize = AtomicUsize::new(0);

// [CCO-08]
pub fn open() {
    open_at(usize::MAX);
}

pub fn open_at(page: usize) {
    START.store(page, Ordering::SeqCst);
    match WINDOW.compare_exchange(0, ALONE, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => {
            std::thread::spawn(|| {
                if run().is_none() {
                    sys::alert("Le centre de commande n’a pas pu s’ouvrir.");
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

#[derive(Debug, Clone, PartialEq)]
struct Spot {
    at: Box2,
    cmd: Cmd,
    fixed: bool,
}

enum Hold {
    Move(POINT, [i32; 4]),
    Slide(Knob, Box2),
    Bar(f32, f32),
}

struct Center {
    panel: Panel,
    brush: Brush,
    state: State,
    sections: Vec<Section>,
    glass: Glass,
    back: Option<Arc<Backdrop>>,
    monitor: Monitor,
    k: f32,
    turn: u32,
    ink: Color,
    accent: Color,
    page: usize,
    scroll: f32,
    full: f32,
    spots: Vec<Spot>,
    hot: Option<Cmd>,
    focus: Option<Cmd>,
    hold: Option<Hold>,
    due: Option<Knob>,
    sent: Instant,
}

thread_local! {
    static CENTER: RefCell<Option<Center>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Center) -> R) -> Option<R> {
    CENTER.with(|c| c.try_borrow_mut().ok().and_then(|mut c| c.as_mut().map(f)))
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
}

// [CCO-09]
fn run() -> Option<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None).ok()?.into(),
            lpszClassName: CLASS,
            hIcon: sys::icon(true),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);
        let mut c = Center::new()?;
        let h = c.panel.hwnd;
        SetWindowLongPtrW(h, GWL_STYLE, (WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX).0 as isize);
        SetWindowLongPtrW(h, GWL_EXSTYLE, (WS_EX_LAYERED | WS_EX_APPWINDOW).0 as isize);
        let _ = SetWindowPos(h, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED);
        for (n, big) in [(ICON_BIG, true), (ICON_SMALL, false)] {
            SendMessageW(h, WM_SETICON, Some(WPARAM(n as usize)), Some(LPARAM(sys::icon(big).0 as isize)));
        }
        c.asked();
        c.draw();
        CENTER.with(|v| *v.borrow_mut() = Some(c));
        WINDOW.store(h.0 as isize, Ordering::SeqCst);
        bus::join(h);
        front(h);
        SetTimer(Some(h), 1, 1500, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        bus::leave(h);
        CENTER.with(|v| v.borrow_mut().take());
    }
    Some(())
}

fn front(h: HWND) {
    unsafe {
        let _ = ShowWindow(h, if IsIconic(h).as_bool() { SW_RESTORE } else { SW_SHOW });
        let _ = SetForegroundWindow(h);
    }
}

// [CCO-10]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let cmd = match m {
        WM_LBUTTONDOWN => with(|c| c.down(at)).flatten(),
        WM_LBUTTONUP => with(|c| c.up(at)).flatten(),
        WM_MOUSEMOVE => {
            with(|c| c.motion(at));
            None
        }
        WM_MOUSEWHEEL => {
            with(|c| c.roll(-((w.0 >> 16) as i16 as f32) / 120.0 * 64.0));
            None
        }
        WM_KEYDOWN => with(|c| c.key(VIRTUAL_KEY(w.0 as u16))).flatten(),
        WM_TIMER if w.0 == 2 => {
            with(Center::flush);
            None
        }
        WM_TIMER => {
            with(Center::reread);
            None
        }
        bus::LOOK | bus::PREFS | bus::WALL => {
            with(Center::reread);
            None
        }
        SHOW => {
            with(Center::asked);
            front(h);
            None
        }
        WM_DISPLAYCHANGE => {
            with(Center::settle);
            None
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            None
        }
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    };
    if let Some(c) = cmd {
        obey(h, c);
        with(Center::reread);
    }
    LRESULT(0)
}

fn pick<T: Clone>(all: Vec<(String, T)>, now: impl Fn(&T) -> bool, at: Place) -> Option<T> {
    menu::show(all.into_iter().map(|(n, v)| Row::new(&n, v.clone()).check(now(&v))).collect(), at)
}

// [CCO-11]
fn obey(h: HWND, c: Cmd) {
    match c {
        Cmd::Page(n) => {
            with(|c| c.turn_to(n));
        }
        Cmd::Close => {
            let _ = unsafe { DestroyWindow(h) };
        }
        Cmd::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Cmd::Flip(f) => flip(f),
        Cmd::Accent(v) => look::change(|c| c.verre.accent = v),
        Cmd::Tint(v) => look::change(|c| c.verre.teinte = v),
        Cmd::Other(accent) => {
            let g = look::config().verre;
            let help = "Couleur au format web, par exemple #17b8a6.";
            let Some(t) = prompt::ask(if accent { "Accent" } else { "Teinte du verre" }, help, if accent { &g.accent } else { &g.teinte }, false) else {
                return;
            };
            let t = format!("#{}", t.trim().trim_start_matches('#').to_lowercase());
            if Color::hex(&t).is_none() {
                return sys::alert("Cette couleur n’a pas été comprise : six chiffres ou lettres de 0 à f, par exemple #17b8a6.");
            }
            look::change(|c| *(if accent { &mut c.verre.accent } else { &mut c.verre.teinte }) = t);
        }
        Cmd::Choose(l) => choose(l, Cmd::Choose(l)),
        Cmd::Go(g) => go(g),
        Cmd::Slide(_) => {}
    }
}

fn flip(f: Flag) {
    use host::Part::{Bar, Modules};
    match f {
        Flag::Glass => look::change(|c| c.verre.actif = !c.verre.actif),
        Flag::Bar => host::enable(Bar, !host::running(Bar)),
        Flag::Modules => host::enable(Modules, !host::running(Modules)),
        Flag::Module(k) => {
            look::change(|c| {
                let on = c.modules.iter().any(|p| p.module == k && p.visible);
                c.modules.iter_mut().filter(|p| p.module == k).for_each(|p| p.visible = !on);
            });
        }
        Flag::Ip => look::change(|c| c.ip_externe = !c.ip_externe),
        Flag::Follow => {
            assist::toggle();
            if assist::linked() {
                look::change(|c| c.modules.iter_mut().filter(|p| p.module == Kind::Usage).for_each(|p| p.visible = true));
            }
        }
        Flag::Replace => dock::app::send(Act::Replace),
        Flag::WinKey => dock::app::send(Act::WinKey),
        Flag::Bin => dock::app::send(Act::Bin),
        Flag::Tuck => dock::app::send(Act::Hide),
        Flag::Clips => {
            look::change(|c| c.presse_papiers = !c.presse_papiers);
            presse::apply();
        }
        Flag::Level => dock::app::send(Act::Level),
        Flag::Depart => depart::choose(),
        Flag::Auto => sys::set_autostart("SHADE", !sys::autostart("SHADE")),
        Flag::Hidden => prefs(|c| c.caches = !c.caches),
        Flag::Viewer => prefs(|c| c.visionneuse = !c.visionneuse),
        Flag::Player => prefs(|c| c.lecteur = !c.lecteur),
        Flag::Zips => prefs(|c| c.archives = !c.archives),
        Flag::Updates => {
            look::change(|c| c.maj_auto = !c.maj_auto);
            if look::config().maj_auto {
                maj::search(true);
            }
        }
        Flag::Reel => {
            let r = fond::reel();
            if r.dossier.is_empty() {
                forms::reel_folder();
            } else {
                fond::set_reel(|r| r.actif = !r.actif);
            }
        }
        Flag::Mixed => fond::set_reel(|r| r.melange = !r.melange),
        Flag::Each => fond::set_reel(|r| r.par_ecran = !r.par_ecran),
        Flag::SnipKey => {
            look::change(|c| c.captures.touche = !c.captures.touche);
            capture::watch();
        }
        Flag::SnipFix => look::change(|c| c.captures.retouche = !c.captures.retouche),
        Flag::SnipCopy => look::change(|c| {
            c.captures.copier = !c.captures.copier;
            c.captures.enregistrer |= !c.captures.copier;
        }),
        Flag::SnipSave => look::change(|c| c.captures.enregistrer = !c.captures.enregistrer),
        Flag::Preview => prefs(|c| c.apercu = !c.apercu),
        Flag::Actions => prefs(|c| c.actions = !c.actions),
        Flag::Default => {
            if let Err(e) = ops::set_default(!ops::is_default()) {
                sys::alert(&e.message());
            }
        }
    }
}

// [CCO-12]
fn prefs(f: impl FnOnce(&mut FilesConfig)) {
    let Some(p) = sys::config_path().map(|p| p.with_file_name("fichiers.json")) else { return };
    let mut c = FilesConfig::load(&p);
    f(&mut c);
    match c.save(&p) {
        Ok(_) => bus::tell(bus::PREFS),
        Err(e) => sys::alert(&e.to_string()),
    }
}

// [CCO-13]
fn choose(l: List, cmd: Cmd) {
    let at = with(|c| {
        let b = c.spots.iter().find(|s| s.cmd == cmd).map(|s| s.at).unwrap_or_default();
        Place::Below(c.panel.at[0] + (b.x + b.w) as i32, c.panel.at[1] + (b.y + b.h + 4.0 * c.k) as i32)
    })
    .unwrap_or(Place::Cursor);
    let c = look::config();
    match l {
        List::Font | List::Face => {
            let now = if l == List::Font { &c.police } else { &c.interface };
            let own = [("Doto (pixel)", "doto"), ("DM Sans", "dmsans"), ("Source Sans 3", "sourcesans")].map(|(n, v)| (n.to_string(), v.to_string()));
            let mut all: Vec<(String, String)> = own.into();
            if now.contains(['\\', '/']) {
                all.push((police::title(now), now.clone()));
            }
            all.extend(police::families().into_iter().map(|n| (n.clone(), n)));
            let Some(v) = pick(all, |v| v == now, at) else { return };
            if police::find(&v).is_none() {
                return sys::alert(&format!("La police « {v} » ne peut pas être dessinée par SHADE."));
            }
            look::change(|c| *(if l == List::Font { &mut c.police } else { &mut c.interface }) = v);
        }
        List::Style => {
            let all = Style::ALL.map(|s| (s.label().to_string(), s));
            if let Some(s) = pick(all.into(), |s| *s == c.style, at) {
                look::change(|c| c.wear(s));
            }
        }
        List::Back => {
            let all = pages::BACKS.map(|b| (b.0.to_string(), b.1));
            if let Some(b) = pick(all.into(), |b| *b == c.fond, at) {
                look::change(|c| {
                    c.fond = b;
                    c.modules.iter_mut().for_each(|p| p.fond = None);
                });
            }
        }
        List::Variant(k) => {
            let all = k.variants().iter().enumerate().map(|(i, n)| (n.to_string(), i)).collect();
            let now = c.modules.iter().find(|p| p.module == k).map_or(0, |p| p.variante);
            if let Some(i) = pick(all, |i| *i == now, at) {
                look::change(|c| c.modules.iter_mut().filter(|p| p.module == k).for_each(|p| p.variante = i));
            }
        }
        List::View => {
            let now = with(|c| c.state.files.vue).unwrap_or_default();
            if let Some(v) = pick(pages::views().into_iter().map(|(v, n)| (n.to_string(), v)).collect(), |v| *v == now, at) {
                prefs(|c| c.vue = v);
            }
        }
        List::Place => {
            let now = with(|c| c.state.screens.first().map(|s| s.1.position)).flatten().unwrap_or(4);
            if let Some(p) = pick(pages::places().map(|(n, p)| (n.to_string(), p)).into(), |p| *p == now, at) {
                forms::change(None, fond::Change { position: Some(p), ..Default::default() });
            }
        }
        List::Side => {
            let now = with(|c| c.state.dock.cote).unwrap_or_default();
            if let Some(s) = pick(Side::ALL.map(|s| (s.label().to_string(), s)).into(), |s| *s == now, at) {
                dock::app::send(Act::Side(s));
            }
        }
        List::Menu => {
            let now = with(|c| c.state.dock.menu).unwrap_or_default();
            if let Some(s) = pick(MenuSize::ALL.map(|s| (s.label().to_string(), s)).into(), |s| *s == now, at) {
                dock::app::send(Act::Height(s));
            }
        }
        List::Pace => {
            let now = fond::reel().minutes;
            let all = [1u32, 5, 10, 15, 30, 60, 180, 720, 1440].map(|n| (pages::pace(n), n));
            if let Some(n) = pick(all.into(), |n| *n == now, at) {
                fond::set_reel(|r| r.minutes = n);
            }
        }
        List::Every => {
            let all = [1u32, 2, 5, 10, 15, 30, 60].map(|n| (if n == 1 { "Chaque minute".into() } else { format!("Toutes les {n} min") }, n));
            if let Some(n) = pick(all.into(), |n| *n == c.sites.minutes, at) {
                look::change(|c| c.sites.minutes = n);
            }
        }
    }
}

fn go(g: Go) {
    match g {
        Go::City => forms::city(),
        Go::Rss => forms::rss(),
        Go::Stocks => forms::stocks(),
        Go::Sites => forms::sites(),
        Go::Disks => forms::disks(),
        Go::Ai => dock::app::send(Act::EditAi),
        Go::Reset => look::change(|c| c.tidy()),
        Go::Wall(on) => forms::wallpaper(on),
        Go::Reel => forms::reel_folder(),
        Go::NextWall if fond::reel().dossier.is_empty() => forms::reel_folder(),
        Go::NextWall => {
            std::thread::spawn(fond::advance);
        }
        Go::WallColor => {
            let k = with(|c| c.state.screens.first().map(|s| s.1.color)).flatten().unwrap_or(0).to_le_bytes();
            let now = format!("#{:02x}{:02x}{:02x}", k[0], k[1], k[2]);
            let Some(t) = prompt::ask("Couleur de fond", "Couleur au format web, par exemple #17b8a6.", &now, false) else { return };
            match Color::hex(&format!("#{}", t.trim().trim_start_matches('#').to_lowercase())) {
                Some(c) => forms::change(None, fond::Change { color: Some(u32::from_le_bytes([c.r, c.g, c.b, 0])), ..Default::default() }),
                None => sys::alert("Cette couleur n’a pas été comprise : six chiffres ou lettres de 0 à f, par exemple #17b8a6."),
            }
        }
        Go::Snip => capture::start(capture::Mode::Choose),
        Go::SnipFolder => forms::snip_folder(),
        Go::SnipOpen => {
            if let Some(d) = capture::folder() {
                let _ = std::fs::create_dir_all(&d);
                crate::fichiers::win::open(d, false);
            }
        }
        Go::Search => maj::search(true),
        Go::Restart => maj::restart(),
        Go::Trial => session::propose(),
        Go::Journal => trace::path().iter().for_each(|p| sys::open(&p.display().to_string())),
        Go::Folder => {
            if let Some(d) = sys::config_path().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
                crate::fichiers::win::open(d, false);
            }
        }
        Go::Player => {
            defaut::choose();
            bus::tell(bus::PREFS);
        }
        Go::Forget => {
            defaut::withdraw();
            bus::tell(bus::PREFS);
        }
        Go::Task => taches::open(),
        Go::Windows => sys::open("ms-settings:"),
        Go::Page => sys::open("https://github.com/D-Goth/Black-Lab-SHADE"),
    }
}

// [CCO-14]
fn write(k: Knob, v: f32) {
    match k {
        Knob::Hard => look::change(|c| c.verre.durete = v),
        Knob::Blur => look::change(|c| c.verre.flou = v),
        Knob::Radius => look::change(|c| c.verre.arrondi = v),
        Knob::Modules => look::change(|c| c.taille = v),
        Knob::Bar => dock::app::send(Act::Size(v)),
        Knob::Text => prefs(|c| (c.texte, c.hauteur_ligne) = (v, (v / 0.44).round())),
        Knob::Icons => prefs(|c| c.taille_icones = v),
    }
}

impl Center {
    fn new() -> Option<Self> {
        let p = cursor();
        let all = screen::monitors();
        let monitor = all.iter().find(|m| m.contains(p.x, p.y)).or(all.first())?.clone();
        let state = State::read();
        let mut c = Self {
            panel: Panel::new(CLASS, "Centre de commande SHADE", WINDOW_EX_STYLE(0)).ok()?,
            brush: police::brush()?,
            sections: state.page(0),
            glass: state.cfg.verre.clone(),
            state,
            back: None,
            k: monitor.dpi,
            monitor,
            turn: 0,
            ink: Color::WHITE,
            accent: Color::WHITE,
            page: 0,
            scroll: 0.0,
            full: 0.0,
            spots: Vec::new(),
            hot: None,
            focus: None,
            hold: None,
            due: None,
            sent: Instant::now(),
        };
        c.fit(true);
        c.reglass();
        Some(c)
    }

    // [CCO-15]
    fn fit(&mut self, middle: bool) {
        let m = self.monitor.work;
        let w = ((WIDE * self.k) as i32).min(m.right - m.left - 16);
        let h = ((TALL * self.k) as i32).min(m.bottom - m.top - 16);
        let [x, y, ..] = self.panel.at;
        let (x, y) = if middle { ((m.left + m.right - w) / 2, (m.top + m.bottom - h) / 2) } else { (x, y) };
        self.panel.at = [x.clamp(m.left - w / 2, m.right - w / 2), y.clamp(m.top, (m.bottom - 60).max(m.top)), w, h];
    }

    fn reglass(&mut self) {
        let all = screen::monitors();
        self.glass = self.state.cfg.verre.clone();
        self.back = self.glass.actif.then(|| screen::shared(&self.monitor, &all, self.glass.flou)).flatten().map(|b| b.0);
        self.ink = if text_is_dark(&self.glass, self.back.as_deref()) { Color::INK } else { Color::WHITE };
        self.accent = Color::hex(&self.glass.accent).unwrap_or(Color::WHITE);
        self.turn += 1;
    }

    // [CCO-16]
    fn settle(&mut self) {
        let [x, y, w, h] = self.panel.at;
        let all = screen::monitors();
        let Some(m) = all.iter().find(|m| m.contains(x + w / 2, y + h / 2)).or(all.first()) else { return };
        if m.name != self.monitor.name || m.dpi != self.k || m.rect != self.monitor.rect {
            self.monitor = m.clone();
            self.k = m.dpi;
            self.fit(false);
            self.reglass();
        }
        self.draw();
    }

    // [CCO-17]
    fn reread(&mut self) {
        if matches!(self.hold, Some(Hold::Slide(..))) || self.due.is_some() {
            return;
        }
        self.state = State::read();
        let fresh = police::refresh(&mut self.brush);
        if self.state.cfg.verre != self.glass || fresh {
            self.reglass();
        }
        self.sections = self.state.page(self.page);
        self.draw();
    }

    fn asked(&mut self) {
        let n = START.swap(usize::MAX, Ordering::SeqCst);
        if n < PAGES.len() {
            self.turn_to(n);
        }
    }

    fn turn_to(&mut self, n: usize) {
        (self.page, self.scroll, self.focus) = (n, 0.0, None);
        self.sections = self.state.page(n);
        self.draw();
    }

    fn view(&self) -> Box2 {
        let [_, _, w, h] = self.panel.at;
        Box2::new(SIDE * self.k, TOP * self.k, w as f32 - SIDE * self.k, h as f32 - (TOP + 14.0) * self.k)
    }

    fn under(&self, p: (f32, f32)) -> Option<&Spot> {
        let inside = self.view().has(p.0, p.1);
        self.spots.iter().find(|s| (s.fixed || inside) && s.at.has(p.0, p.1))
    }

    fn slide(&mut self, k: Knob, v: f32) {
        if *self.state.knob(k) == v {
            return;
        }
        *self.state.knob(k) = v;
        self.sections = self.state.page(self.page);
        self.due = Some(k);
        if k != Knob::Blur && self.sent.elapsed() > Duration::from_millis(140) {
            self.flush();
        } else {
            unsafe { SetTimer(Some(self.panel.hwnd), 2, if k == Knob::Blur { 350 } else { 150 }, None) };
        }
        self.draw();
    }

    // [CCO-18]
    fn flush(&mut self) {
        let _ = unsafe { KillTimer(Some(self.panel.hwnd), 2) };
        if let Some(k) = self.due.take() {
            write(k, *self.state.knob(k));
            self.sent = Instant::now();
            if matches!(k, Knob::Hard | Knob::Blur | Knob::Radius) {
                self.reglass();
                self.draw();
            }
        }
    }

    // [CCO-19]
    fn down(&mut self, p: (f32, f32)) -> Option<Cmd> {
        self.focus = None;
        let spot = self.under(p).cloned();
        let hold = match spot {
            Some(Spot { cmd: Cmd::Slide(k), at, .. }) => Some(Hold::Slide(k, at)),
            Some(_) => None,
            None if p.0 > self.panel.at[2] as f32 - 16.0 * self.k && self.view().has(p.0, p.1) => Some(Hold::Bar(p.1, self.scroll)),
            None => Some(Hold::Move(cursor(), self.panel.at)),
        };
        self.hold = hold;
        if self.hold.is_some() {
            unsafe { SetCapture(self.panel.hwnd) };
        }
        self.motion(p);
        None
    }

    fn up(&mut self, p: (f32, f32)) -> Option<Cmd> {
        if let Some(h) = self.hold.take() {
            let _ = unsafe { ReleaseCapture() };
            match h {
                Hold::Slide(k, b) => {
                    self.slide(k, k.snap((p.0 - b.x) / b.w));
                    self.flush();
                }
                Hold::Move(..) => self.settle(),
                Hold::Bar(..) => {}
            }
            return None;
        }
        self.under(p).map(|s| s.cmd.clone())
    }

    fn motion(&mut self, p: (f32, f32)) {
        match self.hold {
            Some(Hold::Move(from, at)) => {
                let c = cursor();
                self.panel.at = [at[0] + c.x - from.x, at[1] + c.y - from.y, at[2], at[3]];
                return self.draw();
            }
            Some(Hold::Slide(k, b)) => return self.slide(k, k.snap((p.0 - b.x) / b.w)),
            Some(Hold::Bar(y, s)) => {
                let v = self.view().h;
                self.scroll = s + (p.1 - y) * self.full / v;
                return self.roll(0.0);
            }
            None => {}
        }
        let hot = self.under(p).map(|s| s.cmd.clone());
        if hot != self.hot {
            self.hot = hot;
            self.draw();
        }
    }

    fn roll(&mut self, by: f32) {
        self.scroll = (self.scroll + by * self.k).clamp(0.0, (self.full - self.view().h).max(0.0));
        self.draw();
    }

    // [CCO-20]
    fn key(&mut self, k: VIRTUAL_KEY) -> Option<Cmd> {
        let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        let page = |n: usize| Some(Cmd::Page(n % PAGES.len()));
        match k {
            VK_ESCAPE => return Some(Cmd::Close),
            VK_TAB if ctrl => return page(self.page + if shift { PAGES.len() - 1 } else { 1 }),
            VK_TAB => {
                let all: Vec<Cmd> = self.spots.iter().filter(|s| !s.fixed).map(|s| s.cmd.clone()).collect();
                let n = all.len();
                if n > 0 {
                    let now = self.focus.as_ref().and_then(|f| all.iter().position(|c| c == f));
                    let next = match (now, shift) {
                        (Some(i), false) => (i + 1) % n,
                        (Some(i), true) => (i + n - 1) % n,
                        (None, false) => 0,
                        (None, true) => n - 1,
                    };
                    self.focus = Some(all[next].clone());
                    self.reach();
                }
            }
            VK_SPACE | VK_RETURN => return self.focus.clone().filter(|c| !matches!(c, Cmd::Slide(_))),
            VK_LEFT | VK_RIGHT => {
                if let Some(Cmd::Slide(s)) = self.focus {
                    let (lo, hi, step, _) = s.range();
                    let v = (*self.state.knob(s) + if k == VK_LEFT { -step } else { step }).clamp(lo, hi);
                    self.slide(s, v);
                }
            }
            VK_UP => return page(self.page + PAGES.len() - 1),
            VK_DOWN => return page(self.page + 1),
            VK_PRIOR => self.roll(-300.0),
            VK_NEXT => self.roll(300.0),
            _ => {}
        }
        None
    }

    fn reach(&mut self) {
        let v = self.view();
        if let Some(b) = self.focus.as_ref().and_then(|f| self.spots.iter().find(|s| s.cmd == *f)).map(|s| s.at) {
            let gap = 50.0 * self.k;
            if b.y < v.y + gap {
                self.scroll -= v.y + gap - b.y;
            } else if b.y + b.h > v.y + v.h - gap {
                self.scroll += b.y + b.h - (v.y + v.h - gap);
            }
        }
        self.roll(0.0);
    }

    // [CCO-21]
    fn draw(&mut self) {
        let k = self.k;
        let at = self.panel.at;
        let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: self.turn };
        self.panel.begin(at, (self.glass.arrondi * k).min(28.0 * k), &skin);
        let view = self.view();
        let (ink, accent) = (self.ink, self.accent);
        let shade = Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 1.0 };
        let (f, b) = (&mut self.panel.frame, &mut self.brush);
        let (wide, tall) = (at[2] as f32, at[3] as f32);
        f.fill(Box2::new(0.0, 0.0, wide, tall), shade.alpha(0.3));
        f.fill(Box2::new(0.0, 0.0, SIDE * k, tall), shade.alpha(0.25));
        f.fill(Box2::new(SIDE * k, 0.0, 1.0, tall), ink.alpha(0.1));
        f.text(b, 24.0 * k, 38.0 * k, 17.0 * k, "SHADE", Align::Left, true, ink);
        f.fill(Box2::new(24.0 * k, 46.0 * k, 26.0 * k, 2.0 * k), accent);
        self.spots.clear();
        for (i, (name, icon)) in PAGES.iter().enumerate() {
            let r = Box2::new(12.0 * k, (TOP + i as f32 * 42.0) * k, (SIDE - 24.0) * k, 36.0 * k);
            let (on, cmd) = (i == self.page, Cmd::Page(i));
            if on || self.hot.as_ref() == Some(&cmd) {
                f.round(b, r, 10.0 * k, if on { accent.alpha(0.26) } else { ink.alpha(0.08) });
            }
            f.icon(b, icon, r.x + 12.0 * k, r.y + 9.0 * k, 18.0 * k, if on { accent } else { ink.alpha(0.75) }, false);
            f.text(b, r.x + 42.0 * k, r.y + 23.0 * k, 14.0 * k, name, Align::Left, on, if on { ink } else { ink.alpha(0.8) });
            self.spots.push(Spot { at: r, cmd, fixed: true });
        }
        f.text(b, view.x + 28.0 * k, 41.0 * k, 21.0 * k, PAGES[self.page].0, Align::Left, true, ink);
        for (n, (icon, cmd)) in [(icons::CLOSE, Cmd::Close), (icons::MINUS, Cmd::Shrink)].into_iter().enumerate() {
            let r = Box2::new(wide - (46.0 + n as f32 * 38.0) * k, 16.0 * k, 32.0 * k, 32.0 * k);
            if self.hot.as_ref() == Some(&cmd) {
                f.round(b, r, 10.0 * k, if n == 0 { accent.alpha(0.6) } else { ink.alpha(0.14) });
            }
            f.icon(b, icon, r.x + 8.0 * k, r.y + 8.0 * k, 16.0 * k, ink.alpha(0.85), false);
            self.spots.push(Spot { at: r, cmd, fixed: true });
        }
        f.clip(Some(view));
        let (left, room) = (view.x + 28.0 * k, view.w - 56.0 * k);
        let mut y = view.y - self.scroll;
        let mut see = Pen { f, b, k, ink, accent, shade, hot: &self.hot, focus: &self.focus, spots: &mut self.spots };
        for s in &self.sections {
            see.f.text(see.b, left + 2.0 * k, y + 20.0 * k, 12.5 * k, s.title, Align::Left, true, ink.alpha(0.6));
            y += 30.0 * k;
            let tall = |l: &pages::Line| if l.note.is_empty() { 46.0 } else { 58.0 } * k;
            let full: f32 = s.lines.iter().map(tall).sum();
            see.f.round(see.b, Box2::new(left, y, room, full), 14.0 * k, ink.alpha(0.07));
            for (i, l) in s.lines.iter().enumerate() {
                let r = Box2::new(left, y, room, tall(l));
                if i > 0 {
                    see.f.fill(Box2::new(left + 16.0 * k, y, room - 32.0 * k, 1.0), ink.alpha(0.08));
                }
                see.line(r, l);
                y += r.h;
            }
            y += 18.0 * k;
        }
        self.full = y + self.scroll - view.y;
        if self.full > view.h + 1.0 {
            let (h, held) = ((view.h * view.h / self.full).max(30.0 * k), matches!(self.hold, Some(Hold::Bar(..))));
            let part = self.scroll / (self.full - view.h);
            f.round(b, Box2::new(wide - 11.0 * k, view.y + (view.h - h) * part, 5.0 * k, h), 2.5 * k, ink.alpha(if held { 0.5 } else { 0.25 }));
        }
        f.clip(None);
        self.panel.present();
    }
}

struct Pen<'a> {
    f: &'a mut shade_core::ui::Frame,
    b: &'a mut Brush,
    k: f32,
    ink: Color,
    accent: Color,
    shade: Color,
    hot: &'a Option<Cmd>,
    focus: &'a Option<Cmd>,
    spots: &'a mut Vec<Spot>,
}

impl Pen<'_> {
    fn over(&self, c: &Cmd) -> bool {
        self.hot.as_ref() == Some(c)
    }

    fn halo(&mut self, r: Box2, round: f32, c: &Cmd) {
        if self.focus.as_ref() == Some(c) {
            self.f.round(self.b, r.inset(-3.0 * self.k), round + 3.0 * self.k, self.ink.alpha(0.5));
            self.f.round(self.b, r.inset(-self.k), round + self.k, self.shade.alpha(0.9));
        }
    }

    fn spot(&mut self, at: Box2, cmd: &Cmd) {
        self.spots.push(Spot { at, cmd: cmd.clone(), fixed: false });
    }

    // [CCO-22]
    fn line(&mut self, r: Box2, l: &pages::Line) {
        let (k, ink) = (self.k, self.ink);
        let first = self.spots.len();
        let mut x = r.x + r.w - 16.0 * k;
        let mid = r.y + r.h / 2.0;
        for c in l.ctl.iter().rev() {
            x = self.ctl(x, mid, c) - 10.0 * k;
        }
        self.spots[first..].reverse();
        let room = x - r.x - 20.0 * k;
        let t = self.b.elide(&l.label, 14.0 * k, false, room);
        self.f.text(self.b, r.x + 16.0 * k, if l.note.is_empty() { mid + 5.0 * k } else { mid - 3.0 * k }, 14.0 * k, &t, Align::Left, false, ink);
        if !l.note.is_empty() {
            let t = self.b.elide(&l.note, 12.0 * k, false, room);
            self.f.text(self.b, r.x + 16.0 * k, mid + 15.0 * k, 12.0 * k, &t, Align::Left, false, ink.alpha(0.6));
        }
    }

    // [CCO-23]
    fn ctl(&mut self, right: f32, mid: f32, c: &Ctl) -> f32 {
        let (k, ink, accent) = (self.k, self.ink, self.accent);
        match c {
            Ctl::Switch(on, cmd) => {
                let r = Box2::new(right - 42.0 * k, mid - 12.0 * k, 42.0 * k, 24.0 * k);
                self.halo(r, 12.0 * k, cmd);
                let back = if *on { accent.alpha(if self.over(cmd) { 1.0 } else { 0.85 }) } else { ink.alpha(if self.over(cmd) { 0.3 } else { 0.2 }) };
                self.f.round(self.b, r, 12.0 * k, back);
                let x = if *on { r.x + r.w - 21.0 * k } else { r.x + 3.0 * k };
                let knob = if *on && accent.luminance() > 0.7 { Color::INK } else { Color::WHITE };
                self.f.round(self.b, Box2::new(x, r.y + 3.0 * k, 18.0 * k, 18.0 * k), 9.0 * k, knob);
                self.spot(r, cmd);
                r.x
            }
            Ctl::Slider(v, knob) => {
                let (lo, hi, step, unit) = knob.range();
                let cmd = Cmd::Slide(*knob);
                let t = if step < 1.0 { format!("{v:.1} {unit}").replace('.', ",") } else { format!("{v:.0} {unit}") };
                self.f.text(self.b, right, mid + 4.5 * k, 13.0 * k, &t, Align::Right, false, ink.alpha(0.8));
                let r = Box2::new(right - 296.0 * k, mid - 12.0 * k, 232.0 * k, 24.0 * k);
                let part = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
                self.f.round(self.b, Box2::new(r.x, mid - 2.5 * k, r.w, 5.0 * k), 2.5 * k, ink.alpha(0.2));
                self.f.round(self.b, Box2::new(r.x, mid - 2.5 * k, (r.w * part).max(5.0 * k), 5.0 * k), 2.5 * k, accent);
                let d = if self.over(&cmd) { 20.0 } else { 17.0 } * k;
                let dot = Box2::new(r.x + r.w * part - d / 2.0, mid - d / 2.0, d, d);
                self.halo(dot, d / 2.0, &cmd);
                self.f.round(self.b, dot, d / 2.0, Color::WHITE);
                self.f.round(self.b, dot.inset(4.5 * k), d / 2.0 - 4.5 * k, accent);
                self.spot(r, &cmd);
                r.x
            }
            Ctl::Pick(t, cmd) | Ctl::Push(t, cmd) => {
                let arrow = if matches!(c, Ctl::Pick(..)) { 20.0 * k } else { 0.0 };
                let t = self.b.elide(t, 13.0 * k, false, 220.0 * k);
                let w = self.b.width(&t, 13.0 * k, false) + 26.0 * k + arrow;
                let r = Box2::new(right - w, mid - 15.0 * k, w, 30.0 * k);
                self.halo(r, 9.0 * k, cmd);
                self.f.round(self.b, r, 9.0 * k, ink.alpha(if self.over(cmd) { 0.24 } else { 0.13 }));
                self.f.text(self.b, r.x + 13.0 * k, mid + 4.5 * k, 13.0 * k, &t, Align::Left, false, ink);
                if arrow > 0.0 {
                    self.f.icon(self.b, "M 6 9 L 12 15 L 18 9", r.x + r.w - 26.0 * k, mid - 7.0 * k, 14.0 * k, ink.alpha(0.7), false);
                }
                self.spot(r, cmd);
                r.x
            }
            Ctl::Colors(v, now, own) => {
                let other = Cmd::Other(matches!(v.first(), Some((_, Cmd::Accent(_)))));
                let mut x = right;
                let last = if *own { now.clone() } else { String::new() };
                for (hex, cmd) in std::iter::once((&last, &other)).chain(v.iter().rev().map(|(h, c)| (h, c))) {
                    let r = Box2::new(x - 26.0 * k, mid - 13.0 * k, 26.0 * k, 26.0 * k);
                    let on = !hex.is_empty() && hex.eq_ignore_ascii_case(now);
                    self.halo(r, 13.0 * k, cmd);
                    if on {
                        self.f.round(self.b, r.inset(-2.5 * k), 15.5 * k, ink);
                        self.f.round(self.b, r.inset(-0.5 * k), 13.5 * k, self.shade);
                    }
                    let pad = if self.over(cmd) { 0.5 } else { 2.0 } * k;
                    match Color::hex(hex) {
                        Some(c) => {
                            self.f.round(self.b, r.inset(pad), 13.0 * k - pad, ink.alpha(0.35));
                            self.f.round(self.b, r.inset(pad + k), 12.0 * k - pad, c);
                        }
                        None => self.f.round(self.b, r.inset(pad), 13.0 * k - pad, ink.alpha(0.16)),
                    }
                    if *cmd == other {
                        self.f.icon(self.b, icons::PLUS, r.x + 6.0 * k, r.y + 6.0 * k, 14.0 * k, ink.alpha(0.9), false);
                    }
                    self.spot(r, cmd);
                    x -= 34.0 * k;
                }
                x
            }
        }
    }
}
