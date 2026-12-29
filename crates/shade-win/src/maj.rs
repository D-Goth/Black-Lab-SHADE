use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use shade_core::icons;
use shade_core::update::{self, KEY, Version};
use shade_win::prompt::{self, Answer, Form};
use shade_win::{bus, look, screen, sys};
use windows::Win32::Foundation::{CloseHandle, RECT};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};

use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect};

use crate::bureau::services;
use crate::dock::app::Act;
use crate::{dock, fichiers, host, session};

pub const AFTER: &str = "--apres";
const MOST: usize = 60 << 20;
const DAY: Duration = Duration::from_secs(86_400);

// [MJW-01]
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Idle,
    Busy,
    Current,
    Ready(Version),
    Failed(String),
}

static STATE: Mutex<State> = Mutex::new(State::Idle);
static BUSY: AtomicBool = AtomicBool::new(false);

pub fn state() -> State {
    STATE.lock().map(|s| s.clone()).unwrap_or(State::Idle)
}

fn set(v: State) {
    if let Ok(mut s) = STATE.lock() {
        *s = v;
    }
    bus::tell(bus::PREFS);
}

pub fn phrase() -> String {
    match state() {
        State::Idle => "Rien n’a été cherché depuis le lancement.".into(),
        State::Busy => "Recherche en cours…".into(),
        State::Current => "SHADE est à jour.".into(),
        State::Ready(v) => format!("La version {v} est installée, active au prochain lancement."),
        State::Failed(t) => t,
    }
}

// [MJW-10]
pub fn invitation() -> Option<String> {
    let State::Ready(v) = state() else { return None };
    Some(format!("Relancer pour passer à la version {v}"))
}

fn beside(exe: &Path, end: &str) -> PathBuf {
    let mut n = exe.file_name().unwrap_or_default().to_os_string();
    n.push(end);
    exe.with_file_name(n)
}

// [MJW-02]
fn olds(exe: &Path) -> impl Iterator<Item = PathBuf> {
    [".ancien", ".ancien2", ".ancien3", ".ancien4"].into_iter().map(|e| beside(exe, e))
}

fn swap(exe: &Path, new: &[u8]) -> std::io::Result<()> {
    let fresh = beside(exe, ".nouveau");
    fs::write(&fresh, new)?;
    let old = olds(exe).find(|p| !p.exists() || fs::remove_file(p).is_ok()).ok_or(std::io::ErrorKind::ResourceBusy)?;
    fs::rename(exe, &old)?;
    fs::rename(&fresh, exe).inspect_err(|_| {
        let _ = fs::rename(&old, exe);
    })
}

// [MJW-03]
fn fetch() -> Result<Option<Version>, String> {
    let lost = |_| "GitHub n’a pas répondu. Nouvel essai plus tard.".to_string();
    let none = |e: &windows::core::Error| e.code().0 as u32 & 0xFFFF == 404;
    let text = |b: Vec<u8>| String::from_utf8(b).map_err(|_| update::UpdateError::Unreadable.to_string());
    let sig = match services::get(&update::news()) {
        Ok(b) => text(b)?,
        Err(e) if none(&e) => return Ok(None),
        Err(e) => return Err(lost(e)),
    };
    let own = Version::own();
    let Some(v) = update::claimed(&sig).filter(|v| *v > own) else { return Ok(None) };
    let sig = text(services::get(&update::file(v, "shade.exe.minisig")).map_err(lost)?)?;
    let exe = services::fetch(&update::file(v, "shade.exe"), MOST).map_err(lost)?;
    let v = update::check(&exe, &sig, KEY, own).map_err(|e| e.to_string())?;
    let at = std::env::current_exe().map_err(|e| e.to_string())?;
    swap(&at, &exe).map_err(|e| format!("Le dossier de SHADE n’accepte pas la mise à jour : {e}"))?;
    Ok(Some(v))
}

// [MJW-04]
pub fn search(asked: bool) {
    if matches!(state(), State::Ready(_)) || BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        set(State::Busy);
        let mut new = None;
        set(match fetch() {
            Ok(Some(v)) => {
                mark(&v.to_string());
                new = Some(v);
                State::Ready(v)
            }
            Ok(None) => State::Current,
            Err(e) => State::Failed(e),
        });
        BUSY.store(false, Ordering::SeqCst);
        if let Some(v) = new {
            invite(v, asked);
        }
    });
}

// [MJW-07]
fn invite(v: Version, asked: bool) {
    if !asked && playing() {
        dock::app::send(Act::Say("Mise à jour installée".into(), format!("SHADE {v} vous attend. Rien ne presse.")));
    }
    while !asked && playing() {
        std::thread::sleep(Duration::from_secs(5));
    }
    let mut help = String::from("La mise à jour est installée. SHADE disparaît quelques secondes, le temps de se relancer. Vos applications restent ouvertes.");
    if fichiers::win::count() > 0 {
        help += "\n\nVos fenêtres de dossiers se fermeront.";
    }
    let title = format!("SHADE {v} est prêt");
    let f = Form { title: &title, help: &help, icon: icons::DOWNLOAD, fields: Vec::new(), yes: "Relancer maintenant", no: Some("Plus tard"), careful: !asked };
    if matches!(prompt::form(f), Answer::Yes(_)) {
        restart();
    }
}

// [MJW-08]
fn playing() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        let mut r = RECT::default();
        !h.is_invalid()
            && GetWindowRect(h, &mut r).is_ok()
            && !matches!(dock::taskbar::class(h).as_str(), "Progman" | "WorkerW" | "ShadePlan")
            && screen::monitors().iter().any(|m| screen::covers(m, &r, false))
    }
}

// [MJW-09]
fn note() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("maj.txt"))
}

fn mark(v: &str) {
    if let Some(p) = note() {
        let _ = fs::write(p, v);
    }
}

fn greet() {
    let Some(p) = note() else { return };
    let Ok(t) = fs::read_to_string(&p) else { return };
    let v = Version::own();
    if Version::read(&t).is_none_or(|n| n <= v) {
        let _ = fs::remove_file(p);
        if Version::read(&t) == Some(v) {
            dock::app::send(Act::Say("SHADE est à jour".into(), format!("Version {v}")));
        }
    }
}

// [MJW-05]
pub fn watch() {
    std::thread::spawn(|| {
        if let Ok(exe) = std::env::current_exe() {
            std::thread::sleep(Duration::from_secs(10));
            olds(&exe).for_each(|p| {
                let _ = fs::remove_file(p);
            });
        }
        greet();
        let mut last: Option<Instant> = None;
        loop {
            std::thread::sleep(Duration::from_secs(50));
            if last.is_none_or(|t| t.elapsed() >= DAY) && look::config().maj_auto {
                last = Some(Instant::now());
                search(false);
            }
        }
    });
}

// [MJW-06]
pub fn restart() {
    if !host::free() {
        return;
    }
    if session::alone() {
        if session::renew() {
            return host::close();
        }
        return sys::alert("Le gardien de la session ne répond pas. La nouvelle version sera active au prochain lancement.");
    }
    let run = std::env::current_exe().and_then(|e| std::process::Command::new(e).args([AFTER, &std::process::id().to_string()]).spawn());
    match run {
        Ok(_) => host::close(),
        Err(e) => sys::alert(&e.to_string()),
    }
}

pub fn wait(pid: Option<u32>) {
    let Some(p) = pid else { return };
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, p) {
            WaitForSingleObject(h, 20_000);
            let _ = CloseHandle(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;

    #[test]
    fn remplacement_avec_retour() {
        let d = std::env::temp_dir().join(format!("shade-maj-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let exe = d.join("Mon SHADE.exe");
        fs::write(&exe, "un").unwrap();
        swap(&exe, b"deux").unwrap();
        swap(&exe, b"trois").unwrap();
        assert_eq!((fs::read(&exe).unwrap(), fs::read(d.join("Mon SHADE.exe.ancien")).unwrap()), (b"trois".to_vec(), b"deux".to_vec()));
        assert!(swap(&d.join("absent.exe"), b"x").is_err());
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(d.join("Mon SHADE.exe.ancien")).unwrap();
        swap(&exe, b"quatre").unwrap();
        drop(held);
        assert_eq!((fs::read(&exe).unwrap(), fs::read(d.join("Mon SHADE.exe.ancien2")).unwrap()), (b"quatre".to_vec(), b"trois".to_vec()));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn remplacement_d_un_programme_lance() {
        let d = std::env::temp_dir().join(format!("shade-maj-vif-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let exe = d.join("attente.exe");
        fs::copy(std::env::var("WINDIR").map(|w| PathBuf::from(w).join("System32\\PING.EXE")).unwrap(), &exe).unwrap();
        let mut run = std::process::Command::new(&exe).args(["-n", "30", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        swap(&exe, b"nouveau").unwrap();
        assert!(run.try_wait().unwrap().is_none());
        assert_eq!(fs::read(&exe).unwrap(), b"nouveau");
        run.kill().unwrap();
        run.wait().unwrap();
        let _ = fs::remove_dir_all(&d);
    }
}
