use std::fs;
use std::io::Write;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use shade_win::sys;
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS};
use windows::Win32::System::Registry::*;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::{CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SHIFT};
use windows::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetSystemMetrics, PostMessageW, SM_CLEANBOOT, SW_SHOWNORMAL, WM_CLOSE};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

use crate::fichiers::ops;
use crate::session;

pub const START: &str = "--demarrage";
const LOGON: &str = "Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon";
const EXPLORER: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer";
const MOST: u32 = 2;
const STUFF: [&str; 2] = ["RunStuffHasBeenRun", "StartupHasBeenRun"];

static DUE: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];

fn put(key: &str, name: &str, v: &str) -> bool {
    let b: Vec<u16> = v.encode_utf16().chain([0]).collect();
    unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_SZ.0, Some(b.as_ptr().cast()), (b.len() * 2) as u32) == ERROR_SUCCESS
    }
}

fn drop_value(root: HKEY, key: &str, name: &str) -> bool {
    unsafe { RegDeleteKeyValueW(root, &HSTRING::from(key), &HSTRING::from(name)) == ERROR_SUCCESS }
}

// [DEP-01]
fn keeper() -> Option<PathBuf> {
    let d = match std::env::var_os("SHADE_REGLAGES") {
        Some(p) => PathBuf::from(p).parent()?.to_path_buf(),
        None => PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("SHADE"),
    };
    Some(d.join("garde.exe"))
}

fn line(exe: &Path) -> Option<String> {
    Some(format!("\"{}\" {START} \"{}\"", keeper()?.display(), exe.display()))
}

fn value() -> Option<String> {
    sys::reg_text(HKEY_CURRENT_USER, LOGON, "Shell").filter(|v| !v.is_empty())
}

pub fn on() -> bool {
    keeper().zip(value()).is_some_and(|(k, v)| v.to_lowercase().starts_with(&format!("\"{}\"", k.display()).to_lowercase()))
}

// [DEP-02]
fn install(exe: &Path) -> std::io::Result<()> {
    let k = keeper().ok_or(std::io::ErrorKind::NotFound)?;
    if fs::read(&k).ok().zip(fs::read(exe).ok()).is_some_and(|(a, b)| a == b) {
        return Ok(());
    }
    if let Some(d) = k.parent() {
        fs::create_dir_all(d)?;
    }
    let (fresh, old) = (k.with_extension("nouveau"), k.with_extension("ancien"));
    fs::copy(exe, &fresh)?;
    if k.exists() {
        let _ = fs::remove_file(&old);
        fs::rename(&k, &old)?;
    }
    fs::rename(&fresh, &k)?;
    let _ = fs::remove_file(&old);
    Ok(())
}

// [DEP-03]
pub fn set(want: bool) -> Result<(), String> {
    if !want {
        if !on() {
            return Ok(());
        }
        let ok = match sys::reg_text(HKEY_CURRENT_USER, LOGON, "ShadePrecedent") {
            Some(old) => put(LOGON, "Shell", &old) && drop_value(HKEY_CURRENT_USER, LOGON, "ShadePrecedent"),
            None => drop_value(HKEY_CURRENT_USER, LOGON, "Shell"),
        };
        count(0);
        log(if ok { "option coupée" } else { "option : Windows a refusé de la couper" });
        return if ok { Ok(()) } else { Err("Windows a refusé de retirer SHADE du démarrage.".into()) };
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    install(&exe).map_err(|e| format!("Le gardien n’a pas pu être installé : {e}"))?;
    if !on()
        && let Some(old) = value()
    {
        put(LOGON, "ShadePrecedent", &old);
    }
    count(0);
    let l = line(&exe).ok_or("dossier du gardien introuvable")?;
    let ok = put(LOGON, "Shell", &l) && on();
    log(if ok { "option activée" } else { "option : Windows a refusé de l’activer" });
    if ok { Ok(()) } else { Err("Windows a refusé d’inscrire SHADE au démarrage.".into()) }
}

// [DEP-04]
pub fn refresh() {
    let Ok(exe) = std::env::current_exe() else { return };
    if !on() || keeper().is_some_and(|k| k == exe) {
        return;
    }
    if let Some(l) = line(&exe).filter(|l| value().as_ref() != Some(l)) {
        put(LOGON, "Shell", &l);
    }
    let _ = install(&exe);
}

fn ledger() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("demarrage.txt"))
}

fn diary() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("journal-demarrage.txt"))
}

// [DEP-14]
pub fn log(s: &str) {
    let Some(p) = diary() else { return };
    let t = unsafe { GetLocalTime() };
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(p) {
        let _ = writeln!(f, "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {s}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    }
}

pub fn trim() {
    let Some((p, all)) = diary().and_then(|p| fs::read_to_string(&p).ok().map(|t| (p, t))) else { return };
    let v: Vec<&str> = all.lines().collect();
    if v.len() > 300 {
        let _ = fs::write(p, v[v.len() - 200..].join("\n") + "\n");
    }
}

// [DEP-05]
pub fn count(n: u32) {
    let Some(p) = ledger() else { return };
    let _ = if n == 0 { fs::remove_file(p) } else { p.parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| fs::write(p, n.to_string())) };
}

fn tries() -> u32 {
    ledger().and_then(|p| fs::read_to_string(p).ok()).and_then(|t| t.trim().parse().ok()).unwrap_or(0)
}

// [DEP-06]
pub fn run(target: Option<String>) {
    let shift = || unsafe { GetAsyncKeyState(VK_SHIFT.0 as i32) } < 0;
    let safe = unsafe { GetSystemMetrics(SM_CLEANBOOT) } != 0;
    let held = shift() && {
        std::thread::sleep(Duration::from_millis(400));
        shift()
    };
    trim();
    log(&format!("ouverture de session, gardien {}", env!("CARGO_PKG_VERSION")));
    if safe || held {
        log(if safe { "mode sans échec : place laissée à Windows" } else { "Maj maintenue : place laissée à Windows" });
        session::back();
        return;
    }
    let Some(exe) = target.map(PathBuf::from).filter(|p| p.is_file()) else {
        return give_up("shade.exe a été déplacé ou supprimé. L’Explorateur de Windows a repris sa place, et SHADE ne se lancera plus au démarrage.");
    };
    let n = tries();
    if n >= MOST {
        return give_up("SHADE n’a pas réussi à démarrer plusieurs fois de suite. L’Explorateur de Windows a repris sa place, et l’option a été coupée.");
    }
    count(n + 1);
    for (name, due) in STUFF.iter().zip(&DUE) {
        if !marked(name) {
            mark(name);
            due.store(true, Ordering::Relaxed);
        }
    }
    session::run(&exe, true);
}

pub fn give_up(why: &str) {
    log(&format!("abandon : {why}"));
    let _ = set(false);
    session::back();
    sys::crisis(why);
}

// [DEP-07]
pub fn settled() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(45));
        count(0);
        log("démarrage réussi");
    });
}

fn session_key() -> Option<String> {
    let mut id = 0;
    unsafe { ProcessIdToSessionId(std::process::id(), &mut id) }.ok()?;
    Some(format!("{EXPLORER}\\SessionInfo\\{id}"))
}

fn marked(name: &str) -> bool {
    let Some(k) = session_key() else { return false };
    let mut h = HKEY::default();
    let ok = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(format!("{k}\\{name}")), None, KEY_READ, &mut h) } == ERROR_SUCCESS;
    if ok {
        let _ = unsafe { RegCloseKey(h) };
    }
    ok
}

fn mark(name: &str) {
    let Some(k) = session_key() else { return };
    let mut h = HKEY::default();
    unsafe {
        let path = HSTRING::from(format!("{k}\\{name}"));
        if RegCreateKeyExW(HKEY_CURRENT_USER, &path, None, PCWSTR::null(), REG_OPTION_VOLATILE, KEY_WRITE, None, &mut h, None) == ERROR_SUCCESS {
            let _ = RegCloseKey(h);
        }
    }
}

// [DEP-08]
pub fn programs() {
    std::thread::spawn(|| {
        if DUE[0].swap(false, Ordering::Relaxed) {
            entries().iter().for_each(|c| launch(c));
        }
        if DUE[1].swap(false, Ordering::Relaxed) {
            [FOLDERID_Startup, FOLDERID_CommonStartup].iter().filter_map(ops::known).for_each(|d| folder(&d));
        }
    });
}

// [DEP-09]
fn folder(d: &Path) {
    let mut v: Vec<PathBuf> = fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    v.sort();
    for p in v {
        let name = p.file_name().unwrap_or_default();
        if name.eq_ignore_ascii_case("desktop.ini") || refused("StartupFolder", name) {
            continue;
        }
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(p.as_os_str()), None, &HSTRING::from(d.as_os_str()), SW_SHOWNORMAL) };
    }
}

// [DEP-12]
pub fn values(root: HKEY, key: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    let mut h = HKEY::default();
    unsafe {
        if RegOpenKeyExW(root, &HSTRING::from(key), None, KEY_READ, &mut h) != ERROR_SUCCESS {
            return v;
        }
        for i in 0.. {
            let mut name = [0u16; 1024];
            let mut n = name.len() as u32;
            let r = RegEnumValueW(h, i, Some(PWSTR(name.as_mut_ptr())), &mut n, None, None, None, None);
            if r != ERROR_SUCCESS {
                break;
            }
            let mut b = [0u16; 4096];
            let mut len = size_of_val(&b) as u32;
            let any = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
            if RegGetValueW(h, None, PCWSTR(name.as_ptr()), any, None, Some(b.as_mut_ptr().cast()), Some(&mut len)) == ERROR_SUCCESS {
                v.push((sys::wide(&name), sys::wide(&b)));
            }
        }
        let _ = RegCloseKey(h);
    }
    v
}

fn entries() -> Vec<String> {
    let run = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    let old = "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run";
    let mut v: Vec<String> = Vec::new();
    for (root, key, kind) in [(HKEY_LOCAL_MACHINE, run, "Run"), (HKEY_LOCAL_MACHINE, old, "Run32"), (HKEY_CURRENT_USER, run, "Run")] {
        let all = values(root, key).into_iter().filter(|(n, _)| !n.starts_with("SHADE") && !refused(kind, std::ffi::OsStr::new(n)));
        v.extend(all.map(|e| e.1));
    }
    let once = format!("{run}Once");
    for (n, c) in values(HKEY_CURRENT_USER, &once) {
        if drop_value(HKEY_CURRENT_USER, &once, &n) {
            v.push(c);
        }
    }
    v.retain(|c| !c.is_empty());
    v
}

// [DEP-13]
fn launch(line: &str) {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
    let mut c: Vec<u16> = line.encode_utf16().chain([0]).collect();
    let (si, mut pi) = (STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() }, PROCESS_INFORMATION::default());
    unsafe {
        let at = HSTRING::from(home.as_os_str());
        if CreateProcessW(None, Some(PWSTR(c.as_mut_ptr())), None, None, false, Default::default(), None, &at, &si, &mut pi).is_ok() {
            let _ = CloseHandle(pi.hProcess);
            let _ = CloseHandle(pi.hThread);
        }
    }
}

fn refused(kind: &str, name: &std::ffi::OsStr) -> bool {
    let n: Vec<u16> = name.encode_wide().chain([0]).collect();
    let key = HSTRING::from(format!("{EXPLORER}\\StartupApproved\\{kind}"));
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().any(|root| {
        let (mut b, mut len) = ([0u8; 64], 64u32);
        let r = unsafe { RegGetValueW(root, &key, PCWSTR(n.as_ptr()), RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr().cast()), Some(&mut len)) };
        r == ERROR_SUCCESS && len > 0 && b[0] & 1 == 1
    })
}

// [DEP-10]
pub fn give_back() {
    let _ = set(false);
    let host = unsafe { FindWindowW(w!("ShadeHote"), None) };
    if let Ok(h) = host.as_ref().copied()
        && session::running()
    {
        let _ = unsafe { PostMessageW(Some(h), WM_CLOSE, Default::default(), Default::default()) };
        return;
    }
    if crate::dock::taskbar::bars().is_empty() {
        session::back();
    }
    crate::dock::taskbar::give_back();
}

// [DEP-11]
pub fn choose() {
    if on() {
        if let Err(e) = set(false) {
            sys::alert(&e);
        }
        return;
    }
    let t = "SHADE s’ouvrira à la place de l’Explorateur de Windows à chaque ouverture de session, pour votre compte seulement.\n\n\
        Pour revenir à Windows :\n\
        •  Maj maintenue à l’ouverture de session : Windows, pour cette fois ;\n\
        •  Ctrl+Alt+Maj+E en cas de blocage ;\n\
        •  cette option, à couper ici ;\n\
        •  en dernier recours, Ctrl+Maj+Échap, puis lancer explorer.exe.\n\n\
        Après plusieurs démarrages ratés, SHADE rend la place tout seul. Avant de supprimer shade.exe, coupez cette option.";
    if sys::confirm("SHADE à chaque démarrage", t, "Activer")
        && let Err(e) = set(true)
    {
        sys::alert(&e);
    }
}
