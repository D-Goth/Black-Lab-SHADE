use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

use shade_core::archive::{ArchiveError, Meter, Want, free, kind, stem};
use shade_core::config::Glass;
use shade_core::dock::{reorder, slot};
use shade_core::files::{Entry, FilesConfig, Sort, extension, fold, shift, valid_name};
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::net::{self, Spot};
use shade_core::paint::Color;
use shade_core::ui::{Box2, Brush, Edit, Frame};
use shade_core::viewer::viewable;
use shade_core::views::{Step, View};
use shade_win::look::{self, Look};
use shade_win::menu::{self, Place, Row};
use shade_win::screen::Monitor;
use shade_win::{bus, police, prompt, sys};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, w};

use super::annuler;
use super::corbeille;
use super::ops::{self, Job};
use super::outils::{self, Tool};
use super::reseau;
use super::scan::{self, Ask, News, Post, Preview, Volume};
use super::tab::{State, Tab};
use super::thumbs::{self, Thumbs};
use super::view::{Deed, Hit};
use super::work::{self, Task};
use crate::bureau::forms;
use crate::{host, images, lecteur, session};

const CLASS: PCWSTR = w!("ShadeFichiers");

// [FEN-02]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    List,
    Path,
    Filter,
    Rename,
}

// [FEN-03]
enum Then {
    Nothing,
    Drag(Vec<PathBuf>),
    Lift,
    Context(Option<usize>),
    Settings,
    Views,
    Deed(Deed),
    Side(PathBuf),
    Keep,
    Connect,
    Shell(Vec<PathBuf>),
    Quit,
    Send(WPARAM),
    Min,
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some((_, m)) = &self.work {
            m.stop.store(true, Ordering::Relaxed);
        }
    }
}

// [FEN-37]
pub struct Band {
    from: (f32, f32),
    to: (f32, f32),
    kept: HashSet<Box<str>>,
}

// [FEN-50]
pub struct Hold {
    pub path: PathBuf,
    pub from: f32,
    pub to: Option<usize>,
}

// [FEN-56]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum After {
    #[default]
    Stay,
    Enter,
    Clip,
    Start,
    With,
}

// [FEN-04]
pub struct App {
    pub hwnd: HWND,
    pub frame: Frame,
    pub brush: Brush,
    pub k: f32,
    pub glass: Glass,
    blurred: f32,
    pub dark_text: bool,
    pub cfg: FilesConfig,
    pub tabs: Vec<Tab>,
    pub tab: usize,
    pub focus: Focus,
    pub path_edit: Edit,
    pub name_edit: Edit,
    pub hits: Vec<(Box2, Hit)>,
    pub mouse: (f32, f32),
    pub inside: bool,
    pub active: bool,
    pub maxed: bool,
    pub hold: Option<Hold>,
    pub side: f32,
    pub side_room: f32,
    pub places: Vec<(String, &'static str, PathBuf)>,
    pub gone: Vec<corbeille::Item>,
    pub volumes: Vec<Volume>,
    pub cut_paths: HashSet<PathBuf>,
    pub preview: Preview,
    pub bar: Option<f32>,
    pub band: Option<Band>,
    pub thumbs: Thumbs,
    back: Option<(Arc<Backdrop>, Monitor)>,
    base: Vec<u32>,
    based: Option<(i32, i32, i32, i32)>,
    busy: Arc<AtomicBool>,
    post: Post,
    rx: Receiver<News>,
    live: Arc<AtomicU64>,
    count: u64,
    watch: Sender<PathBuf>,
    peek: (Sender<Ask>, Arc<AtomicU64>),
    peeked: Option<PathBuf>,
    press: Option<(f32, f32, usize, bool)>,
    typed: (String, Instant),
    sorted: Instant,
    moved: Instant,
    config: Option<PathBuf>,
    named: String,
    pub work: Option<(String, Arc<Meter>)>,
    after: After,
    live2: Arc<AtomicU64>,
    watch2: Sender<PathBuf>,
    gone2: Vec<corbeille::Item>,
    quiet: bool,
    pub cutting: bool,
    pub carry: Option<usize>,
    pub said: Option<String>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

static LAST: AtomicIsize = AtomicIsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
static ENTER: AtomicBool = AtomicBool::new(false);

pub fn count() -> usize {
    COUNT.load(Ordering::Relaxed)
}

// [FEN-05]
pub fn open(p: PathBuf, new: bool) {
    let h = LAST.load(Ordering::Relaxed);
    if !new && h != 0 && count() > 0 {
        let b = Box::into_raw(Box::new(p.clone()));
        if bus::post(h, bus::VISIT, 0, b as isize) {
            return;
        }
        drop(unsafe { Box::from_raw(b) });
    }
    COUNT.fetch_add(1, Ordering::Relaxed);
    std::thread::spawn(move || {
        if let Err(e) = run(p) {
            sys::alert(&format!("L’explorateur n’a pas pu démarrer.\n\n{e}"));
        }
        COUNT.fetch_sub(1, Ordering::Relaxed);
        host::ended();
    });
}

// [FEN-72]
pub fn enter(p: &Path) -> bool {
    let c = sys::config_path().map(|c| FilesConfig::load(&c.with_file_name("fichiers.json"))).unwrap_or_default();
    if c.archives {
        ENTER.store(true, Ordering::Relaxed);
        open(p.to_path_buf(), true);
    }
    c.archives
}

pub fn close_all() {
    unsafe extern "system" fn each(h: HWND, _: LPARAM) -> BOOL {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if pid == std::process::id() && crate::dock::taskbar::class(h) == "ShadeFichiers" {
            bus::post(h.0 as isize, WM_CLOSE, 0, 0);
        }
        true.into()
    }
    let _ = unsafe { EnumWindows(Some(each), LPARAM(0)) };
}

// [FEN-06]
fn run(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let shift = count() > 1 && IsWindow(Some(HWND(LAST.load(Ordering::Relaxed) as *mut _))).as_bool();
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
        let config = sys::config_path().map(|p| p.with_file_name("fichiers.json"));
        let cfg = config.as_deref().map(FilesConfig::load).unwrap_or_default();
        let [x, y, w, h] = cfg.fenetre.unwrap_or([CW_USEDEFAULT, CW_USEDEFAULT, 0, 0]);
        let style = WS_OVERLAPPEDWINDOW;
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, w!("SHADE Fichiers"), style, x, y, w, h, None, None, Some(inst.into()), None)?;
        let k = GetDpiForWindow(hwnd).max(48) as f32 / 96.0;
        let seen = cfg.fenetre.is_some_and(|_| !MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL).is_invalid());
        if !seen {
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY), &mut i);
            let (aw, ah) = (i.rcWork.right - i.rcWork.left, i.rcWork.bottom - i.rcWork.top);
            let (w, h) = (((1180.0 * k) as i32).min(aw), ((740.0 * k) as i32).min(ah));
            let _ = SetWindowPos(hwnd, None, i.rcWork.left + (aw - w) / 2, i.rcWork.top + (ah - h) / 2, w, h, SWP_NOZORDER);
        }
        clear(hwnd);
        DragAcceptFiles(hwnd, true);
        let big = cfg.agrandie;
        let app = App::new(hwnd, k, cfg, config, path)?;
        APP.with(|a| *a.borrow_mut() = Some(app));
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER);
        bus::join(hwnd);
        with(App::resize);
        if shift && !big {
            let mut r = RECT::default();
            let _ = GetWindowRect(hwnd, &mut r);
            let d = (28.0 * k) as i32;
            let _ = SetWindowPos(hwnd, None, r.left + d, r.top + d, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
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

// [FEN-43]
pub fn clear(hwnd: HWND) {
    unsafe {
        let (square, none) = (DWMWCP_DONOTROUND, DWMWA_COLOR_NONE);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const square).cast(), 4);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, (&raw const none).cast(), 4);
        let nothing = CreateRectRgn(0, 0, -1, -1);
        let b = DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: true.into(), hRgnBlur: nothing, ..Default::default() };
        let _ = DwmEnableBlurBehindWindow(hwnd, &b);
        let _ = DeleteObject(nothing.into());
    }
}

// [FEN-07]
fn places() -> Vec<(String, &'static str, PathBuf)> {
    [
        ("Bureau", icons::DESKTOP, FOLDERID_Desktop),
        ("Téléchargements", icons::DOWNLOAD, FOLDERID_Downloads),
        ("Documents", icons::FILE_TEXT, FOLDERID_Documents),
        ("Images", icons::IMAGE, FOLDERID_Pictures),
        ("Musique", icons::MUSIC, FOLDERID_Music),
        ("Vidéos", icons::FILM, FOLDERID_Videos),
    ]
    .into_iter()
    .filter_map(|(n, d, id)| ops::known(&id).map(|p| (n.to_string(), d, p)))
    .chain([("Corbeille".to_string(), icons::TRASH, PathBuf::from(net::BIN))])
    .collect()
}

impl App {
    fn new(hwnd: HWND, k: f32, cfg: FilesConfig, config: Option<PathBuf>, path: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let (post, rx) = Post::new(hwnd);
        let glass = look::config().verre;
        let watch2 = scan::watch(post.clone());
        let mut a = Self {
            hwnd,
            frame: Frame::new(1, 1),
            brush: police::brush().ok_or("police introuvable")?,
            k,
            dark_text: text_is_dark(&glass, None),
            blurred: glass.flou,
            glass,
            cfg,
            tabs: Vec::new(),
            tab: 0,
            focus: Focus::List,
            path_edit: Edit::default(),
            name_edit: Edit::default(),
            hits: Vec::new(),
            mouse: (0.0, 0.0),
            inside: false,
            active: true,
            maxed: false,
            hold: None,
            side: 0.0,
            side_room: 0.0,
            places: places(),
            gone: Vec::new(),
            volumes: Vec::new(),
            cut_paths: HashSet::new(),
            preview: Preview::default(),
            bar: None,
            band: None,
            thumbs: Thumbs::new(&post),
            back: None,
            base: Vec::new(),
            based: None,
            busy: Arc::default(),
            watch: scan::watch(post.clone()),
            peek: scan::preview(post.clone()),
            peeked: None,
            post,
            rx,
            live: Arc::default(),
            count: 0,
            press: None,
            typed: (String::new(), Instant::now()),
            sorted: Instant::now(),
            moved: Instant::now(),
            config,
            named: String::new(),
            work: None,
            after: After::Stay,
            live2: Arc::default(),
            watch2,
            gone2: Vec::new(),
            quiet: false,
            cutting: false,
            carry: None,
            said: None,
        };
        scan::volumes(a.post.clone());
        if ENTER.swap(false, Ordering::Relaxed) {
            a.open_tab(path)
        } else {
            a.land(path)
        }
        if a.cfg.double {
            a.split();
        }
        a.reglass();
        Ok(a)
    }

    pub fn dirty(&self) {
        let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
    }

    fn save(&self) {
        if let Some(p) = &self.config
            && let Err(e) = self.cfg.save(p)
        {
            sys::alert(&e.to_string());
        }
    }

    // [FEN-08]
    fn reglass(&mut self) {
        if self.glass.actif {
            let mut r = RECT::default();
            let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
            let blur = self.glass.flou;
            if scan::glass(self.post.clone(), blur, ((r.left + r.right) / 2, (r.top + r.bottom) / 2), self.busy.clone()) {
                self.blurred = blur;
            }
        }
    }

    // [FEN-41]
    fn relook(&mut self) {
        self.recall();
        self.dirty();
        police::refresh(&mut self.brush);
        self.glass = look::config().verre;
        self.dark_text = text_is_dark(&self.glass, self.back.as_ref().map(|b| &*b.0));
        self.based = None;
        if !self.glass.actif {
            self.back = None;
        }
        self.reglass();
        self.dirty();
    }

    // [FEN-09]
    pub fn backdrop(&mut self) {
        let mut p = POINT::default();
        let _ = unsafe { ClientToScreen(self.hwnd, &mut p) };
        let key = (p.x, p.y, self.frame.w, self.frame.h);
        if self.based != Some(key) {
            let tint = Color::hex(&self.glass.teinte).unwrap_or(Color::INK);
            match &self.back {
                Some((b, m)) if self.glass.actif => b.cover(&mut self.frame, (p.x - m.rect.left, p.y - m.rect.top), tint, self.glass.durete / 100.0),
                _ => self.frame.px.fill(0xFF00_0000 | (tint.r as u32) << 16 | (tint.g as u32) << 8 | tint.b as u32),
            }
            self.base.clone_from(&self.frame.px);
            self.based = Some(key);
        } else {
            self.frame.px.copy_from_slice(&self.base);
        }
    }

    // [FEN-10]
    fn resize(&mut self) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        self.maxed = unsafe { IsZoomed(self.hwnd) }.as_bool();
        if r.right > 0 && (r.right != self.frame.w || r.bottom != self.frame.h) {
            self.frame = Frame::new(r.right, r.bottom);
            self.clamp();
            self.across(Self::clamp);
        }
        self.dirty();
    }

    fn limit(&self) -> f32 {
        (self.plan().height() - self.list_box().h).max(0.0)
    }

    fn clamp(&mut self) {
        let m = self.limit();
        let t = &mut self.tabs[self.tab];
        t.aim = t.aim.clamp(0.0, m);
        t.scroll = t.scroll.clamp(0.0, m);
    }

    // [FEN-57]
    fn flip(&mut self) -> bool {
        if !self.tabs[self.tab].flip() {
            return false;
        }
        std::mem::swap(&mut self.live, &mut self.live2);
        std::mem::swap(&mut self.watch, &mut self.watch2);
        std::mem::swap(&mut self.gone, &mut self.gone2);
        true
    }

    // [FEN-58]
    pub fn across(&mut self, f: impl FnOnce(&mut Self)) {
        if self.flip() {
            let (focus, quiet) = (std::mem::replace(&mut self.focus, Focus::List), std::mem::replace(&mut self.quiet, true));
            f(self);
            (self.focus, self.quiet) = (focus, quiet);
            self.flip();
        }
    }

    pub fn double(&self) -> bool {
        self.tabs[self.tab].twin.is_some()
    }

    fn other(&self) -> Option<PathBuf> {
        self.tabs[self.tab].twin.as_ref().map(|t| t.path.clone())
    }

    // [FEN-59]
    fn switch(&mut self) {
        self.leave_edit();
        if self.flip() {
            (self.press, self.band, self.bar, self.peeked) = (None, None, None, None);
            self.focus = Focus::List;
            self.after();
        }
    }

    // [FEN-60]
    fn aim(&mut self) -> bool {
        let Some(right) = self.tabs[self.tab].twin.as_ref().map(|t| t.right) else { return false };
        let on = self.far_box(right).has(self.mouse.0, self.mouse.1);
        if on {
            self.switch();
            self.draw();
        }
        on
    }

    // [FEN-61]
    fn split(&mut self) {
        let on = !self.double();
        let path = self.tabs[self.tab].path.clone();
        if on {
            let mut t = Tab::new(PathBuf::new());
            t.right = true;
            self.tabs[self.tab].right = false;
            self.tabs[self.tab].twin = Some(Box::new(t));
            self.across(|a| a.go(path, false));
        } else {
            self.unsplit();
        }
        if self.cfg.double != on {
            self.cfg.double = on;
            self.save();
        }
        self.after();
    }

    fn unsplit(&mut self) {
        let t = &mut self.tabs[self.tab];
        (t.twin, t.right) = (None, false);
        self.live2.store(0, Ordering::Relaxed);
    }

    // [FEN-62]
    fn send(&mut self, mv: bool) {
        let Some(to) = self.other().filter(|p| !scan::flat(p)) else { return };
        if let Some((zip, picks)) = self.tabs[self.tab].picks() {
            return self.pull(zip, picks, to, After::Stay);
        }
        let t = &self.tabs[self.tab];
        let v = t.chosen();
        if v.is_empty() || t.flat() || mv && t.path == to {
            return;
        }
        ops::run(self.hwnd, if mv { Job::Move(v, to) } else { Job::Copy(v, to) });
    }

    // [FEN-63]
    fn pull(&mut self, zip: PathBuf, picks: Vec<Vec<String>>, to: PathBuf, then: After) {
        if self.work(Task::Pull(zip, picks, to)) {
            self.after = then;
        }
    }

    // [FEN-64]
    fn beside_zip(&mut self) {
        let t = &self.tabs[self.tab];
        let (Some((zip, picks)), all) = (t.picks(), t.picked.is_empty()) else { return };
        let dir = zip.parent().map(Path::to_path_buf).unwrap_or_default();
        let to = if all { free(&dir, stem(&zip.file_name().unwrap_or_default().to_string_lossy())) } else { dir };
        self.pull(zip, picks, to, After::Stay);
    }

    // [FEN-65]
    fn over(&mut self) -> Option<PathBuf> {
        if !self.aim() {
            return self.hit().and_then(|h| if let Hit::Go(p) = h.1 { Some(p) } else { None });
        }
        let row = self.hit().and_then(|h| if let Hit::Row(i) = h.1 { Some(i) } else { None });
        let t = &self.tabs[self.tab];
        let to = row.and_then(|i| t.at(i)).filter(|e| e.dir).map_or(t.path.clone(), |e| t.full(e));
        self.switch();
        Some(to)
    }

    // [FEN-11]
    fn paint(&mut self) {
        fn ease(t: &mut Tab) -> bool {
            let gap = t.aim - t.scroll;
            let moving = gap.abs() > 0.4;
            t.scroll = if moving { t.scroll + gap * 0.28 } else { t.aim };
            moving
        }
        let t = &mut self.tabs[self.tab];
        let moving = ease(t) | t.twin.as_mut().is_some_and(|t| ease(t));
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
            let (w, h) = (self.frame.w, self.frame.h);
            SetDIBitsToDevice(dc, 0, 0, w as u32, h as u32, 0, 0, 0, h as u32, self.frame.px.as_ptr().cast(), &i, DIB_RGB_COLORS);
            let _ = EndPaint(self.hwnd, &ps);
            if moving {
                let _ = DwmFlush();
                self.dirty();
            }
        }
    }

    // [FEN-66]
    fn land(&mut self, p: PathBuf) {
        if p.to_string_lossy().starts_with(net::ROOT) || !p.is_file() {
            return self.open_tab(p);
        }
        self.open_tab(p.parent().map(Path::to_path_buf).unwrap_or_default());
        self.tabs[self.tab].wanted = p.file_name().map(|n| n.to_string_lossy().into_owned());
    }

    fn enters(&self, p: &Path) -> bool {
        self.cfg.archives && kind(&p.to_string_lossy()).is_some()
    }

    // [FEN-12]
    fn open_tab(&mut self, p: PathBuf) {
        let at = if self.tabs.is_empty() { 0 } else { self.tab + 1 };
        self.tabs.insert(at, Tab::new(PathBuf::new()));
        self.tab = at;
        self.go(p, false);
    }

    fn show_tab(&mut self, i: usize) {
        self.tab = i.min(self.tabs.len() - 1);
        self.focus = Focus::List;
        self.live2.store(0, Ordering::Relaxed);
        self.reload();
        self.across(Self::reload);
    }

    fn close_tab(&mut self, i: usize) -> Then {
        if self.tabs.len() == 1 {
            return Then::Quit;
        }
        self.tabs.remove(i);
        let n = if self.tab > i || self.tab == self.tabs.len() { self.tab - 1 } else { self.tab };
        self.show_tab(n);
        Then::Nothing
    }

    // [FEN-13]
    fn go(&mut self, p: PathBuf, keep: bool) {
        let (dir, want) = if !p.as_os_str().is_empty() && !p.to_string_lossy().starts_with(net::ROOT) && p.is_file() && !self.enters(&p) {
            (p.parent().map(Path::to_path_buf).unwrap_or_default(), p.file_name().map(|n| n.to_string_lossy().into_owned()))
        } else {
            (p, None)
        };
        let t = &mut self.tabs[self.tab];
        let old = std::mem::replace(&mut t.path, dir);
        if keep && (old != t.path || t.search.is_some()) {
            let from = old.to_string_lossy();
            t.wanted = match net::parent(&from) {
                Some(up) if up == t.path.to_string_lossy() => Some(net::last(&from).to_string()),
                _ => old.strip_prefix(&t.path).ok().and_then(|r| r.components().next()).map(|c| c.as_os_str().to_string_lossy().into_owned()),
            };
            drop(from);
            t.back.push(old);
            t.next.clear();
        }
        if want.is_some() {
            t.wanted = want;
        }
        t.search = None;
        t.filter = Edit::default();
        self.focus = Focus::List;
        self.load();
    }

    // [FEN-14]
    fn load(&mut self) {
        let w = self.tabs[self.tab].wanted.take();
        self.tabs[self.tab].clear();
        self.tabs[self.tab].wanted = w;
        self.ask();
    }

    // [FEN-15]
    fn reload(&mut self) {
        if self.tabs[self.tab].search.is_none() {
            self.tabs[self.tab].fresh = Some(Vec::new());
            self.ask();
        }
        self.dirty();
    }

    fn ask(&mut self) {
        self.count += 1;
        let id = self.count;
        self.live.store(id, Ordering::Relaxed);
        let t = &mut self.tabs[self.tab];
        t.id = id;
        t.zip = work::inside(&t.path);
        let p = t.path.clone();
        let _ = self.watch.send(p.clone());
        if p.as_os_str().is_empty() {
            t.fresh = None;
            self.home();
        } else {
            let mut known = self.cfg.machines.clone();
            let near = self.volumes.iter().filter_map(|v| v.label.rsplit_once('(')).map(|(_, h)| h.trim_end_matches(')').to_string());
            let fav = self.cfg.favoris.iter().filter_map(|f| net::host(f)).map(String::from);
            known.extend(fav.chain(near.filter(|h| self.volumes.iter().any(|v| v.kind == 4 && v.label.ends_with(&format!("({h})"))))));
            scan::list(self.post.clone(), id, self.live.clone(), p, known);
        }
        self.dirty();
    }

    fn home(&mut self) {
        let t = &mut self.tabs[self.tab];
        t.all = self.volumes.iter().map(|v| Entry::new(&v.root, v.free, 0, true, false, false)).collect();
        t.state = State::Ready;
        t.arrange(Sort::Nom, false, true);
        self.after();
    }

    fn arrange(&mut self) {
        let h = self.cfg.caches;
        let (s, d) = self.sorting();
        self.tabs[self.tab].arrange(s, d, h);
        self.sorted = Instant::now();
        self.after();
    }

    // [FEN-73]
    pub fn sorting(&self) -> (Sort, bool) {
        self.cfg.sort_of(&self.tabs[self.tab].path)
    }

    fn sort_by(&mut self, s: Sort, down: bool) {
        let p = self.tabs[self.tab].path.clone();
        self.cfg.set_sort(&p, s, down);
        self.save();
        self.arrange_all();
    }

    fn arrange_all(&mut self) {
        self.arrange();
        self.across(Self::arrange);
    }

    fn after(&mut self) {
        if self.quiet {
            self.clamp();
            return self.dirty();
        }
        let t = self.tabs[self.tab].label();
        if t != self.named {
            let _ = unsafe { SetWindowTextW(self.hwnd, &HSTRING::from(&t)) };
            self.named = t;
        }
        self.clamp();
        self.peek();
        self.dirty();
    }

    // [FEN-16]
    fn news(&mut self) {
        let mut sort = [false; 2];
        while let Ok(n) = self.rx.try_recv() {
            let far = match &n {
                News::Batch(id, _) | News::Gone(id, _) | News::Done(id, _) => self.tabs[self.tab].twin.as_ref().is_some_and(|t| t.id == *id),
                _ => false,
            };
            if far {
                self.across(|a| sort[1] |= a.receive(n));
            } else {
                sort[0] |= self.receive(n);
            }
        }
        if sort[0] {
            self.arrange();
        }
        if sort[1] {
            self.across(Self::arrange);
        }
    }

    // [FEN-67]
    fn receive(&mut self, n: News) -> bool {
        let mut sort = false;
        match n {
            News::Batch(id, mut v) => {
                if let Some(t) = self.tabs.get_mut(self.tab).filter(|t| t.id == id) {
                    match &mut t.fresh {
                        Some(f) => f.append(&mut v),
                        None => {
                            t.all.append(&mut v);
                            sort |= t.all.len() < 4000 || self.sorted.elapsed().as_millis() > 250;
                        }
                    }
                }
            }
            News::Gone(id, v) => {
                if self.tabs[self.tab].id == id {
                    self.gone = v;
                }
            }
            News::Done(id, r) => {
                if let Some(t) = self.tabs.get_mut(self.tab).filter(|t| t.id == id) {
                    if let Some(f) = t.fresh.take() {
                        t.replace(f);
                    }
                    let ok = r.is_ok();
                    t.state = match r {
                        Ok(()) => State::Ready,
                        Err((e, locked)) => {
                            t.replace(Vec::new());
                            State::Failed(e, locked)
                        }
                    };
                    let p = t.path.to_string_lossy().into_owned();
                    if let Some(h) = net::host(&p).filter(|_| ok && t.search.is_none()) {
                        self.meet(h);
                    }
                    sort = true;
                }
            }
            News::Changed(p) => {
                if self.tabs[self.tab].path == p && self.focus != Focus::Rename {
                    self.peeked = None;
                    self.reload();
                }
                if self.other().is_some_and(|o| o == p) {
                    self.across(Self::reload);
                }
            }
            News::Volumes(v) => {
                let new = v.len() != self.volumes.len();
                self.volumes = v;
                let show = |a: &mut Self| {
                    if a.tabs[a.tab].path.as_os_str().is_empty() && (new || a.tabs[a.tab].all.is_empty()) {
                        a.home();
                    }
                };
                show(self);
                self.across(show);
                self.dirty();
            }
            News::Preview(id, p) => {
                if id == self.peek.1.load(Ordering::Relaxed) {
                    self.preview = p;
                    self.dirty();
                }
            }
            News::Worked(r) => self.worked(r),
            News::Thumb(k, p) => {
                self.thumbs.receive(k, p);
                self.dirty();
            }
            News::Glass(b) => {
                self.back = *b;
                self.dark_text = text_is_dark(&self.glass, self.back.as_ref().map(|b| &*b.0));
                self.based = None;
                self.dirty();
                if self.blurred != self.glass.flou {
                    self.reglass();
                }
            }
        }
        sort
    }

    // [FEN-17]
    fn peek(&mut self) {
        if !self.cfg.apercu {
            return;
        }
        let t = &self.tabs[self.tab];
        let cur = t.current().filter(|e| t.picked.len() == 1 && t.picked.contains(&e.name));
        let want = cur.map(|e| t.full(e)).filter(|_| !t.flat());
        if want == self.peeked {
            return;
        }
        let id = self.peek.1.fetch_add(1, Ordering::Relaxed) + 1;
        if let (Some(p), Some(e)) = (&want, cur) {
            let _ = self.peek.0.send((id, p.clone(), e.dir, (262.0 * self.k) as u32));
        }
        self.peeked = want;
    }

    fn reveal(&mut self) {
        let h = self.list_box().h;
        let c = self.plan().cell(self.tabs[self.tab].focus);
        let (y, rh) = (c.y, c.h);
        let t = &mut self.tabs[self.tab];
        if y < t.aim {
            t.aim = y;
        } else if y + rh > t.aim + h {
            t.aim = y + rh - h;
        }
        self.after();
    }

    // [FEN-18]
    fn open(&mut self, new_tab: bool) {
        if self.bin() {
            return corbeille::restore(self.thrown(), true);
        }
        let t = &self.tabs[self.tab];
        let v: Vec<(PathBuf, bool)> = t.view.iter().map(|i| &t.all[*i as usize]).filter(|e| t.picked.contains(&e.name)).map(|e| (t.full(e), e.dir)).collect();
        let many = v.len() > 1 || new_tab;
        for (p, dir) in v.into_iter().take(20) {
            let p = if dir {
                Some(p)
            } else if self.tabs[self.tab].zip.is_some() {
                self.lend(After::Start);
                return;
            } else if extension(&p.to_string_lossy()).eq_ignore_ascii_case("lnk") {
                self.follow(&p)
            } else {
                self.start(&p)
            };
            match p {
                Some(p) if many => {
                    let at = self.tab;
                    self.open_tab(p);
                    self.show_tab(at);
                }
                Some(p) => self.go(p, true),
                None => {}
            }
        }
    }

    // [FEN-68]
    fn lend(&mut self, then: After) {
        if let Some((zip, picks)) = self.tabs[self.tab].picks() {
            self.pull(zip, picks, work::scratch(), then);
        }
    }

    fn start(&mut self, p: &Path) -> Option<PathBuf> {
        if self.enters(p) {
            return Some(p.to_path_buf());
        }
        if session::alone() && work::archives(&[p.to_path_buf()]) {
            if self.work(Task::Folder(vec![p.to_path_buf()])) {
                self.after = After::Enter;
            }
            return None;
        }
        if self.cfg.visionneuse && images::accepts(p) && !thumbs::online_only(p) {
            let t = &self.tabs[self.tab];
            let near = t.view.iter().map(|i| &t.all[*i as usize]).filter(|e| !e.dir && viewable(&e.name)).map(|e| t.full(e));
            let all = if work::lent(p) { Vec::new() } else { near.collect() };
            images::open(p.to_path_buf(), all);
            return None;
        }
        if self.cfg.lecteur && !thumbs::online_only(p) && lecteur::accepts(p) {
            lecteur::open(p);
            return None;
        }
        ops::launch(self.hwnd, p, PCWSTR::null(), None, None);
        None
    }

    fn follow(&mut self, p: &Path) -> Option<PathBuf> {
        ops::target(p).filter(|t| t.is_dir()).or_else(|| self.start(p))
    }

    fn back(&mut self, forward: bool) {
        let t = &mut self.tabs[self.tab];
        let Some(p) = (if forward { t.next.pop() } else { t.back.pop() }) else { return };
        let old = t.path.clone();
        t.wanted = old.strip_prefix(&p).ok().and_then(|r| r.components().next()).map(|c| c.as_os_str().to_string_lossy().into_owned());
        if forward {
            t.back.push(old)
        } else {
            t.next.push(old)
        }
        t.path = p;
        t.search = None;
        t.filter = Edit::default();
        self.focus = Focus::List;
        self.load();
    }

    fn up(&mut self) {
        if let Some(p) = self.tabs[self.tab].parent() {
            self.go(p, true);
        }
    }

    // [FEN-19]
    fn search(&mut self) {
        let t = &mut self.tabs[self.tab];
        let q = t.filter.text();
        if q.trim().is_empty() || t.flat() && t.zip.is_none() {
            return;
        }
        t.clear();
        t.search = Some(q.trim().to_string());
        self.count += 1;
        t.id = self.count;
        self.live.store(self.count, Ordering::Relaxed);
        scan::search(self.post.clone(), self.count, self.live.clone(), t.path.clone(), q);
        self.focus = Focus::List;
        self.dirty();
    }

    fn unfilter(&mut self) {
        let t = &mut self.tabs[self.tab];
        t.filter = Edit::default();
        self.focus = Focus::List;
        if t.search.take().is_some() { self.load() } else { self.arrange() }
    }

    // [FEN-20]
    fn rename(&mut self) {
        let t = &self.tabs[self.tab];
        let Some(e) = t.current().filter(|_| !t.flat()) else { return };
        let name = e.name.rsplit('\\').next().unwrap_or(&e.name).to_string();
        let mut ed = Edit::new(&name);
        let x = if e.dir { 0 } else { extension(&name).chars().count() };
        ed.jump(0, false);
        ed.jump(name.chars().count() - if x > 0 { x + 1 } else { 0 }, true);
        self.name_edit = ed;
        self.focus = Focus::Rename;
        self.reveal();
    }

    fn renamed(&mut self) {
        self.focus = Focus::List;
        let new = self.name_edit.text().trim().to_string();
        let t = &mut self.tabs[self.tab];
        let Some(p) = t.current().map(|e| t.full(e)) else { return };
        if p.file_name().is_some_and(|n| n.to_string_lossy() == new) {
            return;
        }
        if let Err(m) = valid_name(&new) {
            self.focus = Focus::Rename;
            return sys::alert(m);
        }
        t.wanted = Some(new.clone());
        ops::run(self.hwnd, Job::Rename(p, new));
    }

    // [FEN-21]
    fn create(&mut self, dir: bool) {
        let t = &mut self.tabs[self.tab];
        if t.flat() || t.search.is_some() {
            return;
        }
        let (stem, ext) = if dir { ("Nouveau dossier", "") } else { ("Nouveau fichier", ".txt") };
        for i in 1..1000 {
            let n = if i == 1 { format!("{stem}{ext}") } else { format!("{stem} ({i}){ext}") };
            let p = t.path.join(&n);
            let r = if dir { std::fs::create_dir(&p) } else { std::fs::File::create_new(&p).map(|_| ()) };
            match r {
                Ok(()) => {
                    annuler::made(format!("Création de « {n} »"), std::slice::from_ref(&p));
                    t.filter = Edit::default();
                    t.all.push(Entry::new(&n, 0, 0, dir, false, false));
                    t.wanted = Some(n);
                    self.arrange();
                    return self.rename();
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return sys::alert(&format!("Création impossible : {e}")),
            }
        }
    }

    fn copy(&mut self, cut: bool) {
        if self.tabs[self.tab].zip.is_some() && !self.tabs[self.tab].picked.is_empty() && !cut {
            return self.lend(After::Clip);
        }
        let v = self.tabs[self.tab].chosen();
        if !v.is_empty() && !self.tabs[self.tab].flat() && ops::copy(self.hwnd, &v, cut).is_ok() {
            self.cut_paths = if cut { v.into_iter().collect() } else { HashSet::new() };
            self.dirty();
        }
    }

    fn paste(&mut self) {
        let p = self.tabs[self.tab].path.clone();
        if !scan::flat(&p) {
            self.cut_paths.clear();
            ops::paste(self.hwnd, &p);
        }
    }

    fn remove(&mut self, forever: bool) {
        if self.bin() {
            return corbeille::erase(self.thrown());
        }
        let v = self.tabs[self.tab].chosen();
        if !v.is_empty() && !self.tabs[self.tab].flat() {
            ops::run(self.hwnd, if forever { Job::Erase(v) } else { Job::Trash(v) });
        }
    }

    fn terminal(&self) {
        let p = &self.tabs[self.tab].path;
        if !scan::flat(p) {
            ops::launch(self.hwnd, Path::new("cmd.exe"), PCWSTR::null(), None, Some(p));
        }
    }

    // [FEN-22]
    fn typed_path(&mut self) {
        let t = self.path_edit.text();
        let t = net::typed(&t);
        self.focus = Focus::List;
        let mut full = String::new();
        let mut rest = t.as_str();
        while let Some(a) = rest.find('%') {
            let Some(b) = rest[a + 1..].find('%') else { break };
            full += &rest[..a];
            full += &std::env::var(&rest[a + 1..a + 1 + b]).unwrap_or_default();
            rest = &rest[a + b + 2..];
        }
        full += rest;
        if full.ends_with(':') {
            full.push('\\');
        }
        let p = PathBuf::from(&full);
        if full.is_empty() || full.eq_ignore_ascii_case("ce pc") {
            self.go(PathBuf::new(), true);
        } else if p.is_absolute() || full.starts_with("\\\\") {
            self.go(p, true);
        } else {
            let p = self.tabs[self.tab].path.join(p);
            self.go(p, true);
        }
    }

    // [FEN-23]
    fn hit(&self) -> Option<(Box2, Hit)> {
        self.hits.iter().rev().find(|(r, _)| r.has(self.mouse.0, self.mouse.1)).cloned()
    }

    fn leave_edit(&mut self) {
        match self.focus {
            Focus::Rename => self.renamed(),
            Focus::Path | Focus::Filter => self.focus = Focus::List,
            Focus::List => {}
        }
    }

    // [FEN-24]
    fn press(&mut self, double: bool) -> Then {
        let Some((r, h)) = self.hit() else { return Then::Nothing };
        if h != Hit::Field && !(h == Hit::Filter && self.focus == Focus::Filter) {
            self.leave_edit();
        }
        self.dirty();
        let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
        match h {
            Hit::Tab(i) if i != self.tab => self.show_tab(i),
            Hit::TabClose(i) => return self.close_tab(i),
            Hit::NewTab => self.open_tab(PathBuf::new()),
            Hit::Twin => self.split(),
            Hit::Shut => {
                self.flip();
                self.split();
            }
            Hit::Cut if double => {
                self.cfg.partage = 0.5;
                self.save();
            }
            Hit::Cut => self.cutting = true,
            Hit::Back => self.back(false),
            Hit::Next => self.back(true),
            Hit::Up => self.up(),
            Hit::Refresh => self.reload(),
            Hit::Go(p) if ctrl => self.open_tab(p),
            Hit::Go(p) if self.beside() && self.cfg.favoris.contains(&p.display().to_string()) => {
                self.hold = Some(Hold { path: p, from: self.mouse.1, to: None });
            }
            Hit::Go(p) => self.go(p, true),
            Hit::PathBox => self.edit_path(),
            Hit::Login => self.login(),
            Hit::Filter => {
                self.focus = Focus::Filter;
                self.tabs[self.tab].filter.all();
            }
            Hit::FilterClear => self.unfilter(),
            Hit::Column(s) => {
                let (by, down) = self.sorting();
                self.sort_by(s, if by == s { !down } else { s.downward() });
            }
            Hit::Row(_) if double => self.open(false),
            Hit::Row(i) => {
                let t = &mut self.tabs[self.tab];
                let on = t.at(i).is_some_and(|e| t.picked.contains(&e.name));
                if !on || ctrl || shift {
                    t.pick(i, ctrl, shift);
                }
                self.press = Some((self.mouse.0, self.mouse.1, i, on && !ctrl && !shift));
                self.after();
            }
            Hit::Blank => {
                if !ctrl {
                    self.tabs[self.tab].picked.clear();
                }
                let p = self.inner();
                self.band = Some(Band { from: p, to: p, kept: self.tabs[self.tab].picked.clone() });
                self.after();
            }
            Hit::Bar => {
                self.bar = Some(self.mouse.1 - r.y);
                self.slide();
            }
            Hit::Panel => {
                self.cfg.apercu = !self.cfg.apercu;
                self.peeked = None;
                self.save();
                self.after();
            }
            Hit::Stop => {
                if let Some((_, m)) = &self.work {
                    m.stop.store(true, Ordering::Relaxed);
                }
            }
            Hit::Views => return Then::Views,
            Hit::Deed(d) => return Then::Deed(d),
            Hit::Keep => return Then::Keep,
            Hit::Connect => return Then::Connect,
            Hit::Menu => return Then::Settings,
            Hit::Min => return Then::Min,
            Hit::Max => return Then::Send(WPARAM(if self.maxed { SC_RESTORE } else { SC_MAXIMIZE } as usize)),
            Hit::Close => return Then::Quit,
            _ => {}
        }
        Then::Nothing
    }

    fn edit_path(&mut self) {
        self.path_edit = Edit::new(&if self.bin() { "Corbeille".into() } else { self.tabs[self.tab].path.display().to_string() });
        self.path_edit.all();
        self.focus = Focus::Path;
        self.dirty();
    }

    // [FEN-38]
    fn inner(&self) -> (f32, f32) {
        let l = self.list_box();
        (self.mouse.0 - l.x - 4.0, self.mouse.1 - l.y + self.tabs[self.tab].scroll)
    }

    pub fn band_box(&self) -> Option<Box2> {
        let b = self.band.as_ref()?;
        let (x, y) = (b.from.0.min(b.to.0), b.from.1.min(b.to.1));
        let r = Box2::new(x, y, (b.from.0 - b.to.0).abs(), (b.from.1 - b.to.1).abs());
        (r.w + r.h > 6.0).then_some(r)
    }

    fn stretch(&mut self) {
        let l = self.list_box();
        let push = if self.mouse.1 < l.y { self.mouse.1 - l.y } else { (self.mouse.1 - l.y - l.h).max(0.0) };
        if push != 0.0 {
            self.tabs[self.tab].aim += push;
            self.clamp();
        }
        let to = self.inner();
        let Some(b) = &mut self.band else { return };
        b.to = to;
        let mut v = b.kept.clone();
        if let Some(r) = self.band_box() {
            let t = &self.tabs[self.tab];
            v.extend(self.plan().within(r).into_iter().filter_map(|i| t.at(i)).map(|e| e.name.clone()));
        }
        self.tabs[self.tab].picked = v;
    }

    // [FEN-42]
    fn work(&mut self, t: Task) -> bool {
        if self.work.is_some() {
            sys::alert("Une archive est déjà en cours dans cette fenêtre.");
            return false;
        }
        (self.after, self.said) = (After::Stay, None);
        let m = Arc::new(Meter::default());
        self.work = Some((t.label(), m.clone()));
        let post = self.post.clone();
        work::start(t, m, move |r| {
            post.send(News::Worked(r));
        });
        unsafe { SetTimer(Some(self.hwnd), 3, 100, None) };
        self.dirty();
        true
    }

    fn worked(&mut self, r: Result<Vec<PathBuf>, ArchiveError>) {
        self.work = None;
        let after = std::mem::take(&mut self.after);
        let _ = unsafe { KillTimer(Some(self.hwnd), 3) };
        match r {
            Ok(v) => {
                let Some(p) = v.first() else { return };
                match after {
                    After::Stay => {}
                    After::Enter => return self.go(p.clone(), true),
                    After::Clip => {
                        self.cut_paths.clear();
                        let ok = ops::copy(self.hwnd, &v, false).is_ok();
                        return self.say(if ok { "Copié. Collez où vous voulez.".into() } else { "Le presse-papiers est occupé.".into() });
                    }
                    After::Start | After::With => {
                        for p in v.iter().take(20) {
                            if let Ok(d) = std::fs::metadata(p) {
                                let mut a = d.permissions();
                                a.set_readonly(d.is_file());
                                let _ = std::fs::set_permissions(p, a);
                            }
                            if after == After::With {
                                ops::launch(self.hwnd, p, w!("openas"), None, None);
                            } else if let Some(d) = self.start(p) {
                                self.open_tab(d);
                            }
                        }
                        return self.say("Ouvert en lecture seule, depuis une copie temporaire.".into());
                    }
                }
                if self.tabs[self.tab].zip.is_some() {
                    let to = p.parent().map(|d| d.display().to_string()).unwrap_or_default();
                    self.say(format!("Extrait dans {to}"));
                }
                let t = &mut self.tabs[self.tab];
                if p.parent() == Some(&t.path) {
                    t.wanted = p.file_name().map(|n| n.to_string_lossy().into_owned());
                }
                self.reload();
                self.across(Self::reload);
            }
            Err(ArchiveError::Stopped) => self.reload(),
            Err(e) => {
                let t = e.to_string();
                std::thread::spawn(move || sys::alert(&t));
            }
        }
    }

    // [FEN-69]
    fn say(&mut self, t: String) {
        self.said = Some(t);
        unsafe { SetTimer(Some(self.hwnd), 4, 6000, None) };
        self.dirty();
    }

    // [FEN-39]
    pub fn set_view(&mut self, v: View) {
        let p = self.tabs[self.tab].path.clone();
        self.cfg.set_view(&p, v);
        self.save();
        self.reveal();
    }

    // [FEN-25]
    fn slide(&mut self) {
        let l = self.list_box();
        let full = self.plan().height();
        let h = (l.h * l.h / full.max(1.0)).max(34.0);
        let f = ((self.mouse.1 - l.y - h / 2.0) / (l.h - h).max(1.0)).clamp(0.0, 1.0);
        let m = self.limit();
        let t = &mut self.tabs[self.tab];
        t.aim = f * m;
        t.scroll = t.aim;
        self.dirty();
    }

    fn motion(&mut self, x: f32, y: f32) -> Then {
        self.mouse = (x, y);
        if !self.inside {
            self.inside = true;
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
            let _ = unsafe { TrackMouseEvent(&mut t) };
        }
        if self.bar.is_some() {
            self.slide();
        }
        if self.cutting {
            let f = self.ground();
            self.cfg.partage = ((x - f.x) / f.w.max(1.0)).clamp(0.2, 0.8);
            self.clamp();
            self.across(Self::clamp);
        }
        if self.band.is_some() {
            self.stretch();
        }
        if let Some(h) = &self.hold
            && (h.to.is_some() || (y - h.from).abs() > 5.0)
        {
            let v = self.fav_rows();
            let mid: Vec<f32> = v.iter().map(|r| r.y + r.h / 2.0).collect();
            let n = slot(&mid, y);
            if let Some(h) = &mut self.hold {
                h.to = Some(n);
            }
        }
        self.dirty();
        if let Some((a, b, ..)) = self.press
            && (x - a).hypot(y - b) > 6.0
            && (!self.tabs[self.tab].flat() || self.tabs[self.tab].zip.is_some())
        {
            self.press = None;
            if self.tabs[self.tab].zip.is_some() {
                return Then::Lift;
            }
            return Then::Drag(self.tabs[self.tab].chosen());
        }
        Then::Nothing
    }

    // [FEN-51]
    pub fn fav_rows(&self) -> Vec<Box2> {
        let after = self.hits.iter().position(|h| h.1 == Hit::Keep).map_or(self.hits.len(), |i| i + 1);
        self.hits[after..].iter().take(self.cfg.favoris.len()).map(|h| h.0).collect()
    }

    fn release(&mut self) {
        if let Some(h) = self.hold.take() {
            let s = h.path.display().to_string();
            match h.to {
                None => self.go(h.path, true),
                Some(to) => self.favourites(|v| {
                    if let Some(from) = v.iter().position(|f| *f == s) {
                        reorder(v, from, if to > from { to - 1 } else { to });
                    }
                }),
            }
        }
        self.bar = None;
        self.band = None;
        if std::mem::take(&mut self.cutting) {
            self.save();
        }
        if self.carry.take().is_some()
            && let Some((zip, picks)) = self.tabs[self.tab].picks()
            && let Some(to) = self.over()
        {
            if scan::flat(&to) {
                self.say("Rien ne peut être déposé ici.".into());
            } else {
                self.pull(zip, picks, to, After::Stay);
            }
        }
        if let Some((_, _, i, true)) = self.press.take() {
            self.tabs[self.tab].only(i);
            self.after();
        }
        self.dirty();
    }

    // [FEN-26]
    fn wheel(&mut self, notches: f32) {
        let step = self.plan().ch.clamp(96.0, 180.0);
        if down(VK_CONTROL) {
            if matches!(self.plan().view, View::Icones | View::Galerie) {
                self.cfg.taille_icones = (self.cfg.taille_icones * 1.15f32.powf(notches.signum())).round().clamp(40.0, 256.0);
            } else {
                self.cfg.hauteur_ligne = (self.cfg.hauteur_ligne + notches.signum() * 2.0).clamp(22.0, 64.0);
                self.cfg.texte = (self.cfg.hauteur_ligne * 0.44).clamp(11.0, 20.0);
            }
            self.save();
        } else {
            self.tabs[self.tab].aim -= notches * step;
        }
        self.clamp();
        self.dirty();
    }

    fn editor(&mut self) -> Option<&mut Edit> {
        match self.focus {
            Focus::Path => Some(&mut self.path_edit),
            Focus::Filter => Some(&mut self.tabs[self.tab].filter),
            Focus::Rename => Some(&mut self.name_edit),
            Focus::List => None,
        }
    }

    fn edited(&mut self) {
        if self.focus == Focus::Filter {
            let t = &mut self.tabs[self.tab];
            t.focus = 0;
            t.aim = 0.0;
            if t.search.take().is_some() { self.load() } else { self.arrange() }
        }
        self.dirty();
    }

    // [FEN-27]
    fn key_edit(&mut self, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
        let hwnd = self.hwnd;
        let focus = self.focus;
        let Some(e) = self.editor() else { return false };
        let before = e.text();
        match k {
            VK_LEFT => e.step(true, ctrl, shift),
            VK_RIGHT => e.step(false, ctrl, shift),
            VK_HOME => e.jump(0, shift),
            VK_END => e.jump(usize::MAX, shift),
            VK_BACK => e.erase(true, ctrl),
            VK_DELETE => e.erase(false, ctrl),
            VK_A if ctrl => e.all(),
            VK_C | VK_X if ctrl => {
                let _ = ops::copy_text(hwnd, &e.selected());
                if k == VK_X {
                    e.insert("");
                }
            }
            VK_V if ctrl => {
                if let Some(t) = ops::read_text(hwnd) {
                    e.insert(&t);
                }
            }
            VK_Z if ctrl => {}
            VK_ESCAPE if focus == Focus::Filter => {
                self.unfilter();
                return true;
            }
            VK_ESCAPE => self.focus = Focus::List,
            VK_RETURN => match focus {
                Focus::Path => self.typed_path(),
                Focus::Rename => self.renamed(),
                _ => self.search(),
            },
            VK_DOWN | VK_UP | VK_TAB if focus == Focus::Filter => {
                self.focus = Focus::List;
                self.tabs[self.tab].only(0);
                self.after();
            }
            _ => return matches!(k, VK_SPACE) || !ctrl,
        }
        if self.editor().is_some_and(|e| e.text() != before) {
            self.edited();
        }
        self.dirty();
        true
    }

    // [FEN-28]
    fn key(&mut self, k: VIRTUAL_KEY, alt: bool) -> Then {
        let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
        if self.key_edit(k, ctrl, shift) {
            return Then::Nothing;
        }
        self.dirty();
        let plan = self.plan();
        let n = plan.n;
        let f = self.tabs[self.tab].focus;
        let flat = plan.cols == 1;
        let to = match k {
            VK_DOWN if !alt && self.tabs[self.tab].picked.is_empty() && f == 0 => Some(Step::Home),
            VK_UP if !alt => Some(Step::Up),
            VK_DOWN if !alt => Some(Step::Down),
            VK_LEFT if !alt && !flat => Some(Step::Left),
            VK_RIGHT if !alt && !flat => Some(Step::Right),
            VK_PRIOR => Some(Step::PageUp),
            VK_NEXT => Some(Step::PageDown),
            VK_HOME => Some(Step::Home),
            VK_END => Some(Step::End),
            _ => None,
        };
        if let Some(i) = to.map(|s| plan.step(f, s, self.list_box().h)) {
            if n > 0 {
                let t = &mut self.tabs[self.tab];
                if ctrl && !shift {
                    t.focus = i
                } else {
                    t.pick(i, false, shift)
                }
                self.reveal();
            }
            return Then::Nothing;
        }
        match k {
            VK_LEFT if alt => self.back(false),
            VK_RIGHT if alt => self.back(true),
            VK_UP if alt => self.up(),
            VK_BACK => self.up(),
            VK_RETURN if alt => self.properties(),
            VK_RETURN => self.open(ctrl),
            VK_F2 => self.rename(),
            VK_F3 => self.split(),
            VK_F7 => self.send(false),
            VK_F8 => self.send(true),
            VK_TAB if !ctrl => self.switch(),
            VK_F5 => self.reload(),
            VK_F6 | VK_F4 => self.edit_path(),
            VK_DELETE => self.remove(shift),
            VK_ESCAPE => {
                if !self.tabs[self.tab].filter.is_empty() || self.tabs[self.tab].search.is_some() {
                    self.unfilter();
                } else {
                    self.cut_paths.clear();
                    self.tabs[self.tab].picked.clear();
                    self.after();
                }
            }
            VK_APPS => return Then::Context(Some(f)),
            VK_SPACE if ctrl => {
                self.tabs[self.tab].pick(f, true, false);
                self.after();
            }
            VK_TAB if ctrl => {
                let n = self.tabs.len();
                self.show_tab((self.tab + if shift { n - 1 } else { 1 }) % n);
            }
            _ if ctrl => match k {
                VK_A => {
                    self.tabs[self.tab].everything();
                    self.after();
                }
                VK_C => self.copy(false),
                VK_X => self.copy(true),
                VK_V => self.paste(),
                VK_Z => annuler::undo(self.hwnd),
                VK_T => self.open_tab(PathBuf::new()),
                VK_W => return self.close_tab(self.tab),
                VK_L => self.edit_path(),
                VK_F => {
                    self.focus = Focus::Filter;
                    self.tabs[self.tab].filter.all();
                }
                VK_H => {
                    self.cfg.caches = !self.cfg.caches;
                    self.save();
                    self.arrange_all();
                }
                VK_N if shift => self.create(true),
                VK_N => open(self.tabs[self.tab].path.clone(), true),
                VK_1 | VK_2 | VK_3 | VK_4 | VK_5 if shift => self.set_view(View::ALL[(k.0 - VK_1.0) as usize]),
                _ => {}
            },
            _ => {}
        }
        Then::Nothing
    }

    fn properties(&self) {
        let t = &self.tabs[self.tab];
        let v = t.chosen();
        let p = t.zip.as_ref().map(|z| &z.0).or(v.first()).unwrap_or(&t.path);
        if !p.as_os_str().is_empty() {
            ops::launch(self.hwnd, p, w!("properties"), None, None);
        }
    }

    // [FEN-29]
    fn letter(&mut self, c: char) {
        if c.is_control() || down(VK_CONTROL) && !down(VK_MENU) {
            return;
        }
        if let Some(e) = self.editor() {
            e.insert(&c.to_string());
            return self.edited();
        }
        if self.typed.1.elapsed().as_millis() > 900 {
            self.typed.0.clear();
        }
        self.typed.0.push_str(&fold(&c.to_string()));
        self.typed.1 = Instant::now();
        let t = &mut self.tabs[self.tab];
        let n = t.view.len();
        let one = self.typed.0.chars().all(|c| self.typed.0.starts_with(c));
        let want = if one { &self.typed.0[..c.len_utf8().min(self.typed.0.len())] } else { &self.typed.0 };
        let from = t.focus + one as usize;
        if let Some(i) = (0..n).map(|i| (from + i) % n).find(|i| t.at(*i).is_some_and(|e| e.starts(want))) {
            t.only(i);
            self.reveal();
        }
    }

    // [FEN-30]
    fn dropped(&mut self, v: Vec<PathBuf>) {
        let mut to = self.tabs[self.tab].path.clone();
        match self.hit().map(|h| h.1) {
            Some(Hit::Row(i)) => {
                if let Some(e) = self.tabs[self.tab].at(i).filter(|e| e.dir) {
                    to = self.tabs[self.tab].full(e);
                }
            }
            Some(Hit::Go(p)) if self.cfg.favoris.contains(&p.display().to_string()) && v.iter().all(|f| f.is_dir()) => return self.keep(v),
            Some(Hit::Go(p)) => to = p,
            _ if self.beside() => return self.keep(v),
            _ => {}
        }
        if to.as_os_str() == net::BIN {
            return ops::run(self.hwnd, Job::Trash(v));
        }
        let v: Vec<PathBuf> = v.into_iter().filter(|p| p.parent() != Some(&to) && *p != to).collect();
        if v.is_empty() || scan::flat(&to) {
            return;
        }
        let same = v.iter().all(|p| p.components().next() == to.components().next());
        let mv = if down(VK_CONTROL) || v.iter().any(|p| work::lent(p)) { false } else { same || down(VK_SHIFT) };
        ops::run(self.hwnd, if mv { Job::Move(v, to) } else { Job::Copy(v, to) });
    }

    // [FEN-44]
    fn beside(&self) -> bool {
        let l = self.ground();
        l.x > 0.0 && self.mouse.0 < l.x && self.mouse.1 > self.roof()
    }

    // [FEN-45]
    fn keep(&mut self, v: Vec<PathBuf>) {
        let v: Vec<String> = v.into_iter().filter(|p| p.to_string_lossy().starts_with("\\\\") || p.is_dir()).map(|p| p.display().to_string()).collect();
        self.favourites(|f| {
            for p in v {
                if !f.contains(&p) && f.len() < 60 {
                    f.push(p);
                }
            }
        });
    }

    // [FEN-54]
    pub fn bin(&self) -> bool {
        self.tabs[self.tab].path.as_os_str() == net::BIN
    }

    pub fn thrown(&self) -> Vec<corbeille::Item> {
        let t = &self.tabs[self.tab];
        self.gone.iter().filter(|i| self.bin() && t.picked.contains(i.name.as_str())).cloned().collect()
    }

    // [FEN-52]
    fn meet(&mut self, h: &str) {
        self.recall();
        if net::remember(&mut self.cfg.machines, h) {
            self.save();
            bus::tell(bus::LOOK);
        }
    }

    pub fn login(&self) {
        reseau::login(self.post.clone(), self.hwnd.0 as isize, self.tabs[self.tab].path.clone());
    }

    // [FEN-49]
    fn favourites(&mut self, f: impl FnOnce(&mut Vec<String>)) {
        self.recall();
        f(&mut self.cfg.favoris);
        self.save();
        self.dirty();
        bus::tell(bus::LOOK);
    }

    fn recall(&mut self) {
        if let Some(p) = self.config.as_deref().filter(|p| p.exists()) {
            let c = FilesConfig::load(p);
            (self.cfg.favoris, self.cfg.machines) = (c.favoris, c.machines);
        }
    }

    // [FEN-55]
    fn prefer(&mut self) {
        let Some(c) = self.config.as_deref().filter(|p| p.exists()).map(FilesConfig::load) else { return };
        let mine = FilesConfig { fenetre: self.cfg.fenetre, agrandie: self.cfg.agrandie, ..c };
        if mine != self.cfg {
            self.cfg = mine;
            self.arrange_all();
            self.dirty();
        }
    }

    fn closing(&mut self) {
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        if unsafe { GetWindowPlacement(self.hwnd, &mut p) }.is_ok() {
            let r = p.rcNormalPosition;
            self.cfg.fenetre = Some([r.left, r.top, r.right - r.left, r.bottom - r.top]);
            self.cfg.agrandie = self.maxed;
            self.save();
        }
    }
}

fn down(k: VIRTUAL_KEY) -> bool {
    let s = unsafe { GetKeyState(k.0 as i32) };
    s < 0
}

// [FEN-32]
#[derive(Clone, Copy, PartialEq)]
enum Act {
    Open,
    Tab,
    Window,
    With,
    Cut,
    Copy,
    CopyPath,
    Paste,
    PasteIn,
    Plug,
    Restore,
    Empty,
    Rename,
    Trash,
    Here,
    Unpack,
    Pack,
    Favourite,
    More,
    Properties,
    Folder,
    File,
    Console,
    Reload,
    View(View),
    Icons(f32),
    Everywhere,
    SortEverywhere,
    Sort(Sort),
    Order(bool),
    Hidden,
    Preview,
    Default,
    Look(Look),
    Tool(Tool),
    All,
    Invert,
    Deeds,
    Connect,
    AddFavourite,
    Undo,
    Twin,
    OpenThere,
    CopyThere,
    MoveThere,
    Beside,
    Elsewhere,
    Zips,
    Watch,
}

fn undo_row() -> Vec<Row<Act>> {
    annuler::label().map(|t| Row::new(&t, Act::Undo).icon(icons::UNDO)).into_iter().collect()
}

fn views(a: &App) -> Vec<Row<Act>> {
    let now = a.plan().view;
    let mut v: Vec<Row<Act>> = View::ALL
        .iter()
        .enumerate()
        .map(|(i, v)| Row::new(&format!("{}\tCtrl+Maj+{}", v.label(), i + 1), Act::View(*v)).icon(v.icon()).check(*v == now))
        .collect();
    v.push(Row::Line);
    let s = a.cfg.taille_icones;
    v.extend(
        [("Icônes moyennes", 64.0), ("Grandes icônes", 112.0), ("Très grandes icônes", 192.0)]
            .map(|(n, t)| Row::new(n, Act::Icons(t)).check(now == View::Icones && (s - t).abs() < 8.0)),
    );
    v.extend([Row::Line, Row::new("Utiliser cette vue partout", Act::Everywhere)]);
    v
}

fn sorts(a: &App) -> Row<Act> {
    let (by, down) = a.sorting();
    let mut v: Vec<Row<Act>> = [("Nom", Sort::Nom), ("Date", Sort::Date), ("Type", Sort::Type), ("Taille", Sort::Taille)]
        .map(|(n, s)| Row::new(n, Act::Sort(s)).check(s == by))
        .into();
    v.extend([Row::Line, Row::new("Croissant", Act::Order(false)).check(!down), Row::new("Décroissant", Act::Order(true)).check(down)]);
    v.extend([Row::Line, Row::new("Utiliser ce tri partout", Act::SortEverywhere)]);
    Row::sub("Trier par", v)
}

fn context(hwnd: HWND, row: Option<usize>) {
    let rows = with(|a| {
        if let Some(i) = row {
            let t = &mut a.tabs[a.tab];
            if !t.at(i).is_some_and(|e| t.picked.contains(&e.name)) {
                t.pick(i, false, false);
            }
        }
        a.after();
        let t = &a.tabs[a.tab];
        let (n, dir) = (t.picked.len(), t.current().is_some_and(|e| e.dir));
        let (home, one, pc) = (t.flat(), n == 1, t.path.as_os_str().is_empty());
        let spot = net::spot(&t.path.to_string_lossy());
        let v = if home || n > 200 { Vec::new() } else { t.chosen() };
        let arch = work::archives(&v);
        let chosen = v.clone();
        let into = match v.as_slice() {
            [p] => format!("Extraire dans « {} »", stem(&p.file_name().unwrap_or_default().to_string_lossy())),
            _ => "Extraire chacune dans son dossier".into(),
        };
        if t.zip.is_some() {
            return inner(a, row.is_some());
        }
        if a.bin() {
            let some = row.is_some() && n > 0;
            return vec![
                Row::new("Restaurer", Act::Restore).icon(icons::UNDO).when(some),
                Row::new("Supprimer définitivement\tSuppr", Act::Trash).icon(icons::TRASH).when(some),
                Row::Line,
                Row::new("Tout sélectionner\tCtrl+A", Act::All).icon(icons::CHECK),
                Row::sub("Affichage", views(a)).icon(icons::EYE),
                sorts(a).icon(icons::ROWS),
                Row::new("Actualiser\tF5", Act::Reload).icon(icons::REFRESH),
                Row::Line,
                Row::new("Vider la corbeille…", Act::Empty).icon(icons::TRASH).when(!a.gone.is_empty()),
            ];
        }
        if row.is_some() && n > 0 {
            let paste = match dir && one && spot != Spot::Net {
                true => Row::new("Coller dans ce dossier", Act::PasteIn).when(ops::can_paste()),
                false => Row::new("Coller\tCtrl+V", Act::Paste).when(!home && t.search.is_none() && ops::can_paste()),
            };
            let paste = paste.icon(icons::PASTE);
            let mut v = vec![Row::new("Ouvrir\tEntrée", Act::Open).icon(icons::EXTERNAL)];
            if dir {
                v.push(Row::new("Ouvrir dans un nouvel onglet\tCtrl+Entrée", Act::Tab).icon(icons::PLUS));
                v.push(Row::new("Ouvrir dans l’autre volet", Act::OpenThere).icon(icons::SPLIT).when(one));
                v.push(Row::new("Ouvrir dans une nouvelle fenêtre", Act::Window).icon(icons::LOCAL).when(one));
                let far = t.chosen().first().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
                if one && net::spot(&far) == Spot::Folder && net::host(&far).is_some() {
                    v.push(Row::new("Connecter comme lecteur réseau…", Act::Plug).icon(icons::SERVER));
                }
            } else {
                if one && chosen.first().is_some_and(|p| lecteur::accepts(p)) {
                    v.push(Row::new("Lire dans SHADE", Act::Watch).icon(icons::PLAY));
                }
                v.push(Row::new("Ouvrir avec…", Act::With).icon(icons::APP).when(one));
                v.extend(outils::rows(&chosen, Act::Tool));
            }
            v.extend([
                Row::Line,
                Row::new("Couper\tCtrl+X", Act::Cut).icon(icons::CUT).when(!home),
                Row::new("Copier\tCtrl+C", Act::Copy).icon(icons::COPY).when(!home),
                paste,
                Row::new("Copier le chemin", Act::CopyPath).icon(icons::LINK),
                Row::Line,
                Row::new("Extraire ici", Act::Here).icon(icons::ARCHIVE).when(arch && !home),
                Row::new(&into, Act::Unpack).icon(icons::FOLDER_NEW).when(arch && !home),
                Row::new("Compresser en ZIP", Act::Pack).icon(icons::ARCHIVE).when(!home),
                Row::Line,
                Row::new("Renommer\tF2", Act::Rename).icon(icons::PENCIL).when(!home && one),
                Row::new("Supprimer\tSuppr", Act::Trash).icon(icons::TRASH).when(!home),
                outils::links(&chosen, Act::Tool).when(!chosen.is_empty()),
                Row::Line,
            ]);
            if dir && one && !pc {
                v.push(Row::new("Ajouter aux favoris", Act::Favourite).icon(icons::STAR));
            }
            if let Some(p) = a.other() {
                let ok = !home && !scan::flat(&p);
                let at = v.iter().position(|r| matches!(r, Row::Item(_, Act::CopyPath))).unwrap_or(v.len());
                v.splice(
                    at..at,
                    [
                        Row::new("Copier dans l’autre volet\tF7", Act::CopyThere).icon(icons::SPLIT).when(ok),
                        Row::new("Déplacer vers l’autre volet\tF8", Act::MoveThere).when(ok && p != t.path),
                    ],
                );
            }
            if !arch {
                v.retain(|r| !matches!(r, Row::Item(_, Act::Here | Act::Unpack)));
            }
            v.push(Row::new("Options des applications…\tMaj+clic droit", Act::More).icon(icons::MORE));
            v.push(Row::new("Propriétés\tAlt+Entrée", Act::Properties).icon(icons::INFO));
            return v;
        }
        let ok = !home && t.search.is_none();
        let mut v = vec![
            Row::sub("Affichage", views(a)).icon(icons::EYE).when(t.search.is_none()),
            sorts(a).icon(icons::ROWS).when(!pc),
            Row::new("Actualiser\tF5", Act::Reload).icon(icons::REFRESH),
            Row::Line,
            Row::new("Nouveau dossier\tCtrl+Maj+N", Act::Folder).icon(icons::FOLDER_NEW).when(ok),
            Row::new("Nouveau fichier texte", Act::File).icon(icons::FILE_NEW).when(ok),
            Row::new("Coller\tCtrl+V", Act::Paste).icon(icons::PASTE).when(ok && ops::can_paste()),
            Row::Line,
            Row::new("Invite de commandes ici", Act::Console).icon(icons::RUN).when(!home),
            Row::new("Propriétés", Act::Properties).icon(icons::INFO).when(!home),
        ];
        v.splice(7..7, undo_row());
        v
    });
    let _ = unsafe { UpdateWindow(hwnd) };
    ask(hwnd, rows, Place::Cursor);
}

// [FEN-31]
fn ask(hwnd: HWND, rows: Option<Vec<Row<Act>>>, at: Place) {
    if let Some(a) = rows.and_then(|r| menu::show(r, at)) {
        act(hwnd, a);
    }
}

fn under(hwnd: HWND, h: Hit) -> Place {
    let left = matches!(h, Hit::Deed(_));
    let r = with(|a| a.hits.iter().find(|x| x.1 == h).map(|x| ((x.0.x + if left { 0.0 } else { x.0.w }) * a.k, (x.0.y + x.0.h + 4.0) * a.k))).flatten();
    let Some((x, y)) = r else { return Place::Cursor };
    let mut p = POINT { x: x as i32, y: y as i32 };
    let _ = unsafe { ClientToScreen(hwnd, &mut p) };
    if left { Place::Under(p.x, p.y) } else { Place::Below(p.x, p.y) }
}

// [FEN-40]
fn act(hwnd: HWND, x: Act) {
    match x {
        Act::Look(l) => return look::apply(l),
        Act::Undo => return annuler::undo(hwnd),
        Act::Connect => return connect(hwnd, None),
        Act::Plug => return connect(hwnd, with(|a| a.tabs[a.tab].chosen().first().cloned()).flatten()),
        Act::AddFavourite => return add(hwnd),
        Act::Elsewhere => return elsewhere(hwnd),
        Act::Tool(t) => {
            if let Some(v) = with(|a| a.tabs[a.tab].chosen()) {
                outils::run(hwnd, &v, t);
            }
            return;
        }
        Act::More => {
            if let Some(v) = with(|a| a.tabs[a.tab].chosen()) {
                shell(hwnd, &v);
            }
            return;
        }
        Act::Default => {
            if let Err(e) = ops::set_default(!ops::is_default()) {
                sys::alert(&e.message());
            }
            return;
        }
        _ => {}
    }
    with(|a| match x {
        Act::Open => a.open(false),
        Act::Tab => a.open(true),
        Act::Window => a.tabs[a.tab].chosen().into_iter().take(1).for_each(|p| open(p, true)),
        Act::With if a.tabs[a.tab].zip.is_some() => a.lend(After::With),
        Act::With => a.tabs[a.tab].chosen().first().into_iter().for_each(|p| ops::launch(hwnd, p, w!("openas"), None, None)),
        Act::Cut => a.copy(true),
        Act::Copy => a.copy(false),
        Act::CopyPath => {
            let t = a.tabs[a.tab].chosen().iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\r\n");
            let _ = ops::copy_text(hwnd, &t);
        }
        Act::Paste => a.paste(),
        Act::PasteIn => {
            if let Some(p) = a.tabs[a.tab].chosen().first() {
                ops::paste(hwnd, p);
            }
        }
        Act::Rename => a.rename(),
        Act::Trash => a.remove(false),
        Act::Here | Act::Unpack | Act::Pack => {
            let v = a.tabs[a.tab].chosen();
            a.work(match x {
                Act::Here => Task::Here(v),
                Act::Unpack => Task::Folder(v),
                _ => Task::Pack(v),
            });
        }
        Act::Favourite => {
            let t = &a.tabs[a.tab];
            let p = t.chosen().first().unwrap_or(&t.path).display().to_string();
            if !p.is_empty() {
                a.favourites(|v| match v.iter().position(|f| *f == p) {
                    Some(i) => {
                        v.remove(i);
                    }
                    None => v.push(p),
                });
            }
        }
        Act::Properties => a.properties(),
        Act::Folder => a.create(true),
        Act::File => a.create(false),
        Act::Console => a.terminal(),
        Act::Reload => a.reload(),
        Act::View(v) => a.set_view(v),
        Act::Icons(s) => {
            a.cfg.taille_icones = s;
            a.set_view(View::Icones);
        }
        Act::Everywhere => {
            let v = a.plan().view;
            a.cfg.everywhere(v);
            a.save();
        }
        Act::Sort(s) => {
            let (by, down) = a.sorting();
            a.sort_by(s, if by == s { down } else { s.downward() });
        }
        Act::SortEverywhere => {
            let (s, d) = a.sorting();
            a.cfg.sort_everywhere(s, d);
            a.save();
            a.arrange_all();
        }
        Act::Order(d) => {
            let (s, _) = a.sorting();
            a.sort_by(s, d);
        }
        Act::Hidden => {
            a.cfg.caches = !a.cfg.caches;
            a.save();
            a.arrange_all();
        }
        Act::Preview => {
            a.cfg.apercu = !a.cfg.apercu;
            a.peeked = None;
            a.save();
            a.after();
        }
        Act::All => {
            a.tabs[a.tab].everything();
            a.after();
        }
        Act::Invert => {
            let t = &mut a.tabs[a.tab];
            t.picked = t.view.iter().map(|i| &t.all[*i as usize].name).filter(|n| !t.picked.contains(*n)).cloned().collect();
            a.after();
        }
        Act::Deeds => {
            a.cfg.actions = !a.cfg.actions;
            a.save();
            a.clamp();
            a.after();
        }
        Act::Restore => corbeille::restore(a.thrown(), false),
        Act::Empty => corbeille::empty(),
        Act::Twin => a.split(),
        Act::OpenThere => {
            if let Some(p) = a.tabs[a.tab].chosen().into_iter().next() {
                if !a.double() {
                    a.split();
                }
                a.across(|a| a.go(p, true));
                a.dirty();
            }
        }
        Act::CopyThere => a.send(false),
        Act::MoveThere => a.send(true),
        Act::Beside => a.beside_zip(),
        Act::Watch => a.tabs[a.tab].chosen().first().into_iter().for_each(|p| lecteur::open(p)),
        Act::Zips => {
            a.cfg.archives = !a.cfg.archives;
            a.save();
        }
        Act::Elsewhere | Act::Undo | Act::Connect | Act::Plug | Act::AddFavourite | Act::Look(_) | Act::Tool(_) | Act::More | Act::Default => {}
    });
}

// [FEN-70]
fn elsewhere(hwnd: HWND) {
    let Some((zip, picks)) = with(|a| a.tabs[a.tab].picks()).flatten() else { return };
    if let Some(to) = forms::choose(true, zip.parent().unwrap_or(&zip)) {
        with(|a| a.pull(zip, picks, to.into(), After::Stay));
    }
    let _ = unsafe { SetForegroundWindow(hwnd) };
}

// [FEN-71]
fn extracts(a: &App) -> Vec<Row<Act>> {
    let n = a.tabs[a.tab].picked.len();
    let what = if n == 0 { "tout" } else { "la sélection" };
    let there = a.other().is_some_and(|p| !scan::flat(&p));
    let mut v = vec![Row::new(&format!("Extraire {what} à côté de l’archive"), Act::Beside).icon(icons::ARCHIVE)];
    if a.double() {
        v.push(Row::new(&format!("Extraire {what} dans l’autre volet\tF7"), Act::CopyThere).icon(icons::SPLIT).when(there));
    }
    v.push(Row::new(&format!("Extraire {what} vers…"), Act::Elsewhere).icon(icons::FOLDER));
    v
}

fn inner(a: &App, row: bool) -> Vec<Row<Act>> {
    let t = &a.tabs[a.tab];
    let (n, dir) = (t.picked.len(), t.current().is_some_and(|e| e.dir));
    let mut v = Vec::new();
    if row && n > 0 {
        v.push(Row::new("Ouvrir\tEntrée", Act::Open).icon(icons::EXTERNAL));
        if dir {
            v.push(Row::new("Ouvrir dans un nouvel onglet\tCtrl+Entrée", Act::Tab).icon(icons::PLUS));
            v.push(Row::new("Ouvrir dans l’autre volet", Act::OpenThere).icon(icons::SPLIT).when(n == 1));
        } else {
            v.push(Row::new("Ouvrir avec…", Act::With).icon(icons::APP).when(n == 1));
        }
        v.push(Row::Line);
    }
    v.extend(extracts(a));
    v.push(Row::Line);
    if row && n > 0 {
        v.push(Row::new("Copier\tCtrl+C", Act::Copy).icon(icons::COPY));
        v.push(Row::new("Copier le chemin", Act::CopyPath).icon(icons::LINK));
    }
    v.extend([
        Row::new("Tout sélectionner\tCtrl+A", Act::All).icon(icons::CHECK),
        Row::sub("Affichage", views(a)).icon(icons::EYE).when(t.search.is_none()),
        sorts(a).icon(icons::ROWS),
        Row::Line,
        Row::new("Propriétés de l’archive", Act::Properties).icon(icons::INFO),
    ]);
    v
}

fn shell(hwnd: HWND, v: &[PathBuf]) {
    if let Err(e) = ops::shell_menu(hwnd, v)
        && e.code() != E_ABORT
        && e.code().0 as u32 != 0x8007_04C7
    {
        sys::alert(&e.message());
    }
}

// [FEN-46]
fn deed(hwnd: HWND, d: Deed) {
    let at = || under(hwnd, Hit::Deed(d));
    match d {
        Deed::Extract => ask(hwnd, with(|a| extracts(a)), at()),
        Deed::Cut => act(hwnd, Act::Cut),
        Deed::Copy => act(hwnd, Act::Copy),
        Deed::Paste => act(hwnd, Act::Paste),
        Deed::Rename => act(hwnd, Act::Rename),
        Deed::Trash => act(hwnd, Act::Trash),
        Deed::Restore => act(hwnd, Act::Restore),
        Deed::Empty => act(hwnd, Act::Empty),
        Deed::New => {
            let ok = with(|a| !a.tabs[a.tab].flat() && a.tabs[a.tab].search.is_none()).unwrap_or(false);
            if ok {
                let rows =
                    vec![Row::new("Dossier\tCtrl+Maj+N", Act::Folder).icon(icons::FOLDER_NEW), Row::new("Fichier texte", Act::File).icon(icons::FILE_NEW)];
                ask(hwnd, Some(rows), at());
            }
        }
        Deed::Sort => ask(
            hwnd,
            with(|a| match sorts(a) {
                Row::Sub(_, v) => v,
                r => vec![r],
            }),
            at(),
        ),
        Deed::View => ask(hwnd, with(|a| views(a)), at()),
        Deed::More => ask(hwnd, with(more), at()),
    }
}

fn more(a: &mut App) -> Vec<Row<Act>> {
    let t = &a.tabs[a.tab];
    let home = t.flat();
    let v = if home || t.picked.len() > 200 { Vec::new() } else { t.chosen() };
    let (some, arch) = (!home && !t.picked.is_empty(), work::archives(&v));
    let mut v = vec![
        Row::new("Tout sélectionner\tCtrl+A", Act::All).icon(icons::CHECK),
        Row::new("Inverser la sélection", Act::Invert),
        Row::Line,
        Row::new("Copier le chemin", Act::CopyPath).icon(icons::LINK).when(some),
        Row::new("Compresser en ZIP", Act::Pack).icon(icons::ARCHIVE).when(some),
        Row::new("Extraire ici", Act::Here).icon(icons::ARCHIVE).when(some && arch),
        Row::new("Options des applications…", Act::More).icon(icons::MORE).when(some),
        Row::Line,
        Row::new("Fichiers cachés\tCtrl+H", Act::Hidden).check(a.cfg.caches),
        Row::new("Panneau d’aperçu", Act::Preview).check(a.cfg.apercu),
        Row::Line,
        Row::new("Ajouter un favori…", Act::AddFavourite).icon(icons::STAR),
        Row::new("Connecter un lecteur réseau…", Act::Connect).icon(icons::SERVER),
        Row::new("Invite de commandes ici", Act::Console).icon(icons::RUN).when(!home),
        Row::new("Propriétés\tAlt+Entrée", Act::Properties).icon(icons::INFO).when(!home),
    ];
    v.splice(2..2, undo_row());
    v
}

// [FEN-47]
#[derive(Clone, Copy)]
enum Side {
    Forget,
    Paste,
    Empty,
    Open,
    Tab,
    Window,
    Keep,
    Up,
    Down,
    Drop,
    Unplug,
    Properties,
}

fn side(hwnd: HWND, p: PathBuf) {
    let s = p.display().to_string();
    let rows = with(|a| {
        let fav = a.cfg.favoris.iter().position(|f| *f == s);
        let known = net::spot(&s) == Spot::Host && net::host(&s).is_some_and(|h| a.cfg.machines.iter().any(|m| fold(m) == fold(h)));
        let far = a.volumes.iter().any(|v| v.kind == 4 && p.as_os_str() == v.root.as_str());
        let mut v = vec![
            Row::new("Ouvrir", Side::Open).icon(icons::EXTERNAL),
            Row::new("Ouvrir dans un nouvel onglet", Side::Tab).icon(icons::PLUS),
            Row::new("Ouvrir dans une nouvelle fenêtre", Side::Window).icon(icons::LOCAL),
            Row::Line,
        ];
        if !scan::flat(&p) {
            v.extend([Row::new("Coller dans ce dossier", Side::Paste).icon(icons::PASTE).when(ops::can_paste()), Row::Line]);
        }
        if net::spot(&s) == Spot::Bin {
            v.push(Row::new("Vider la corbeille…", Side::Empty).icon(icons::TRASH));
            return v;
        }
        match fav {
            Some(i) => v.extend([
                Row::new("Monter", Side::Up).icon(icons::UP).when(i > 0),
                Row::new("Descendre", Side::Down).when(i + 1 < a.cfg.favoris.len()),
                Row::new("Retirer des favoris", Side::Drop).icon(icons::CLOSE),
            ]),
            None if !matches!(net::spot(&s), Spot::Pc | Spot::Net) => v.push(Row::new("Ajouter aux favoris", Side::Keep).icon(icons::STAR)),
            None => {}
        }
        if known {
            v.push(Row::new("Retirer de la liste", Side::Forget).icon(icons::CLOSE));
        }
        if far {
            v.push(Row::new("Déconnecter…", Side::Unplug).icon(icons::OFFLINE));
        }
        if !matches!(net::spot(&s), Spot::Pc | Spot::Net | Spot::Host) {
            v.extend([Row::Line, Row::new("Propriétés", Side::Properties).icon(icons::INFO)]);
        }
        v
    });
    let Some(x) = rows.and_then(|r| menu::show(r, Place::Cursor)) else { return };
    match x {
        Side::Window => open(p, true),
        Side::Paste => ops::paste(hwnd, &p),
        Side::Properties => ops::launch(hwnd, &p, w!("properties"), None, None),
        Side::Unplug => reseau::unplug(&s),
        Side::Empty => corbeille::empty(),
        _ => {
            with(|a| match x {
                Side::Open => a.go(p, true),
                Side::Tab => a.open_tab(p),
                Side::Keep => a.keep(vec![p]),
                Side::Forget => {
                    let h = net::host(&s).map(fold).unwrap_or_default();
                    a.recall();
                    a.cfg.machines.retain(|m| fold(m) != h);
                    a.save();
                    a.dirty();
                }
                Side::Drop => a.favourites(|v| v.retain(|f| *f != s)),
                _ => a.favourites(|v| {
                    shift(v, &s, matches!(x, Side::Up));
                }),
            });
        }
    }
}

// [FEN-48]
fn add(hwnd: HWND) {
    let now = with(|a| a.tabs[a.tab].path.display().to_string()).unwrap_or_default();
    let help = "Dossier de ce PC, ou dossier partagé : \\\\serveur\\partage";
    let Some(t) = prompt::ask("Ajouter un favori", help, &now, false).map(|t| t.trim().trim_matches('"').to_string()) else { return };
    let p = PathBuf::from(&t);
    if t.starts_with("\\\\") || p.is_absolute() && p.is_dir() {
        with(|a| a.keep(vec![p]));
    } else if !t.is_empty() {
        sys::alert("Ce dossier est introuvable.");
    }
    let _ = unsafe { SetForegroundWindow(hwnd) };
}

// [FEN-53]
fn connect(hwnd: HWND, from: Option<PathBuf>) {
    let p = from.or_else(|| with(|a| a.tabs[a.tab].path.clone())).map(|p| p.display().to_string()).unwrap_or_default();
    reseau::plug(hwnd, if net::spot(&p) == Spot::Folder && net::host(&p).is_some() { &p } else { "" });
    let _ = unsafe { SetForegroundWindow(hwnd) };
}

// [FEN-33]
fn settings(a: &App) -> Vec<Row<Act>> {
    let t = &a.tabs[a.tab];
    let p = t.path.display().to_string();
    let fav = a.cfg.favoris.contains(&p);
    vec![
        Row::sub("Affichage", views(a)).icon(icons::EYE).when(t.search.is_none()),
        sorts(a).icon(icons::ROWS).when(!p.is_empty()),
        Row::new("Fichiers cachés\tCtrl+H", Act::Hidden).check(a.cfg.caches),
        Row::new("Panneau d’aperçu", Act::Preview).check(a.cfg.apercu),
        Row::new("Barre d’actions", Act::Deeds).check(a.cfg.actions),
        Row::new(if fav { "Retirer des favoris" } else { "Ajouter aux favoris" }, Act::Favourite).icon(icons::STAR).when(!p.is_empty() && t.picked.is_empty()),
        Row::Line,
        look::rows(&a.glass, Act::Look),
        Row::new("Ouvrir les dossiers et Win+E avec SHADE", Act::Default).check(ops::is_default()),
        Row::new("Double volet\tF3", Act::Twin).check(a.double()),
        Row::new("Ouvrir les archives comme des dossiers", Act::Zips).check(a.cfg.archives),
    ]
}

// [FEN-34]
fn then(hwnd: HWND, t: Option<Then>) {
    match t.unwrap_or(Then::Nothing) {
        Then::Nothing => {}
        Then::Drag(v) => {
            let _ = unsafe { ReleaseCapture() };
            let _ = ops::drag(hwnd, &v);
            with(App::release);
        }
        Then::Lift => {
            let Some((zip, picks)) = with(|a| a.tabs[a.tab].picks()).flatten() else { return };
            let small = work::catalogue(&zip).is_ok_and(|c| c.weigh(&Want::new(&picks)) < 64 << 20);
            let got = if small { work::now(&zip, &picks).ok() } else { None };
            if got.is_none() || unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } >= 0 {
                with(|a| a.carry = got.is_none().then_some(a.tabs[a.tab].picked.len()));
                return;
            }
            let _ = unsafe { ReleaseCapture() };
            let _ = ops::drag(hwnd, &got.unwrap_or_default());
            with(App::release);
        }
        Then::Context(r) => context(hwnd, r),
        Then::Settings => ask(hwnd, with(|a| settings(a)), under(hwnd, Hit::Menu)),
        Then::Views => ask(hwnd, with(|a| views(a)), under(hwnd, Hit::Views)),
        Then::Deed(d) => deed(hwnd, d),
        Then::Side(p) => side(hwnd, p),
        Then::Keep => add(hwnd),
        Then::Connect => connect(hwnd, None),
        Then::Shell(v) => shell(hwnd, &v),
        Then::Quit => {
            let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        Then::Send(w) => {
            let _ = unsafe { PostMessageW(Some(hwnd), WM_SYSCOMMAND, w, LPARAM(0)) };
        }
        Then::Min => {
            let _ = unsafe { ShowWindow(hwnd, SW_MINIMIZE) };
        }
    }
}

// [FEN-35]
fn zone(hwnd: HWND, l: LPARAM) -> LRESULT {
    let mut p = POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 };
    let mut r = RECT::default();
    unsafe {
        let _ = ScreenToClient(hwnd, &mut p);
        let _ = GetClientRect(hwnd, &mut r);
    }
    let v = with(|a| {
        let e = (6.0 * a.k) as i32;
        if !a.maxed {
            let (l, t, rr, b) = (p.x < e, p.y < e, p.x >= r.right - e, p.y >= r.bottom - e);
            let c = match (l, t, rr, b) {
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
        if y < 42.0 && !a.hits.iter().any(|(r, _)| r.has(x, y)) { HTCAPTION } else { HTCLIENT }
    });
    LRESULT(v.unwrap_or(HTCLIENT) as isize)
}

// [FEN-36]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = || with(|a| (l.0 as i16 as f32 / a.k, (l.0 >> 16) as i16 as f32 / a.k));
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
        WM_NCACTIVATE => return LRESULT(1),
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            if with(App::paint).is_none() {
                let _ = unsafe { ValidateRect(Some(h), None) };
            }
        }
        WM_SIZE => {
            with(App::resize);
        }
        WM_MOVE => {
            with(|a| {
                let mut r = RECT::default();
                let _ = unsafe { GetWindowRect(h, &mut r) };
                let c = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
                if a.back.as_ref().is_some_and(|(_, m)| !m.contains(c.0, c.1)) && a.moved.elapsed().as_millis() > 300 {
                    a.moved = Instant::now();
                    a.reglass();
                }
                a.dirty();
            });
        }
        WM_DPICHANGED => {
            let r = unsafe { *(l.0 as *const RECT) };
            with(|a| a.k = (w.0 & 0xFFFF) as f32 / 96.0);
            let _ = unsafe { SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE) };
        }
        WM_ACTIVATE => {
            if w.0 & 0xFFFF != 0 {
                LAST.store(h.0 as isize, Ordering::Relaxed);
            }
            with(|a| {
                a.active = w.0 & 0xFFFF != 0;
                a.dirty();
            });
        }
        WM_SETTINGCHANGE if w.0 == SPI_SETDESKWALLPAPER.0 as usize => {
            with(|a| a.reglass());
        }
        WM_TIMER if w.0 == 4 => {
            let _ = unsafe { KillTimer(Some(h), 4) };
            with(|a| {
                a.said = None;
                a.dirty();
            });
        }
        WM_SETCURSOR if l.0 as u32 & 0xFFFF == HTCLIENT && with(|a| a.cutting || a.hit().is_some_and(|h| h.1 == Hit::Cut)).unwrap_or(false) => {
            unsafe { SetCursor(LoadCursorW(None, IDC_SIZEWE).ok()) };
            return LRESULT(1);
        }
        WM_TIMER if w.0 == 3 => {
            with(|a| a.dirty());
        }
        scan::WAKE => {
            with(App::news);
        }
        WM_MOUSEMOVE => {
            if let Some((x, y)) = at() {
                then(h, with(|a| a.motion(x, y)));
            }
        }
        WM_MOUSELEAVE => {
            with(|a| {
                a.inside = false;
                a.dirty();
            });
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            unsafe { SetCapture(h) };
            let t = with(|a| {
                a.mouse = (l.0 as i16 as f32 / a.k, (l.0 >> 16) as i16 as f32 / a.k);
                a.aim();
                a.press(m == WM_LBUTTONDBLCLK)
            });
            if !matches!(t, None | Some(Then::Nothing)) {
                let _ = unsafe { ReleaseCapture() };
            }
            then(h, t);
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
            with(App::release);
        }
        WM_RBUTTONUP => {
            let t = with(|a| {
                a.mouse = (l.0 as i16 as f32 / a.k, (l.0 >> 16) as i16 as f32 / a.k);
                a.aim();
                a.leave_edit();
                match a.hit().map(|h| h.1) {
                    Some(Hit::Row(i)) if down(VK_SHIFT) && a.tabs[a.tab].zip.is_none() => {
                        a.tabs[a.tab].pick(i, false, false);
                        Then::Shell(a.tabs[a.tab].chosen())
                    }
                    Some(Hit::Row(i)) => Then::Context(Some(i)),
                    Some(Hit::Blank) => Then::Context(None),
                    Some(Hit::Go(p)) if a.beside() => Then::Side(p),
                    _ => Then::Nothing,
                }
            });
            then(h, t);
        }
        WM_MBUTTONUP => {
            with(App::aim);
            let t = with(|a| match a.hit().map(|h| h.1) {
                Some(Hit::Tab(i) | Hit::TabClose(i)) => a.close_tab(i),
                Some(Hit::Go(p)) => {
                    a.open_tab(p);
                    Then::Nothing
                }
                Some(Hit::Row(i)) if a.tabs[a.tab].at(i).is_some_and(|e| e.dir) => {
                    a.tabs[a.tab].only(i);
                    a.open(true);
                    Then::Nothing
                }
                _ => Then::Nothing,
            });
            then(h, t);
        }
        WM_XBUTTONUP => {
            with(|a| a.back((w.0 >> 16) & 0xFFFF == 2));
        }
        WM_MOUSEWHEEL => {
            let n = (w.0 >> 16) as i16 as f32 / 120.0;
            with(|a| {
                if a.beside() && a.side_room > 0.0 {
                    a.side = (a.side - n * 60.0).clamp(0.0, a.side_room);
                    a.dirty();
                } else if a.tabs[a.tab].twin.as_ref().is_some_and(|t| a.far_box(t.right).has(a.mouse.0, a.mouse.1)) {
                    a.across(|a| a.wheel(n));
                } else {
                    a.wheel(n);
                }
            });
        }
        WM_KEYDOWN if w.0 as u16 == VK_Z.0 && l.0 >> 30 & 1 == 1 && down(VK_CONTROL) => {}
        WM_KEYDOWN => then(h, with(|a| a.key(VIRTUAL_KEY(w.0 as u16), false))),
        WM_SYSKEYDOWN if matches!(VIRTUAL_KEY(w.0 as u16), VK_LEFT | VK_RIGHT | VK_UP | VK_RETURN) => then(h, with(|a| a.key(VIRTUAL_KEY(w.0 as u16), true))),
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32) {
                with(|a| a.letter(c));
            }
        }
        WM_DROPFILES => {
            let d = HDROP(w.0 as *mut _);
            let v = ops::dropped(d);
            let mut p = POINT::default();
            unsafe {
                let _ = DragQueryPoint(d, &mut p);
                DragFinish(d);
            }
            with(|a| {
                a.mouse = (p.x as f32 / a.k, p.y as f32 / a.k);
                let far = a.aim();
                a.dropped(v);
                if far {
                    a.switch();
                }
            });
        }
        bus::VISIT => {
            let p = unsafe { Box::from_raw(l.0 as *mut PathBuf) };
            with(|a| {
                if !p.as_os_str().is_empty() {
                    a.land(*p);
                }
            });
            unsafe {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindow(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
            }
        }
        bus::WALL => {
            with(|a| a.reglass());
        }
        bus::LOOK => {
            with(App::relook);
        }
        bus::PREFS => {
            with(App::prefer);
        }
        bus::FILES => {
            with(|a| {
                if a.focus != Focus::Rename && (a.bin() || !a.tabs[a.tab].flat()) {
                    a.reload();
                }
                a.across(|a| {
                    if a.bin() || !a.tabs[a.tab].flat() {
                        a.reload();
                    }
                });
            });
        }
        WM_CLOSE => {
            with(App::closing);
            let _ = unsafe { DestroyWindow(h) };
        }
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}
