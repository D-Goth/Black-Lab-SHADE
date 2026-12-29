use std::collections::HashSet;
use std::ffi::c_void;
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use shade_core::files::{Entry, fold};
use shade_core::icons;
use shade_core::net::{self, Spot};
use shade_win::prompt::{self, Answer, Field, Form};
use shade_win::{bus, sys};
use windows::Win32::Foundation::{
    ERROR_ALREADY_ASSIGNED, ERROR_CANCELLED, ERROR_DEVICE_ALREADY_REMEMBERED, ERROR_DEVICE_IN_USE, ERROR_MORE_DATA, ERROR_OPEN_FILES,
    ERROR_SESSION_CREDENTIAL_CONFLICT, ERROR_SUCCESS, HWND, WIN32_ERROR,
};
use windows::Win32::NetworkManagement::Dns::*;
use windows::Win32::NetworkManagement::NetManagement::NetApiBufferFree;
use windows::Win32::NetworkManagement::WNet::*;
use windows::Win32::Storage::FileSystem::{GetLogicalDrives, NetShareEnum, SHARE_INFO_1};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_NetworkFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT, SHGetKnownFolderItem, SIGDN_DESKTOPABSOLUTEPARSING,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, Result, w};

use super::scan::{News, Post};

const PENDING: i32 = 9506;

fn machine(name: &str) -> Entry {
    Entry::new(name, 0, 0, true, false, false)
}

// [PAR-01]
pub fn machines(known: &[String], mut f: impl FnMut(Entry) -> bool) -> Result<()> {
    let mut seen = HashSet::new();
    for n in known {
        if seen.insert(fold(n)) && !f(machine(n)) {
            return Ok(());
        }
    }
    let (tx, rx) = channel::<String>();
    let far = tx.clone();
    thread::spawn(move || {
        let _ = neighbours(&far);
    });
    thread::spawn(move || services(&tx));
    let end = Instant::now() + Duration::from_secs(10);
    while let Ok(n) = rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
        if seen.insert(fold(&n)) && !f(machine(&n)) {
            break;
        }
    }
    Ok(())
}

// [PAR-02]
fn neighbours(tx: &Sender<String>) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let all: IShellItem = SHGetKnownFolderItem(&FOLDERID_NetworkFolder, KF_FLAG_DEFAULT, None)?;
        let all: IEnumShellItems = all.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut one = [None];
            let mut n = 0;
            all.Next(&mut one, Some(&mut n))?;
            let Some(i) = one[0].take().filter(|_| n == 1) else { return Ok(()) };
            let Ok(p) = i.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING) else { continue };
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const c_void));
            if net::spot(&s) == Spot::Host
                && let Some(h) = net::host(&s)
                && tx.send(h.into()).is_err()
            {
                return Ok(());
            }
        }
    }
}

static HEARD: Mutex<Vec<String>> = Mutex::new(Vec::new());

// [PAR-03]
unsafe extern "system" fn heard(_: u32, _: *const c_void, first: *const DNS_RECORDW) {
    let (mut hosts, mut names) = (Vec::new(), Vec::new());
    let mut r = first;
    while let Some(d) = unsafe { r.as_ref() } {
        let (p, v) = match DNS_TYPE(d.wType) {
            DNS_TYPE_SRV => (unsafe { d.Data.SRV.pNameTarget }, &mut hosts),
            DNS_TYPE_PTR => (unsafe { d.Data.PTR.pNameHost }, &mut names),
            _ => (PWSTR::null(), &mut names),
        };
        if !p.is_null() {
            v.extend(net::announced(&unsafe { p.to_string() }.unwrap_or_default()));
        }
        r = d.pNext;
    }
    if let Ok(mut h) = HEARD.lock() {
        h.extend(if hosts.is_empty() { names } else { hosts });
    }
    if !first.is_null() {
        unsafe { DnsFree(Some(first.cast()), DnsFreeRecordList) };
    }
}

// [PAR-04]
fn services(tx: &Sender<String>) {
    let ask = DNS_SERVICE_BROWSE_REQUEST {
        Version: DNS_QUERY_REQUEST_VERSION1.0,
        InterfaceIndex: 0,
        QueryName: w!("_smb._tcp.local"),
        Anonymous: DNS_SERVICE_BROWSE_REQUEST_0 { pBrowseCallback: Some(heard) },
        pQueryContext: std::ptr::null_mut(),
    };
    let mut stop = DNS_SERVICE_CANCEL::default();
    if unsafe { DnsServiceBrowse(&ask, &mut stop) } != PENDING {
        return;
    }
    for _ in 0..16 {
        thread::sleep(Duration::from_millis(250));
        let v = HEARD.lock().map(|mut h| std::mem::take(&mut *h)).unwrap_or_default();
        if v.into_iter().any(|n| tx.send(n).is_err()) {
            break;
        }
    }
    let _ = unsafe { DnsServiceBrowseCancel(&stop) };
}

// [PAR-05]
pub fn shares(host: &str, mut f: impl FnMut(Entry) -> bool) -> Result<()> {
    let server = HSTRING::from(format!("\\\\{host}"));
    let mut resume = 0u32;
    loop {
        let (mut b, mut n, mut all) = (std::ptr::null_mut::<u8>(), 0u32, 0u32);
        let r = WIN32_ERROR(unsafe { NetShareEnum(&server, 1, &mut b, u32::MAX, &mut n, &mut all, Some(&mut resume)) });
        let mut go = r == ERROR_MORE_DATA;
        if (r == ERROR_SUCCESS || go) && !b.is_null() {
            let v = unsafe { std::slice::from_raw_parts(b as *const SHARE_INFO_1, n as usize) };
            for s in v.iter().filter(|s| s.shi1_type.0 & 0x8000_00FF == 0) {
                let name = unsafe { s.shi1_netname.to_string() }.unwrap_or_default();
                if !name.is_empty() && !name.ends_with('$') && !f(machine(&name)) {
                    go = false;
                    break;
                }
            }
        }
        if !b.is_null() {
            unsafe { NetApiBufferFree(Some(b as *const c_void)) };
        }
        if !go {
            return if r == ERROR_MORE_DATA { Ok(()) } else { r.ok() };
        }
    }
}

// [PAR-06]
pub fn locked(dir: &Path, code: u32) -> bool {
    net::host(&dir.to_string_lossy()).is_some() && matches!(code, 5 | 65 | 86 | 1219 | 1244 | 1272 | 1311 | 1326..=1331 | 1385 | 1907 | 1909 | 2202)
}

// [PAR-07]
pub fn reason(dir: &Path, code: u32) -> Option<String> {
    let p = dir.to_string_lossy();
    let host = net::host(&p)?;
    Some(match code {
        5 | 65 | 1244 => format!("« {host} » demande un identifiant."),
        86 | 1326 => "Identifiant ou mot de passe refusé.".into(),
        1219 => format!("Windows est déjà connecté à « {host} » avec un autre identifiant."),
        1272 => format!("« {host} » propose un accès invité, que Windows bloque. Connectez-vous avec un identifiant."),
        1327..=1331 | 1385 | 1907 | 1909 => "Ce compte ne peut pas ouvrir de session sur cette machine.".into(),
        53 | 64 | 121 | 1203 | 1231 | 1232 => format!("« {host} » ne répond pas. Vérifiez son nom et qu’elle est allumée."),
        67 => "Ce partage n’existe pas sur cette machine.".into(),
        50 | 1702..=1727 => format!("« {host} » ne donne pas la liste de ses partages. Tapez \\\\{host}\\ suivi du nom du partage."),
        _ => return None,
    })
}

// [PAR-08]
pub fn login(post: Post, hwnd: isize, dir: std::path::PathBuf) {
    thread::spawn(move || {
        let p = dir.to_string_lossy().into_owned();
        let Some(h) = net::host(&p) else { return };
        let root = match net::spot(&p) {
            Spot::Host => format!("\\\\{h}\\IPC$"),
            _ => p.split('\\').take(4).collect::<Vec<_>>().join("\\"),
        };
        let mut name: Vec<u16> = root.encode_utf16().chain([0]).collect();
        let n = NETRESOURCEW { dwType: RESOURCETYPE_ANY, lpRemoteName: PWSTR(name.as_mut_ptr()), ..Default::default() };
        let r = unsafe { WNetAddConnection3W(Some(HWND(hwnd as *mut _)), &n, PCWSTR::null(), PCWSTR::null(), CONNECT_INTERACTIVE | CONNECT_PROMPT) };
        match r {
            ERROR_SUCCESS => {
                post.send(News::Changed(dir));
            }
            ERROR_CANCELLED => {}
            ERROR_SESSION_CREDENTIAL_CONFLICT => {
                sys::alert(&format!(
                    "Windows est déjà connecté à « {h} » avec un autre identifiant. Fermez les fichiers ouverts sur cette machine, déconnectez ses lecteurs réseau, puis réessayez."
                ));
            }
            e => sys::alert(&reason(&dir, e.0).unwrap_or_else(|| windows::core::Error::from(e.to_hresult()).message())),
        }
    });
}

// [PAR-09]
fn letters() -> Vec<String> {
    let used = unsafe { GetLogicalDrives() };
    ('D'..='Z').rev().filter(|c| used & (1 << (*c as u32 - 'A' as u32)) == 0).map(|c| format!("{c}:")).collect()
}

// [PAR-10]
pub fn plug(owner: HWND, from: &str) {
    let list = letters();
    if list.is_empty() {
        return sys::alert("Toutes les lettres de lecteur sont déjà prises.");
    }
    let mut fields = vec![
        Field::choice("Lecteur", list, 0),
        Field::text("Dossier partagé", from, "\\\\serveur\\partage"),
        Field::check("Se reconnecter à l’ouverture de session", true),
        Field::check("Utiliser un autre identifiant", false),
    ];
    loop {
        let help = "Le dossier partagé apparaîtra avec les lecteurs de ce PC. Si un identifiant est nécessaire, c’est Windows qui le demande et le garde.";
        let f = Form { title: "Connecter un lecteur réseau", help, icon: icons::SERVER, fields, yes: "Connecter", no: Some("Annuler"), careful: false };
        let Answer::Yes(v) = prompt::form(f) else { return };
        let (letter, dir) = (v[0].value(), net::typed(&v[1].value()));
        if net::host(&dir).is_none() || net::spot(&dir) != Spot::Folder {
            sys::alert("Indiquez une machine et un partage, par exemple \\\\serveur\\partage.");
            fields = v;
            continue;
        }
        let mut flags = CONNECT_INTERACTIVE;
        if v[2].on() {
            flags |= CONNECT_UPDATE_PROFILE;
        }
        if v[3].on() {
            flags |= CONNECT_PROMPT;
        }
        let h = owner.0 as isize;
        thread::spawn(move || attach(h, &letter, &dir, flags));
        return;
    }
}

// [PAR-11]
fn attach(owner: isize, letter: &str, dir: &str, flags: NET_CONNECT_FLAGS) {
    let z = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (mut local, mut remote) = (z(letter), z(dir));
    let n = NETRESOURCEW { dwType: RESOURCETYPE_DISK, lpLocalName: PWSTR(local.as_mut_ptr()), lpRemoteName: PWSTR(remote.as_mut_ptr()), ..Default::default() };
    let e = unsafe { WNetAddConnection3W(Some(HWND(owner as *mut _)), &n, PCWSTR::null(), PCWSTR::null(), flags) };
    match e {
        ERROR_SUCCESS => bus::tell(bus::FILES),
        ERROR_CANCELLED => {}
        ERROR_ALREADY_ASSIGNED | ERROR_DEVICE_ALREADY_REMEMBERED => {
            sys::alert(&format!("La lettre {letter} est déjà réservée à un autre lecteur réseau. Choisissez-en une autre."))
        }
        e => sys::alert(&reason(Path::new(dir), e.0).unwrap_or_else(|| windows::core::Error::from(e.to_hresult()).message())),
    }
}

// [PAR-12]
pub fn unplug(root: &str) {
    let letter: String = root.chars().take(2).collect();
    let name = HSTRING::from(letter.as_str());
    if !sys::confirm(
        "Déconnecter le lecteur réseau",
        &format!("Le lecteur {letter} disparaîtra de ce PC. Les fichiers restent sur la machine distante."),
        "Déconnecter",
    ) {
        return;
    }
    thread::spawn(move || {
        let cut = |force| unsafe { WNetCancelConnection2W(&name, CONNECT_UPDATE_PROFILE, force) };
        let mut e = cut(false);
        if matches!(e, ERROR_OPEN_FILES | ERROR_DEVICE_IN_USE) {
            let t = format!("Le lecteur {letter} est encore utilisé. Le travail non enregistré dans ses fichiers serait perdu.");
            if !sys::confirm("Lecteur utilisé", &t, "Déconnecter quand même") {
                return;
            }
            e = cut(true);
        }
        match e {
            ERROR_SUCCESS => bus::tell(bus::FILES),
            e => sys::alert(&windows::core::Error::from(e.to_hresult()).message()),
        }
    });
}
