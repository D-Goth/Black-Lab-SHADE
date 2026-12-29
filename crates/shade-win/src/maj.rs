use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use shade_core::update::{self, KEY, Version};
use shade_win::{bus, look, sys};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};

use crate::bureau::services;
use crate::dock::app::Act;
use crate::{dock, host, session};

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

fn beside(exe: &Path, end: &str) -> PathBuf {
    let mut n = exe.file_name().unwrap_or_default().to_os_string();
    n.push(end);
    exe.with_file_name(n)
}

// [MJW-02]
fn swap(exe: &Path, new: &[u8]) -> std::io::Result<()> {
    let (fresh, old) = (beside(exe, ".nouveau"), beside(exe, ".ancien"));
    fs::write(&fresh, new)?;
    if old.exists() {
        fs::remove_file(&old)?;
    }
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
pub fn search() {
    if matches!(state(), State::Ready(_)) || BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        set(State::Busy);
        set(match fetch() {
            Ok(Some(v)) => {
                dock::app::send(Act::Say("Mise à jour installée".into(), format!("SHADE {v} sera actif au prochain lancement.")));
                State::Ready(v)
            }
            Ok(None) => State::Current,
            Err(e) => State::Failed(e),
        });
        BUSY.store(false, Ordering::SeqCst);
    });
}

// [MJW-05]
pub fn watch() {
    std::thread::spawn(|| {
        if let Ok(exe) = std::env::current_exe() {
            std::thread::sleep(Duration::from_secs(10));
            let _ = fs::remove_file(beside(&exe, ".ancien"));
        }
        let mut last: Option<Instant> = None;
        loop {
            std::thread::sleep(Duration::from_secs(50));
            if last.is_none_or(|t| t.elapsed() >= DAY) && look::config().maj_auto {
                last = Some(Instant::now());
                search();
            }
        }
    });
}

// [MJW-06]
pub fn restart() {
    if session::alone() {
        return sys::alert("SHADE tient lieu de bureau pour cette session. La nouvelle version sera active au prochain lancement.");
    }
    let run = std::env::current_exe().and_then(|e| std::process::Command::new(e).args([AFTER, &std::process::id().to_string()]).spawn());
    match run {
        Ok(_) => host::quit(),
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
