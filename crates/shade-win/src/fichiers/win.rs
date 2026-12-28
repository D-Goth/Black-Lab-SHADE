use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

use shade_core::config::{ACCENTS, Config, Glass, TINTS};
use shade_core::files::{Entry, FilesConfig, Sort, extension, fold, valid_name};
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::paint::{Color, Font};
use shade_core::ui::{Box2, Brush, Edit, Frame};
use shade_win::screen::Monitor;
use shade_win::sys;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::ops::{self, Job};
use crate::scan::{self, Ask, News, Post, Preview, Volume};
use crate::tab::{State, Tab};
use crate::view::Hit;

const CLASS: PCWSTR = w!("ShadeFichiers");
const FIOLE: &[u8] = include_bytes!("../../../../assets/img/fiole.png");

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
    Context(Option<usize>),
    Settings,
    Shell(Vec<PathBuf>),
    Quit,
    Send(WPARAM),
    Min,
}

// [FEN-04]
pub struct App {
    pub hwnd: HWND,
    pub frame: Frame,
    pub brush: Brush,
    pub k: f32,
    pub glass: Glass,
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
    pub places: Vec<(String, &'static str, PathBuf)>,
    pub volumes: Vec<Volume>,
    pub cut_paths: HashSet<PathBuf>,
    pub preview: Preview,
    pub bar: Option<f32>,
    back: Option<(Backdrop, Monitor)>,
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
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

// [FEN-05]
fn argument() -> Option<PathBuf> {
    let a = std::env::args().nth(1)?;
    let a = a.trim_matches('"').trim();
    if a.is_empty() {
        return None;
    }
    Some(PathBuf::from(if a.ends_with(':') { format!("{a}\\") } else { a.to_string() }))
}

// [FEN-06]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let path = argument();
        if std::env::var_os("SHADE_REGLAGES").is_none()
            && let Ok(h) = FindWindowW(CLASS, None)
        {
            let t: Vec<u16> = path.map(|p| p.to_string_lossy().encode_utf16().collect()).unwrap_or_default();
            let d = COPYDATASTRUCT { dwData: 1, cbData: (t.len() * 2) as u32, lpData: t.as_ptr() as *mut _ };
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
            SendMessageW(h, WM_COPYDATA, None, Some(LPARAM(&raw const d as isize)));
            return Ok(());
        }
        OleInitialize(None)?;
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            hIcon: CreateIconFromResourceEx(FIOLE, true, 0x0003_0000, 32, 32, LR_DEFAULTCOLOR).unwrap_or_default(),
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
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const round).cast(), 4);
        DragAcceptFiles(hwnd, true);
        let big = cfg.agrandie;
        let app = App::new(hwnd, k, cfg, config, path.unwrap_or_default())?;
        APP.with(|a| *a.borrow_mut() = Some(app));
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER);
        with(App::resize);
        let _ = ShowWindow(hwnd, if big { SW_SHOWMAXIMIZED } else { SW_SHOW });
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    Ok(())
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
    .collect()
}

impl App {
    fn new(hwnd: HWND, k: f32, cfg: FilesConfig, config: Option<PathBuf>, path: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let (post, rx) = Post::new(hwnd);
        let glass = sys::config_path().and_then(|p| Config::load(&p).ok()).map(|c| c.verre).unwrap_or_default();
        let mut a = Self {
            hwnd,
            frame: Frame::new(1, 1),
            brush: Brush::new(Font::sans()?.with_fallback(ops::fallback)),
            k,
            dark_text: text_is_dark(&glass, None),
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
            places: places(),
            volumes: Vec::new(),
            cut_paths: HashSet::new(),
            preview: Preview::default(),
            bar: None,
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
        };
        scan::volumes(a.post.clone());
        a.open_tab(path);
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
    fn reglass(&self) {
        if self.glass.actif {
            let mut r = RECT::default();
            let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
            scan::glass(self.post.clone(), self.glass.flou.max(8.0), ((r.left + r.right) / 2, (r.top + r.bottom) / 2), self.busy.clone());
        }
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
        }
        self.dirty();
    }

    fn limit(&self) -> f32 {
        (self.tabs[self.tab].view.len() as f32 * self.cfg.hauteur_ligne - self.list_box().h).max(0.0)
    }

    fn clamp(&mut self) {
        let m = self.limit();
        let t = &mut self.tabs[self.tab];
        t.aim = t.aim.clamp(0.0, m);
        t.scroll = t.scroll.clamp(0.0, m);
    }

    // [FEN-11]
    fn paint(&mut self) {
        let t = &mut self.tabs[self.tab];
        let gap = t.aim - t.scroll;
        let moving = gap.abs() > 0.4;
        t.scroll = if moving { t.scroll + gap * 0.28 } else { t.aim };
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
        self.reload();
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
        let (dir, want) = if !p.as_os_str().is_empty() && p.is_file() {
            (p.parent().map(Path::to_path_buf).unwrap_or_default(), p.file_name().map(|n| n.to_string_lossy().into_owned()))
        } else {
            (p, None)
        };
        let t = &mut self.tabs[self.tab];
        let old = std::mem::replace(&mut t.path, dir);
        if keep && (old != t.path || t.search.is_some()) {
            t.wanted = old.strip_prefix(&t.path).ok().and_then(|r| r.components().next()).map(|c| c.as_os_str().to_string_lossy().into_owned());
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
        let p = t.path.clone();
        let _ = self.watch.send(p.clone());
        if p.as_os_str().is_empty() {
            t.fresh = None;
            self.home();
        } else {
            scan::list(self.post.clone(), id, self.live.clone(), p);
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
        let (s, d, h) = (self.cfg.tri, self.cfg.decroissant, self.cfg.caches);
        self.tabs[self.tab].arrange(s, d, h);
        self.sorted = Instant::now();
        self.after();
    }

    fn after(&mut self) {
        self.clamp();
        self.peek();
        self.dirty();
    }

    // [FEN-16]
    fn news(&mut self) {
        let mut sort = false;
        while let Ok(n) = self.rx.try_recv() {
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
                News::Done(id, r) => {
                    if let Some(t) = self.tabs.get_mut(self.tab).filter(|t| t.id == id) {
                        if let Some(f) = t.fresh.take() {
                            t.all = f;
                        }
                        t.state = match r {
                            Ok(()) => State::Ready,
                            Err(e) => {
                                t.all.clear();
                                State::Failed(e)
                            }
                        };
                        let names: HashSet<Box<str>> = t.all.iter().map(|e| e.name.clone()).filter(|n| t.picked.contains(n)).collect();
                        t.picked = names;
                        sort = true;
                    }
                }
                News::Changed(p) => {
                    if self.tabs[self.tab].path == p && self.focus != Focus::Rename {
                        self.peeked = None;
                        self.reload();
                    }
                }
                News::Volumes(v) => {
                    let new = v.len() != self.volumes.len();
                    self.volumes = v;
                    if self.tabs[self.tab].path.as_os_str().is_empty() && (new || self.tabs[self.tab].all.is_empty()) {
                        self.home();
                    }
                    self.dirty();
                }
                News::Preview(id, p) => {
                    if id == self.peek.1.load(Ordering::Relaxed) {
                        self.preview = p;
                        self.dirty();
                    }
                }
                News::Glass(b) => {
                    self.back = *b;
                    self.dark_text = text_is_dark(&self.glass, self.back.as_ref().map(|b| &b.0));
                    self.based = None;
                    self.dirty();
                }
            }
        }
        if sort {
            self.arrange();
        }
    }

    // [FEN-17]
    fn peek(&mut self) {
        if !self.cfg.apercu {
            return;
        }
        let t = &self.tabs[self.tab];
        let cur = t.current().filter(|e| t.picked.len() == 1 && t.picked.contains(&e.name));
        let want = cur.map(|e| t.full(e)).filter(|_| !t.path.as_os_str().is_empty());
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
        let (rh, h) = (self.cfg.hauteur_ligne, self.list_box().h);
        let t = &mut self.tabs[self.tab];
        let y = t.focus as f32 * rh;
        if y < t.aim {
            t.aim = y;
        } else if y + rh > t.aim + h {
            t.aim = y + rh - h;
        }
        self.after();
    }

    // [FEN-18]
    fn open(&mut self, new_tab: bool) {
        let t = &self.tabs[self.tab];
        let v: Vec<(PathBuf, bool)> = t.view.iter().map(|i| &t.all[*i as usize]).filter(|e| t.picked.contains(&e.name)).map(|e| (t.full(e), e.dir)).collect();
        let many = v.len() > 1 || new_tab;
        for (p, dir) in v.into_iter().take(20) {
            let p = if dir {
                Some(p)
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

    fn start(&self, p: &Path) -> Option<PathBuf> {
        ops::launch(self.hwnd, p, PCWSTR::null(), None, None);
        None
    }

    fn follow(&self, p: &Path) -> Option<PathBuf> {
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
        if q.trim().is_empty() || t.path.as_os_str().is_empty() {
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
        let Some(e) = t.current().filter(|_| !t.path.as_os_str().is_empty()) else { return };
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
        if t.path.as_os_str().is_empty() || t.search.is_some() {
            return;
        }
        let (stem, ext) = if dir { ("Nouveau dossier", "") } else { ("Nouveau fichier", ".txt") };
        for i in 1..1000 {
            let n = if i == 1 { format!("{stem}{ext}") } else { format!("{stem} ({i}){ext}") };
            let p = t.path.join(&n);
            let r = if dir { std::fs::create_dir(&p) } else { std::fs::File::create_new(&p).map(|_| ()) };
            match r {
                Ok(()) => {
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
        let v = self.tabs[self.tab].chosen();
        if !v.is_empty() && !self.tabs[self.tab].path.as_os_str().is_empty() && ops::copy(self.hwnd, &v, cut).is_ok() {
            self.cut_paths = if cut { v.into_iter().collect() } else { HashSet::new() };
            self.dirty();
        }
    }

    fn paste(&mut self) {
        let p = self.tabs[self.tab].path.clone();
        if !p.as_os_str().is_empty() {
            self.cut_paths.clear();
            ops::paste(self.hwnd, &p);
        }
    }

    fn remove(&mut self, forever: bool) {
        let v = self.tabs[self.tab].chosen();
        if !v.is_empty() && !self.tabs[self.tab].path.as_os_str().is_empty() {
            ops::run(self.hwnd, if forever { Job::Erase(v) } else { Job::Trash(v) });
        }
    }

    fn terminal(&self) {
        let p = &self.tabs[self.tab].path;
        if !p.as_os_str().is_empty() {
            ops::launch(self.hwnd, Path::new("cmd.exe"), PCWSTR::null(), None, Some(p));
        }
    }

    // [FEN-22]
    fn typed_path(&mut self) {
        let t = self.path_edit.text();
        let t = t.trim().trim_matches('"');
        self.focus = Focus::List;
        let mut full = String::new();
        let mut rest = t;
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
            Hit::Back => self.back(false),
            Hit::Next => self.back(true),
            Hit::Up => self.up(),
            Hit::Refresh => self.reload(),
            Hit::Go(p) if ctrl => self.open_tab(p),
            Hit::Go(p) => self.go(p, true),
            Hit::PathBox => self.edit_path(),
            Hit::Filter => {
                self.focus = Focus::Filter;
                self.tabs[self.tab].filter.all();
            }
            Hit::FilterClear => self.unfilter(),
            Hit::Column(s) => {
                self.cfg.decroissant = if self.cfg.tri == s { !self.cfg.decroissant } else { matches!(s, Sort::Date | Sort::Taille) };
                self.cfg.tri = s;
                self.save();
                self.arrange();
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
            Hit::Menu => return Then::Settings,
            Hit::Min => return Then::Min,
            Hit::Max => return Then::Send(WPARAM(if self.maxed { SC_RESTORE } else { SC_MAXIMIZE } as usize)),
            Hit::Close => return Then::Quit,
            _ => {}
        }
        Then::Nothing
    }

    fn edit_path(&mut self) {
        self.path_edit = Edit::new(&self.tabs[self.tab].path.display().to_string());
        self.path_edit.all();
        self.focus = Focus::Path;
        self.dirty();
    }

    // [FEN-25]
    fn slide(&mut self) {
        let l = self.list_box();
        let full = self.tabs[self.tab].view.len() as f32 * self.cfg.hauteur_ligne;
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
        self.dirty();
        if let Some((a, b, ..)) = self.press
            && (x - a).hypot(y - b) > 6.0
            && !self.tabs[self.tab].path.as_os_str().is_empty()
        {
            self.press = None;
            return Then::Drag(self.tabs[self.tab].chosen());
        }
        Then::Nothing
    }

    fn release(&mut self) {
        self.bar = None;
        if let Some((_, _, i, true)) = self.press.take() {
            self.tabs[self.tab].only(i);
            self.after();
        }
        self.dirty();
    }

    // [FEN-26]
    fn wheel(&mut self, notches: f32) {
        if down(VK_CONTROL) {
            self.cfg.hauteur_ligne = (self.cfg.hauteur_ligne + notches.signum() * 2.0).clamp(22.0, 64.0);
            self.cfg.texte = (self.cfg.hauteur_ligne * 0.44).clamp(11.0, 20.0);
            self.save();
        } else {
            self.tabs[self.tab].aim -= notches * self.cfg.hauteur_ligne * 3.0;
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
        let page = (self.list_box().h / self.cfg.hauteur_ligne) as usize;
        let n = self.tabs[self.tab].view.len();
        let f = self.tabs[self.tab].focus;
        let to = match k {
            VK_UP if !alt => Some(f.saturating_sub(1)),
            VK_DOWN if !alt => Some(if self.tabs[self.tab].picked.is_empty() && f == 0 { 0 } else { f + 1 }),
            VK_PRIOR => Some(f.saturating_sub(page.max(1))),
            VK_NEXT => Some(f + page.max(1)),
            VK_HOME => Some(0),
            VK_END => Some(usize::MAX),
            _ => None,
        };
        if let Some(i) = to {
            if n > 0 {
                let t = &mut self.tabs[self.tab];
                let i = i.min(n - 1);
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
                    self.arrange();
                }
                VK_N if shift => self.create(true),
                _ => {}
            },
            _ => {}
        }
        Then::Nothing
    }

    fn properties(&self) {
        let t = &self.tabs[self.tab];
        let v = t.chosen();
        let p = v.first().unwrap_or(&t.path);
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
            Some(Hit::Go(p)) => to = p,
            _ => {}
        }
        let v: Vec<PathBuf> = v.into_iter().filter(|p| p.parent() != Some(&to) && *p != to).collect();
        if v.is_empty() || to.as_os_str().is_empty() {
            return;
        }
        let same = v.iter().all(|p| p.components().next() == to.components().next());
        let mv = if down(VK_CONTROL) { false } else { same || down(VK_SHIFT) };
        ops::run(self.hwnd, if mv { Job::Move(v, to) } else { Job::Copy(v, to) });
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

// [FEN-31]
fn popup(hwnd: HWND, items: &[(&str, bool, bool)]) -> usize {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return 0 };
        for (i, (t, on, check)) in items.iter().enumerate() {
            if t.is_empty() {
                let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
            } else {
                let f = if *on { MF_STRING } else { MF_GRAYED } | if *check { MF_CHECKED } else { MF_STRING };
                let _ = AppendMenuW(m, f, i + 1, &HSTRING::from(*t));
            }
        }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, hwnd, None).0;
        let _ = DestroyMenu(m);
        r as usize
    }
}

// [FEN-32]
fn context(hwnd: HWND, row: Option<usize>) {
    let Some((n, dir, home, search, multi)) = with(|a| {
        if let Some(i) = row {
            let t = &mut a.tabs[a.tab];
            if !t.at(i).is_some_and(|e| t.picked.contains(&e.name)) {
                t.pick(i, false, false);
            }
        }
        a.after();
        let t = &a.tabs[a.tab];
        (t.picked.len(), t.current().is_some_and(|e| e.dir), t.path.as_os_str().is_empty(), t.search.is_some(), t.picked.len() > 1)
    }) else {
        return;
    };
    let _ = unsafe { UpdateWindow(hwnd) };
    if row.is_some() && n > 0 {
        let v = [
            ("Ouvrir\tEntrée", true, false),
            ("Ouvrir dans un nouvel onglet\tCtrl+Entrée", dir, false),
            ("Ouvrir avec…", !dir && !multi, false),
            ("", true, false),
            ("Couper\tCtrl+X", !home, false),
            ("Copier\tCtrl+C", !home, false),
            ("Copier le chemin", true, false),
            ("", true, false),
            ("Renommer\tF2", !home && !multi, false),
            ("Supprimer\tSuppr", !home, false),
            ("", true, false),
            ("Ajouter aux favoris", dir && !multi && !home, false),
            ("Menu Windows complet…", true, false),
            ("Propriétés\tAlt+Entrée", true, false),
        ];
        let r = popup(hwnd, &v);
        if r == 13 {
            if let Some(v) = with(|a| a.tabs[a.tab].chosen()) {
                shell(hwnd, &v);
            }
            return;
        }
        with(|a| match r {
            1 => a.open(false),
            2 => a.open(true),
            3 => a.tabs[a.tab].chosen().first().into_iter().for_each(|p| ops::launch(hwnd, p, w!("openas"), None, None)),
            5 => a.copy(true),
            6 => a.copy(false),
            7 => {
                let t = a.tabs[a.tab].chosen().iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\r\n");
                let _ = ops::copy_text(hwnd, &t);
            }
            9 => a.rename(),
            10 => a.remove(false),
            12 => {
                let v = a.tabs[a.tab].chosen();
                a.cfg.favoris.extend(v.iter().map(|p| p.display().to_string()));
                a.cfg.favoris.dedup();
                a.save();
                a.dirty();
            }
            14 => a.properties(),
            _ => {}
        });
    } else {
        let ok = !home && !search;
        let v = [
            ("Nouveau dossier\tCtrl+Maj+N", ok, false),
            ("Nouveau fichier texte", ok, false),
            ("Coller\tCtrl+V", ok && ops::can_paste(), false),
            ("", true, false),
            ("Invite de commandes ici", !home, false),
            ("Actualiser\tF5", true, false),
            ("Propriétés", !home, false),
        ];
        let r = popup(hwnd, &v);
        with(|a| match r {
            1 => a.create(true),
            2 => a.create(false),
            3 => a.paste(),
            5 => a.terminal(),
            6 => a.reload(),
            7 => a.properties(),
            _ => {}
        });
    }
}

fn shell(hwnd: HWND, v: &[PathBuf]) {
    if let Err(e) = ops::shell_menu(hwnd, v)
        && e.code() != E_ABORT
        && e.code().0 as u32 != 0x8007_04C7
    {
        sys::alert(&e.message());
    }
}

// [FEN-33]
fn settings(hwnd: HWND) {
    let Some((g, c, fav)) = with(|a| {
        let p = a.tabs[a.tab].path.display().to_string();
        (a.glass.clone(), a.cfg.clone(), a.cfg.favoris.iter().position(|f| *f == p))
    }) else {
        return;
    };
    let on = ops::is_default();
    let mut v: Vec<(&str, bool, bool)> = vec![
        ("Fichiers cachés\tCtrl+H", true, c.caches),
        ("Panneau d’aperçu", true, c.apercu),
        ("Effet de verre", true, g.actif),
        (if fav.is_some() { "Retirer ce dossier des favoris" } else { "Ajouter ce dossier aux favoris" }, true, false),
        ("", true, false),
        ("Ouvrir les dossiers et Win+E avec SHADE", true, on),
        ("", true, false),
    ];
    let first = v.len();
    v.extend(ACCENTS.iter().map(|(n, h)| (*n, true, g.accent.eq_ignore_ascii_case(h))));
    v.push(("", true, false));
    let second = v.len();
    v.extend(TINTS.iter().map(|(n, h)| (*n, true, g.teinte.eq_ignore_ascii_case(h))));
    v.push(("", true, false));
    let third = v.len();
    const HARD: [(&str, f32); 5] = [("Verre très clair", 25.0), ("Verre clair", 45.0), ("Verre fumé", 62.0), ("Verre sombre", 80.0), ("Opaque", 100.0)];
    v.extend(HARD.iter().map(|(n, h)| (*n, true, (g.durete - h).abs() < 3.0)));
    let Some(r) = popup(hwnd, &v).checked_sub(1) else { return };
    if r == 5 {
        if let Err(e) = ops::set_default(!on) {
            sys::alert(&e.message());
        }
        return;
    }
    with(|a| {
        match r {
            0 => a.cfg.caches = !c.caches,
            1 => a.cfg.apercu = !c.apercu,
            3 => match fav {
                Some(i) => {
                    a.cfg.favoris.remove(i);
                }
                None => {
                    let p = a.tabs[a.tab].path.display().to_string();
                    if !p.is_empty() {
                        a.cfg.favoris.push(p);
                    }
                }
            },
            _ => {
                if r == 2 {
                    a.glass.actif = !g.actif;
                } else if r >= third {
                    a.glass.durete = HARD[r - third].1;
                } else if r >= second {
                    a.glass.teinte = TINTS[r - second].1.into();
                } else if r >= first {
                    a.glass.accent = ACCENTS[r - first].1.into();
                }
                if let Some(p) = sys::config_path()
                    && let Ok(mut c) = Config::load(&p)
                {
                    c.verre = a.glass.clone();
                    let _ = c.save(&p);
                }
                a.dark_text = text_is_dark(&a.glass, a.back.as_ref().map(|b| &b.0));
                a.based = None;
                if a.back.is_none() {
                    a.reglass();
                }
            }
        }
        a.save();
        a.arrange();
    });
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
        Then::Context(r) => context(hwnd, r),
        Then::Settings => settings(hwnd),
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
    if matches!(m, WM_INITMENUPOPUP | WM_DRAWITEM | WM_MEASUREITEM)
        && let Some(c) = ops::MENU.take()
    {
        let _ = unsafe { c.HandleMenuMsg(m, w, l) };
        ops::MENU.set(Some(c));
        return LRESULT(0);
    }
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
            with(|a| {
                a.active = w.0 & 0xFFFF != 0;
                a.dirty();
            });
        }
        WM_SETTINGCHANGE if w.0 == SPI_SETDESKWALLPAPER.0 as usize => {
            with(|a| a.reglass());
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
                a.leave_edit();
                match a.hit().map(|h| h.1) {
                    Some(Hit::Row(i)) if down(VK_SHIFT) => {
                        a.tabs[a.tab].pick(i, false, false);
                        Then::Shell(a.tabs[a.tab].chosen())
                    }
                    Some(Hit::Row(i)) => Then::Context(Some(i)),
                    Some(Hit::Blank) => Then::Context(None),
                    _ => Then::Nothing,
                }
            });
            then(h, t);
        }
        WM_MBUTTONUP => {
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
            with(|a| a.wheel((w.0 >> 16) as i16 as f32 / 120.0));
        }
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
                a.dropped(v);
            });
        }
        WM_COPYDATA => {
            let d = unsafe { &*(l.0 as *const COPYDATASTRUCT) };
            if d.dwData == 1 {
                let t = if d.lpData.is_null() {
                    String::new()
                } else {
                    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(d.lpData.cast(), d.cbData as usize / 2) })
                };
                with(|a| a.open_tab(PathBuf::from(t)));
                unsafe {
                    if IsIconic(h).as_bool() {
                        let _ = ShowWindow(h, SW_RESTORE);
                    }
                    let _ = SetForegroundWindow(h);
                }
                return LRESULT(1);
            }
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
