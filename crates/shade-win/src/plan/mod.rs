use std::cell::RefCell;
use std::collections::HashSet;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Instant;

use shade_core::archive::ArchiveError;
use shade_core::desk::{DeskConfig, place};
use shade_core::files::natural;
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::ui::{Box2, Brush, Frame};
use shade_win::look::{self, Look};
use shade_win::menu::{self, Place, Row};
use shade_win::screen::{self, Monitor, Wallpaper};
use shade_win::{bus, fond, police, prompt, shell, sys};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryPoint, FOLDERID_Desktop, FOLDERID_PublicDesktop, HDROP};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use super::bureau::forms;
use super::dock::{app::WAKE, apps, bar::Icons};
use super::fichiers::annuler;
use super::fichiers::outils::{self, Tool};
use super::fichiers::work::{self, Task};
use super::fichiers::{self, ops};
use super::{host, images, lecteur, reglages, session, trace};

pub const CLASS: PCWSTR = w!("ShadePlan");
// [PLA-13]
const SINK: u32 = WM_APP + 28;
const AGAIN: u32 = WM_APP + 29;
const PC: &str = "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}";
use shade_core::net::BIN;

// [PLA-01]
#[derive(Debug, Clone, PartialEq)]
struct Item {
    name: String,
    path: PathBuf,
    dir: bool,
}

struct Screen {
    hwnd: HWND,
    monitor: Monitor,
    base: Option<Vec<u32>>,
    wall: Wallpaper,
}

// [PLA-02]
struct Plan {
    screens: Vec<Screen>,
    items: Vec<Item>,
    spots: Vec<(u16, u16)>,
    cfg: DeskConfig,
    path: Option<PathBuf>,
    icons: Icons,
    brush: Brush,
    accent: Color,
    round: f32,
    picked: HashSet<PathBuf>,
    over: Option<usize>,
    press: Option<(f32, f32, bool)>,
    band: Option<(f32, f32, f32, f32)>,
    used: Instant,
}

thread_local! {
    static PLAN: RefCell<Option<Plan>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Plan) -> R) -> Option<R> {
    PLAN.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

fn folder() -> PathBuf {
    ops::known(&FOLDERID_Desktop).unwrap_or_default()
}

// [PLA-03]
fn number(key: &str, name: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_REG_DWORD, None, Some((&raw mut v).cast()), Some(&mut n)) };
    r.is_ok().then_some(v)
}

fn special(id: &str, default: bool) -> bool {
    number("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\HideDesktopIcons\\NewStartPanel", &id[2..]).map_or(default, |v| v == 0)
}

fn list() -> Vec<Item> {
    let mut v = Vec::new();
    for d in [Some(folder()), ops::known(&FOLDERID_PublicDesktop)].into_iter().flatten() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.file_attributes() & 0x6 != 0 {
                continue;
            }
            let full = e.file_name().to_string_lossy().into_owned();
            let lower = full.to_lowercase();
            let name = if lower.ends_with(".lnk") || lower.ends_with(".url") { full[..full.len() - 4].to_string() } else { full };
            v.push(Item { name, path: e.path(), dir: m.is_dir() });
        }
    }
    v.sort_by(|a, b| b.dir.cmp(&a.dir).then_with(|| natural(&a.name, &b.name)));
    for (id, name, default) in [(BIN, "Corbeille", true), (PC, "Ce PC", false)] {
        if special(id, default) {
            v.insert(0, Item { name: name.into(), path: id.into(), dir: false });
        }
    }
    v
}

// [PLA-04]
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        OleInitialize(None)?;
        let class = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None)?.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        RegisterClassW(&class);
        let screens = open_screens()?;
        let root = screens.first().ok_or("aucun écran")?.hwnd;
        let path = sys::config_path().map(|p| p.with_file_name("bureau.json"));
        let mut p = Plan {
            items: Vec::new(),
            spots: Vec::new(),
            cfg: path.as_deref().map(DeskConfig::load).unwrap_or_default(),
            path,
            icons: Icons::new(apps::painter(root)),
            brush: police::brush().ok_or("police introuvable")?,
            accent: Color::hex(&look::config().verre.accent).unwrap_or(Color::WHITE),
            round: look::config().verre.arrondi,
            picked: HashSet::new(),
            over: None,
            press: None,
            band: None,
            used: Instant::now(),
            screens,
        };
        p.reload();
        let all: Vec<HWND> = p.screens.iter().map(|s| s.hwnd).collect();
        PLAN.with(|a| *a.borrow_mut() = Some(p));
        for h in all {
            let _ = ShowWindow(h, SW_SHOWNA);
        }
        DragAcceptFiles(root, true);
        SetTimer(Some(root), 1, 1500, None);
        let hook = session::alone().then(|| {
            session::uncover();
            SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(session::shown), 0, 0, WINEVENT_OUTOFCONTEXT)
        });
        host::root(host::Part::Desk, root);
        bus::join(root);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        if let Some(h) = hook {
            let _ = UnhookWinEvent(h);
        }
        bus::leave(root);
        if let Some(p) = PLAN.with(|a| a.borrow_mut().take()) {
            p.screens.iter().for_each(|s| {
                let _ = DestroyWindow(s.hwnd);
            });
        }
    }
    Ok(())
}

fn open_screens() -> windows::core::Result<Vec<Screen>> {
    let inst = unsafe { GetModuleHandleW(None)? };
    screen::monitors()
        .into_iter()
        .map(|m| {
            let (w, h) = m.size();
            let (ex, r) = (WS_EX_TOOLWINDOW, m.rect);
            let hwnd = unsafe { CreateWindowExW(ex, CLASS, w!("Bureau SHADE"), WS_POPUP, r.left, r.top, w, h, None, None, Some(inst.into()), None)? };
            Ok(Screen { hwnd, monitor: m, base: None, wall: Wallpaper::default() })
        })
        .collect()
}

impl Plan {
    fn k(&self) -> f32 {
        self.screens[0].monitor.dpi
    }

    fn grid(&self) -> (u16, u16, f32, f32) {
        let (m, k) = (&self.screens[0].monitor, self.k());
        let (w, h) = ((m.rect.right - m.rect.left) as f32 - 16.0 * k, (m.rect.bottom - m.rect.top) as f32 - 100.0 * k);
        ((w / (96.0 * k)) as u16, (h / (104.0 * k)) as u16, 96.0 * k, 104.0 * k)
    }

    // [PLA-14]
    fn hidden(&self) -> bool {
        self.cfg.masquees.unwrap_or_else(|| number("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "HideIcons") == Some(1))
    }

    // [PLA-05]
    fn reload(&mut self) {
        let v = if self.hidden() { Vec::new() } else { list() };
        if v != self.items || self.spots.is_empty() {
            self.items = v;
            self.arrange();
        }
    }

    fn arrange(&mut self) {
        let (c, r, ..) = self.grid();
        let names: Vec<String> = self.items.iter().map(|i| i.path.to_string_lossy().into_owned()).collect();
        self.spots = place(&names, &self.cfg.places, c, r);
        self.dirty();
    }

    fn save(&mut self) {
        if let Some(p) = &self.path
            && let Err(e) = self.cfg.save(p)
        {
            sys::alert(&e.to_string());
        }
    }

    fn cell(&self, i: usize) -> Box2 {
        let (.., w, h) = self.grid();
        let (c, r) = self.spots.get(i).copied().unwrap_or_default();
        Box2::new(8.0 * self.k() + c as f32 * w, 8.0 * self.k() + r as f32 * h, w, h)
    }

    fn at(&self, x: f32, y: f32) -> Option<usize> {
        (0..self.items.len()).find(|i| self.cell(*i).inset(6.0 * self.k()).has(x, y))
    }

    fn dirty(&self) {
        let _ = unsafe { InvalidateRect(Some(self.screens[0].hwnd), None, false) };
    }

    // [PLA-16]
    fn picture(&self, n: usize, all: &[Monitor]) -> Vec<u32> {
        let from = Instant::now();
        let (v, ok) = screen::picture_of(&all[n], all);
        let s = &self.screens[n];
        let state = if ok { "dessiné" } else { "illisible" };
        trace::note(&format!("fond de l’écran {} {state} en {} ms : {} (position {})", n + 1, from.elapsed().as_millis(), s.wall.path, s.wall.position));
        v
    }

    // [PLA-06]
    fn paint(&mut self, h: HWND) {
        let all: Vec<Monitor> = self.screens.iter().map(|s| s.monitor.clone()).collect();
        let Some(n) = self.screens.iter().position(|s| s.hwnd == h) else { return };
        let (w, hh) = all[n].size();
        self.used = Instant::now();
        let base = self.screens[n].base.take().unwrap_or_else(|| self.picture(n, &all));
        let mut f = Frame::new(w, hh);
        if base.len() == f.px.len() {
            f.px.copy_from_slice(&base);
        }
        self.screens[n].base = Some(base);
        if n == 0 {
            self.draw(&mut f);
        }
        let i = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -hh,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut ps = PAINTSTRUCT::default();
        unsafe {
            let dc = BeginPaint(h, &mut ps);
            SetDIBitsToDevice(dc, 0, 0, w as u32, hh as u32, 0, 0, 0, hh as u32, f.px.as_ptr().cast(), &i, DIB_RGB_COLORS);
            let _ = EndPaint(h, &ps);
        }
    }

    // [PLA-07]
    fn draw(&mut self, f: &mut Frame) {
        let k = self.k();
        let (white, shade) = (Color::WHITE, Color { r: 0, g: 0, b: 0, a: 0.55 });
        for i in 0..self.items.len() {
            let c = self.cell(i).inset(3.0 * k);
            let it = self.items[i].clone();
            let on = self.picked.contains(&it.path);
            if on || self.over == Some(i) {
                f.round(&mut self.brush, c, 0.5 * self.round * k, if on { self.accent.alpha(0.34) } else { white.alpha(0.1) });
            }
            let s = (48.0 * k).round();
            let (x, y) = (c.x + (c.w - s) / 2.0, c.y + 6.0 * k);
            let key = it.path.to_string_lossy().into_owned();
            let path = key.clone();
            if let Some(p) = self.icons.get(&key, s as u32, || path) {
                f.image(p, x, y);
            }
            let (a, b) = self.brush.wrap(&it.name, 12.5 * k, c.w - 6.0 * k);
            for (n, t) in [a, b].into_iter().enumerate() {
                let (tx, ty) = (c.x + c.w / 2.0, y + s + (17.0 + 15.0 * n as f32) * k);
                for (dx, dy) in [(1.0, 1.0), (-1.0, 1.0), (0.0, 2.0)] {
                    f.text(&mut self.brush, tx + dx, ty + dy, 12.5 * k, &t, Align::Center, false, shade);
                }
                f.text(&mut self.brush, tx, ty, 12.5 * k, &t, Align::Center, false, white);
            }
        }
        if let Some(b) = self.band_box() {
            f.fill(b, self.accent.alpha(0.2));
        }
    }

    fn band_box(&self) -> Option<Box2> {
        self.band.map(|(a, b, c, d)| Box2::new(a.min(c), b.min(d), (a - c).abs(), (b - d).abs()))
    }

    fn chosen(&self) -> Vec<PathBuf> {
        self.items.iter().filter(|i| self.picked.contains(&i.path) && !virtual_(&i.path)).map(|i| i.path.clone()).collect()
    }

    // [PLA-08]
    fn moved(&mut self, x: f32, y: f32, v: &[PathBuf]) {
        let (cols, rows, w, h) = self.grid();
        let base = ((x / w) as u16, (y / h) as u16);
        for (n, p) in v.iter().enumerate() {
            let to = (base.0 + (base.1 + n as u16) / rows.max(1), (base.1 + n as u16) % rows.max(1));
            if to.0 < cols {
                self.cfg.places.retain(|_, q| *q != to);
                self.cfg.places.insert(p.to_string_lossy().into_owned(), to);
            }
        }
        self.save();
        self.arrange();
    }

    fn tick(&mut self) {
        self.reload();
        session::uncover();
        if self.used.elapsed().as_secs() >= 20 {
            self.screens.iter_mut().for_each(|s| s.base = None);
        }
        self.walls();
    }

    // [PLA-15]
    fn walls(&mut self) {
        for s in &mut self.screens {
            let w = screen::wallpaper(&s.monitor);
            if w != s.wall {
                (s.wall, s.base) = (w, None);
                let _ = unsafe { InvalidateRect(Some(s.hwnd), None, false) };
            }
        }
    }
}

fn virtual_(p: &Path) -> bool {
    p.to_string_lossy().starts_with("::")
}

fn down(k: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(k.0 as i32) < 0 }
}

// [PLA-09]
fn open(h: HWND, v: Vec<Item>) {
    for i in v.into_iter().take(20) {
        let p = i.path.to_string_lossy();
        if p == PC {
            fichiers::win::open(PathBuf::new(), false);
        } else if p == BIN {
            fichiers::win::open(PathBuf::from(BIN), false);
        } else if i.dir {
            fichiers::win::open(i.path.clone(), false);
        } else {
            if work::archives(std::slice::from_ref(&i.path)) {
                if fichiers::win::enter(&i.path) {
                    continue;
                }
                act(h, Act::Unpack);
                continue;
            }
            match shell::target(&i.path).filter(|t| t.is_dir()) {
                Some(t) => fichiers::win::open(t, false),
                None if images::wanted(&i.path) => images::open(i.path.clone(), Vec::new()),
                None if lecteur::wanted(&i.path) => lecteur::open(&i.path),
                None => shell::launch(h, &i.path, PCWSTR::null(), None, None),
            }
        }
    }
}

fn picked() -> Vec<Item> {
    with(|p| p.items.iter().filter(|i| p.picked.contains(&i.path)).cloned().collect()).unwrap_or_default()
}

#[derive(Debug, Clone, Copy)]
enum Act {
    Undo,
    Open,
    With,
    Cut,
    Copy,
    Paste,
    PasteIn,
    Rename,
    Trash,
    Here,
    Unpack,
    Pack,
    More,
    Properties,
    Empty,
    Reload,
    Folder,
    Tidy,
    Icons,
    Wall,
    NextWall,
    Walls,
    Page(&'static str),
    Look(Look),
    Tool(Tool),
    Leave,
}

// [PLA-17]
fn under(h: HWND) -> Option<usize> {
    let all = screen::monitors();
    let i = with(|p| p.screens.iter().position(|s| s.hwnd == h)).flatten()?;
    (all.len() > 1).then_some(i)
}

// [PLA-10]
fn context(h: HWND) {
    let v = picked();
    let arch = work::archives(&v.iter().map(|i| i.path.clone()).collect::<Vec<_>>());
    let real = v.iter().all(|i| !virtual_(&i.path));
    let shown = !with(|p| p.hidden()).unwrap_or(false);
    let rows = if v.is_empty() {
        let mut v = vec![
            Row::new("Actualiser\tF5", Act::Reload).icon(icons::REFRESH),
            Row::new("Afficher les icônes du Bureau", Act::Icons).check(shown),
            Row::new("Ranger les icônes", Act::Tidy).icon(icons::GRID).when(shown),
            Row::Line,
            Row::new("Nouveau dossier", Act::Folder).icon(icons::FOLDER_NEW),
            Row::new("Coller\tCtrl+V", Act::Paste).icon(icons::PASTE).when(ops::can_paste()),
            Row::Line,
            look::rows(&look::config().verre, Act::Look),
            Row::new("Écrans", Act::Page("ms-settings:display")).icon(icons::MONITOR),
            Row::sub(
                "Fond d’écran",
                vec![
                    Row::new("Choisir une image…", Act::Wall).icon(icons::IMAGE),
                    Row::new("Image suivante du diaporama", Act::NextWall).icon(icons::RIGHT).when(!fond::reel().dossier.is_empty()),
                    Row::Line,
                    Row::new("Tous les réglages…", Act::Walls).icon(icons::SETTINGS),
                ],
            )
            .icon(icons::IMAGE),
            Row::Line,
            Row::new("Revenir à l’Explorateur de Windows", Act::Leave).icon(icons::LOGOUT),
        ];
        v.splice(6..6, annuler::label().map(|t| Row::new(&t, Act::Undo).icon(icons::UNDO)));
        v
    } else if real {
        let one = v.len() == 1;
        let mut r = vec![
            Row::new("Ouvrir\tEntrée", Act::Open).icon(icons::EXTERNAL),
            Row::new("Ouvrir avec…", Act::With).icon(icons::APP).when(one && !v[0].dir),
            Row::Line,
            Row::new("Couper\tCtrl+X", Act::Cut).icon(icons::CUT),
            Row::new("Copier\tCtrl+C", Act::Copy).icon(icons::COPY),
            Row::new(if one && v[0].dir { "Coller dans ce dossier" } else { "Coller\tCtrl+V" }, Act::PasteIn).icon(icons::PASTE).when(ops::can_paste()),
            Row::Line,
            Row::new("Extraire ici", Act::Here).icon(icons::ARCHIVE).when(arch),
            Row::new("Extraire dans un dossier", Act::Unpack).icon(icons::FOLDER_NEW).when(arch),
            Row::new("Compresser en ZIP", Act::Pack).icon(icons::ARCHIVE),
            Row::Line,
            Row::new("Renommer…\tF2", Act::Rename).icon(icons::PENCIL).when(one),
            Row::new("Supprimer\tSuppr", Act::Trash).icon(icons::TRASH),
            Row::Line,
            Row::new("Options des applications…", Act::More).icon(icons::MORE),
            Row::new("Propriétés", Act::Properties).icon(icons::INFO).when(one),
        ];
        let paths: Vec<_> = v.iter().map(|i| i.path.clone()).collect();
        r.splice(2..2, outils::rows(&paths, Act::Tool));
        let at = r.len() - 3;
        r.insert(at, outils::links(&paths, Act::Tool));
        if !arch {
            r.retain(|r| !matches!(r, Row::Item(_, Act::Here | Act::Unpack)));
        }
        r
    } else {
        let bin = v.iter().any(|i| i.path.to_string_lossy() == BIN);
        let mut r = vec![Row::new("Ouvrir", Act::Open).icon(icons::EXTERNAL)];
        if bin {
            r = vec![Row::new("Ouvrir", Act::Open).icon(icons::EXTERNAL), Row::new("Vider la corbeille…", Act::Empty).icon(icons::TRASH)];
        }
        r
    };
    if let Some(a) = menu::show(rows, Place::Cursor) {
        act(h, a);
    }
}

// [PLA-11]
fn act(h: HWND, a: Act) {
    let v = with(|p| p.chosen()).unwrap_or_default();
    let first = v.first().cloned();
    match a {
        Act::Open => open(h, picked()),
        Act::With => first.iter().for_each(|p| shell::launch(h, p, w!("openas"), None, None)),
        Act::Cut | Act::Copy if !v.is_empty() => {
            let _ = ops::copy(h, &v, matches!(a, Act::Cut));
        }
        Act::Undo => annuler::undo(h),
        Act::Paste => ops::paste(h, &folder()),
        Act::PasteIn => {
            let to = first.filter(|p| v.len() == 1 && p.is_dir()).unwrap_or_else(folder);
            ops::paste(h, &to);
        }
        Act::Rename => {
            if let Some(p) = first
                && let Some(old) = p.file_name().map(|n| n.to_string_lossy().into_owned())
                && let Some(new) = prompt::ask("Renommer", "Nouveau nom, extension comprise.", &old, false).map(|n| n.trim().to_string())
                && new != old
            {
                match shade_core::files::valid_name(&new) {
                    Ok(()) => ops::run(h, ops::Job::Rename(p, new)),
                    Err(m) => sys::alert(m),
                }
            }
        }
        Act::Here | Act::Unpack | Act::Pack if !v.is_empty() => {
            let t = match a {
                Act::Here => Task::Here(v),
                Act::Unpack => Task::Folder(v),
                _ => Task::Pack(v),
            };
            work::start(t, Default::default(), |r| {
                if let Err(e) = r
                    && !matches!(e, ArchiveError::Stopped)
                {
                    sys::alert(&e.to_string());
                }
            });
        }
        Act::Trash if !v.is_empty() => ops::run(h, ops::Job::Trash(v)),
        Act::More if !v.is_empty() => {
            let _ = ops::shell_menu(h, &v);
        }
        Act::Properties => first.iter().for_each(|p| shell::launch(h, p, w!("properties"), None, None)),
        Act::Empty => {
            fichiers::corbeille::empty();
        }
        Act::Reload => {
            with(|p| {
                p.screens.iter_mut().for_each(|s| s.base = None);
                p.reload();
                p.dirty();
            });
        }
        Act::Folder => {
            let d = folder();
            let p = (1..500).map(|i| d.join(if i == 1 { "Nouveau dossier".into() } else { format!("Nouveau dossier ({i})") })).find(|p| !p.exists());
            if let Some(p) = p {
                match std::fs::create_dir(&p) {
                    Ok(()) => annuler::made(format!("Création de {}", annuler::what(std::slice::from_ref(&p))), &[p]),
                    Err(e) => sys::alert(&format!("Création impossible : {e}")),
                }
            }
            with(Plan::reload);
        }
        Act::Icons => {
            with(|p| {
                p.cfg.masquees = Some(!p.hidden());
                p.save();
                p.picked.clear();
                p.over = None;
                p.spots.clear();
                p.reload();
            });
        }
        Act::Tidy => {
            with(|p| {
                p.cfg.places.clear();
                p.save();
                p.arrange();
            });
        }
        Act::Page(u) => sys::open(u),
        Act::Wall => forms::wallpaper(under(h)),
        Act::NextWall => {
            std::thread::spawn(fond::advance);
        }
        Act::Walls => reglages::open_at(1),
        Act::Look(l) => look::apply(l),
        Act::Tool(t) => outils::run(h, &v, t),
        Act::Leave => host::quit(),
        _ => {}
    }
}

fn key(h: HWND, k: VIRTUAL_KEY) {
    let ctrl = down(VK_CONTROL);
    match k {
        VK_RETURN => act(h, Act::Open),
        VK_DELETE => act(h, Act::Trash),
        VK_F2 => act(h, Act::Rename),
        VK_F5 => act(h, Act::Reload),
        VK_C if ctrl => act(h, Act::Copy),
        VK_X if ctrl => act(h, Act::Cut),
        VK_V if ctrl => act(h, Act::Paste),
        VK_Z if ctrl => act(h, Act::Undo),
        VK_A if ctrl => {
            with(|p| {
                p.picked = p.items.iter().map(|i| i.path.clone()).collect();
                p.dirty();
            });
        }
        VK_ESCAPE => {
            with(|p| {
                p.picked.clear();
                p.dirty();
            });
        }
        _ => {}
    }
}

// [PLA-12]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let root = with(|p| p.screens[0].hwnd == h).unwrap_or(false);
    match m {
        WM_WINDOWPOSCHANGING => {
            let p = unsafe { &mut *(l.0 as *mut WINDOWPOS) };
            p.hwndInsertAfter = HWND_BOTTOM;
            p.flags &= !SWP_NOZORDER;
        }
        WM_ACTIVATE if w.0 & 0xFFFF != 0 => {
            let _ = unsafe { PostMessageW(Some(h), SINK, WPARAM(0), LPARAM(0)) };
        }
        SINK => {
            let all = with(|p| p.screens.iter().map(|s| s.hwnd).collect::<Vec<_>>()).unwrap_or_default();
            for s in all {
                let _ = unsafe { SetWindowPos(s, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
            }
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            if with(|p| p.paint(h)).is_none() {
                unsafe {
                    let _ = ValidateRect(Some(h), None);
                    let _ = PostMessageW(Some(h), AGAIN, WPARAM(0), LPARAM(0));
                }
            }
        }
        AGAIN => unsafe {
            SetTimer(Some(h), 3, 60, None);
        },
        WM_TIMER if w.0 == 3 => unsafe {
            let _ = KillTimer(Some(h), 3);
            let _ = InvalidateRect(Some(h), None, false);
        },
        bus::WALL => {
            with(Plan::walls);
        }
        WM_TIMER if w.0 == 1 => {
            with(Plan::tick);
        }
        WAKE => {
            with(|p| {
                if p.icons.receive() {
                    p.dirty();
                }
            });
        }
        bus::LOOK => {
            with(|p| {
                let g = look::config().verre;
                p.accent = Color::hex(&g.accent).unwrap_or(Color::WHITE);
                p.round = g.arrondi;
                police::refresh(&mut p.brush);
                p.dirty();
            });
        }
        WM_DISPLAYCHANGE if root => unsafe {
            SetTimer(Some(h), 2, 500, None);
        },
        WM_TIMER if w.0 == 2 => {
            let _ = unsafe { KillTimer(Some(h), 2) };
            with(|p| {
                let now = screen::monitors();
                while p.screens.len() > now.len().max(1) {
                    if let Some(s) = p.screens.pop() {
                        let _ = unsafe { DestroyWindow(s.hwnd) };
                    }
                }
                if now.len() > p.screens.len()
                    && let Ok(mut v) = open_screens()
                {
                    for s in v.drain(..p.screens.len()) {
                        let _ = unsafe { DestroyWindow(s.hwnd) };
                    }
                    p.screens.append(&mut v);
                }
                for (s, m) in p.screens.iter_mut().zip(now) {
                    let ((w, h), r) = (m.size(), m.rect);
                    (s.monitor, s.base) = (m, None);
                    let _ = unsafe { SetWindowPos(s.hwnd, None, r.left, r.top, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW) };
                    let _ = unsafe { InvalidateRect(Some(s.hwnd), None, false) };
                }
                p.arrange();
            });
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN if root => {
            unsafe {
                SetCapture(h);
                let _ = SetForegroundWindow(h);
            }
            with(|p| {
                let i = p.at(x, y).map(|i| p.items[i].path.clone());
                let ctrl = down(VK_CONTROL);
                match &i {
                    Some(f) if ctrl && p.picked.contains(f) => {
                        p.picked.remove(f);
                    }
                    Some(f) => {
                        if !ctrl && !p.picked.contains(f) {
                            p.picked.clear();
                        }
                        p.picked.insert(f.clone());
                    }
                    None if !ctrl => p.picked.clear(),
                    None => {}
                }
                if m == WM_LBUTTONDOWN {
                    p.press = Some((x, y, i.is_some()));
                }
                p.dirty();
            });
        }
        WM_MOUSEMOVE if root => {
            let drag = with(|p| {
                if let Some((a, b, on)) = p.press
                    && (x - a).hypot(y - b) > 5.0
                {
                    if on {
                        p.press = None;
                        return Some(p.chosen());
                    }
                    p.band = Some((a, b, x, y));
                    if let Some(r) = p.band_box() {
                        let v = (0..p.items.len()).filter(|i| {
                            let c = p.cell(*i).inset(10.0).meet(r);
                            c.w > 0.0 && c.h > 0.0
                        });
                        p.picked = v.map(|i| p.items[i].path.clone()).collect();
                    }
                    p.dirty();
                    return None;
                }
                let o = p.at(x, y);
                if o != p.over {
                    p.over = o;
                    p.dirty();
                }
                None
            });
            if let Some(v) = drag.flatten().filter(|v| !v.is_empty()) {
                let _ = unsafe { ReleaseCapture() };
                let _ = ops::drag(h, &v);
            }
        }
        WM_LBUTTONUP if root => {
            let _ = unsafe { ReleaseCapture() };
            with(|p| {
                (p.press, p.band) = (None, None);
                p.dirty();
            });
        }
        WM_LBUTTONDBLCLK if root => {
            if with(|p| p.at(x, y)).flatten().is_some() {
                open(h, picked());
            }
        }
        WM_RBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
            context(h);
        }
        WM_KEYDOWN if w.0 as u16 == VK_Z.0 && l.0 >> 30 & 1 == 1 => {}
        WM_KEYDOWN => key(h, VIRTUAL_KEY(w.0 as u16)),
        WM_DROPFILES => {
            let d = HDROP(w.0 as *mut _);
            let v = ops::dropped(d);
            let mut p = POINT::default();
            unsafe {
                let _ = DragQueryPoint(d, &mut p);
                DragFinish(d);
            }
            let to = folder();
            let own = with(|q| v.iter().all(|f| q.items.iter().any(|i| i.path == *f))).unwrap_or(false);
            if own {
                with(|q| q.moved(p.x as f32, p.y as f32, &v));
            } else if !v.is_empty() {
                let same = v.iter().all(|f| f.components().next() == to.components().next());
                let mv = !down(VK_CONTROL) && (same || down(VK_SHIFT));
                ops::run(h, if mv { ops::Job::Move(v, to) } else { ops::Job::Copy(v, to) });
            }
        }
        WM_CLOSE => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}
