use std::path::Path;

use shade_core::tasks::{Order, Proc, Verb};
use shade_win::{prompt, sys};
use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, ERROR_CANCELLED, FILETIME, HANDLE, HWND, WAIT_OBJECT_0};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{Error, HSTRING, PCWSTR, Result, w};

use super::{demarrage, services};

pub const ORDER: &str = "--tache";

struct Own(HANDLE);

impl Drop for Own {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

fn same(p: HANDLE, start: i64) -> bool {
    let mut t = [FILETIME::default(); 4];
    let [a, b, c, d] = &mut t;
    unsafe { GetProcessTimes(p, a, b, c, d) }.is_ok() && ((a.dwHighDateTime as i64) << 32 | a.dwLowDateTime as i64) == start
}

fn open(pid: u32, start: i64, rights: PROCESS_ACCESS_RIGHTS) -> Result<Option<Own>> {
    let p = match unsafe { OpenProcess(rights | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) } {
        Ok(p) => Own(p),
        Err(e) if e.code() == E_ACCESSDENIED => return Err(e),
        Err(_) => return Ok(None),
    };
    Ok(same(p.0, start).then_some(p))
}

// [AGI-01]
pub fn end(pid: u32, start: i64) -> Result<()> {
    let Some(p) = open(pid, start, PROCESS_TERMINATE | PROCESS_SYNCHRONIZE)? else { return Ok(()) };
    let mut vital = false.into();
    if unsafe { IsProcessCritical(p.0, &mut vital) }.is_ok() && vital.as_bool() {
        return Err(Error::new(E_ACCESSDENIED, VITAL));
    }
    unsafe {
        TerminateProcess(p.0, 1)?;
        if WaitForSingleObject(p.0, 4000) != WAIT_OBJECT_0 {
            return Err(Error::new(windows::Win32::Foundation::E_FAIL, "Le programme ne s’est pas arrêté."));
        }
    }
    Ok(())
}

const VITAL: &str = "Windows a besoin de ce processus : l’arrêter ferait planter le PC.";

pub fn vital(all: &[(u32, i64)]) -> bool {
    all.iter().any(|(pid, start)| {
        let mut v = false.into();
        *pid <= 4
            || open(*pid, *start, PROCESS_QUERY_LIMITED_INFORMATION)
                .ok()
                .flatten()
                .is_some_and(|p| unsafe { IsProcessCritical(p.0, &mut v) }.is_ok() && v.as_bool())
    })
}

// [AGI-02]
pub const RANKS: [(&str, PROCESS_CREATION_FLAGS); 6] = [
    ("Haute", HIGH_PRIORITY_CLASS),
    ("Supérieure à la normale", ABOVE_NORMAL_PRIORITY_CLASS),
    ("Normale", NORMAL_PRIORITY_CLASS),
    ("Inférieure à la normale", BELOW_NORMAL_PRIORITY_CLASS),
    ("Basse", IDLE_PRIORITY_CLASS),
    ("Temps réel", REALTIME_PRIORITY_CLASS),
];

pub fn rank(pid: u32, start: i64) -> &'static str {
    let c = open(pid, start, PROCESS_QUERY_LIMITED_INFORMATION).ok().flatten().map_or(0, |p| unsafe { GetPriorityClass(p.0) });
    RANKS.iter().find(|r| r.1.0 == c).map_or("–", |r| r.0)
}

pub fn set_rank(pid: u32, start: i64, to: PROCESS_CREATION_FLAGS) -> Result<()> {
    match open(pid, start, PROCESS_SET_INFORMATION)? {
        Some(p) => unsafe { SetPriorityClass(p.0, to) },
        None => Ok(()),
    }
}

// [AGI-03]
fn obey(o: &Order) -> Result<()> {
    match o {
        Order::End(v) => v.iter().try_for_each(|(p, s)| end(*p, *s)),
        Order::Service(v, n) => services::command(*v, n),
        Order::Startup(on, kind, n) => demarrage::approve(HKEY_LOCAL_MACHINE, kind, n, *on),
        Order::Task(on, n) => demarrage::set_task(n, *on),
    }
}

// [AGI-04]
pub fn helper(args: &[String]) -> ! {
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    std::process::exit(match Order::parse(args) {
        Some(o) => obey(&o).map_or_else(|e| e.code().0, |_| 0),
        None => 2,
    })
}

fn elevated(o: &Order) -> Result<()> {
    let exe = HSTRING::from(std::env::current_exe().unwrap_or_default().as_os_str());
    let args = HSTRING::from(format!("{ORDER} {}", o.args()));
    let mut i = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        hwnd: HWND::default(),
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut i)?;
        let p = Own(i.hProcess);
        let mut code = 1;
        WaitForSingleObject(p.0, 60_000);
        GetExitCodeProcess(p.0, &mut code)?;
        if code == 0 { Ok(()) } else { windows::core::HRESULT(code as i32).ok().and(Err(Error::from_hresult(windows::Win32::Foundation::E_FAIL))) }
    }
}

// [AGI-05]
pub fn run(o: Order) -> bool {
    let r = match &o {
        Order::Startup(..) => Err(Error::from_hresult(E_ACCESSDENIED)),
        o => obey(o),
    };
    let r = match r {
        Err(e) if e.code() == E_ACCESSDENIED && e.message() != VITAL => elevated(&o),
        r => r,
    };
    match r {
        Ok(()) => true,
        Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => false,
        Err(e) => {
            let what = match &o {
                Order::End(_) => "Ce programme n’a pas pu être arrêté.",
                Order::Service(..) => "Le service n’a pas suivi la demande.",
                _ => "Ce réglage n’a pas pu être changé.",
            };
            sys::alert(&format!("{what}\n\n{}", e.message()));
            false
        }
    }
}

// [AGI-06]
pub fn finish(name: &str, all: &[&Proc]) -> bool {
    let ids: Vec<(u32, i64)> = all.iter().map(|p| (p.pid, p.start)).collect();
    if vital(&ids) {
        sys::alert(&format!("« {name} » ne peut pas être arrêté.\n\n{VITAL}"));
        return false;
    }
    let mine = all.iter().any(|p| p.file.eq_ignore_ascii_case("shade.exe") || p.file.eq_ignore_ascii_case("garde.exe"));
    let t = match (mine, ids.len()) {
        (true, _) => "C’est SHADE lui-même : la barre, les modules et cette fenêtre se fermeront.".to_string(),
        (_, 1) => "Le travail non enregistré dans ce programme sera perdu.".to_string(),
        (_, n) => format!("Ses {n} processus seront arrêtés. Le travail non enregistré sera perdu."),
    };
    prompt::confirm(&format!("Arrêter « {name} »"), &t, "Fin de tâche").unwrap_or(false) && run(Order::End(ids))
}

pub fn relaunch(name: &str, all: &[&Proc], path: &str) {
    if finish(name, all) {
        shade_win::shell::launch(HWND::default(), Path::new(path), PCWSTR::null(), None, None);
    }
}

pub fn service(v: Verb, name: &str, title: &str) -> bool {
    let sure = v == Verb::Start || {
        let (a, b) = if v == Verb::Stop { ("Arrêter", "Arrêter") } else { ("Relancer", "Relancer") };
        prompt::confirm(&format!("{a} « {title} »"), "Les programmes qui utilisent ce service peuvent cesser de fonctionner.", b).unwrap_or(false)
    };
    sure && run(Order::Service(v, name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arret_d_un_processus() {
        let mut c = std::process::Command::new("ping.exe").args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        let mut t = [FILETIME::default(); 4];
        let [a, b, k, u] = &mut t;
        let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, c.id()) }.map(Own).unwrap();
        unsafe { GetProcessTimes(h.0, a, b, k, u) }.unwrap();
        let start = (a.dwHighDateTime as i64) << 32 | a.dwLowDateTime as i64;
        set_rank(c.id(), start, NORMAL_PRIORITY_CLASS).unwrap();
        assert_eq!(rank(c.id(), start), "Normale");
        set_rank(c.id(), start, IDLE_PRIORITY_CLASS).unwrap();
        assert_eq!(rank(c.id(), start), "Basse");
        end(c.id(), start + 1).unwrap();
        assert!(c.try_wait().unwrap().is_none());
        assert!(vital(&[(4, 0)]) && !vital(&[(c.id(), start)]));
        end(c.id(), start).unwrap();
        assert_eq!(c.wait().unwrap().code(), Some(1));
    }
}
