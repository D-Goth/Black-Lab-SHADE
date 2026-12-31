use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use shade_core::archive::{self, ArchiveError, Kind, kind};
use shade_core::files::{Entry, Family, count, extension, family, fold, place_name, weight};
use shade_core::glass::Backdrop;
use shade_core::icons;
use shade_core::net::{self, Spot};
use shade_core::player;
use shade_win::{screen, sys};
use tiny_skia::Pixmap;
use windows::Win32::Foundation::{ERROR_NO_MORE_FILES, ERROR_SUCCESS, FILETIME, HWND, LPARAM, PROPERTYKEY, SYSTEMTIME, WAIT_OBJECT_0, WPARAM};
use windows::Win32::NetworkManagement::WNet::WNetGetConnectionW;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows::Win32::System::WindowsProgramming::{DRIVE_CDROM, DRIVE_REMOTE, DRIVE_REMOVABLE};
use windows::Win32::UI::Shell::PropertiesSystem::{GPS_DEFAULT, IPropertyStore, SHGetPropertyStoreFromParsingName};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::{GUID, HSTRING, PWSTR, Result};

use super::corbeille;
use super::reseau;
use super::thumbs::{online_only, poster};
use super::work;

pub const WAKE: u32 = WM_APP + 7;

// [EXP-01]
#[derive(Debug, Clone, Default)]
pub struct Volume {
    pub root: String,
    pub label: String,
    pub free: u64,
    pub total: u64,
    pub kind: u32,
}

impl Volume {
    pub fn title(&self) -> String {
        let n = match self.label.as_str() {
            "" => self.sort().0,
            l => l,
        };
        format!("{n} ({})", self.root.trim_end_matches('\\'))
    }

    // [EXP-19]
    pub fn sort(&self) -> (&'static str, &'static str) {
        match self.kind {
            DRIVE_REMOTE => ("Lecteur réseau", icons::SERVER),
            DRIVE_REMOVABLE => ("Disque amovible", icons::USB),
            DRIVE_CDROM => ("Lecteur optique", icons::DISC),
            _ => ("Disque local", icons::DRIVE),
        }
    }

    pub fn used(&self) -> f32 {
        if self.total == 0 { 0.0 } else { 1.0 - (self.free as f64 / self.total as f64) as f32 }
    }
}

// [EXP-02]
#[derive(Default)]
pub struct Preview {
    pub path: PathBuf,
    pub image: Option<Pixmap>,
    pub text: Vec<String>,
    pub facts: Vec<(&'static str, String)>,
}

// [EXP-03]
pub enum News {
    Batch(u64, Vec<Entry>),
    Gone(u64, Vec<corbeille::Item>),
    Done(u64, std::result::Result<(), (String, bool)>),
    Changed(PathBuf),
    Volumes(Vec<Volume>),
    Preview(u64, Preview),
    Glass(Box<Option<(Arc<Backdrop>, screen::Monitor)>>),
    Thumb(u64, Option<Pixmap>),
    Worked(std::result::Result<Vec<PathBuf>, ArchiveError>),
}

// [EXP-04]
#[derive(Clone)]
pub struct Post {
    tx: Sender<News>,
    hwnd: isize,
}

impl Post {
    pub fn new(hwnd: HWND) -> (Self, Receiver<News>) {
        let (tx, rx) = channel();
        (Self { tx, hwnd: hwnd.0 as isize }, rx)
    }

    pub fn send(&self, n: News) -> bool {
        let ok = self.tx.send(n).is_ok();
        if ok {
            let _ = unsafe { PostMessageW(Some(HWND(self.hwnd as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
        }
        ok
    }
}

// [EXP-20]
pub fn flat(p: &Path) -> bool {
    net::spot(&p.to_string_lossy()) != Spot::Folder || work::inside(p).is_some()
}

// [EXP-21]
fn packed(post: &Post, id: u64, zip: &Path, inner: &str, find: Option<&str>) {
    let gone = || ("Ce dossier n’est plus dans l’archive.".to_string(), false);
    let r = match work::catalogue(zip) {
        Ok(c) => match find {
            Some(w) => Ok(c.search(inner, w, 100_000)),
            None => c.level(inner).ok_or_else(gone),
        },
        Err(e) => Err((e.to_string(), false)),
    };
    let (v, r) = match r {
        Ok(v) => (v, Ok(())),
        Err(e) => (Vec::new(), Err(e)),
    };
    post.send(News::Batch(id, v));
    post.send(News::Done(id, r));
}

// [EXP-05]
pub fn long(p: &Path) -> HSTRING {
    let s = p.to_string_lossy().replace('/', "\\");
    if s.starts_with("\\\\?\\") {
        HSTRING::from(&s)
    } else if let Some(r) = s.strip_prefix("\\\\") {
        HSTRING::from(format!("\\\\?\\UNC\\{r}"))
    } else {
        HSTRING::from(format!("\\\\?\\{s}"))
    }
}

// [EXP-06]
fn each(dir: &Path, mut f: impl FnMut(Entry) -> bool) -> Result<()> {
    let mut d = WIN32_FIND_DATAW::default();
    let mask = long(&dir.join("*"));
    let h = unsafe { FindFirstFileExW(&mask, FindExInfoBasic, (&raw mut d).cast(), FindExSearchNameMatch, None, FIND_FIRST_EX_LARGE_FETCH) }?;
    let r = loop {
        let n = &d.cFileName[..d.cFileName.iter().position(|c| *c == 0).unwrap_or(d.cFileName.len())];
        let name = String::from_utf16_lossy(n);
        if name != "." && name != ".." {
            let a = d.dwFileAttributes;
            let e = Entry::new(
                &name,
                (d.nFileSizeHigh as u64) << 32 | d.nFileSizeLow as u64,
                (d.ftLastWriteTime.dwHighDateTime as u64) << 32 | d.ftLastWriteTime.dwLowDateTime as u64,
                a & FILE_ATTRIBUTE_DIRECTORY.0 != 0,
                a & (FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0) != 0,
                a & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 && matches!(d.dwReserved0, 0xA000_0003 | 0xA000_000C),
            );
            if !f(e) {
                break Ok(());
            }
        }
        if let Err(e) = unsafe { FindNextFileW(h, &mut d) } {
            break if e.code() == ERROR_NO_MORE_FILES.to_hresult() { Ok(()) } else { Err(e) };
        }
    };
    let _ = unsafe { FindClose(h) };
    r
}

// [EXP-07]
pub fn list(post: Post, id: u64, live: Arc<AtomicU64>, dir: PathBuf, known: Vec<String>) {
    thread::spawn(move || {
        if let Some((zip, inner)) = work::inside(&dir) {
            return packed(&post, id, &zip, &inner, None);
        }
        let mut v = Vec::with_capacity(512);
        let mut at = Instant::now();
        let s = dir.to_string_lossy().into_owned();
        let slow = net::spot(&s) == Spot::Net;
        let mut add = |e| {
            v.push(e);
            if slow || v.len() >= 256 && at.elapsed() > Duration::from_millis(60) {
                post.send(News::Batch(id, std::mem::take(&mut v)));
                at = Instant::now();
            }
            live.load(Ordering::Relaxed) == id
        };
        let r = match (net::spot(&s), net::host(&s)) {
            (Spot::Bin, _) => {
                let v = corbeille::list();
                v.iter().for_each(|i| {
                    add(Entry::new(&i.name, i.gone.size, i.gone.time, i.dir, false, false));
                });
                post.send(News::Gone(id, v));
                Ok(())
            }
            (Spot::Net, _) => reseau::machines(&known, &mut add),
            (Spot::Host, Some(h)) => reseau::shares(h, &mut add),
            _ => each(&dir, &mut add),
        };
        post.send(News::Batch(id, v));
        post.send(News::Done(
            id,
            r.map_err(|e| {
                let code = e.code().0 as u32 & 0xFFFF;
                (reseau::reason(&dir, code).unwrap_or_else(|| reason(&e)), reseau::locked(&dir, code))
            }),
        ));
    });
}

// [EXP-08]
pub fn reason(e: &windows::core::Error) -> String {
    match e.code().0 as u32 & 0xFFFF {
        5 => "Accès refusé. Ce dossier demande des droits supplémentaires.".into(),
        2 | 3 => "Ce dossier n’existe plus.".into(),
        21 => "Le lecteur n’est pas prêt.".into(),
        53 | 64 | 67 | 1231 => "Emplacement réseau injoignable.".into(),
        _ => e.message(),
    }
}

// [EXP-09]
pub fn search(post: Post, id: u64, live: Arc<AtomicU64>, dir: PathBuf, what: String) {
    let want = fold(what.trim());
    thread::spawn(move || {
        if let Some((zip, inner)) = work::inside(&dir) {
            return packed(&post, id, &zip, &inner, Some(&want));
        }
        let queue = Arc::new((Mutex::new((vec![PathBuf::new()], 0usize)), std::sync::Condvar::new()));
        let n = thread::available_parallelism().map(|n| n.get().clamp(2, 8)).unwrap_or(4);
        let total = Arc::new(AtomicU64::new(0));
        let hands: Vec<_> = (0..n)
            .map(|_| {
                let (queue, live, post, dir, want, total) = (queue.clone(), live.clone(), post.clone(), dir.clone(), want.clone(), total.clone());
                thread::spawn(move || {
                    let (m, wake) = &*queue;
                    let mut found = Vec::new();
                    let mut at = Instant::now();
                    loop {
                        let Ok(mut g) = m.lock() else { return };
                        let sub = loop {
                            if live.load(Ordering::Relaxed) != id || total.load(Ordering::Relaxed) > 100_000 {
                                wake.notify_all();
                                return;
                            }
                            if let Some(d) = g.0.pop() {
                                g.1 += 1;
                                break Some(d);
                            }
                            if g.1 == 0 {
                                wake.notify_all();
                                break None;
                            }
                            let Ok((n, _)) = wake.wait_timeout(g, Duration::from_millis(50)) else { return };
                            g = n;
                        };
                        drop(g);
                        let Some(sub) = sub else { break };
                        let mut dirs = Vec::new();
                        let _ = each(&dir.join(&sub), |e| {
                            if e.dir && !e.link {
                                dirs.push(sub.join(&*e.name));
                            }
                            if e.matches(&want) {
                                let rel = sub.join(&*e.name);
                                found.push(Entry::new(&rel.to_string_lossy(), e.size, e.time, e.dir, e.hidden, e.link));
                                total.fetch_add(1, Ordering::Relaxed);
                            }
                            live.load(Ordering::Relaxed) == id
                        });
                        if let Ok(mut g) = m.lock() {
                            g.0.append(&mut dirs);
                            g.1 -= 1;
                        }
                        wake.notify_all();
                        if !found.is_empty() && at.elapsed() > Duration::from_millis(80) {
                            post.send(News::Batch(id, std::mem::take(&mut found)));
                            at = Instant::now();
                        }
                    }
                    if !found.is_empty() {
                        post.send(News::Batch(id, found));
                    }
                })
            })
            .collect();
        for h in hands {
            let _ = h.join();
        }
        post.send(News::Done(id, Ok(())));
    });
}

// [EXP-10]
pub fn watch(post: Post) -> Sender<PathBuf> {
    let (tx, rx) = channel::<PathBuf>();
    thread::spawn(move || {
        let what = FILE_NOTIFY_CHANGE_FILE_NAME
            | FILE_NOTIFY_CHANGE_DIR_NAME
            | FILE_NOTIFY_CHANGE_SIZE
            | FILE_NOTIFY_CHANGE_LAST_WRITE
            | FILE_NOTIFY_CHANGE_ATTRIBUTES;
        let Ok(mut path) = rx.recv() else { return };
        loop {
            let h = if flat(&path) { None } else { unsafe { FindFirstChangeNotificationW(&long(&path), false, what) }.ok() };
            let next = loop {
                match rx.recv_timeout(Duration::from_millis(if h.is_some() { 1 } else { 400 })) {
                    Ok(p) if p == path && h.is_some() => {}
                    Ok(p) => break p,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                    Err(_) => {}
                }
                let Some(h) = h else { continue };
                if unsafe { WaitForSingleObject(h, 120) } == WAIT_OBJECT_0 {
                    post.send(News::Changed(path.clone()));
                    thread::sleep(Duration::from_millis(250));
                    let _ = unsafe { FindNextChangeNotification(h) };
                }
            };
            if let Some(h) = h {
                let _ = unsafe { FindCloseChangeNotification(h) };
            }
            path = rx.try_iter().last().unwrap_or(next);
        }
    });
    tx
}

// [EXP-11]
pub fn volumes(post: Post) {
    thread::spawn(move || {
        let mut old: Vec<Volume> = Vec::new();
        loop {
            let mask = unsafe { GetLogicalDrives() };
            let mut v: Vec<Volume> = Vec::new();
            for r in (0..26u8).filter(|i| mask & (1 << i) != 0).map(|i| format!("{}:\\", (b'A' + i) as char)) {
                if unsafe { GetDriveTypeW(&HSTRING::from(&r)) } != DRIVE_REMOTE {
                    v.push(volume(&r));
                } else {
                    let known = old.iter().find(|o| o.root == r).cloned();
                    v.push(known.unwrap_or_else(|| Volume { label: share(&r), kind: DRIVE_REMOTE, root: r, ..Default::default() }));
                }
            }
            if !post.send(News::Volumes(v.clone())) {
                return;
            }
            let far: Vec<usize> = (0..v.len()).filter(|i| v[*i].kind == DRIVE_REMOTE).collect();
            for i in far {
                v[i] = Volume { label: share(&v[i].root), ..volume(&v[i].root) };
                if !post.send(News::Volumes(v.clone())) {
                    return;
                }
            }
            old = v;
            thread::sleep(Duration::from_secs(4));
        }
    });
}

// [EXP-17]
fn share(root: &str) -> String {
    let mut b = [0u16; 512];
    let mut n = b.len() as u32;
    let r = unsafe { WNetGetConnectionW(&HSTRING::from(root.trim_end_matches('\\')), Some(PWSTR(b.as_mut_ptr())), &mut n) };
    if r == ERROR_SUCCESS { place_name(&sys::wide(&b)) } else { String::new() }
}

fn volume(root: &str) -> Volume {
    let h = HSTRING::from(root);
    let mut v = Volume { root: root.into(), kind: unsafe { GetDriveTypeW(&h) }, ..Default::default() };
    let mut name = [0u16; 128];
    unsafe {
        if GetDiskFreeSpaceExW(&h, Some(&mut v.free), Some(&mut v.total), None).is_ok() {
            let _ = GetVolumeInformationW(&h, Some(&mut name), None, None, None, None);
            v.label = sys::wide(&name);
        }
    }
    v
}

// [EXP-12]
pub fn date(t: u64) -> String {
    let f = FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
    let (mut u, mut l) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    if t == 0 || unsafe { FileTimeToSystemTime(&f, &mut u).and_then(|_| SystemTimeToTzSpecificLocalTime(None, &u, &mut l)) }.is_err() {
        return String::new();
    }
    format!("{:02}/{:02}/{} {:02}:{:02}", l.wDay, l.wMonth, l.wYear, l.wHour, l.wMinute)
}

pub type Ask = (u64, PathBuf, bool, u32);

// [EXP-13]
pub fn preview(post: Post) -> (Sender<Ask>, Arc<AtomicU64>) {
    let (tx, rx) = channel::<Ask>();
    let live = Arc::new(AtomicU64::new(0));
    let now = live.clone();
    thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        while let Ok(mut r) = rx.recv() {
            if let Some(n) = rx.try_iter().last() {
                r = n;
            }
            let (id, path, dir, side) = r;
            let mut p = Preview { path: path.clone(), ..Default::default() };
            if dir {
                measure(&post, id, &now, &path);
                continue;
            }
            let name = path.to_string_lossy().into_owned();
            if online_only(&path) {
                p.facts.push(("État", "En ligne seulement".into()));
                post.send(News::Preview(id, p));
                continue;
            }
            match family(extension(&name)) {
                Family::Image => {
                    if let Ok((i, w, h)) = screen::picture(&name, side, side) {
                        p.facts.push(("Dimensions", format!("{w} × {h}")));
                        p.image = Some(i);
                    }
                }
                Family::Video => {
                    p.image = poster(&path, side);
                    p.facts = film(&path);
                }
                Family::Audio => p.facts = film(&path),
                Family::Archive if kind(&name) == Some(Kind::Zip) => {
                    if let Ok((n, size, locked, v)) = archive::list(&path, 80) {
                        p.facts.push(("Contenu", count(n, "élément", "éléments")));
                        p.facts.push(("Extrait", weight(size)));
                        if locked {
                            p.facts.push(("Accès", "Mot de passe".into()));
                        }
                        p.text = v;
                    }
                }
                Family::Code | Family::Text | Family::Sheet | Family::Other => p.text = lines(&path),
                _ => {}
            }
            if now.load(Ordering::Relaxed) == id {
                post.send(News::Preview(id, p));
            }
        }
    });
    (tx, live)
}

const FILM: GUID = GUID::from_u128(0x64440491_4c8b_11d1_8b70_080036b11a03);
const SOUND: GUID = GUID::from_u128(0x64440490_4c8b_11d1_8b70_080036b11a03);

// [EXP-22]
fn film(p: &Path) -> Vec<(&'static str, String)> {
    let Ok(s) = (unsafe { SHGetPropertyStoreFromParsingName::<_, _, IPropertyStore>(&HSTRING::from(p.as_os_str()), None, GPS_DEFAULT) }) else {
        return Vec::new();
    };
    let get = |fmtid, pid| {
        let v = unsafe { s.GetValue(&PROPERTYKEY { fmtid, pid }) }.map(|v| v.to_string()).unwrap_or_default();
        v.trim().parse::<u64>().unwrap_or(0)
    };
    let (mut w, mut h) = (get(FILM, 3) as u32, get(FILM, 4) as u32);
    if matches!(get(FILM, 42), 90 | 270) && w > h {
        (w, h) = (h, w);
    }
    let mut v = Vec::new();
    if w > 0 && h > 0 {
        v.extend([("Dimensions", format!("{w} × {h}")), ("Définition", player::quality(w, h))]);
    }
    v.push(("Cadence", player::cadence(get(FILM, 6) as u32)));
    let time = get(SOUND, 3);
    if time > 0 {
        v.push(("Durée", player::clock(time as f64 / 1e7)));
    }
    v
}

// [EXP-14]
fn lines(p: &Path) -> Vec<String> {
    use std::io::Read;
    let mut b = Vec::new();
    let ok = std::fs::File::open(p).and_then(|f| f.take(12_288).read_to_end(&mut b)).is_ok();
    let b = b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&b);
    let t = if let Some(w) = b.strip_prefix(&[0xFF, 0xFE]) {
        String::from_utf16_lossy(&w.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>())
    } else if !ok || b.contains(&0) {
        return Vec::new();
    } else {
        String::from_utf8_lossy(b).into_owned()
    };
    t.lines().take(80).map(|l| l.replace('\t', "  ").chars().filter(|c| !c.is_control()).take(200).collect()).collect()
}

// [EXP-15]
fn measure(post: &Post, id: u64, live: &AtomicU64, root: &Path) {
    let (mut size, mut files, mut dirs) = (0u64, 0usize, 0usize);
    let mut todo = vec![root.to_path_buf()];
    let mut at = Instant::now();
    let send = |size, files, dirs, end| {
        let more = if end { "" } else { " …" };
        let facts = vec![
            ("Contenu", format!("{}, {}{more}", count(files, "fichier", "fichiers"), count(dirs, "dossier", "dossiers"))),
            ("Taille", format!("{}{more}", weight(size))),
        ];
        post.send(News::Preview(id, Preview { path: root.to_path_buf(), facts, ..Default::default() }));
    };
    while let Some(d) = todo.pop() {
        let _ = each(&d, |e| {
            if e.dir {
                dirs += 1;
                if !e.link {
                    todo.push(d.join(&*e.name));
                }
            } else {
                files += 1;
                size += e.size;
            }
            live.load(Ordering::Relaxed) == id
        });
        if live.load(Ordering::Relaxed) != id {
            return;
        }
        if at.elapsed() > Duration::from_millis(250) {
            send(size, files, dirs, false);
            at = Instant::now();
        }
    }
    send(size, files, dirs, true);
}

// [EXP-16]
pub fn glass(post: Post, blur: f32, at: (i32, i32), busy: Arc<AtomicBool>) -> bool {
    if busy.swap(true, Ordering::Relaxed) {
        return false;
    }
    thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains(at.0, at.1)).or(all.first()).cloned();
        let b = m.and_then(|m| Some((screen::shared(&m, &all, blur)?.0, m)));
        busy.store(false, Ordering::Relaxed);
        post.send(News::Glass(Box::new(b)));
    });
    true
}
