use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use shade_core::files::{count, place_name};
use shade_core::transfer::Step;
use shade_core::undo::{Deed, Made, Pile, Trip, sweep};
use shade_win::{bus, sys};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;

use super::ops::{self, Job};
use super::scan::long;
use super::{copie, corbeille};
use crate::dock;

static PILE: Mutex<Pile> = Mutex::new(Pile::new());
static BUSY: AtomicBool = AtomicBool::new(false);

// [ANN-01]
pub fn note(name: String, d: Deed) {
    if let Ok(mut p) = PILE.lock() {
        p.push(name, d);
    }
}

pub fn what(v: &[PathBuf]) -> String {
    match v {
        [p] => format!("« {} »", place_name(&p.to_string_lossy())),
        v => count(v.len(), "élément", "éléments"),
    }
}

pub fn now() -> u64 {
    let t = unsafe { GetSystemTimeAsFileTime() };
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}

// [ANN-02]
pub fn label() -> Option<String> {
    let p = PILE.lock().ok()?;
    let n = p.last()?;
    let low: String = n.chars().take(1).flat_map(char::to_lowercase).chain(n.chars().skip(1)).collect();
    let short = if low.chars().count() > 46 { format!("{}…", low.chars().take(45).collect::<String>()) } else { low };
    Some(format!("Annuler : {short}\tCtrl+Z"))
}

// [ANN-03]
pub fn made(name: String, v: &[PathBuf]) {
    let mut t = Trip::default();
    for p in v {
        let p = PathBuf::from(long(p).to_os_string());
        match Made::read(&p) {
            Some(m) => t.made.push(m),
            None => t.fresh.push(p),
        }
    }
    note(name, Deed::Made(t));
}

pub fn renamed(p: &Path, new: &str) {
    let to = p.with_file_name(new);
    let l = |p: &Path| PathBuf::from(long(p).to_os_string());
    let t = Trip { steps: vec![Step { from: l(p), to: l(&to), size: 0, whole: true, taken: false }], ..Default::default() };
    note(format!("Renommage en « {new} »"), Deed::Moved(t));
}

// [ANN-04]
pub fn undo(owner: HWND) {
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    let Some((name, d)) = PILE.lock().ok().and_then(|mut p| p.pop()) else { return BUSY.store(false, Ordering::SeqCst) };
    let h = owner.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let left = |n: usize| format!("{name} : {} en place, car remplacés ou modifiés depuis.", count(n, "fichier reste", "fichiers restent"));
        let mut bad = None;
        match d {
            Deed::Fixed(t) => bad = Some(format!("{name}\n\n{t}")),
            Deed::Moved(t) => {
                let n = t.replaced;
                let some = !t.steps.is_empty() || !t.fresh.is_empty();
                bad = (n > 0).then(|| left(n));
                if some && !copie::back(h, name.clone(), t) {
                    bad = Some(bad.unwrap_or_default());
                }
            }
            Deed::Made(t) => {
                let s = sweep(&t);
                let n = s.kept + t.replaced;
                if !s.trash.is_empty() {
                    ops::classic(HWND(h as *mut _), &Job::Trash(s.trash.iter().map(|p| short(p)).collect()));
                }
                bad = (n > 0).then(|| left(n));
            }
            Deed::Thrown(v, since) => {
                let (gone, failed) = corbeille::again(&v, since);
                if gone > 0 || !failed.is_empty() {
                    let lost = (gone > 0).then(|| format!("{} dans la corbeille.", count(gone, "élément n’est plus", "éléments ne sont plus")));
                    bad = Some(lost.into_iter().chain(failed.into_iter().take(6)).collect::<Vec<_>>().join("\n"));
                }
            }
        }
        BUSY.store(false, Ordering::SeqCst);
        bus::tell(bus::FILES);
        match bad {
            Some(t) if !t.is_empty() => sys::alert(&t),
            Some(_) => {}
            None => dock::app::send(dock::app::Act::Say("Annulé".into(), name)),
        }
        crate::host::ended();
    });
}

// [ANN-05]
fn short(p: &Path) -> PathBuf {
    let t = p.to_string_lossy();
    match t.strip_prefix("\\\\?\\UNC\\") {
        Some(r) => format!("\\\\{r}").into(),
        None => t.strip_prefix("\\\\?\\").unwrap_or(&t).into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait() {
        std::thread::sleep(std::time::Duration::from_millis(50));
        while BUSY.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    #[test]
    fn annuler_dans_l_ordre() {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let base = PathBuf::from(format!("{}\\shade-annuler-{}", std::env::var("PUBLIC").unwrap(), std::process::id()));
        std::fs::create_dir_all(base.join("dossier")).unwrap();
        let (a, b) = (base.join("un.txt"), base.join("deux.txt"));
        std::fs::write(&a, "un").unwrap();
        made("Création".into(), std::slice::from_ref(&a));
        ops::act(HWND::default(), &Job::Rename(a.clone(), "deux.txt".into()));
        ops::act(HWND::default(), &Job::Trash(vec![b.clone(), base.join("dossier")]));
        assert!(!b.exists() && !base.join("dossier").exists());
        assert!(label().unwrap().starts_with("Annuler : suppression de 2 éléments"));
        undo(HWND::default());
        wait();
        assert!(b.exists() && base.join("dossier").is_dir(), "corbeille rendue");
        undo(HWND::default());
        wait();
        assert!(a.exists() && !b.exists(), "nom rendu");
        undo(HWND::default());
        wait();
        assert!(!a.exists(), "création annulée");
        std::fs::remove_dir_all(base).unwrap();
    }
}
