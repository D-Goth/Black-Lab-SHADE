use std::collections::HashMap;

use shade_core::tasks::Verb;
use windows::Win32::System::Services::*;
use windows::core::{Error, HSTRING, PCWSTR, Result};

// [SRV-01]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Service {
    pub name: String,
    pub title: String,
    pub about: String,
    pub state: u32,
    pub start: &'static str,
    pub pid: u32,
}

impl Service {
    pub fn state(&self) -> &'static str {
        match self.state {
            1 => "Arrêté",
            2 => "Démarrage…",
            3 => "Arrêt…",
            4 => "En cours",
            7 => "En pause",
            _ => "En attente",
        }
    }
}

struct Handle(SC_HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { CloseServiceHandle(self.0) };
    }
}

fn manager(rights: u32) -> Result<Handle> {
    unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), rights) }.map(Handle)
}

// [SRV-02]
fn each(mut f: impl FnMut(&ENUM_SERVICE_STATUS_PROCESSW)) {
    let Ok(m) = manager(SC_MANAGER_ENUMERATE_SERVICE) else { return };
    let mut from = 0u32;
    loop {
        let mut b = vec![0u64; 32_768];
        let (mut need, mut n) = (0, 0);
        let len = b.len() * 8;
        let bytes = unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr().cast::<u8>(), len) };
        let r = unsafe {
            EnumServicesStatusExW(m.0, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, Some(bytes), &mut need, &mut n, Some(&mut from), PCWSTR::null())
        };
        let all = unsafe { std::slice::from_raw_parts(b.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(), n as usize) };
        all.iter().for_each(&mut f);
        if r.is_ok() || n == 0 || from == 0 {
            return;
        }
    }
}

fn text(p: windows::core::PWSTR) -> String {
    if p.is_null() { String::new() } else { unsafe { p.to_string() }.unwrap_or_default() }
}

pub fn by_process() -> HashMap<u32, String> {
    let mut v: HashMap<u32, String> = HashMap::new();
    each(|s| {
        let pid = s.ServiceStatusProcess.dwProcessId;
        if pid != 0 {
            let t = v.entry(pid).or_default();
            if !t.is_empty() {
                t.push_str(", ");
            }
            t.push_str(&text(s.lpDisplayName));
        }
    });
    v
}

// [SRV-03]
fn detail(m: &Handle, name: &str) -> (&'static str, String) {
    let Ok(s) = (unsafe { OpenServiceW(m.0, &HSTRING::from(name), SERVICE_QUERY_CONFIG) }).map(Handle) else { return ("", String::new()) };
    let mut b = vec![0u64; 1024];
    let mut n = 0;
    let conf = b.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
    let start = if unsafe { QueryServiceConfigW(s.0, Some(conf), 8192, &mut n) }.is_ok() {
        let late = || {
            let mut d = [0u8; 4];
            let mut n = 0;
            unsafe { QueryServiceConfig2W(s.0, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, Some(&mut d), &mut n) }.is_ok() && d[0] != 0
        };
        match unsafe { (*conf).dwStartType } {
            SERVICE_AUTO_START if late() => "Automatique, différé",
            SERVICE_AUTO_START => "Automatique",
            SERVICE_DEMAND_START => "Manuel",
            SERVICE_DISABLED => "Désactivé",
            _ => "Système",
        }
    } else {
        ""
    };
    let bytes = unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr().cast::<u8>(), 8192) };
    let about = match unsafe { QueryServiceConfig2W(s.0, SERVICE_CONFIG_DESCRIPTION, Some(bytes), &mut n) } {
        Ok(()) => text(unsafe { (*b.as_ptr().cast::<SERVICE_DESCRIPTIONW>()).lpDescription }),
        Err(_) => String::new(),
    };
    (start, about.split_whitespace().collect::<Vec<_>>().join(" "))
}

pub fn all(known: &[Service]) -> Vec<Service> {
    let mut v = Vec::new();
    each(|s| {
        v.push(Service {
            name: text(s.lpServiceName),
            title: text(s.lpDisplayName),
            state: s.ServiceStatusProcess.dwCurrentState.0,
            pid: s.ServiceStatusProcess.dwProcessId,
            ..Default::default()
        });
    });
    let old: HashMap<&str, &Service> = known.iter().map(|s| (s.name.as_str(), s)).collect();
    if let Ok(m) = manager(SC_MANAGER_CONNECT) {
        for s in &mut v {
            (s.start, s.about) = match old.get(s.name.as_str()) {
                Some(o) => (o.start, o.about.clone()),
                None => detail(&m, &s.name),
            };
        }
    }
    v
}

fn state_of(s: &Handle) -> Result<SERVICE_STATUS_CURRENT_STATE> {
    let mut b = [0u64; 8];
    let mut n = 0;
    let bytes = unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr().cast::<u8>(), 64) };
    unsafe { QueryServiceStatusEx(s.0, SC_STATUS_PROCESS_INFO, Some(bytes), &mut n) }?;
    Ok(unsafe { (*b.as_ptr().cast::<SERVICE_STATUS_PROCESS>()).dwCurrentState })
}

// [SRV-04]
pub fn command(v: Verb, name: &str) -> Result<()> {
    let m = manager(SC_MANAGER_CONNECT)?;
    let rights = SERVICE_QUERY_STATUS | if v == Verb::Stop { 0 } else { SERVICE_START } | if v == Verb::Start { 0 } else { SERVICE_STOP };
    let s = unsafe { OpenServiceW(m.0, &HSTRING::from(name), rights) }.map(Handle)?;
    let wait = |want: SERVICE_STATUS_CURRENT_STATE| {
        for _ in 0..100 {
            if state_of(&s)? == want {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        Err(Error::new(windows::Win32::Foundation::ERROR_SERVICE_REQUEST_TIMEOUT.to_hresult(), "Le service n’a pas répondu à temps."))
    };
    if v != Verb::Start && state_of(&s)? != SERVICE_STOPPED {
        let mut st = SERVICE_STATUS::default();
        unsafe { ControlService(s.0, SERVICE_CONTROL_STOP, &mut st) }?;
        wait(SERVICE_STOPPED)?;
    }
    if v != Verb::Stop && state_of(&s)? != SERVICE_RUNNING {
        unsafe { StartServiceW(s.0, None) }?;
        wait(SERVICE_RUNNING)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liste_des_services() {
        let v = all(&[]);
        let r = v.iter().find(|s| s.name.eq_ignore_ascii_case("RpcSs")).unwrap();
        assert!(v.len() > 50 && r.state == 4 && r.pid != 0 && r.start == "Automatique" && !r.about.is_empty() && !r.title.is_empty());
        assert!(by_process()[&r.pid].contains(&r.title));
        assert_eq!(all(&v).len(), v.len());
        assert!(command(Verb::Stop, "shade-service-inconnu").is_err());
    }
}
