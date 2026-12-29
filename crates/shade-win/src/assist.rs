use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use shade_core::assist::{self, RELAY, Usage};
use shade_core::config::write_json;
use windows::Win32::Storage::FileSystem::GetShortPathNameW;
use windows::core::HSTRING;

use crate::sys;

pub const HOME: &str = "https://claude.ai";

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// [RIA-01]
pub fn path() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("usage-ia.json"))
}

pub fn load() -> Usage {
    path().and_then(|p| fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

// [RIA-08]
#[derive(Default)]
pub struct Watch {
    pub usage: Usage,
    pub on: bool,
    seen: Option<[Option<SystemTime>; 2]>,
}

impl Watch {
    pub fn poll(&mut self) -> bool {
        let of = |p: Option<PathBuf>| p.and_then(|p| fs::metadata(p).ok()).and_then(|m| m.modified().ok());
        let s = Some([of(path()), of(settings())]);
        if s == self.seen {
            return false;
        }
        self.seen = s;
        self.on = linked();
        self.usage = if self.on { load() } else { Usage::default() };
        true
    }
}

// [RIA-02]
pub fn relay() {
    let mut b = Vec::new();
    let _ = std::io::stdin().lock().take(32 << 20).read_to_end(&mut b);
    let Ok(v) = serde_json::from_slice::<Value>(&b) else { return };
    let Some(p) = path() else { return };
    if let Some(d) = p.parent() {
        let _ = fs::create_dir_all(d);
    }
    let lock = fs::File::create(p.with_extension("lock"));
    let _held = lock.as_ref().map(|l| l.lock());
    let (mut u, t) = (load(), now());
    if u.absorb(&v, t) {
        let _ = write_json(&u, &p);
    }
    if v["hook_event_name"].is_null() {
        let part = |n: &str, g: Option<assist::Gauge>| g.and_then(|g| g.live(t)).map(|p| format!("{n} : {p:.0} %"));
        let s: Vec<String> = [part("5 h", u.cinq_heures), part("7 jours", u.sept_jours)].into_iter().flatten().collect();
        let _ = writeln!(std::io::stdout(), "{}", if s.is_empty() { "SHADE".into() } else { s.join("  ·  ") });
    }
}

// [RIA-03]
fn settings() -> Option<PathBuf> {
    let dir = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    dir.or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".claude"))).map(|d| d.join("settings.json"))
}

fn read(p: &Path) -> Result<Option<Value>, String> {
    match fs::read_to_string(p) {
        Ok(t) if t.trim_start_matches('\u{feff}').trim().is_empty() => Ok(Some(json!({}))),
        Ok(t) => serde_json::from_str(t.trim_start_matches('\u{feff}'))
            .map(Some)
            .map_err(|e| format!("Les réglages de Claude Code sont illisibles, rien n’a été changé.\n\n{e}")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Les réglages de Claude Code sont inaccessibles.\n\n{e}")),
    }
}

pub fn installed() -> bool {
    settings().and_then(|p| p.parent().map(Path::is_dir)).unwrap_or(false)
}

pub fn linked() -> bool {
    settings().and_then(|p| read(&p).ok().flatten()).is_some_and(|v| assist::linked(&v))
}

// [RIA-04]
fn command() -> Option<(String, String)> {
    let exe = std::env::current_exe().ok()?.display().to_string();
    let mut line = exe.clone();
    if line.contains(' ') {
        let mut b = [0u16; 1024];
        let n = unsafe { GetShortPathNameW(&HSTRING::from(&exe), Some(&mut b)) } as usize;
        if n > 0 && n < b.len() {
            line = sys::wide(&b);
        }
    }
    let line = line.replace('\\', "/");
    let line = if line.contains([' ', '(', '\'', '&', '$']) { format!("\"{line}\"") } else { line };
    Some((exe, format!("{line} {RELAY}")))
}

// [RIA-05]
pub fn follow(on: bool) -> Result<bool, String> {
    let p = settings().ok_or("Dossier de Claude Code introuvable.")?;
    if on && !installed() {
        return Err("Claude Code n’est pas installé pour ce compte Windows.".into());
    }
    let old = read(&p)?;
    let mut v = old.clone().unwrap_or_else(|| json!({}));
    let free = if on {
        let (exe, line) = command().ok_or("Emplacement de SHADE introuvable.")?;
        assist::link(&mut v, &exe, &line).ok_or("Les réglages de Claude Code ont une forme inattendue, rien n’a été changé.")?
    } else {
        assist::unlink(&mut v);
        true
    };
    if old.as_ref() != Some(&v) {
        if old.is_some() {
            let keep = p.with_file_name("settings.json.avant-shade");
            if on && !old.as_ref().is_some_and(assist::linked) {
                fs::copy(&p, keep).map_err(|e| format!("La copie de sauvegarde a échoué, rien n’a été changé.\n\n{e}"))?;
            }
        }
        write_json(&v, &p).map_err(|e| e.to_string())?;
    }
    if !on && let Some(f) = path() {
        let _ = fs::remove_file(f);
    }
    Ok(free)
}

// [RIA-06]
pub fn repair() {
    let Some(v) = settings().and_then(|p| read(&p).ok().flatten()).filter(assist::linked) else { return };
    let Some((exe, _)) = command() else { return };
    let quoted = serde_json::to_string(&exe).unwrap_or_default();
    if !v["hooks"].to_string().contains(&quoted) || !assist::complete(&v) {
        let _ = follow(true);
    }
}

// [RIA-07]
pub fn toggle() {
    match follow(!linked()) {
        Ok(true) => {}
        Ok(false) => sys::alert(
            "Vous avez déjà votre propre ligne d’état dans Claude Code : SHADE l’a gardée.\n\nLe statut des sessions fonctionnera, mais pas les jauges d’usage.",
        ),
        Err(e) => sys::alert(&e),
    }
}
