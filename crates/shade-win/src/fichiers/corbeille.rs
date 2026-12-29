use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;

use shade_core::bin::{self, Gone};
use shade_core::files::{count, weight};
use shade_core::net;
use shade_core::transfer::{self, Disk};
use shade_core::undo::{self, Deed};
use shade_win::{bus, sys};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::{SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW};
use windows::core::{HSTRING, PCWSTR, PWSTR};

use super::annuler;
use super::copie::System;
use super::scan::long;

windows::core::link!("shell32.dll" "system" fn SHUpdateRecycleBinIcon() -> i32);

// [COR-01]
#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub dir: bool,
    pub gone: Gone,
    note: PathBuf,
    data: PathBuf,
}

// [COR-02]
fn who() -> Option<String> {
    unsafe {
        let mut t = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t).ok()?;
        let mut b = [0u64; 32];
        let mut n = 0;
        let ok = GetTokenInformation(t, TokenUser, Some(b.as_mut_ptr().cast()), size_of_val(&b) as u32, &mut n).is_ok();
        let _ = CloseHandle(t);
        if !ok {
            return None;
        }
        let mut s = PWSTR::null();
        ConvertSidToStringSidW((*(b.as_ptr() as *const TOKEN_USER)).User.Sid, &mut s).ok()?;
        let r = s.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(s.0.cast())));
        r
    }
}

// [COR-03]
pub fn list() -> Vec<Item> {
    let Some(sid) = who() else { return Vec::new() };
    let used = unsafe { GetLogicalDrives() };
    let mut v = Vec::new();
    for c in ('A'..='Z').filter(|c| used & (1 << (*c as u32 - 'A' as u32)) != 0) {
        let root = format!("{c}:\\");
        if !matches!(unsafe { GetDriveTypeW(&HSTRING::from(root.as_str())) }, 2 | 3) {
            continue;
        }
        let home = PathBuf::from(format!("{root}$Recycle.Bin\\{sid}"));
        for e in fs::read_dir(home).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let Some(rest) = n.strip_prefix("$I") else { continue };
            let data = e.path().with_file_name(format!("$R{rest}"));
            let (Ok(m), Some(gone)) = (fs::symlink_metadata(&data), fs::read(e.path()).ok().and_then(|b| bin::read(&b))) else { continue };
            v.push(Item { name: net::last(&gone.from).to_string(), dir: m.is_dir(), gone, note: e.path(), data });
        }
    }
    v.sort_by(|a, b| b.gone.time.cmp(&a.gone.time).then_with(|| a.data.cmp(&b.data)));
    let mut names = HashSet::new();
    for i in &mut v {
        i.name = bin::label(&i.name, i.dir, &mut names);
    }
    v
}

fn what(v: &[Item]) -> String {
    match v {
        [i] => format!("« {} »", i.name),
        v => count(v.len(), "élément", "éléments"),
    }
}

fn after(failed: Vec<String>, verb: &str) {
    unsafe { SHUpdateRecycleBinIcon() };
    bus::tell(bus::FILES);
    if !failed.is_empty() {
        let more = if failed.len() > 6 { format!("\net {} autres", failed.len() - 6) } else { String::new() };
        sys::alert(&format!("{verb} :\n\n{}{more}", failed[..failed.len().min(6)].join("\n")));
    }
}

// [COR-04]
fn back(i: &Item) -> io::Result<()> {
    let to = PathBuf::from(long(Path::new(&i.gone.from)).to_os_string());
    if let Some(d) = to.parent() {
        fs::create_dir_all(d)?;
    }
    System.rename(&i.data, &transfer::vacant(&to, i.dir))?;
    let _ = fs::remove_file(&i.note);
    Ok(())
}

fn each(v: &[Item], f: impl Fn(&Item) -> io::Result<()>) -> Vec<String> {
    v.iter().filter_map(|i| f(i).err().map(|e| format!("{} : {}", i.name, transfer::reason(&e)))).collect()
}

pub fn restore(v: Vec<Item>, ask: bool) {
    if v.is_empty() {
        return;
    }
    thread::spawn(move || {
        let place = match v.as_slice() {
            [i] => format!("Il retournera dans {}", net::parent(&i.gone.from).unwrap_or_default()),
            _ => "Chacun retournera à son emplacement d’origine.".into(),
        };
        if ask && !sys::confirm(&format!("Restaurer {}", what(&v)), &place, "Restaurer") {
            return;
        }
        after(each(&v, back), "Impossible de restaurer");
        annuler::note(format!("Restauration de {}", what(&v)), Deed::Fixed("Supprimez l’élément pour le remettre dans la corbeille."));
    });
}

// [COR-07]
pub fn again(want: &[PathBuf], since: u64) -> (usize, Vec<String>) {
    let all = list();
    let (v, missing) = undo::lost(want, since, &all.iter().map(|i| i.gone.clone()).collect::<Vec<_>>());
    let v: Vec<Item> = v.into_iter().map(|i| all[i].clone()).collect();
    let failed = each(&v, back);
    unsafe { SHUpdateRecycleBinIcon() };
    (missing, failed)
}

// [COR-05]
fn wipe(i: &Item) -> io::Result<()> {
    if i.dir {
        fs::remove_dir_all(&i.data)?
    } else {
        System.remove(&i.data)?
    }
    let _ = fs::remove_file(&i.note);
    Ok(())
}

pub fn erase(v: Vec<Item>) {
    if v.is_empty() {
        return;
    }
    thread::spawn(move || {
        let t = format!("Supprimer {} de la corbeille ?\n\nCette action ne peut pas être annulée.", what(&v));
        if sys::confirm("Supprimer définitivement", &t, "Supprimer") {
            after(each(&v, wipe), "Impossible de supprimer");
        }
    });
}

// [COR-06]
pub fn empty() {
    thread::spawn(|| {
        let v = list();
        if v.is_empty() {
            return sys::alert("La corbeille est déjà vide.");
        }
        let t = format!(
            "{} ({}) seront supprimés de tous les disques.\n\nCette action ne peut pas être annulée.",
            count(v.len(), "élément", "éléments"),
            weight(v.iter().map(|i| i.gone.size).sum())
        );
        if sys::confirm("Vider la corbeille", &t, "Vider") {
            let r = unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND) };
            after(r.err().map(|e| e.message()).into_iter().collect(), "La corbeille n’a pas pu être vidée");
        }
    });
}
