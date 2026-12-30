use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use shade_core::desk::Falls;
use shade_win::{fond, sys};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Accessibility::HWINEVENTHOOK;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, w};

use super::depart;
use super::dock::{taskbar, tasks};

pub const RUN: &str = "--session";
pub const DESK: &str = "--bureau";
const LEAVE: i32 = 78;
const RENEW: i32 = 79;
const MUTEX: PCWSTR = w!("BlackLabShadeSession");
const READY: &str = "SHADE_PRET";
const KEEPER: &str = "SHADE_GARDIEN";

static ALONE: AtomicBool = AtomicBool::new(false);
static FRESH: AtomicBool = AtomicBool::new(false);

// [SES-01]
pub fn alone() -> bool {
    ALONE.load(Ordering::Relaxed)
}

pub fn enter() {
    ALONE.store(true, Ordering::Relaxed);
    fond::solo();
    let mut m = MINIMIZEDMETRICS { cbSize: size_of::<MINIMIZEDMETRICS>() as u32, ..Default::default() };
    unsafe {
        if SystemParametersInfoW(SPI_GETMINIMIZEDMETRICS, m.cbSize, Some((&raw mut m).cast()), Default::default()).is_ok() {
            m.iArrange = MINIMIZEDMETRICS_ARRANGE(m.iArrange.0 | ARW_HIDE);
            let _ = SystemParametersInfoW(SPI_SETMINIMIZEDMETRICS, m.cbSize, Some((&raw mut m).cast()), Default::default());
        }
    }
}

// [SES-02]
pub fn ready() {
    if let Ok(n) = std::env::var(READY)
        && let Ok(e) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, &HSTRING::from(n)) }
    {
        let _ = unsafe { SetEvent(e) };
        let _ = unsafe { CloseHandle(e) };
    }
}

pub fn leave() -> ! {
    let kept = kept();
    if !kept {
        back();
    }
    std::process::exit(if kept && FRESH.load(Ordering::Relaxed) { RENEW } else { LEAVE })
}

fn kept() -> bool {
    std::env::var(KEEPER).ok().and_then(|p| p.parse().ok()).is_some_and(alive)
}

// [SES-15]
pub fn renew() -> bool {
    let ok = kept();
    FRESH.store(ok, Ordering::Relaxed);
    ok
}

fn alive(pid: u32) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return false };
        let r = WaitForSingleObject(p, 0) != WAIT_OBJECT_0;
        let _ = CloseHandle(p);
        r
    }
}

fn windir() -> PathBuf {
    std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| "C:\\Windows".into())
}

// [SES-03]
pub fn holder() -> Option<(HWND, u32, String)> {
    unsafe {
        let h = GetShellWindow();
        if h.is_invalid() {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let n = tasks::program(h).rsplit('\\').next().unwrap_or("").to_lowercase();
        Some((h, pid, n))
    }
}

fn held_by(name: &str) -> bool {
    holder().is_some_and(|h| h.2 == name)
}

fn until(ms: u64, f: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < end {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    f()
}

// [SES-10]
fn fold_menus() {
    let f = unsafe { GetForegroundWindow() };
    let n = tasks::program(f).rsplit('\\').next().unwrap_or("").to_lowercase();
    if matches!(n.as_str(), "searchhost.exe" | "startmenuexperiencehost.exe" | "shellexperiencehost.exe" | "shellhost.exe") {
        super::dock::app::tap(&[(0x1B, true), (0x1B, false)]);
        std::thread::sleep(Duration::from_millis(700));
    }
}

// [SES-04]
fn close_explorer() -> bool {
    if held_by("explorer.exe") && taskbar::bars().is_empty() {
        until(8000, || !taskbar::bars().is_empty());
        std::thread::sleep(Duration::from_millis(1500));
    }
    fold_menus();
    let Some((h, ..)) = taskbar::bars().into_iter().find(|b| taskbar::class(b.0) == "Shell_TrayWnd") else { return !held_by("explorer.exe") };
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return false };
        let mut r = false;
        for ms in [8_000, 8_000, 12_000] {
            fold_menus();
            let _ = PostMessageW(Some(h), WM_USER + 436, WPARAM(0), LPARAM(0));
            r = WaitForSingleObject(p, ms) == WAIT_OBJECT_0;
            if r {
                break;
            }
        }
        let _ = CloseHandle(p);
        r && until(3000, || !held_by("explorer.exe"))
    }
}

// [SES-05]
fn start_runtime() {
    let p = windir().join("System32\\ShellAppRuntime.exe");
    if holder().is_some() || !p.is_file() || Command::new(p).spawn().is_err() {
        return;
    }
    until(5000, || held_by("shellappruntime.exe"));
    hide_runtime();
}

pub fn hide_runtime() {
    if let Some((h, _, n)) = holder()
        && n == "shellappruntime.exe"
        && unsafe { IsWindowVisible(h) }.as_bool()
    {
        let _ = unsafe { ShowWindowAsync(h, SW_HIDE) };
    }
}

// [SES-12]
fn intruder() -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let v = unsafe { &mut *(l.0 as *mut Vec<(HWND, u32, String)>) };
        let c = taskbar::class(h);
        if matches!(c.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Button") {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
            v.push((h, pid, c));
        }
        true.into()
    }
    let mut v: Vec<(HWND, u32, String)> = Vec::new();
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut v as isize)) };
    let named = |h: HWND| tasks::program(h).to_lowercase().ends_with("\\explorer.exe");
    let Some(pid) = v.iter().find(|w| w.2 == "Progman" && named(w.0)).map(|w| w.1) else { return Vec::new() };
    v.into_iter().filter(|w| w.1 == pid).map(|w| w.0).collect()
}

// [SES-16]
fn origin(pid: u32) -> String {
    let mut v: Vec<(u32, u32, String)> = Vec::new();
    unsafe {
        if let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut ok = Process32FirstW(s, &mut e).is_ok();
            while ok {
                v.push((e.th32ProcessID, e.th32ParentProcessID, sys::wide(&e.szExeFile)));
                ok = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
    }
    let find = |id: u32| v.iter().find(|p| p.0 == id);
    find(pid).and_then(|p| find(p.1)).map_or_else(|| "un programme déjà fermé".into(), |p| p.2.clone())
}

// [SES-13]
pub fn uncover() {
    static LAST: AtomicU32 = AtomicU32::new(0);
    hide_runtime();
    if held_by("explorer.exe") {
        return;
    }
    let found = intruder();
    if let Some(h) = found.first() {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(*h, Some(&mut pid)) };
        if LAST.swap(pid, Ordering::Relaxed) != pid {
            let s = format!("l’Explorateur de Windows est revenu, lancé par {}", origin(pid));
            super::trace::note(&s);
            depart::log(&s);
        }
    }
    for h in found {
        if unsafe { IsWindowVisible(h) }.as_bool() {
            super::trace::note(&format!("Explorateur : {} caché", taskbar::class(h)));
            let _ = unsafe { ShowWindowAsync(h, SW_HIDE) };
        }
    }
}

// [SES-17]
pub unsafe extern "system" fn shown(_: HWINEVENTHOOK, _: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == 0 && !h.is_invalid() && matches!(taskbar::class(h).as_str(), "Progman" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
        uncover();
    }
}

// [SES-14]
fn expel(tries: &mut u32) {
    if *tries < 4 && !intruder().is_empty() {
        *tries += 1;
        close_explorer();
    }
}

fn end_intruder() {
    let Some(h) = intruder().first().copied().filter(|_| !held_by("explorer.exe")) else { return };
    if close_explorer() && intruder().is_empty() {
        return;
    }
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
        if let Ok(p) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid) {
            if TerminateProcess(p, 0).is_ok() {
                WaitForSingleObject(p, 2000);
            }
            let _ = CloseHandle(p);
        }
    }
}

fn end_runtime() {
    let Some((_, pid, n)) = holder() else { return };
    if n != "shellappruntime.exe" {
        return;
    }
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, pid) {
            if TerminateProcess(p, 1).is_ok() {
                WaitForSingleObject(p, 2000);
            }
            let _ = CloseHandle(p);
        }
    }
}

// [SES-06]
pub fn back() -> bool {
    end_intruder();
    for _ in 0..3 {
        if held_by("explorer.exe") {
            return true;
        }
        end_runtime();
        let _ = Command::new(windir().join("explorer.exe")).spawn();
        if until(15_000, || held_by("explorer.exe") && !taskbar::bars().is_empty()) {
            return true;
        }
    }
    false
}

enum End {
    Left,
    Fell,
}

// [SES-07]
pub fn running() -> bool {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, MUTEX) }.is_ok_and(|h| unsafe { CloseHandle(h) }.is_ok())
}

pub fn run(exe: &Path, first: bool) {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let Ok(_) = CreateMutexW(None, false, MUTEX) else { return };
        if windows::Win32::Foundation::GetLastError() == windows::Win32::Foundation::ERROR_ALREADY_EXISTS {
            return;
        }
        let _ = RegisterHotKey(None, 1, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, b'E' as u32);
        if let Ok(h) = FindWindowW(w!("ShadeHote"), None) {
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
            until(12_000, || FindWindowW(w!("ShadeHote"), None).is_err());
        }
    }
    let plain = || {
        let _ = Command::new(exe).spawn();
    };
    let from = Instant::now();
    let closed = close_explorer();
    depart::log(&format!(
        "SHADE prend la place : Explorateur {} en {:.1} s",
        if closed { "absent ou fermé" } else { "resté ouvert" },
        from.elapsed().as_secs_f32()
    ));
    if !closed {
        plain();
        return sys::alert("L’Explorateur de Windows n’a pas voulu se fermer. Rien n’a été changé : SHADE continue à côté de lui.");
    }
    let mut falls = Falls::default();
    let born = Instant::now();
    let end = loop {
        start_runtime();
        let r = watch(exe, first);
        depart::log(&match r {
            Some(LEAVE | 0) => "SHADE fermé".into(),
            Some(RENEW) => "SHADE relancé après une mise à jour".into(),
            None => "raccourci d’urgence".into(),
            Some(n) => format!("SHADE arrêté, code {n}"),
        });
        match r {
            Some(LEAVE | 0) => break End::Left,
            Some(RENEW) if unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } == 0 => {}
            None => break End::Left,
            Some(_) if unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } != 0 => return depart::count(0),
            Some(_) if !falls.again(born.elapsed().as_secs()) => break End::Fell,
            Some(_) => {}
        }
    };
    depart::count(0);
    if unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } != 0 {
        return;
    }
    let cut = matches!(end, End::Fell) && depart::on() && depart::set(false).is_ok();
    let ok = back();
    depart::log(if ok { "Explorateur rétabli" } else { "Explorateur : pas de réponse" });
    match end {
        End::Left if ok => plain(),
        End::Fell if ok && cut => {
            sys::crisis("SHADE s’est arrêté plusieurs fois de suite. L’Explorateur de Windows a repris sa place, et SHADE ne se lancera plus au démarrage.")
        }
        End::Fell if ok => sys::crisis("SHADE s’est arrêté plusieurs fois de suite. L’Explorateur de Windows a repris sa place."),
        _ => sys::crisis("L’Explorateur de Windows n’a pas redémarré. Appuyez sur Ctrl+Maj+Échap, puis lancez explorer.exe depuis le Gestionnaire des tâches."),
    }
}

// [SES-08]
fn watch(exe: &Path, first: bool) -> Option<i32> {
    let me = std::process::id();
    let name = format!("Local\\ShadePret-{me}-{}", Instant::now().elapsed().as_nanos() ^ rand());
    let event = unsafe { CreateEventW(None, true, false, &HSTRING::from(&name)) }.ok()?;
    let child = Command::new(exe).arg(DESK).env(READY, &name).env(KEEPER, me.to_string()).spawn();
    let r = child.map(|mut c| wait(&mut c, event, first)).unwrap_or(Some(1));
    let _ = unsafe { CloseHandle(event) };
    r
}

fn rand() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}

fn wait(c: &mut Child, event: HANDLE, first: bool) -> Option<i32> {
    use std::os::windows::io::AsRawHandle;
    let h = [HANDLE(c.as_raw_handle())];
    let born = Instant::now();
    let mut up = false;
    let mut left = false;
    let mut tries = 0;
    loop {
        unsafe { MsgWaitForMultipleObjects(Some(&h), false, 1000, QS_ALLINPUT) };
        let mut m = MSG::default();
        while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
            if m.message == WM_HOTKEY {
                let _ = c.kill();
                let _ = c.wait();
                return None;
            }
        }
        if let Ok(Some(s)) = c.try_wait() {
            return Some(s.code().unwrap_or(1));
        }
        let now = unsafe { WaitForSingleObject(event, 0) } == WAIT_OBJECT_0;
        if now && !up {
            depart::log(&format!("SHADE prêt en {:.1} s", born.elapsed().as_secs_f32()));
        }
        if now && !up && first {
            static ONCE: std::sync::Once = std::sync::Once::new();
            ONCE.call_once(|| {
                depart::settled();
                depart::programs();
            });
        }
        up |= now;
        if up && !left {
            match holder() {
                Some((_, pid, n)) if n == "explorer.exe" => {
                    depart::log(&format!("l’Explorateur a repris le bureau, lancé par {}", origin(pid)));
                    left = !again(born);
                }
                None if born.elapsed().as_secs() < 600 => start_runtime(),
                Some(_) => expel(&mut tries),
                _ => {}
            }
        }
        if !up && born.elapsed().as_secs() > if first { 75 } else { 30 } {
            depart::log("SHADE n’a pas répondu à temps");
            let _ = c.kill();
            let _ = c.wait();
            return Some(1);
        }
    }
}

// [SES-11]
fn again(born: Instant) -> bool {
    if born.elapsed().as_secs() < 90 {
        if close_explorer() {
            start_runtime();
        }
        return true;
    }
    if let Ok(h) = unsafe { FindWindowW(w!("ShadeHote"), None) } {
        let _ = unsafe { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
    false
}

// [SES-09]
pub fn propose() {
    let t = "SHADE va fermer l’Explorateur de Windows et prendre toute sa place, jusqu’au prochain redémarrage.\n\n\
        Rien n’est modifié dans Windows. Enregistrez votre travail : les fenêtres de dossiers de Windows seront fermées, vos applications restent ouvertes.\n\n\
        Pour revenir :\n\
        •  menu de la barre, « Revenir à l’Explorateur de Windows » ;\n\
        •  en cas de blocage, Ctrl+Alt+Maj+E ;\n\
        •  en dernier recours, redémarrer le PC.";
    if sys::confirm("SHADE sans l’Explorateur", t, "Commencer l’essai")
        && let Ok(e) = std::env::current_exe()
    {
        let _ = Command::new(e).arg(RUN).spawn();
    }
}
