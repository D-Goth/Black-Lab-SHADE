pub mod defaut;
mod ecran;
mod fiche;
mod media;
mod moteur;
mod touches;
mod vlc;

use std::cell::RefCell;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use shade_core::config::Glass;
use shade_core::files::natural;
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::player::{self, Kind, Marks, PlayerConfig, clock, part};
use shade_core::subs;
use shade_core::ui::{Box2, Brush, Frame};
use shade_win::menu::{self, Place, Row};
use shade_win::screen::{self, Monitor};
use shade_win::surface::Surface;
use shade_win::{image, look, police, sys};
use tiny_skia::Pixmap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::Audio::waveOutGetNumDevs;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::System::Power::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use crate::fichiers::ops;
use fiche::Card;
use moteur::{Engine, State, Track};
use touches::Keys;

pub const ORDER: &str = "--lecteur";
pub const EVENT: u32 = WM_APP + 1;
pub const GONE: u32 = WM_APP + 2;
pub const TAGS: u32 = WM_APP + 4;
pub const KEYS: u32 = WM_APP + 5;
pub const SEEK: u32 = WM_APP + 6;
const AWAKE: u32 = WM_APP + 3;
const CLASS: PCWSTR = w!("ShadeLecteur");
const SCREEN: PCWSTR = w!("ShadeEcran");
const PILOT: PCWSTR = w!("ShadePilote");
const SPEECH: PCWSTR = w!("ShadeMots");
const TOP: f32 = 46.0;
const BAR: f32 = 92.0;
const BLACK: u32 = 0xFF00_0000;
const TICK: usize = 1;
const HIDE: usize = 2;
const QUIT: usize = 3;
const WORDS: usize = 4;
const SPEEDS: [f64; 7] = [0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0];

// [LCT-03]
pub fn accepts(p: &Path) -> bool {
    let Some(n) = p.file_name().map(|n| n.to_string_lossy()) else { return false };
    player::kind(&n).is_some() && {
        let mut head = [0; 1];
        !n.to_ascii_lowercase().ends_with(".ts") || std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut head)).is_ok_and(|()| player::stream(&n, &head))
    }
}

pub fn wanted(p: &Path) -> bool {
    let c = sys::config_path().map(|p| shade_core::files::FilesConfig::load(&p.with_file_name("fichiers.json"))).unwrap_or_default();
    c.lecteur && accepts(p)
}

// [LCT-04]
pub fn open(p: &Path) {
    let r = std::env::current_exe().and_then(|e| std::process::Command::new(e).arg(ORDER).arg(p).spawn());
    if let Err(e) = r {
        sys::alert(&format!("Le lecteur n’a pas pu s’ouvrir.\n\n{e}"));
    }
}

fn prefs() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("lecteur.json"))
}

fn marks() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("reprises.json"))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Track,
    Volume,
    Mute,
    Before,
    Back,
    Play,
    Forward,
    After,
    Menu,
    Full,
    Shrink,
    Grow,
    Close,
}

#[derive(Clone, Copy)]
enum Act {
    Sound(i32),
    Words(i32),
    Speed(f64),
    By(By),
    With,
    Folder,
    Properties,
    Facts,
    Resume,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum By {
    Windows,
    Vlc,
}

// [LCT-05]
struct Shown {
    time: f64,
    length: f64,
    playing: bool,
    volume: f32,
    mute: bool,
    full: bool,
    hot: Option<Hit>,
    near: bool,
    more: bool,
    ink: Color,
    accent: Color,
}

struct App {
    hwnd: HWND,
    pilot: HWND,
    surface: Surface,
    speech: HWND,
    paper: Surface,
    said: (String, [i32; 6]),
    subs: Vec<(String, PathBuf)>,
    sub: Option<usize>,
    lines: Vec<subs::Line>,
    keys: Option<Keys>,
    told: Instant,
    tapped: Instant,
    card: Card,
    art: Option<(u32, Pixmap)>,
    marked: Instant,
    hint: Option<(String, Instant)>,
    screen: HWND,
    frame: Frame,
    brush: Brush,
    glass: Glass,
    ink: Color,
    accent: Color,
    k: f32,
    back: Option<(Arc<Backdrop>, Monitor)>,
    all: Vec<PathBuf>,
    at: usize,
    file: Option<PathBuf>,
    engine: Option<Box<dyn Engine>>,
    by: By,
    asked: Option<By>,
    turn: usize,
    since: Instant,
    tuned: bool,
    lived: bool,
    live: Option<(f64, f64)>,
    seen: State,
    failed: Option<String>,
    note: Option<String>,
    rate: f64,
    cfg: PlayerConfig,
    hits: Vec<(Box2, Hit)>,
    hot: Option<Hit>,
    drag: Option<(Hit, f32)>,
    mouse: (f32, f32),
    moved: Instant,
    bars: bool,
    drawn: (u64, i32),
    awake: bool,
    leaving: bool,
    full: Option<WINDOWPLACEMENT>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

fn genre(p: &Path) -> Option<Kind> {
    player::kind(&p.file_name()?.to_string_lossy())
}

// [LCT-06]
fn siblings(p: &Path) -> Vec<PathBuf> {
    let name = |p: &PathBuf| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut v: Vec<PathBuf> = p
        .parent()
        .and_then(|d| std::fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|x| x == p || genre(x) == genre(p) && accepts(x))
        .collect();
    v.sort_by(|a, b| natural(&name(a), &name(b)));
    v
}

// [LCT-07]
pub fn main(path: Option<PathBuf>) {
    let Some(path) = path else { return };
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    if let Ok(h) = unsafe { FindWindowW(CLASS, None) } {
        let t: Vec<u16> = path.to_string_lossy().encode_utf16().collect();
        let d = COPYDATASTRUCT { dwData: 1, cbData: (t.len() * 2) as u32, lpData: t.as_ptr() as *mut _ };
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
            SendMessageW(h, WM_COPYDATA, None, Some(LPARAM(&raw const d as isize)));
        }
        return;
    }
    if let Err(e) = run(path) {
        sys::alert(&format!("Le lecteur n’a pas pu s’ouvrir.\n\n{e}"));
    }
}

fn run(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        OleInitialize(None)?;
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: inst,
            hIcon: sys::icon(true),
            hIconSm: sys::icon(false),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&class);
        for name in [SCREEN, PILOT, SPEECH] {
            let class = WNDCLASSW {
                lpfnWndProc: Some(glassy),
                hInstance: inst,
                hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                lpszClassName: name,
                ..Default::default()
            };
            RegisterClassW(&class);
        }
        let mut c = POINT::default();
        let _ = GetCursorPos(&mut c);
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains(c.x, c.y)).or(all.first()).ok_or("aucun écran")?;
        let (aw, ah) = (m.work.right - m.work.left, m.work.bottom - m.work.top);
        let (w, h) = if genre(&path) == Some(Kind::Audio) {
            let k = m.dpi;
            ((560.0 * k) as i32, (430.0 * k) as i32)
        } else {
            ((aw as f32 * 0.7) as i32, (ah as f32 * 0.78) as i32)
        };
        let (w, h) = (w.min(aw), h.min(ah));
        let (x, y) = (m.work.left + (aw - w) / 2, m.work.top + (ah - h) / 2);
        let hwnd =
            CreateWindowExW(WINDOW_EX_STYLE(0), CLASS, w!("SHADE Lecteur"), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, x, y, w, h, None, None, Some(inst), None)?;
        let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        let float = |name| CreateWindowExW(ex, name, None, WS_POPUP, 0, 0, 1, 1, Some(hwnd), None, Some(inst), None);
        let (pilot, speech) = (float(PILOT)?, float(SPEECH)?);
        crate::fichiers::win::clear(hwnd);
        DragAcceptFiles(hwnd, true);
        let app = App::new(hwnd, pilot, speech)?;
        APP.with(|a| *a.borrow_mut() = Some(app));
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER);
        with(App::resize);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        with(|a| a.show(path));
        SetTimer(Some(hwnd), TICK, 200, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    std::process::exit(0);
}

unsafe extern "system" fn glassy(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_ERASEBKGND => {
            let mut r = RECT::default();
            let i = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: 1,
                    biHeight: 1,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            unsafe {
                let _ = GetClientRect(h, &mut r);
                StretchDIBits(HDC(w.0 as *mut _), 0, 0, r.right, r.bottom, 0, 0, 1, 1, Some((&BLACK as *const u32).cast()), &i, DIB_RGB_COLORS, SRCCOPY);
            }
            LRESULT(1)
        }
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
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

// [LCT-08]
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
        WM_GETMINMAXINFO => {
            let k = unsafe { GetDpiForWindow(h) }.max(48) as f32 / 96.0;
            let i = unsafe { &mut *(l.0 as *mut MINMAXINFO) };
            i.ptMinTrackSize = POINT { x: (480.0 * k) as i32, y: (300.0 * k) as i32 };
            None
        }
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
        WM_ACTIVATE | WM_SETTINGCHANGE => {
            with(App::reglass);
            None
        }
        WM_DPICHANGED => {
            let r = unsafe { *(l.0 as *const RECT) };
            with(|a| a.k = (w.0 & 0xFFFF) as f32 / 96.0);
            let _ = unsafe { SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE) };
            None
        }
        WM_SETCURSOR if with(|a| a.full.is_some() && !a.bars).unwrap_or(false) => {
            unsafe { SetCursor(None) };
            return LRESULT(1);
        }
        WM_LBUTTONDOWN => {
            with(|a| a.down(at));
            None
        }
        WM_LBUTTONUP => with(|a| a.up(at)).flatten(),
        WM_LBUTTONDBLCLK => with(|a| {
            if a.under(at).is_some() {
                a.down(at);
                return None;
            }
            a.film().has(at.0, at.1).then_some(Hit::Full)
        })
        .flatten(),
        WM_RBUTTONUP => Some(Hit::Menu),
        WM_MOUSEMOVE => {
            with(|a| a.motion(at));
            None
        }
        WM_MOUSELEAVE => {
            with(|a| {
                a.hot = None;
                a.dirty();
            });
            None
        }
        WM_MOUSEWHEEL => {
            let up = (w.0 >> 16) as i16 > 0;
            with(|a| a.louder(if up { 0.05 } else { -0.05 }));
            None
        }
        WM_KEYDOWN => with(|a| a.key(VIRTUAL_KEY(w.0 as u16))).flatten(),
        WM_APPCOMMAND => {
            let x = match (l.0 >> 16) as u32 & 0xFFF {
                11 => Hit::After,
                12 => Hit::Before,
                14 | 46 | 47 => Hit::Play,
                _ => return unsafe { DefWindowProcW(h, m, w, l) },
            };
            with(|a| a.media(x));
            return LRESULT(1);
        }
        WM_TIMER if w.0 == QUIT => {
            unsafe { PostQuitMessage(0) };
            None
        }
        WM_TIMER => {
            with(|a| a.timer(w.0));
            None
        }
        EVENT => {
            with(|a| {
                if a.turn == w.0 {
                    a.look();
                }
            });
            None
        }
        TAGS => {
            let c = unsafe { Box::from_raw(l.0 as *mut Card) };
            with(|a| a.carded(*c));
            None
        }
        KEYS => {
            with(|a| {
                let on = a.seen == State::Playing;
                match w.0 {
                    0 if !on => a.media(Hit::Play),
                    1 | 2 if on => a.media(Hit::Play),
                    4 => a.media(Hit::Forward),
                    5 => a.media(Hit::Back),
                    6 => a.media(Hit::After),
                    7 => a.media(Hit::Before),
                    _ => {}
                }
            });
            None
        }
        SEEK => {
            with(|a| a.jump(w.0 as f64 / 1000.0));
            None
        }
        AWAKE => {
            with(App::woken);
            None
        }
        GONE => {
            let _ = unsafe { DestroyWindow(HWND(w.0 as *mut _)) };
            if with(|a| a.leaving).unwrap_or(false) {
                unsafe { PostQuitMessage(0) };
            }
            None
        }
        WM_DROPFILES => {
            let d = HDROP(w.0 as *mut _);
            let mut b = vec![0u16; 32768];
            let n = unsafe { DragQueryFileW(d, 0, Some(&mut b)) } as usize;
            unsafe { DragFinish(d) };
            let p = PathBuf::from(String::from_utf16_lossy(&b[..n.min(b.len())]));
            if accepts(&p) {
                with(|a| a.show(p));
            }
            None
        }
        WM_COPYDATA => {
            let d = unsafe { &*(l.0 as *const COPYDATASTRUCT) };
            let n = d.cbData as usize / 2;
            if d.dwData != 1 || d.lpData.is_null() || n == 0 {
                return LRESULT(0);
            }
            let p = PathBuf::from(String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(d.lpData.cast(), n) }));
            if accepts(&p) {
                with(|a| a.show(p));
            }
            unsafe {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindow(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
            }
            return LRESULT(1);
        }
        WM_CLOSE => {
            with(App::leave);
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

// [LCT-09]
fn press(h: HWND, x: Hit, mouse: bool) {
    match x {
        Hit::Close => {
            let _ = unsafe { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        Hit::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Hit::Grow => {
            let _ = unsafe { ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }) };
        }
        Hit::Full => full(h),
        Hit::Menu => options(h, mouse),
        x => {
            with(|a| a.go(x));
        }
    }
}

// [LCT-10]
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
    with(|a| {
        a.bars = true;
        a.moved = Instant::now();
        a.resize();
        unsafe { SetTimer(Some(h), HIDE, 2000, None) };
    });
}

// [LCT-11]
fn options(h: HWND, mouse: bool) {
    let Some((p, tracks, rate, by, resume, at)) = with(|a| {
        let b = a.hits.iter().find(|x| x.1 == Hit::Menu).map(|x| x.0).unwrap_or_default();
        let mut t = a.engine.as_ref().map(|e| e.tracks()).unwrap_or_default();
        if a.by == By::Windows && !a.subs.is_empty() {
            t.words.push(Track { id: -1, name: "Aucun".into(), on: a.sub.is_none() });
            t.words.extend(a.subs.iter().enumerate().map(|(i, s)| Track { id: i as i32, name: s.0.clone(), on: a.sub == Some(i) }));
        }
        (a.path(), t, a.rate, a.by, a.cfg.reprise, (b.x + b.w / 2.0, b.y))
    }) else {
        return;
    };
    let Some(p) = p else { return };
    let list = |v: Vec<Track>, f: fn(i32) -> Act| v.into_iter().map(|t| Row::new(&t.name.replace('\t', " "), f(t.id)).check(t.on)).collect::<Vec<_>>();
    let mut v = Vec::new();
    if tracks.sound.len() > 1 {
        v.push(Row::sub("Piste audio", list(tracks.sound, Act::Sound)).icon(icons::VOLUME));
    }
    if tracks.words.len() > 1 {
        v.push(Row::sub("Sous-titres", list(tracks.words, Act::Words)).icon(icons::FILE_TEXT));
    }
    let speed = |s: f64| format!("× {s}").replace('.', ",");
    v.push(Row::sub("Vitesse", SPEEDS.iter().map(|s| Row::new(&speed(*s), Act::Speed(*s)).check(*s == rate)).collect()).icon(icons::FORWARD));
    v.push(
        Row::sub(
            "Moteur de lecture",
            vec![
                Row::new("Windows", Act::By(By::Windows)).check(by == By::Windows),
                Row::new(if vlc::here() { "VLC (libVLC)" } else { "VLC (non installé)" }, Act::By(By::Vlc)).check(by == By::Vlc).when(vlc::here()),
            ],
        )
        .icon(icons::SETTINGS),
    );
    if genre(&p) == Some(Kind::Video) {
        v.push(Row::new("Reprendre les vidéos en cours", Act::Resume).icon(icons::REFRESH).check(resume));
    }
    v.extend([
        Row::Line,
        Row::new("Ouvrir avec…", Act::With).icon(icons::APP),
        Row::new("Afficher dans son dossier", Act::Folder).icon(icons::FOLDER),
        Row::Line,
        Row::new("Copier les informations de lecture\tI", Act::Facts).icon(icons::COPY),
        Row::new("Propriétés", Act::Properties).icon(icons::INFO),
    ]);
    let place = if mouse {
        Place::Cursor
    } else {
        let mut q = POINT { x: at.0 as i32, y: at.1 as i32 };
        let _ = unsafe { ClientToScreen(h, &mut q) };
        Place::Above(q.x, q.y)
    };
    match menu::show(v, place) {
        Some(Act::With) => ops::launch(h, &p, w!("openas"), None, None),
        Some(Act::Properties) => ops::launch(h, &p, w!("properties"), None, None),
        Some(Act::Folder) => {
            let _ = std::env::current_exe().and_then(|e| std::process::Command::new(e).arg("--fichiers").arg(&p).spawn());
        }
        Some(x) => {
            with(|a| a.set(x));
        }
        None => {}
    }
}

impl App {
    fn new(hwnd: HWND, pilot: HWND, speech: HWND) -> Result<Self, Box<dyn std::error::Error>> {
        let mut a = Self {
            hwnd,
            pilot,
            surface: Surface::new(),
            speech,
            paper: Surface::new(),
            said: Default::default(),
            subs: Vec::new(),
            sub: None,
            lines: Vec::new(),
            keys: Keys::new(hwnd).ok(),
            told: Instant::now(),
            tapped: Instant::now(),
            card: Card::default(),
            art: None,
            marked: Instant::now(),
            hint: None,
            screen: HWND::default(),
            frame: Frame::new(1, 1),
            brush: police::brush().ok_or("police introuvable")?,
            glass: look::config().verre,
            ink: Color::WHITE,
            accent: Color::WHITE,
            k: unsafe { GetDpiForWindow(hwnd) }.max(48) as f32 / 96.0,
            back: None,
            all: Vec::new(),
            at: 0,
            file: None,
            engine: None,
            by: By::Windows,
            asked: None,
            turn: 0,
            since: Instant::now(),
            tuned: false,
            lived: false,
            live: None,
            seen: State::Loading,
            failed: None,
            note: None,
            rate: 1.0,
            cfg: prefs().map(|p| PlayerConfig::load(&p)).unwrap_or_default(),
            hits: Vec::new(),
            hot: None,
            drag: None,
            mouse: (-1.0, -1.0),
            moved: Instant::now(),
            bars: true,
            drawn: (0, 0),
            awake: false,
            leaving: false,
            full: None,
        };
        a.reglass();
        Ok(a)
    }

    fn dirty(&mut self) {
        let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
        self.steer();
        self.speak();
    }

    fn path(&self) -> Option<PathBuf> {
        self.all.get(self.at).cloned()
    }

    fn reglass(&mut self) {
        let glass = look::config().verre;
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)).or(all.first()).cloned();
        self.glass = glass;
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

    // [LCT-12]
    fn film(&self) -> Box2 {
        let (w, h) = (self.frame.w as f32, self.frame.h as f32);
        if self.full.is_some() { Box2::new(0.0, 0.0, w, h) } else { Box2::new(0.0, TOP * self.k, w, (h - (TOP + BAR) * self.k).max(1.0)) }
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
        self.fit();
        self.dirty();
    }

    // [LCT-25]
    fn fit(&mut self) {
        let f = self.film();
        let shape = self.engine.as_ref().and_then(|e| e.shape());
        self.live = shape;
        if !self.screen.is_invalid() {
            let b = shape.map_or(f, |s| {
                let z = (f.w as f64 / s.0).min(f.h as f64 / s.1);
                let (w, h) = ((s.0 * z).round().max(1.0) as f32, (s.1 * z).round().max(1.0) as f32);
                Box2::new((f.x + (f.w - w) / 2.0).round(), (f.y + (f.h - h) / 2.0).round(), w, h)
            });
            unsafe {
                let _ = MoveWindow(self.screen, b.x as i32, b.y as i32, b.w as i32, b.h as i32, true);
                let _ = ShowWindow(self.screen, if shape.is_some() { SW_SHOWNA } else { SW_HIDE });
            }
        }
        if let Some(e) = &self.engine {
            e.fit();
        }
    }

    // [LCT-13]
    fn show(&mut self, p: PathBuf) {
        self.all = siblings(&p);
        self.at = self.all.iter().position(|x| *x == p).unwrap_or(0);
        if self.all.is_empty() {
            self.all.push(p);
        }
        (self.asked, self.rate) = (None, 1.0);
        self.load();
    }

    fn stop(&mut self) {
        self.mark();
        let was = self.engine.take().is_some();
        let old = std::mem::take(&mut self.screen);
        if !old.is_invalid() {
            unsafe {
                let _ = ShowWindow(old, SW_HIDE);
                if !was {
                    let _ = DestroyWindow(old);
                }
            }
        }
    }

    fn load(&mut self) {
        self.stop();
        self.turn += 1;
        (self.seen, self.failed, self.note) = (State::Loading, None, None);
        self.by = self.asked.unwrap_or(By::Windows);
        (self.card, self.art, self.hint) = (Card::default(), None, None);
        self.seek_words();
        if let Some(p) = self.path() {
            fiche::ask(self.hwnd, p.clone(), genre(&p), self.turn);
        }
        let n = self.path().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
        let _ = unsafe { SetWindowTextW(self.hwnd, &HSTRING::from(n)) };
        self.begin();
    }

    // [LCT-14]
    fn begin(&mut self) {
        let Some(p) = self.path() else { return };
        self.stop();
        self.file = Some(p.clone());
        (self.tuned, self.lived, self.since) = (false, false, Instant::now());
        let made = unsafe {
            CreateWindowExW(WINDOW_EX_STYLE(0), SCREEN, None, WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS, 0, 0, 16, 16, Some(self.hwnd), None, None, None)
        };
        self.screen = made.unwrap_or_default();
        match self.by {
            By::Windows => match media::Player::new(self.hwnd, self.screen, &p, self.turn) {
                Ok(e) => self.engine = Some(Box::new(e)),
                Err(e) => return self.relay(&e.message()),
            },
            By::Vlc if !vlc::ready() => vlc::wake(self.hwnd, AWAKE),
            By::Vlc => match vlc::Player::new(self.hwnd, self.screen, &p) {
                Some(e) => self.engine = Some(Box::new(e)),
                None => self.relay("Le moteur de VLC n’a pas pu démarrer."),
            },
        }
        self.fit();
        self.dirty();
    }

    fn woken(&mut self) {
        if self.by == By::Vlc && self.engine.is_none() && self.failed.is_none() && !self.leaving {
            self.begin();
        }
    }

    // [LCT-15]
    fn relay(&mut self, why: &str) {
        if self.by == By::Windows && self.asked.is_none() && vlc::here() {
            self.stop();
            self.by = By::Vlc;
            return self.begin();
        }
        self.stop();
        let mute = self.path().is_some_and(|p| genre(&p) == Some(Kind::Audio)) && unsafe { waveOutGetNumDevs() } == 0;
        self.failed = Some(if mute {
            "Aucune sortie audio : branchez un casque ou des enceintes.".into()
        } else if self.by == By::Windows && !vlc::here() {
            "Windows ne sait pas lire ce fichier. Installez VLC : SHADE utilisera son moteur.".into()
        } else {
            format!("Lecture impossible. {}", why.trim())
        });
        self.dirty();
    }

    // [LCT-16]
    fn look(&mut self) {
        let Some(e) = &self.engine else { return };
        let s = e.state();
        if let State::Failed(_) = s {
            return self.relay("Le fichier est abîmé ou son format est inconnu.");
        }
        let live = matches!(s, State::Playing | State::Paused);
        if s == State::Ended && !self.lived && e.length() <= 0.0 {
            return self.relay("Le fichier est abîmé ou son format est inconnu.");
        }
        let shape = e.shape();
        if !self.lived && live && (e.length() > 0.0 || e.time() > 0.0) {
            self.lived = true;
            self.resume();
        }
        let Some(e) = &self.engine else { return };
        if live && !self.tuned {
            e.volume(self.cfg.volume, self.cfg.muet);
            e.rate(self.rate);
            let blind = e.size().is_none() && self.path().is_some_and(|p| genre(&p) == Some(Kind::Video));
            if blind && self.by == By::Windows {
                if self.asked.is_none() && vlc::here() {
                    return self.relay("");
                }
                self.note = Some("Son seul : Windows ne sait pas décoder l’image.".into());
            }
            self.tuned = self.by == By::Windows || !blind || e.time() > 1.0;
        }
        if shape != self.live {
            self.fit();
            self.stay(s == State::Playing);
            self.dirty();
        }
        if self.by == By::Vlc {
            unsafe {
                let _ = EnumChildWindows(Some(self.screen), Some(still), LPARAM(0));
            }
        }
        if self.marked.elapsed() > Duration::from_secs(30) {
            self.mark();
        }
        if s != self.seen {
            self.seen = s;
            self.tell();
            self.stay(s == State::Playing);
            if s == State::Ended && self.at + 1 < self.all.len() && self.path().is_some_and(|p| genre(&p) == Some(Kind::Audio)) {
                self.at += 1;
                return self.load();
            }
            self.dirty();
        }
    }

    // [LCT-17]
    fn stay(&mut self, on: bool) {
        let on = on && self.engine.as_ref().is_some_and(|e| e.size().is_some());
        if on != self.awake {
            self.awake = on;
            unsafe { SetThreadExecutionState(if on { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }) };
        }
    }

    fn leave(&mut self) {
        if let Some(p) = prefs() {
            let _ = self.cfg.save(&p);
        }
        self.leaving = true;
        self.stay(false);
        let wait = self.engine.is_some();
        unsafe {
            let _ = ShowWindow(self.pilot, SW_HIDE);
            let _ = ShowWindow(self.speech, SW_HIDE);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        self.stop();
        unsafe {
            if wait {
                SetTimer(Some(self.hwnd), QUIT, 3000, None);
            } else {
                PostQuitMessage(0);
            }
        }
    }

    fn times(&self) -> (f64, f64) {
        let (t, d) = self.engine.as_ref().map_or((0.0, 0.0), |e| (e.time(), e.length()));
        match self.drag {
            Some((Hit::Track, x)) => (x as f64 * d, d),
            _ if self.seen == State::Ended => (d, d),
            _ => (t.min(if d > 0.0 { d } else { t }), d),
        }
    }

    fn timer(&mut self, id: usize) {
        match id {
            WORDS => self.speak(),
            TICK => {
                self.look();
                if self.told.elapsed() > Duration::from_secs(5) {
                    self.tell();
                }
                if self.hint.as_ref().is_some_and(|h| h.1.elapsed() > Duration::from_secs(7)) {
                    self.hint = None;
                    self.dirty();
                }
                let (t, d) = self.times();
                let now = (t as u64, if d > 0.0 { (t / d * self.frame.w as f64) as i32 } else { 0 });
                if now != self.drawn {
                    self.drawn = now;
                    self.dirty();
                }
            }
            HIDE => {
                let _ = unsafe { KillTimer(Some(self.hwnd), HIDE) };
                if self.full.is_some() && self.drag.is_none() && self.moved.elapsed() > Duration::from_millis(1800) {
                    let near = self.hits.iter().any(|(b, _)| b.has(self.mouse.0, self.mouse.1));
                    if !near && self.engine.is_some() {
                        self.bars = false;
                        unsafe { SetCursor(None) };
                        self.dirty();
                    }
                }
            }
            _ => {}
        }
    }

    // [LCT-18]
    fn go(&mut self, x: Hit) {
        let n = self.all.len();
        match x {
            Hit::Before if self.times().0 > 5.0 || self.at == 0 => self.jump(0.0),
            Hit::Before => {
                self.at -= 1;
                return self.load();
            }
            Hit::After if self.at + 1 < n => {
                self.at += 1;
                return self.load();
            }
            Hit::Back => self.jump(self.times().0 - 10.0),
            Hit::Forward => self.jump(self.times().0 + 10.0),
            Hit::Mute => {
                self.cfg.muet = !self.cfg.muet;
                self.louder(0.0);
            }
            Hit::Play => match self.seen {
                State::Ended => return self.load(),
                s => {
                    if let Some(e) = &self.engine {
                        e.play(s != State::Playing);
                    }
                }
            },
            _ => {}
        }
        self.look();
        self.dirty();
    }

    fn jump(&mut self, to: f64) {
        let d = self.times().1;
        if self.seen == State::Ended {
            return self.load();
        }
        if let Some(e) = self.engine.as_ref().filter(|_| d > 0.0) {
            e.seek(to.clamp(0.0, (d - 0.3).max(0.0)));
            self.told = Instant::now() - Duration::from_millis(4500);
        }
    }

    fn louder(&mut self, by: f32) {
        if by != 0.0 {
            self.cfg.volume = ((self.cfg.volume + by) * 100.0).round().clamp(0.0, 100.0) / 100.0;
            self.cfg.muet = false;
        }
        if let Some(e) = &self.engine {
            e.volume(self.cfg.volume, self.cfg.muet);
        }
        self.wake();
        self.dirty();
    }

    fn set(&mut self, x: Act) {
        match (x, &self.engine) {
            (Act::Sound(i), Some(e)) => e.sound(i),
            (Act::Words(i), _) if self.by == By::Windows => {
                self.sub = usize::try_from(i).ok();
                self.learn();
            }
            (Act::Words(i), Some(e)) => e.words(i),
            (Act::Resume, _) => self.remember(),
            (Act::Facts, _) => self.report(),
            (Act::Speed(s), Some(e)) => {
                self.rate = s;
                e.rate(s);
            }
            (Act::By(b), _) if b != self.by || self.failed.is_some() => {
                self.asked = Some(b);
                self.load();
            }
            _ => {}
        }
        self.dirty();
    }

    // [LCT-27]
    fn media(&mut self, x: Hit) {
        if self.tapped.elapsed() > Duration::from_millis(300) {
            self.tapped = Instant::now();
            self.go(x);
        }
    }

    fn tell(&mut self) {
        self.told = Instant::now();
        let (t, d) = self.times();
        if let Some(k) = &self.keys {
            k.tell(self.seen, true, self.at + 1 < self.all.len());
            if d > 0.0 {
                k.time(t, d);
            }
        }
    }

    // [LCT-28]
    fn carded(&mut self, c: Card) {
        if c.turn != self.turn {
            return;
        }
        self.card = c;
        if self.card.title.is_empty() {
            self.card.title = self.path().and_then(|p| p.file_stem().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
        }
        if let (Some(k), Some(g)) = (&self.keys, self.path().and_then(|p| genre(&p))) {
            k.name(g, &self.card.title, &self.card.artist, &self.card.album, self.card.cover.as_ref());
        }
        self.tell();
        self.dirty();
    }

    // [LCT-29]
    fn seek_words(&mut self) {
        (self.subs, self.sub) = (Vec::new(), None);
        if let Some(p) = self.path().filter(|p| genre(p) == Some(Kind::Video)) {
            let film = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            for e in p.parent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten() {
                if let Some(t) = subs::belongs(&film, &e.file_name().to_string_lossy()) {
                    self.subs.push((t, e.path()));
                }
            }
            self.subs.sort_by_key(|s| (s.0 != "Français", s.0 != "Sous-titres", s.0.clone()));
            self.sub = (!self.subs.is_empty()).then_some(0);
        }
        self.learn();
    }

    fn learn(&mut self) {
        let p = self.sub.and_then(|i| self.subs.get(i)).map(|s| s.1.clone());
        let small = |p: &PathBuf| std::fs::metadata(p).is_ok_and(|m| m.len() < 16 << 20);
        self.lines = p.filter(small).and_then(|p| std::fs::read(p).ok()).map(|b| subs::parse(&subs::decode(&b))).unwrap_or_default();
        unsafe {
            if self.lines.is_empty() {
                let _ = KillTimer(Some(self.hwnd), WORDS);
            } else {
                SetTimer(Some(self.hwnd), WORDS, 50, None);
            }
        }
        self.speak();
    }

    // [LCT-30]
    fn speak(&mut self) {
        let t = match &self.engine {
            Some(e) if self.by == By::Windows && !self.lines.is_empty() && self.live.is_some() && !self.leaving => subs::at(&self.lines, e.time()),
            _ => String::new(),
        };
        let off = t.is_empty() || unsafe { IsIconic(self.hwnd) }.as_bool();
        let f = self.film();
        let mut o = POINT { x: f.x as i32, y: f.y as i32 };
        let _ = unsafe { ClientToScreen(self.hwnd, &mut o) };
        let up = self.full.is_some() && self.bars;
        let key = (if off { String::new() } else { t }, [o.x, o.y, f.w as i32, f.h as i32, up as i32, self.k.to_bits() as i32]);
        if key == self.said {
            return;
        }
        let old = std::mem::replace(&mut self.said, key);
        if off {
            if !old.0.is_empty() {
                let _ = unsafe { ShowWindow(self.speech, SW_HIDE) };
            }
            return;
        }
        let k = self.k;
        let size = (f.h * 0.05).clamp(15.0 * k, 54.0 * k).round();
        let rows = self.brush.flow(&self.said.0.clone(), size, f.w * 0.86);
        let edge = (size * 0.09).round().max(2.0);
        let step = (size * 1.28).round();
        let wide = rows.iter().map(|r| self.brush.width(r, size, true)).fold(0.0, f32::max) + 4.0 * edge;
        let (w, h) = (wide.ceil().min(f.w).max(1.0) as i32, (step * rows.len() as f32 + 3.0 * edge).ceil().min(f.h).max(1.0) as i32);
        let mut p = Frame::new(w, h);
        p.fill(Box2::new(0.0, 0.0, w as f32, h as f32), Color { r: 0, g: 0, b: 0, a: 1.0 });
        for (n, r) in rows.iter().enumerate() {
            p.text(&mut self.brush, w as f32 / 2.0, edge + step * n as f32 + size, size, r, Align::Center, true, Color::WHITE);
        }
        let cover: Vec<u8> = p.px.iter().map(|v| (v & 255) as u8).collect();
        let mask = subs::halo(&cover, w as usize, h as usize, edge as usize);
        let low = if up { (BAR + 44.0) * k } else { (f.h * 0.05).max(12.0 * k) };
        let at = (o.x + (f.w as i32 - w) / 2, o.y + f.h as i32 - h - low as i32);
        let _ = self.paper.show(self.speech, &p, &mask, at);
        let _ = unsafe { ShowWindow(self.speech, SW_SHOWNA) };
    }

    // [LCT-31]
    fn mark(&mut self) {
        self.marked = Instant::now();
        let (Some(e), Some(p)) = (&self.engine, self.file.clone()) else { return };
        if !self.cfg.reprise || !self.lived || genre(&p) != Some(Kind::Video) {
            return;
        }
        if let Some(f) = marks() {
            let mut m = Marks::load(&f);
            let old = m.clone();
            m.note(&p.to_string_lossy(), if self.seen == State::Ended { e.length() } else { e.time() }, e.length());
            if m != old {
                let _ = m.save(&f);
            }
        }
    }

    fn resume(&mut self) {
        let Some(p) = self.path().filter(|p| self.cfg.reprise && genre(p) == Some(Kind::Video)) else { return };
        if let Some(t) = marks().and_then(|f| Marks::load(&f).of(&p.to_string_lossy())) {
            self.jump(t);
            self.hint = Some((format!("Reprise à {}  ·  ↖ : début", clock(t)), Instant::now()));
            self.dirty();
        }
    }

    fn remember(&mut self) {
        self.cfg.reprise = !self.cfg.reprise;
        if let Some(p) = prefs() {
            let _ = self.cfg.save(&p);
        }
        match marks() {
            Some(f) if !self.cfg.reprise => {
                let _ = std::fs::remove_file(f);
            }
            _ => self.mark(),
        }
    }

    // [LCT-26]
    fn report(&self) {
        let Some(e) = &self.engine else { return };
        let (w, h) = e.size().unwrap_or_default();
        let kind = self.path().and_then(|p| p.extension().map(|x| x.to_string_lossy().into_owned())).unwrap_or_default();
        let mut v = vec![
            ("SHADE", env!("CARGO_PKG_VERSION").to_string()),
            ("Moteur", if self.by == By::Vlc { "VLC".into() } else { "Windows".into() }),
            ("Fichier", kind),
            ("Taille", format!("{w} × {h}")),
            ("Instant", format!("{:.1} / {:.1} s, {:?}", e.time(), e.length(), e.state())),
            ("Depuis l’ouverture", format!("{:.1} s", self.since.elapsed().as_secs_f32())),
        ];
        v.extend(e.facts());
        let t = v.iter().map(|(a, b)| format!("{a} : {b}")).collect::<Vec<_>>().join("\r\n");
        let _ = shade_win::clip::copy_text(self.hwnd, &t);
    }

    // [LCT-19]
    fn key(&mut self, k: VIRTUAL_KEY) -> Option<Hit> {
        match k {
            VK_ESCAPE if self.full.is_some() => return Some(Hit::Full),
            VK_ESCAPE => return Some(Hit::Close),
            VK_F11 | VK_F => return Some(Hit::Full),
            VK_SPACE | VK_K => return Some(Hit::Play),
            VK_LEFT => return Some(Hit::Back),
            VK_RIGHT => return Some(Hit::Forward),
            VK_PRIOR | VK_P => return Some(Hit::Before),
            VK_NEXT | VK_N => return Some(Hit::After),
            VK_M => return Some(Hit::Mute),
            VK_I => self.report(),
            VK_APPS => return Some(Hit::Menu),
            VK_UP => self.louder(0.05),
            VK_DOWN => self.louder(-0.05),
            VK_HOME => self.jump(0.0),
            _ => {}
        }
        None
    }

    fn under(&self, p: (f32, f32)) -> Option<Hit> {
        self.hits.iter().find(|x| x.0.has(p.0, p.1)).map(|x| x.1)
    }

    fn slide(&mut self, h: Hit, x: f32) {
        let Some(b) = self.hits.iter().find(|b| b.1 == h).map(|b| b.0.inset(8.0 * self.k)) else { return };
        let v = part(b, x);
        self.drag = Some((h, v));
        if h == Hit::Volume {
            self.cfg.volume = v;
            self.cfg.muet = false;
            self.louder(0.0);
        }
        self.dirty();
    }

    // [LCT-20]
    fn down(&mut self, p: (f32, f32)) {
        if let Some(h @ (Hit::Track | Hit::Volume)) = self.under(p) {
            unsafe { SetCapture(self.hwnd) };
            self.slide(h, p.0);
        }
    }

    fn up(&mut self, p: (f32, f32)) -> Option<Hit> {
        if let Some((h, _)) = self.drag {
            let _ = unsafe { ReleaseCapture() };
            if h == Hit::Track {
                self.slide(h, p.0);
                let t = self.times();
                self.drag = None;
                self.jump(t.0);
            }
            self.drag = None;
            self.dirty();
            return None;
        }
        self.under(p)
    }

    fn wake(&mut self) {
        self.moved = Instant::now();
        self.bars = true;
        if self.full.is_some() {
            unsafe { SetTimer(Some(self.hwnd), HIDE, 2000, None) };
        }
    }

    fn motion(&mut self, p: (f32, f32)) {
        if p == self.mouse {
            return;
        }
        self.mouse = p;
        let show = !self.bars;
        self.wake();
        if let Some((h, _)) = self.drag {
            return self.slide(h, p.0);
        }
        let hot = self.under(p);
        if show || hot != self.hot {
            self.hot = hot;
            self.dirty();
        }
        unsafe {
            if show {
                SetCursor(LoadCursorW(None, IDC_ARROW).ok());
            }
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
            let _ = TrackMouseEvent(&mut t);
        }
    }

    fn shown(&self, ink: Color) -> Shown {
        let (time, length) = self.times();
        Shown {
            time,
            length,
            playing: self.seen == State::Playing,
            volume: self.cfg.volume,
            mute: self.cfg.muet,
            full: self.full.is_some(),
            hot: self.drag.map(|d| d.0).or(self.hot),
            near: self.at > 0,
            more: self.at + 1 < self.all.len(),
            ink,
            accent: self.accent,
        }
    }

    // [LCT-21]
    fn steer(&mut self) {
        if self.full.is_none() || !self.bars || self.leaving {
            let _ = unsafe { ShowWindow(self.pilot, SW_HIDE) };
            if self.full.is_some() {
                self.hits.clear();
            }
            return;
        }
        let k = self.k;
        let (w, h) = (self.frame.w as f32, self.frame.h as f32);
        let b = Box2::new(0.0, 0.0, (w - 48.0 * k).min(920.0 * k).round(), (BAR * k).round());
        let at = (((w - b.w) / 2.0).round(), h - b.h - (28.0 * k).round());
        let mut f = Frame::new(b.w as i32, b.h as i32);
        f.fill(b, Color { r: 14, g: 16, b: 21, a: 1.0 });
        let s = self.shown(Color::WHITE);
        self.hits = controls(&mut f, &mut self.brush, b, k, &s);
        for x in &mut self.hits {
            (x.0.x, x.0.y) = (x.0.x + at.0, x.0.y + at.1);
        }
        let mask = player::corner(f.w, f.h, 18.0 * k, 0.88);
        let mut p = POINT { x: at.0 as i32, y: at.1 as i32 };
        unsafe {
            let _ = ClientToScreen(self.hwnd, &mut p);
            let _ = self.surface.show(self.pilot, &f, &mask, (p.x, p.y));
            let _ = ShowWindow(self.pilot, SW_SHOWNA);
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

    // [LCT-22]
    fn draw(&mut self) {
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
        let film = self.film();
        let size = self.engine.as_ref().and_then(|e| e.size());
        let path = self.path();
        let name = path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if size.is_some() && !full {
            self.frame.fill(film, Color { r: 0, g: 0, b: 0, a: 1.0 });
        }
        if size.is_none() {
            self.cover(film, &name, path.and_then(|p| genre(&p)), ink);
        }
        if full {
            return;
        }
        self.hits.clear();
        let s = self.shown(ink);
        let (f, b) = (&mut self.frame, &mut self.brush);
        for (n, (icon, x)) in [(icons::CLOSE, Hit::Close), (icons::SQUARE, Hit::Grow), (icons::MINUS, Hit::Shrink)].into_iter().enumerate() {
            let r = Box2::new(wide - (42.0 + n as f32 * 38.0) * k, 7.0 * k, 32.0 * k, 32.0 * k);
            if self.hot == Some(x) {
                f.round(b, r, 9.0 * k, if n == 0 { self.accent.alpha(0.6) } else { ink.alpha(0.14) });
            }
            f.icon(b, icon, r.x + 8.0 * k, r.y + 8.0 * k, 16.0 * k, ink.alpha(0.85), false);
            self.hits.push((r, x));
        }
        let mut more = Vec::new();
        if self.all.len() > 1 {
            more.push(format!("{} / {}", self.at + 1, self.all.len()));
        }
        more.extend(size.map(|(w, h)| format!("{w} × {h}")));
        if self.engine.is_some() {
            more.push(if self.by == By::Vlc { "moteur VLC".into() } else { "moteur Windows".into() });
        }
        if let Some(h) = &self.hint {
            more = vec![h.0.clone()];
        }
        let more = more.join("  ·  ");
        let side = b.width(&more, 12.0 * k, false);
        let title = b.elide(&name, 14.0 * k, true, (wide - 190.0 * k - side).max(40.0));
        let used = f.text(b, 18.0 * k, 29.0 * k, 14.0 * k, &title, Align::Left, true, ink);
        f.text(b, 18.0 * k + used + 14.0 * k, 29.0 * k, 12.0 * k, &more, Align::Left, false, ink.alpha(0.6));
        let bar = Box2::new(0.0, tall - BAR * k, wide, BAR * k);
        self.hits.extend(controls(f, b, bar, k, &s));
        let big = unsafe { IsZoomed(self.hwnd) }.as_bool();
        let r = if big { 0.0 } else { self.glass.arrondi.min(32.0) * k };
        self.frame.outline(r, if big { 0.0 } else { 1.0 }, self.ink.alpha(0.2));
    }

    // [LCT-23]
    fn cover(&mut self, film: Box2, name: &str, kind: Option<Kind>, ink: Color) {
        let k = self.k;
        let side = (film.h * 0.56).min(300.0 * k).max(40.0 * k).round();
        if self.art.as_ref().is_none_or(|a| a.0 != side as u32) {
            self.art = self.card.cover.clone().and_then(|c| image::fit(c, side as u32, side as u32, true)).map(|mut c| {
                let m = player::corner(side as i32, side as i32, 22.0 * k, 1.0);
                for (p, a) in c.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(m) {
                    p.iter_mut().for_each(|v| *v = (*v as u32 * a as u32 / 255) as u8);
                }
                (side as u32, c)
            });
        }
        let (f, b) = (&mut self.frame, &mut self.brush);
        let mid = film.x + film.w / 2.0;
        let r = Box2::new((mid - side / 2.0).round(), (film.y + (film.h - side) / 2.0 - 26.0 * k).round(), side, side);
        let well = self.failed.is_none() && self.note.is_none();
        match &self.art {
            Some((_, c)) if well => f.image(c, r.x, r.y),
            _ => {
                f.round(b, r, 22.0 * k, self.accent.alpha(0.16));
                let i = side * 0.44;
                let icon = if kind == Some(Kind::Audio) { icons::MUSIC } else { icons::FILM };
                f.icon(b, icon, r.x + (side - i) / 2.0, r.y + (side - i) / 2.0, i, self.accent, false);
            }
        }
        let under = match (&self.failed, &self.note, self.engine.is_some()) {
            (Some(t), ..) | (_, Some(t), _) => t.clone(),
            (.., false) => "Chargement…".into(),
            _ if !self.card.title.is_empty() => self.card.title.clone(),
            _ => name.rsplit_once('.').map_or(name, |n| n.0).to_string(),
        };
        let t = b.elide(&under, 16.0 * k, true, film.w - 40.0 * k);
        f.text(b, mid, r.y + side + 30.0 * k, 16.0 * k, &t, Align::Center, true, ink.alpha(0.95));
        let more = [self.card.artist.as_str(), self.card.album.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("  ·  ");
        if well && !more.is_empty() {
            let t = b.elide(&more, 13.0 * k, false, film.w - 40.0 * k);
            f.text(b, mid, r.y + side + 51.0 * k, 13.0 * k, &t, Align::Center, false, ink.alpha(0.65));
        }
    }
}

unsafe extern "system" fn still(h: HWND, _: LPARAM) -> windows::core::BOOL {
    unsafe {
        if IsWindowEnabled(h).as_bool() {
            let _ = EnableWindow(h, false);
        }
    }
    true.into()
}

// [LCT-24]
fn controls(f: &mut Frame, b: &mut Brush, r: Box2, k: f32, s: &Shown) -> Vec<(Box2, Hit)> {
    let mut hits = Vec::new();
    let ink = s.ink;
    let done = if s.length > 0.0 { (s.time / s.length).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let edge = 18.0 * k;
    let side = b.width("0:00:00", 12.5 * k, false).max(34.0 * k);
    let y = r.y + 24.0 * k;
    f.text(b, r.x + edge, y + 4.5 * k, 12.5 * k, &clock(s.time), Align::Left, false, ink.alpha(0.8));
    f.text(b, r.x + r.w - edge, y + 4.5 * k, 12.5 * k, &clock(s.length), Align::Right, false, ink.alpha(0.8));
    let mut line = |x: f32, y: f32, w: f32, v: f32, hot: bool, c: Color| {
        let t = if hot { 6.0 } else { 4.0 } * k;
        f.round(b, Box2::new(x, y - t / 2.0, w, t), t / 2.0, ink.alpha(0.2));
        if v > 0.0 {
            f.round(b, Box2::new(x, y - t / 2.0, (w * v).max(t), t), t / 2.0, c);
        }
        let d = if hot { 14.0 } else { 10.0 } * k;
        f.round(b, Box2::new(x + w * v - d / 2.0, y - d / 2.0, d, d), d / 2.0, c);
    };
    let (x, w) = (r.x + edge + side + 10.0 * k, r.w - 2.0 * (edge + side + 10.0 * k));
    line(x, y, w, done, s.hot == Some(Hit::Track), s.accent);
    hits.push((Box2::new(x - 8.0 * k, y - 11.0 * k, w + 16.0 * k, 22.0 * k), Hit::Track));
    let row = r.y + 62.0 * k;
    let vol = Box2::new(r.x + edge + 36.0 * k, row, 90.0 * k, 0.0);
    if r.w > 440.0 * k {
        line(vol.x, vol.y, vol.w, if s.mute { 0.0 } else { s.volume }, s.hot == Some(Hit::Volume), ink.alpha(0.85));
        hits.push((Box2::new(vol.x - 8.0 * k, row - 11.0 * k, vol.w + 16.0 * k, 22.0 * k), Hit::Volume));
    }
    let mid = r.x + r.w / 2.0;
    let place = if s.mute || s.volume <= 0.0 { icons::VOLUME_OFF } else { icons::VOLUME };
    let buttons = [
        (place, Hit::Mute, r.x + edge + 12.0 * k, 34.0, true),
        (icons::BEFORE, Hit::Before, mid - 92.0 * k, 36.0, s.near || s.time > 1.0),
        (icons::REWIND, Hit::Back, mid - 50.0 * k, 36.0, s.length > 0.0),
        (if s.playing { icons::PAUSE } else { icons::PLAY }, Hit::Play, mid, 46.0, true),
        (icons::FORWARD, Hit::Forward, mid + 50.0 * k, 36.0, s.length > 0.0),
        (icons::AFTER, Hit::After, mid + 92.0 * k, 36.0, s.more),
        (icons::MORE, Hit::Menu, r.x + r.w - edge - 50.0 * k, 34.0, true),
        (if s.full { icons::RESTORE } else { icons::MONITOR }, Hit::Full, r.x + r.w - edge - 12.0 * k, 34.0, true),
    ];
    for (icon, h, x, d, on) in buttons {
        let d = d * k;
        let c = Box2::new(x - d / 2.0, row - d / 2.0, d, d);
        let hot = s.hot == Some(h) && on;
        if h == Hit::Play {
            f.round(b, c, d / 2.0, s.accent.alpha(if hot { 1.0 } else { 0.85 }));
        } else if hot {
            f.round(b, c, 11.0 * k, ink.alpha(0.14));
        }
        let i = if h == Hit::Play { 20.0 } else { 17.0 } * k;
        let shift = if icon == icons::PLAY { 1.5 * k } else { 0.0 };
        let c = if h == Hit::Play { Color::WHITE } else { ink.alpha(if on { 0.9 } else { 0.3 }) };
        f.icon(b, icon, x - i / 2.0 + shift, row - i / 2.0, i, c, h == Hit::Play);
        if on {
            hits.push((Box2::new(x - d / 2.0, row - d / 2.0, d, d), h));
        }
    }
    hits
}
