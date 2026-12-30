use std::path::{Path, PathBuf};

use shade_core::tasks::{Order, program};
use shade_win::shell::target;
use shade_win::sys::reg_text;
use windows::Win32::Foundation::{E_FAIL, ERROR_SUCCESS, FILETIME, VARIANT_BOOL};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::System::TaskScheduler::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup};
use windows::core::{BSTR, Error, HSTRING, Interface, Result};

use crate::depart::values;
use crate::fichiers::ops;

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN32: &str = "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run";
const APPROVED: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    Mine,
    Machine,
    Task,
}

// [DMR-01]
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub line: String,
    pub path: String,
    pub on: bool,
    pub place: Place,
    pub kind: &'static str,
    pub key: String,
    pub missing: bool,
}

impl Entry {
    pub fn order(&self, on: bool) -> Order {
        if self.place == Place::Task { Order::Task(on, self.key.clone()) } else { Order::Startup(on, self.kind.into(), self.key.clone()) }
    }
}

fn expand(t: &str) -> String {
    let mut b = [0u16; 4096];
    let n = unsafe { ExpandEnvironmentStringsW(&HSTRING::from(t), Some(&mut b)) } as usize;
    if n == 0 || n > b.len() { t.to_string() } else { String::from_utf16_lossy(&b[..n - 1]) }
}

fn lost(p: &str) -> bool {
    Path::new(p).is_absolute() && !Path::new(p).exists()
}

// [DMR-02]
fn approved(root: HKEY, kind: &str, name: &str) -> bool {
    let (mut b, mut n) = ([0u8; 64], 64u32);
    let (k, v) = (HSTRING::from(format!("{APPROVED}\\{kind}")), HSTRING::from(name));
    let r = unsafe { RegGetValueW(root, &k, &v, RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr().cast()), Some(&mut n)) };
    r != ERROR_SUCCESS || n == 0 || b[0] & 1 == 0
}

fn keys(v: &mut Vec<Entry>, root: HKEY, place: Place, key: &str, kind: &'static str) {
    for (name, line) in values(root, key) {
        if line.is_empty() || name.is_empty() {
            continue;
        }
        let path = program(&expand(&line));
        v.push(Entry { on: approved(root, kind, &name), missing: lost(&path), key: name.clone(), name, line, path, place, kind });
    }
}

fn folder(v: &mut Vec<Entry>, root: HKEY, place: Place, d: Option<PathBuf>) {
    for p in d.and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file()) {
        let key = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if key.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        let real = target(&p).unwrap_or(p.clone()).to_string_lossy().into_owned();
        v.push(Entry {
            name: p.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
            on: approved(root, "StartupFolder", &key),
            missing: lost(&real),
            line: real.clone(),
            path: real,
            place,
            kind: "StartupFolder",
            key,
        });
    }
}

fn service() -> Result<ITaskService> {
    unsafe {
        let s: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let none = VARIANT::default();
        s.Connect(&none, &none, &none, &none)?;
        Ok(s)
    }
}

fn text(f: impl FnOnce(*mut BSTR) -> Result<()>) -> String {
    let mut b = BSTR::new();
    if f(&mut b).is_ok() { b.to_string() } else { String::new() }
}

// [DMR-03]
fn task(t: &IRegisteredTask) -> Result<Option<Entry>> {
    unsafe {
        let d = t.Definition()?;
        let (tr, mut n) = (d.Triggers()?, 0);
        tr.Count(&mut n)?;
        let starts = (1..=n).filter_map(|i| tr.get_Item(i).ok()).any(|x| {
            let mut k = TASK_TRIGGER_TYPE2::default();
            x.Type(&mut k).is_ok() && matches!(k, TASK_TRIGGER_BOOT | TASK_TRIGGER_LOGON)
        });
        if !starts {
            return Ok(None);
        }
        let (ac, mut n) = (d.Actions()?, 0);
        ac.Count(&mut n)?;
        let Some(x) = (1..=n).filter_map(|i| ac.get_Item(i).ok()).find_map(|a| a.cast::<IExecAction>().ok()) else { return Ok(None) };
        let (p, a) = (text(|b| x.Path(b)), text(|b| x.Arguments(b)));
        let path = expand(p.trim_matches('"'));
        Ok(Some(Entry {
            name: t.Name()?.to_string(),
            line: format!("{p} {a}").trim().to_string(),
            missing: lost(&path),
            path,
            on: t.Enabled()?.as_bool(),
            place: Place::Task,
            kind: "",
            key: t.Path()?.to_string(),
        }))
    }
}

fn tasks(v: &mut Vec<Entry>, f: &ITaskFolder, deep: u32) -> Result<()> {
    unsafe {
        let all = f.GetTasks(1)?;
        for i in 1..=all.Count()? {
            if let Ok(Some(e)) = all.get_Item(&VARIANT::from(i)).and_then(|t| task(&t)) {
                v.push(e);
            }
        }
        let sub = f.GetFolders(0)?;
        for i in 1..=sub.Count()? {
            let Ok(s) = sub.get_Item(&VARIANT::from(i)) else { continue };
            if deep < 6 && s.Path().is_ok_and(|p| p != "\\Microsoft\\Windows") {
                let _ = tasks(v, &s, deep + 1);
            }
        }
    }
    Ok(())
}

// [DMR-04]
pub fn all() -> Vec<Entry> {
    let mut v = Vec::new();
    keys(&mut v, HKEY_CURRENT_USER, Place::Mine, RUN, "Run");
    folder(&mut v, HKEY_CURRENT_USER, Place::Mine, ops::known(&FOLDERID_Startup));
    keys(&mut v, HKEY_LOCAL_MACHINE, Place::Machine, RUN, "Run");
    keys(&mut v, HKEY_LOCAL_MACHINE, Place::Machine, RUN32, "Run32");
    folder(&mut v, HKEY_LOCAL_MACHINE, Place::Machine, ops::known(&FOLDERID_CommonStartup));
    let _ = service().and_then(|s| unsafe { s.GetFolder(&BSTR::from("\\")) }).and_then(|f| tasks(&mut v, &f, 0));
    v.sort_by_cached_key(|e| (e.place as u8, e.name.to_lowercase()));
    v
}

// [DMR-05]
pub fn set(e: &Entry, on: bool) -> Result<()> {
    if e.place == Place::Task {
        set_task(&e.key, on)
    } else {
        approve(if e.place == Place::Mine { HKEY_CURRENT_USER } else { HKEY_LOCAL_MACHINE }, e.kind, &e.key, on)
    }
}

pub fn approve(root: HKEY, kind: &str, name: &str, on: bool) -> Result<()> {
    let mut b = [0u8; 12];
    b[0] = if on { 2 } else { 3 };
    if !on {
        let t: FILETIME = unsafe { GetSystemTimeAsFileTime() };
        b[4..8].copy_from_slice(&t.dwLowDateTime.to_le_bytes());
        b[8..].copy_from_slice(&t.dwHighDateTime.to_le_bytes());
    }
    let (k, n) = (HSTRING::from(format!("{APPROVED}\\{kind}")), HSTRING::from(name));
    unsafe { RegSetKeyValueW(root, &k, &n, REG_BINARY.0, Some(b.as_ptr().cast()), 12) }.ok()
}

pub fn set_task(path: &str, on: bool) -> Result<()> {
    unsafe {
        let t = service()?.GetFolder(&BSTR::from("\\"))?.GetTask(&BSTR::from(path))?;
        t.SetEnabled(VARIANT_BOOL::from(on))?;
        if t.Enabled()?.as_bool() == on { Ok(()) } else { Err(Error::from_hresult(E_FAIL)) }
    }
}

// [DMR-06]
pub fn repair() {
    let Some(line) = reg_text(HKEY_CURRENT_USER, RUN, "SHADE") else { return };
    let old = program(&line);
    let here = std::env::current_exe().unwrap_or_default();
    if lost(&old) && here.is_file() {
        shade_win::sys::set_autostart("SHADE", true);
        crate::depart::log("démarrage avec Windows : chemin de shade.exe corrigé");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

    #[test]
    fn programmes_de_demarrage() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let name = format!("ShadeEssai{}", std::process::id());
        let line: Vec<u16> = "\"C:\\Absent\\rien.exe\" -x".encode_utf16().chain([0]).collect();
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(RUN), &HSTRING::from(&name), REG_SZ.0, Some(line.as_ptr().cast()), line.len() as u32 * 2) }
            .ok()
            .unwrap();
        let find = || all().into_iter().find(|e| e.name == name).unwrap();
        let e = find();
        assert!(e.on && e.missing && e.place == Place::Mine && e.path == "C:\\Absent\\rien.exe");
        set(&e, false).unwrap();
        assert!(!find().on);
        set(&e, true).unwrap();
        assert!(find().on);
        for k in [RUN.to_string(), format!("{APPROVED}\\Run")] {
            let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k), &HSTRING::from(&name)) };
        }
        assert!(service().is_ok());
        println!("MESURE démarrage : {} entrées, {} tâches", all().len(), all().iter().filter(|e| e.place == Place::Task).count());
    }
}
