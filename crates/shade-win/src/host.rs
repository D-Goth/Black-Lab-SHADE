use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

use shade_core::config::Config;
use shade_core::icons;
use shade_win::menu::{self, Place, Row};
use shade_win::{assist, bus, fond, look, sys, tempo};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW, GetExitCodeProcess, INFINITE, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    WaitForSingleObject,
};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::{bureau, calcul, capture, depart, dock, fichiers, images, lecteur, maj, plan, presse, reglages, session, taches, vue};

pub const GUARD: &str = "--gardien";
pub const FIOLE: &[u8] = include_bytes!("../../../assets/img/fiole.png");
const CLASS: PCWSTR = w!("ShadeHote");
const TRAY: u32 = WM_APP + 1;
const ENDED: u32 = WM_APP + 2;
const RESIDENT: usize = 10;
const OPEN: usize = 11;
const CENTER: usize = 12;
const SNIP: usize = 13;
const TASKS: usize = 14;
const SUMS: usize = 15;
const CAPTURE: &str = "--capture";
pub const SETTINGS: &str = "--reglages";

static HOST: AtomicIsize = AtomicIsize::new(0);
static ROOTS: [AtomicIsize; 3] = [const { AtomicIsize::new(0) }; 3];
const PARTS: [Part; 3] = [Part::Desk, Part::Bar, Part::Modules];

// [HOT-02]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    Bar = 0,
    Modules = 1,
    Desk = 2,
}

pub fn running(p: Part) -> bool {
    ROOTS[p as usize].load(Ordering::Relaxed) != 0
}

pub fn wanted(c: &Config, p: Part) -> bool {
    match p {
        Part::Bar => c.barre_active || session::alone(),
        Part::Modules => c.modules_actifs,
        Part::Desk => session::alone(),
    }
}

pub fn root(p: Part, h: HWND) {
    ROOTS[p as usize].store(h.0 as isize, Ordering::Relaxed);
}

// [HOT-03]
fn start(p: Part) {
    if ROOTS[p as usize].swap(-1, Ordering::Relaxed) != 0 {
        return;
    }
    std::thread::spawn(move || {
        let r = match p {
            Part::Bar => dock::app::run(),
            Part::Modules => bureau::app::run(),
            Part::Desk => plan::run(),
        };
        ROOTS[p as usize].store(0, Ordering::Relaxed);
        if let Err(e) = r {
            if p == Part::Bar {
                dock::taskbar::give_back();
            }
            let n = ["La barre", "Les modules", "Le bureau"][p as usize];
            sys::crisis(&format!("SHADE : {n}, démarrage impossible.\n\n{e}"));
        }
        bus::post(HOST.load(Ordering::Relaxed), ENDED, 0, 0);
    });
}

fn stop(p: Part) {
    bus::post(ROOTS[p as usize].load(Ordering::Relaxed), WM_CLOSE, 0, 0);
}

// [HOT-04]
pub fn enable(p: Part, on: bool) {
    let r = look::edit(|c| *(if p == Part::Bar { &mut c.barre_active } else { &mut c.modules_actifs }) = on);
    if let Err(e) = r {
        sys::alert(&e.to_string());
    }
    if on { start(p) } else { stop(p) }
}

// [HOT-14]
pub fn free() -> bool {
    if fichiers::copie::busy() {
        if !sys::confirm(
            "Un transfert est en cours",
            "Quitter SHADE l’arrête : les fichiers déjà copiés restent, les autres gardent leur original. ",
            "Quitter quand même",
        ) {
            return false;
        }
        fichiers::copie::halt();
    }
    true
}

pub fn quit() {
    if free() {
        close();
    }
}

pub fn close() {
    bus::post(HOST.load(Ordering::Relaxed), WM_CLOSE, 0, 0);
}

pub fn ended() {
    bus::post(HOST.load(Ordering::Relaxed), ENDED, 0, 0);
}

fn send(h: HWND, kind: usize, t: &str) {
    let t: Vec<u16> = t.encode_utf16().collect();
    let d = COPYDATASTRUCT { dwData: kind, cbData: (t.len() * 2) as u32, lpData: t.as_ptr() as *mut _ };
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let _ = AllowSetForegroundWindow(pid);
        SendMessageW(h, WM_COPYDATA, None, Some(LPARAM(&raw const d as isize)));
    }
}

// [HOT-05]
fn target(args: &[String]) -> Option<PathBuf> {
    let a = args.first()?.trim_matches('"').trim();
    if a == "--fichiers" {
        return Some(args.get(1).map(PathBuf::from).unwrap_or_default());
    }
    Some(PathBuf::from(if a.ends_with(':') { format!("{a}\\") } else { a.to_string() }))
}

// [HOT-13]
fn visit(p: PathBuf, new: bool) {
    if images::accepts(&p) && p.is_file() {
        images::open(p, Vec::new());
    } else {
        fichiers::win::open(p, new);
    }
}

// [HOT-06]
pub fn run(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let desk = args.first().is_some_and(|a| a == session::DESK);
    if desk {
        session::enter();
    }
    let center = args.first().is_some_and(|a| a == SETTINGS);
    let snip = args.first().is_some_and(|a| a == CAPTURE);
    let tasks = args.first().is_some_and(|a| a == taches::OPEN);
    let sums = args.first().is_some_and(|a| a == calcul::OPEN);
    let path = target(&args).filter(|_| !desk && !center && !snip && !tasks && !sums);
    if let Ok(h) = unsafe { FindWindowW(CLASS, None) } {
        match &path {
            Some(p) => send(h, OPEN, &p.to_string_lossy()),
            None if snip => send(h, SNIP, ""),
            None if tasks => send(h, TASKS, ""),
            None if sums => send(h, SUMS, ""),
            None => send(h, if center { CENTER } else { RESIDENT }, ""),
        }
        return Ok(());
    }
    tempo::unbridle();
    std::thread::spawn(assist::repair);
    std::thread::spawn(fichiers::work::sweep);
    sys::dark_menus();
    let hwnd = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst.into(), lpszClassName: CLASS, ..Default::default() };
        RegisterClassW(&class);
        CreateWindowExW(WS_EX_TOOLWINDOW, CLASS, w!("SHADE"), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst.into()), None)?
    };
    HOST.store(hwnd.0 as isize, Ordering::Relaxed);
    fond::watch();
    if tasks {
        taches::open();
    }
    if sums {
        calcul::open(None);
    }
    match path {
        Some(p) => visit(p, true),
        None if tasks || sums => {}
        None => resident()?,
    }
    if center {
        reglages::open();
    }
    if snip {
        capture::start(capture::Mode::Choose);
    }
    adopt();
    maj::watch();
    if desk {
        std::thread::spawn(|| {
            let real = |p: Part| ROOTS[p as usize].load(Ordering::Relaxed) > 0;
            while !(real(Part::Bar) && real(Part::Desk)) {
                std::thread::sleep(Duration::from_millis(50));
            }
            session::ready();
        });
    }
    let mut m = MSG::default();
    while unsafe { GetMessageW(&mut m, None, 0, 0) }.as_bool() {
        unsafe { DispatchMessageW(&m) };
    }
    tray(hwnd, false);
    PARTS.into_iter().for_each(stop);
    fichiers::win::close_all();
    reglages::close();
    taches::close();
    presse::close();
    presse::stop();
    vue::close();
    taches::journal::stop();
    images::close();
    calcul::close();
    let end = Instant::now() + Duration::from_secs(8);
    while Instant::now() < end
        && (PARTS.into_iter().any(running)
            || fichiers::win::count() > 0
            || reglages::shown()
            || taches::shown()
            || presse::shown()
            || vue::shown()
            || images::shown()
            || calcul::shown()
            || capture::busy())
    {
        std::thread::sleep(Duration::from_millis(20));
    }
    if desk {
        session::leave();
    }
    Ok(())
}

// [HOT-07]
fn resident() -> Result<(), Box<dyn std::error::Error>> {
    let p = sys::config_path().ok_or("dossier des réglages introuvable")?;
    let c = match Config::load(&p) {
        Ok(c) => c,
        Err(e) => {
            let old = p.with_extension("json.illisible");
            std::fs::rename(&p, &old)?;
            sys::alert(&format!("{e}\n\nVos anciens réglages sont conservés dans :\n{}", old.display()));
            Config::default()
        }
    };
    if !p.exists() {
        c.save(&p)?;
    }
    tray(HWND(HOST.load(Ordering::Relaxed) as *mut _), true);
    capture::watch();
    taches::journal::start();
    presse::start();
    for part in PARTS {
        if wanted(&c, part) {
            start(part);
        }
    }
    Ok(())
}

// [HOT-08]
fn adopt() {
    if sys::autostart("SHADE Barre") {
        sys::set_autostart("SHADE Barre", false);
        sys::set_autostart("SHADE", true);
    }
    if fichiers::ops::is_stale() {
        let _ = fichiers::ops::set_default(true);
    }
    depart::refresh();
    lecteur::defaut::repair();
    taches::repair();
}

// [HOT-09]
fn tray(h: HWND, on: bool) {
    let mut d = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_TIP | NIF_ICON,
        uCallbackMessage: TRAY,
        ..Default::default()
    };
    for (d, s) in d.szTip.iter_mut().zip("SHADE".encode_utf16()) {
        *d = s;
    }
    unsafe {
        if on {
            d.hIcon = sys::icon(false);
        }
        let _ = Shell_NotifyIconW(if on { NIM_ADD } else { NIM_DELETE }, &d);
    }
}

#[derive(Clone, Copy)]
enum Act {
    Files,
    Snip,
    Tasks,
    Sums,
    Center,
    Part(Part),
    Look(look::Look),
    Autostart,
    Update,
    Quit,
}

pub fn quit_name() -> &'static str {
    if session::alone() { "Revenir à l’Explorateur de Windows" } else { "Quitter SHADE" }
}

// [HOT-10]
fn open_menu() {
    let c = look::config();
    let mut rows = vec![
        Row::new("Explorateur de fichiers", Act::Files).icon(icons::FOLDER),
        Row::new("Capturer l’écran\tImpr. écran", Act::Snip).icon(icons::CAMERA),
        Row::new("Gestionnaire des tâches", Act::Tasks).icon(icons::TREND),
        Row::new("Calculatrice", Act::Sums).icon(icons::CALC),
        Row::new("Centre de commande…", Act::Center).icon(icons::SETTINGS),
        Row::Line,
        Row::new("Barre des tâches", Act::Part(Part::Bar)).check(running(Part::Bar)).when(!session::alone()),
        Row::new("Modules de bureau", Act::Part(Part::Modules)).check(running(Part::Modules)),
        look::rows(&c.verre, Act::Look),
        Row::new("Démarrer avec Windows", Act::Autostart).check(sys::autostart("SHADE")),
        Row::Line,
        Row::new(quit_name(), Act::Quit).icon(icons::POWER),
    ];
    if let Some(t) = maj::invitation() {
        rows.insert(0, Row::Line);
        rows.insert(0, Row::new(&t, Act::Update).icon(icons::DOWNLOAD));
    }
    match menu::show(rows, Place::Cursor) {
        Some(Act::Update) => maj::restart(),
        Some(Act::Files) => fichiers::win::open(PathBuf::new(), true),
        Some(Act::Snip) => capture::start(capture::Mode::Choose),
        Some(Act::Tasks) => taches::open(),
        Some(Act::Sums) => calcul::open(None),
        Some(Act::Center) => reglages::open(),
        Some(Act::Part(p)) => enable(p, !running(p)),
        Some(Act::Look(l)) => look::apply(l),
        Some(Act::Autostart) => sys::set_autostart("SHADE", !sys::autostart("SHADE")),
        Some(Act::Quit) => quit(),
        None => {}
    }
}

// [HOT-11]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    static AGAIN: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    match m {
        TRAY => match l.0 as u32 & 0xFFFF {
            WM_RBUTTONUP => open_menu(),
            WM_LBUTTONUP => fichiers::win::open(PathBuf::new(), false),
            _ => {}
        },
        ENDED => {
            if !PARTS.into_iter().any(running)
                && fichiers::win::count() == 0
                && !reglages::shown()
                && !taches::shown()
                && !images::shown()
                && !calcul::shown()
                && !capture::busy()
                && !fichiers::copie::busy()
            {
                unsafe { PostQuitMessage(0) };
            }
        }
        WM_COPYDATA => {
            let d = unsafe { &*(l.0 as *const COPYDATASTRUCT) };
            let n = d.cbData as usize / 2;
            let t =
                if d.lpData.is_null() || n == 0 { String::new() } else { String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(d.lpData.cast(), n) }) };
            match d.dwData {
                OPEN => visit(PathBuf::from(t), false),
                RESIDENT => {
                    let _ = resident();
                }
                CENTER => reglages::open(),
                TASKS => taches::open(),
                SUMS => calcul::open(None),
                SNIP => capture::start(capture::Mode::Choose),
                _ => return LRESULT(0),
            }
            return LRESULT(1);
        }
        WM_CLOSE => unsafe { PostQuitMessage(0) },
        WM_ENDSESSION if w.0 != 0 => {
            taches::journal::stop();
            dock::taskbar::give_back();
        }
        _ if m == *AGAIN.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }) => {
            if PARTS.into_iter().any(running) {
                tray(h, true);
            }
        }
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

// [BAR-06]
pub fn start_guard() -> bool {
    if session::alone() {
        return true;
    }
    use std::sync::atomic::AtomicBool;
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.load(Ordering::Relaxed) {
        return true;
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let id = std::process::id().to_string();
    let ok = [CREATE_NO_WINDOW | CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW].iter().any(|f| spawn(&exe, &[GUARD, &id], f.0));
    DONE.store(ok, Ordering::Relaxed);
    ok
}

fn spawn(exe: &Path, args: &[&str], flags: u32) -> bool {
    Command::new(exe).args(args).creation_flags(flags).spawn().is_ok()
}

// [BAR-07]
pub fn guard(pid: Option<u32>) {
    let Some(pid) = pid else { return };
    let born = Instant::now();
    let mut code = 0;
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            WaitForSingleObject(p, INFINITE);
            let _ = GetExitCodeProcess(p, &mut code);
            let _ = CloseHandle(p);
        }
    }
    dock::taskbar::give_back();
    if code >= 0xC000_0000 && born.elapsed() > Duration::from_secs(30) {
        let _ = std::env::current_exe().map(|e| spawn(&e, &[], 0));
    }
}
