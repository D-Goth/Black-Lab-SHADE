use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use shade_core::glass::Backdrop;
use shade_core::wall::{self, Reel, Wallpaper, Walls, mark, position, style};
use windows::Win32::Foundation::COLORREF;
use windows::Win32::System::Com::{CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_ANY, RegGetValueW, RegSetKeyValueW};
use windows::Win32::UI::Shell::{DESKTOP_WALLPAPER_POSITION, DesktopWallpaper, IDesktopWallpaper};
use windows::Win32::UI::WindowsAndMessaging::{SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW};
use windows::core::{HSTRING, PCWSTR, PWSTR, Result};

use crate::screen::{self, Monitor};
use crate::{bus, look, sys};

const DESK: &str = "Control Panel\\Desktop";
const COLORS: &str = "Control Panel\\Colors";

static SOLO: AtomicBool = AtomicBool::new(false);
static MEMORY: Mutex<Option<Walls>> = Mutex::new(None);
static NOW: Mutex<Vec<(String, Wallpaper)>> = Mutex::new(Vec::new());
static LATE: Mutex<Option<Instant>> = Mutex::new(None);

// [FDW-01]
pub fn solo() {
    SOLO.store(true, Ordering::Relaxed);
}

fn path() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("fonds.json"))
}

fn with<R>(f: impl FnOnce(&mut Walls) -> R) -> Option<R> {
    let mut m = MEMORY.lock().ok()?;
    let w = m.get_or_insert_with(|| path().map(|p| Walls::load(&p)).unwrap_or_default());
    let old = w.clone();
    let r = f(w);
    if *w != old
        && let Some(p) = path()
    {
        let _ = w.save(&p);
    }
    Some(r)
}

fn raw(key: &str, name: &str) -> Vec<u8> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut n = 0u32;
    unsafe {
        if RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_ANY, None, None, Some(&mut n)).is_err() {
            return Vec::new();
        }
        let mut b = vec![0u8; n as usize];
        let r = RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_ANY, None, Some(b.as_mut_ptr().cast()), Some(&mut n));
        b.truncate(if r.is_ok() { n as usize } else { 0 });
        b
    }
}

fn text(key: &str, name: &str) -> String {
    sys::reg_text(HKEY_CURRENT_USER, key, name).unwrap_or_default()
}

fn write(key: &str, name: &str, v: &str) {
    let w: Vec<u16> = v.encode_utf16().chain([0]).collect();
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_SZ.0, Some(w.as_ptr().cast()), (w.len() * 2) as u32) };
}

// [FDW-02]
fn stamp() -> String {
    let mut v: Vec<Vec<u8>> = ["WallPaper", "WallpaperStyle", "TileWallpaper", "TranscodedImageCache"].map(|n| raw(DESK, n)).into();
    v.extend((0..8).map(|i| raw(DESK, &format!("TranscodedImageCache_{i:03}"))));
    v.push(raw(COLORS, "Background"));
    mark(&v)
}

// [FDW-03]
fn registry() -> Wallpaper {
    let mut c = text(COLORS, "Background").split_whitespace().filter_map(|n| n.parse::<u8>().ok()).collect::<Vec<_>>();
    c.resize(3, 0);
    let color = u32::from_le_bytes([c[0], c[1], c[2], 0]);
    Wallpaper { path: text(DESK, "WallPaper"), position: position(&text(DESK, "WallpaperStyle"), &text(DESK, "TileWallpaper")), color }
}

pub fn take(p: PWSTR) -> String {
    let s = unsafe { p.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
    s
}

fn shell() -> Result<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER) }
}

fn device(d: &IDesktopWallpaper, m: &Monitor) -> Option<HSTRING> {
    unsafe {
        (0..d.GetMonitorDevicePathCount().ok()?).filter_map(|i| d.GetMonitorDevicePathAt(i).ok()).map(take).find_map(|id| {
            let h = HSTRING::from(&id);
            (!id.is_empty() && d.GetMonitorRECT(&h).is_ok_and(|r| r == m.rect)).then_some(h)
        })
    }
}

fn windows(m: &Monitor) -> Result<Wallpaper> {
    unsafe {
        let d = shell()?;
        let mut path = match device(&d, m) {
            Some(h) => take(d.GetWallpaper(&h)?),
            None => String::new(),
        };
        if path.is_empty() {
            path = take(d.GetWallpaper(PCWSTR::null())?);
        }
        Ok(Wallpaper { path, position: d.GetPosition()?.0, color: d.GetBackgroundColor()?.0 })
    }
}

// [FDW-04]
fn of(m: &Monitor) -> Wallpaper {
    let kept = |w: &Walls| w.ecrans.get(&m.name).cloned();
    if !SOLO.load(Ordering::Relaxed) {
        if let Some(w) = with(|w| w.a_transmettre.then(|| kept(w)).flatten()).flatten() {
            return w;
        }
        if let Ok(v) = windows(m) {
            let s = stamp();
            with(|w| {
                w.empreinte = s;
                if w.ecrans.get(&m.name) != Some(&v) {
                    w.ecrans.insert(m.name.clone(), v.clone());
                }
            });
            return v;
        }
    }
    let s = stamp();
    let late = LATE.lock().is_ok_and(|t| t.is_some_and(|t| t.elapsed() < Duration::from_secs(10)));
    with(|w| {
        if w.empreinte != s {
            if late {
                w.empreinte = s.clone();
            } else {
                w.a_transmettre = false;
            }
        }
        w.known(&m.name, &s).cloned()
    })
    .flatten()
    .unwrap_or_else(registry)
}

// [FDW-05]
#[derive(Debug, Clone, Default)]
pub struct Change {
    pub path: Option<String>,
    pub position: Option<i32>,
    pub color: Option<u32>,
}

fn apply(on: Option<&Monitor>, c: &Change) -> Result<()> {
    unsafe {
        let d = shell()?;
        if let Some(p) = c.position {
            d.SetPosition(DESKTOP_WALLPAPER_POSITION(p))?;
        }
        if let Some(v) = c.color {
            d.SetBackgroundColor(COLORREF(v))?;
        }
        if let Some(p) = &c.path {
            let f = HSTRING::from(p);
            match on.and_then(|m| device(&d, m)) {
                Some(h) => d.SetWallpaper(&h, &f)?,
                None => d.SetWallpaper(PCWSTR::null(), &f)?,
            }
        }
    }
    Ok(())
}

// [FDW-06]
pub fn set(on: Option<&Monitor>, c: Change) -> Result<()> {
    if SOLO.load(Ordering::Relaxed) || apply(on, &c).is_err() {
        alone(on, &c)?;
    }
    refresh();
    bus::tell(bus::WALL);
    bus::tell(bus::PREFS);
    Ok(())
}

// [FDW-10]
fn refresh() -> bool {
    let v: Vec<_> = screen::monitors().iter().map(|m| (m.name.clone(), of(m))).collect();
    NOW.lock().is_ok_and(|mut n| {
        let new = *n != v;
        *n = v;
        new
    })
}

pub fn kept(m: &Monitor) -> Wallpaper {
    let v = NOW.lock().ok().and_then(|n| n.iter().find(|w| w.0 == m.name).map(|w| w.1.clone()));
    v.or_else(|| with(|w| w.ecrans.get(&m.name).cloned()).flatten()).unwrap_or_else(registry)
}

// [FDW-11]
fn warm() -> Vec<Arc<Backdrop>> {
    let g = look::config().verre;
    let all = screen::monitors();
    if g.actif { all.iter().filter_map(|m| screen::shared(m, &all, g.flou)).map(|b| b.0).collect() } else { Vec::new() }
}

fn alone(on: Option<&Monitor>, c: &Change) -> Result<()> {
    let all = screen::monitors();
    let mut now: Vec<(String, Wallpaper)> = all.iter().map(|m| (m.name.clone(), of(m))).collect();
    for (n, w) in &mut now {
        if let Some(p) = c.path.as_ref().filter(|_| on.is_none_or(|m| m.name == *n)) {
            w.path.clone_from(p);
        }
        w.position = c.position.unwrap_or(w.position);
        w.color = c.color.unwrap_or(w.color);
    }
    let Some((_, first)) = now.first().cloned() else { return Ok(()) };
    let (s, t) = style(first.position);
    write(DESK, "WallpaperStyle", s);
    write(DESK, "TileWallpaper", t);
    let k = first.color.to_le_bytes();
    write(COLORS, "Background", &format!("{} {} {}", k[0], k[1], k[2]));
    if let Ok(mut l) = LATE.lock() {
        *l = Some(Instant::now());
    }
    with(|w| {
        w.a_transmettre = true;
        w.ecrans.extend(now);
    });
    let f = HSTRING::from(&first.path);
    let _ = unsafe { SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, Some(f.as_ptr() as *mut _), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) };
    let s = stamp();
    with(|w| w.empreinte = s);
    Ok(())
}

// [FDW-07]
fn hand_over() {
    let Some(v) = with(|w| w.a_transmettre.then(|| w.ecrans.clone())).flatten() else { return };
    if with(|w| w.empreinte.clone()).is_some_and(|m| m != stamp()) {
        with(|w| w.a_transmettre = false);
        return;
    }
    let done = screen::monitors().iter().filter_map(|m| v.get(&m.name).map(|w| (m, w))).all(|(m, w)| {
        let c = Change { path: Some(w.path.clone()), position: Some(w.position), color: Some(w.color) };
        apply(Some(m), &c).is_ok()
    });
    if done {
        with(|w| w.a_transmettre = false);
    }
}

pub fn reel() -> Reel {
    with(|w| w.diaporama.clone()).unwrap_or_default()
}

pub fn set_reel(f: impl FnOnce(&mut Reel)) {
    with(|w| f(&mut w.diaporama));
    bus::tell(bus::PREFS);
}

// [FDW-08]
pub fn advance() -> bool {
    let r = reel();
    let dir = Path::new(&r.dossier);
    let names = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    let all = wall::sorted(names);
    let mut last = r.derniere.clone();
    let mut taken: Vec<String> = Vec::new();
    let dice = |n: u64| r.melange.then(|| SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0) ^ (n << 40));
    let screens = screen::monitors();
    let each: Vec<Option<&Monitor>> = if r.par_ecran && screens.len() > 1 { screens.iter().map(Some).collect() } else { vec![None] };
    for (i, m) in each.into_iter().enumerate() {
        let held: Vec<&str> = taken.iter().map(String::as_str).collect();
        let Some(n) = wall::next(&all, &last, &held, dice(i as u64)).cloned() else { return false };
        let c = Change { path: Some(dir.join(&n).to_string_lossy().into_owned()), ..Default::default() };
        if set(m, c).is_err() {
            return false;
        }
        last.clone_from(&n);
        taken.push(n);
    }
    with(|w| w.diaporama.derniere = last);
    true
}

// [FDW-09]
pub fn watch() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if !SOLO.load(Ordering::Relaxed) {
            hand_over();
        }
        refresh();
        let _ = tx.send(());
        let mut last = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(3));
            if refresh() {
                let held = warm();
                bus::tell(bus::WALL);
                std::thread::sleep(Duration::from_millis(800));
                drop(held);
            }
            let r = reel();
            if !r.actif {
                last = Instant::now();
            } else if last.elapsed() >= Duration::from_secs(r.minutes as u64 * 60) {
                advance();
                last = Instant::now();
            }
        }
    });
    let _ = rx.recv_timeout(Duration::from_millis(1200));
}
