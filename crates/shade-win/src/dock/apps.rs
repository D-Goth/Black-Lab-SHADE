use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use shade_core::dock::{App, Pin, is_noise};
use shade_win::image::icon;
use shade_win::shell::{launch, target};
use shade_win::sys;
use tiny_skia::Pixmap;
use windows::Win32::Foundation::{HWND, LPARAM, PROPERTYKEY, WPARAM};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::UI::Shell::{
    AO_NONE, ApplicationActivationManager, BHID_EnumItems, IApplicationActivationManager, IEnumShellItems, IShellItem, IShellItem2,
    SHCreateItemFromParsingName, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{GUID, HSTRING, PCWSTR, PWSTR, Result};

use super::app::{HERE, WAKE};

const FOLDER: &str = "shell:AppsFolder";
const DESCRIPTION: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x0CEF7D53_FA64_11D1_A203_0000F81FEDEE), pid: 3 };
const ARGUMENTS: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x436F2667_14E2_4FEB_B30A_146C53B5B674), pid: 100 };
const TARGET: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xB9B4B3FC_2B51_4A42_B5D8_324146AFCF25), pid: 2 };

fn text(p: PWSTR) -> String {
    let s = unsafe { p.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
    s
}

// [APL-01]
pub fn all() -> Result<Vec<App>> {
    unsafe {
        let f: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(FOLDER), None)?;
        let e: IEnumShellItems = f.BindToHandler(None, &BHID_EnumItems)?;
        let mut v = Vec::new();
        loop {
            let mut one = [None];
            let mut n = 0;
            if e.Next(&mut one, Some(&mut n)).is_err() || n == 0 {
                break;
            }
            let Some(i) = one[0].take() else { break };
            let name = |k: SIGDN| i.GetDisplayName(k).map(text).unwrap_or_default();
            let (n, id) = (name(SIGDN_NORMALDISPLAY), name(SIGDN_PARENTRELATIVEPARSING));
            if !n.is_empty() && !id.is_empty() && !id.starts_with("http") && !is_noise(&n) {
                v.push(App::new(&n, &id));
            }
        }
        Ok(v)
    }
}

// [APL-02]
pub fn pin_of(a: &App) -> Pin {
    let cible = path_of(&a.id);
    let programme = unsafe {
        SHCreateItemFromParsingName::<_, _, IShellItem2>(&HSTRING::from(&cible), None).and_then(|i| i.GetString(&TARGET)).map(text).unwrap_or_default()
    };
    Pin { nom: a.name.clone(), cible, programme, appid: a.id.clone() }
}

pub fn path_of(id: &str) -> String {
    format!("{FOLDER}\\{id}")
}

pub fn own_pin() -> Pin {
    Pin { appid: HERE.into(), ..Pin::new("Fichiers", HERE) }
}

// [APL-09]
pub fn start(id: &str) {
    let id = id.to_string();
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if id.contains('!') {
            let r = CoCreateInstance::<_, IApplicationActivationManager>(&ApplicationActivationManager, None, CLSCTX_ALL)
                .and_then(|m| m.ActivateApplication(&HSTRING::from(&id), None, AO_NONE));
            if let Err(e) = r {
                sys::alert(&format!("Cette application n’a pas pu démarrer sans l’Explorateur de Windows.\n\n{}", e.message()));
            }
            return;
        }
        let i = SHCreateItemFromParsingName::<_, _, IShellItem2>(&HSTRING::from(path_of(&id)), None);
        let get = |k: &PROPERTYKEY| i.as_ref().ok().and_then(|i| i.GetString(k).ok()).map(text).unwrap_or_default();
        let (p, a) = (get(&TARGET), get(&ARGUMENTS));
        if !p.is_empty() && Path::new(&p).exists() {
            launch(HWND::default(), Path::new(&p), PCWSTR::null(), Some(&a), None);
        } else {
            sys::open(&path_of(&id));
        }
    });
}

// [APL-03]
pub fn windows_pins() -> Vec<Pin> {
    let mut v = vec![own_pin()];
    let Some(dir) = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar")) else {
        return v;
    };
    let mut links: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    links.retain(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")));
    links.sort();
    for l in links {
        let Some(t) = target(&l).filter(|t| t.exists()) else { continue };
        let nom = l.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        v.push(Pin { programme: t.to_string_lossy().into_owned(), ..Pin::new(&nom, &l.to_string_lossy()) });
    }
    v
}

// [APL-04]
pub struct Picture {
    pub key: String,
    pub size: u32,
    pub icon: Option<Pixmap>,
    pub name: Option<String>,
}

pub type Order = (String, String, u32);

// [APL-05]
pub fn painter(h: HWND) -> (Sender<Order>, Receiver<Picture>) {
    let (tx, jobs) = channel::<Order>();
    let (out, rx) = channel();
    let h = h.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        while let Ok((key, path, size)) = jobs.recv() {
            let name = Path::new(&path).extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")).then(|| described(&path)).flatten();
            if out.send(Picture { icon: icon(&path, size).ok(), key, size, name }).is_err() {
                return;
            }
            let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
        }
    });
    (tx, rx)
}

// [APL-06]
fn described(path: &str) -> Option<String> {
    let i: IShellItem2 = unsafe { SHCreateItemFromParsingName(&HSTRING::from(path), None) }.ok()?;
    unsafe { i.GetString(&DESCRIPTION) }.map(text).ok().filter(|s| !s.trim().is_empty())
}
