use std::cell::RefCell;
use std::ffi::c_void;
use std::fs;
use std::io;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::{Duration, Instant};

use shade_core::files::{count, place_name, weight};
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::net;
use shade_core::paint::{Align, Color};
use shade_core::transfer::{Clash, Disk, Gauge, Pace, Plan, Refusal, plan, run};
use shade_core::ui::{Box2, Brush};
use shade_core::undo::{Deed, Trip};
use shade_win::panel::{Panel, Skin};
use shade_win::screen::{self, Monitor};
use shade_win::{bus, look, police, sys};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::{
    DEVICE_SEEK_PENALTY_DESCRIPTOR, IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_PROPERTY_QUERY, StorageDeviceSeekPenaltyProperty,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::WindowsProgramming::DRIVE_REMOTE;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

use super::annuler;
use super::ops::{self, Job};
use super::scan::long;
use crate::host;

// [CPI-01]
pub struct System;

fn code(e: windows::core::Error) -> io::Error {
    let c = e.code().0 as u32;
    if c >> 16 == 0x8007 { io::Error::from_raw_os_error((c & 0xFFFF) as i32) } else { io::Error::other(e.message()) }
}

fn wide(p: &Path) -> HSTRING {
    HSTRING::from(p.as_os_str())
}

struct Track<'a> {
    gauge: &'a Gauge,
    last: u64,
}

// [CPI-02]
unsafe extern "system" fn step(
    _: i64,
    sent: i64,
    _: i64,
    _: i64,
    _: u32,
    _: LPPROGRESS_ROUTINE_CALLBACK_REASON,
    _: HANDLE,
    _: HANDLE,
    data: *const c_void,
) -> COPYPROGRESSROUTINE_PROGRESS {
    let t = unsafe { &mut *(data as *mut Track) };
    let sent = sent.max(0) as u64;
    t.gauge.done.fetch_add(sent.saturating_sub(t.last), Relaxed);
    t.last = sent.max(t.last);
    if t.gauge.wait() { PROGRESS_CONTINUE } else { PROGRESS_CANCEL }
}

fn root(p: &Path) -> Option<String> {
    let mut b = [0u16; 1024];
    let mut at = p;
    loop {
        if unsafe { GetVolumePathNameW(&wide(at), &mut b) }.is_ok() {
            return Some(sys::wide(&b).to_lowercase());
        }
        at = at.parent()?;
    }
}

fn identity(p: &Path) -> Option<(u32, u64)> {
    let f = fs::OpenOptions::new().access_mode(FILE_READ_ATTRIBUTES.0).custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0).open(p).ok()?;
    let mut i = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(HANDLE(f.as_raw_handle()), &mut i) }.ok()?;
    Some((i.dwVolumeSerialNumber, (i.nFileIndexHigh as u64) << 32 | i.nFileIndexLow as u64))
}

// [CPI-03]
fn spins(p: &Path) -> bool {
    let Some(r) = root(p).map(|r| r.trim_start_matches("\\\\?\\").to_string()).filter(|r| r.as_bytes().get(1) == Some(&b':') && r.len() == 3) else {
        return false;
    };
    let Ok(f) = fs::OpenOptions::new().access_mode(0).open(format!("\\\\.\\{}", &r[..2])) else { return false };
    let ask = STORAGE_PROPERTY_QUERY { PropertyId: StorageDeviceSeekPenaltyProperty, QueryType: PropertyStandardQuery, ..Default::default() };
    let mut out = DEVICE_SEEK_PENALTY_DESCRIPTOR::default();
    let mut n = 0;
    let r = unsafe {
        DeviceIoControl(
            HANDLE(f.as_raw_handle()),
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some((&raw const ask).cast()),
            size_of_val(&ask) as u32,
            Some((&raw mut out).cast()),
            size_of_val(&out) as u32,
            Some(&mut n),
            None,
        )
    };
    r.is_ok() && out.IncursSeekPenalty
}

impl Disk for System {
    // [CPI-04]
    fn copy(&self, from: &Path, to: &Path, g: &Gauge) -> io::Result<()> {
        let size = fs::metadata(from)?.len();
        let mut t = Track { gauge: g, last: 0 };
        let r = unsafe { CopyFileExW(&wide(from), &wide(to), Some(step), Some((&raw mut t).cast()), None, COPY_FILE_FAIL_IF_EXISTS) };
        match r {
            Ok(()) => g.done.fetch_add(size.saturating_sub(t.last), Relaxed),
            Err(_) => g.done.fetch_sub(t.last, Relaxed),
        };
        r.map_err(code)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        unsafe { MoveFileExW(&wide(from), &wide(to), MOVE_FILE_FLAGS(0)) }.map_err(code)
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        let go = || unsafe { MoveFileExW(&wide(from), &wide(to), MOVEFILE_REPLACE_EXISTING) }.map_err(code);
        go().or_else(|e| {
            let old = fs::metadata(to)?.file_attributes();
            if old & FILE_ATTRIBUTE_READONLY.0 == 0 {
                return Err(e);
            }
            unsafe { SetFileAttributesW(&wide(to), FILE_FLAGS_AND_ATTRIBUTES(old & !FILE_ATTRIBUTE_READONLY.0)) }.map_err(code)?;
            go().inspect_err(|_| {
                let _ = unsafe { SetFileAttributesW(&wide(to), FILE_FLAGS_AND_ATTRIBUTES(old)) };
            })
        })
    }

    fn folder(&self, like: &Path, to: &Path) -> io::Result<()> {
        fs::create_dir(to)?;
        let keep = fs::metadata(like)?.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_READONLY).0;
        if keep != 0 {
            let _ = unsafe { SetFileAttributesW(&wide(to), FILE_FLAGS_AND_ATTRIBUTES(keep)) };
        }
        Ok(())
    }

    fn remove(&self, p: &Path) -> io::Result<()> {
        fs::remove_file(p).or_else(|e| {
            let a = fs::metadata(p)?.file_attributes();
            if a & FILE_ATTRIBUTE_READONLY.0 == 0 {
                return Err(e);
            }
            unsafe { SetFileAttributesW(&wide(p), FILE_FLAGS_AND_ATTRIBUTES(a & !FILE_ATTRIBUTE_READONLY.0)) }.map_err(code)?;
            fs::remove_file(p)
        })
    }

    fn same(&self, a: &Path, b: &Path) -> bool {
        matches!((identity(a), identity(b)), (Some(a), Some(b)) if a == b)
    }

    fn joined(&self, a: &Path, b: &Path) -> bool {
        matches!((a.parent().and_then(root), root(b)), (Some(a), Some(b)) if a == b)
    }

    fn room(&self, dir: &Path) -> u64 {
        let mut n = 0;
        match unsafe { GetDiskFreeSpaceExW(&wide(dir), Some(&mut n), None, None) } {
            Ok(()) => n,
            Err(_) => u64::MAX,
        }
    }

    fn lanes(&self, from: &Path, to: &Path) -> usize {
        if spins(from) || spins(to) { 1 } else { 8 }
    }
}

static ACTIVE: AtomicUsize = AtomicUsize::new(0);
static SLOTS: AtomicU32 = AtomicU32::new(0);
static GAUGES: Mutex<Vec<Weak<Gauge>>> = Mutex::new(Vec::new());

pub fn busy() -> bool {
    ACTIVE.load(Relaxed) > 0
}

// [CPI-05]
pub fn halt() {
    if let Ok(v) = GAUGES.lock() {
        v.iter().filter_map(Weak::upgrade).for_each(|g| g.stop.store(true, Relaxed));
    }
    let t = Instant::now();
    while busy() && t.elapsed() < Duration::from_secs(5) {
        thread::sleep(Duration::from_millis(20));
    }
}

enum Say {
    Ask(usize),
    Refused(String),
    Going,
    End { failed: Vec<(String, String)>, links: usize },
    Over,
}

enum Reply {
    Clash(Clash),
    Retry,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Press {
    Clash(Clash),
    Retry,
    Close,
    Stop,
    Pause,
}

const NEWS: u32 = WM_APP + 1;

struct Line {
    tx: Sender<Say>,
    thread: u32,
}

impl Line {
    fn say(&self, s: Say) {
        let _ = self.tx.send(s);
        let _ = unsafe { PostThreadMessageW(self.thread, NEWS, WPARAM(0), LPARAM(0)) };
    }
}

// [CPI-06]
fn denied(to: &Path) -> bool {
    let far = root(to).is_none_or(|r| r.contains("unc\\") || unsafe { GetDriveTypeW(&HSTRING::from(r.trim_start_matches("\\\\?\\"))) } == DRIVE_REMOTE);
    if far {
        return false;
    }
    static N: AtomicUsize = AtomicUsize::new(0);
    let p = to.join(format!(".shade-{}-{}", std::process::id(), N.fetch_add(1, Relaxed)));
    let r = fs::OpenOptions::new().write(true).create_new(true).custom_flags(FILE_FLAG_DELETE_ON_CLOSE.0).open(&p);
    r.is_err_and(|e| e.kind() == io::ErrorKind::PermissionDenied)
}

enum Load {
    Items(Vec<PathBuf>, PathBuf, bool),
    Back(Trip),
}

// [CPI-07]
fn labour(load: Load, name: &str, owner: isize, g: &Gauge, out: &Line, back: &Receiver<Reply>) -> bool {
    match load {
        Load::Items(items, to, moving) => {
            let mut t = Trip::default();
            forth(&items, &to, moving, (name, owner), g, out, back, &mut t);
            if !t.empty() {
                annuler::note(name.into(), if moving { Deed::Moved(t) } else { Deed::Made(t) });
            }
            true
        }
        Load::Back(t) => {
            let mut p = Plan::back(t, g);
            drive(&mut p, Clash::Both, 0, g, out, back, &mut Trip::default())
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn forth(items: &[PathBuf], to: &Path, moving: bool, (name, owner): (&str, isize), g: &Gauge, out: &Line, back: &Receiver<Reply>, log: &mut Trip) {
    let from: Vec<PathBuf> = items.iter().map(|p| PathBuf::from(long(p).to_os_string())).collect();
    let goal = PathBuf::from(long(to).to_os_string());
    if denied(&goal) {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let job = if moving { Job::Move(items.to_vec(), to.into()) } else { Job::Copy(items.to_vec(), to.into()) };
        ops::classic(HWND(owner as *mut _), &job);
        return annuler::note(name.into(), Deed::Fixed("Windows s’en est chargé avec vos droits d’administrateur."));
    }
    let mut p = match plan(&from, &goal, moving, &System, g) {
        Ok(p) => p,
        Err(e) => {
            let t = match e {
                Refusal::Stopped => return,
                Refusal::Inside(n) => format!("« {n} » ne peut pas être placé dans lui-même."),
                Refusal::Room { need, free } => format!("Il faut {} et il reste {} sur ce disque.", weight(need), weight(free)),
                Refusal::Unread(p, e) => format!("{} : {e}", place_name(&p.to_string_lossy())),
            };
            out.say(Say::Refused(t));
            let _ = back.recv();
            return;
        }
    };
    let links = p.links;
    let mut clash = Clash::Skip;
    if p.clashes() > 0 {
        out.say(Say::Ask(p.clashes()));
        match back.recv() {
            Ok(Reply::Clash(c)) => clash = c,
            _ => return,
        }
        out.say(Say::Going);
    }
    drive(&mut p, clash, links, g, out, back, log);
    log.dirs = std::mem::take(&mut p.dirs);
}

// [CPI-11]
fn drive(p: &mut Plan, clash: Clash, links: usize, g: &Gauge, out: &Line, back: &Receiver<Reply>, log: &mut Trip) -> bool {
    loop {
        let mut r = run(p, clash, &System, g);
        log.add(&mut r);
        if r.stopped || r.failed.is_empty() && links == 0 {
            return !r.stopped;
        }
        let failed = r.failed.iter().map(|(s, e)| (net::last(&s.from.to_string_lossy()).to_string(), e.clone())).collect();
        out.say(Say::End { failed, links });
        if !matches!(back.recv(), Ok(Reply::Retry)) {
            return r.failed.is_empty();
        }
        g.done.store(0, Relaxed);
        g.files.store(0, Relaxed);
        g.total.store(r.failed.iter().map(|f| f.0.size).sum(), Relaxed);
        g.count.store(r.failed.len() as u64, Relaxed);
        *p = std::mem::take(p).again(&r.failed);
        out.say(Say::Going);
    }
}

enum Phase {
    Work,
    Ask(usize),
    Refused(String),
    End(Vec<(String, String)>, usize),
}

struct Card {
    panel: Panel,
    brush: Brush,
    glass: shade_core::config::Glass,
    back: Option<Arc<Backdrop>>,
    monitor: Monitor,
    k: f32,
    ink: Color,
    accent: Color,
    title: String,
    place: String,
    phase: Phase,
    gauge: Arc<Gauge>,
    pace: Pace,
    born: Instant,
    hits: Vec<(Box2, Press)>,
    hot: Option<Press>,
    grab: Option<(POINT, [i32; 4])>,
}

thread_local! {
    static CARD: RefCell<Option<Card>> = const { RefCell::new(None) };
}

const CLASS: PCWSTR = w!("ShadeTransfert");
const WIDE: f32 = 430.0;

// [CPI-08]
pub fn start(owner: HWND, items: Vec<PathBuf>, to: PathBuf, moving: bool) {
    let owner = owner.0 as isize;
    ACTIVE.fetch_add(1, Relaxed);
    thread::spawn(move || {
        let title = format!("{} de {}", if moving { "Déplacement" } else { "Copie" }, annuler::what(&items));
        let place = place_name(&to.to_string_lossy());
        window(owner, Load::Items(items, to, moving), title, place);
        bus::tell(bus::FILES);
        ACTIVE.fetch_sub(1, Relaxed);
        host::ended();
    });
}

// [CPI-12]
pub fn back(owner: isize, name: String, t: Trip) -> bool {
    ACTIVE.fetch_add(1, Relaxed);
    let place = t.steps.first().and_then(|s| s.from.parent()).map(|p| place_name(&p.to_string_lossy())).unwrap_or_default();
    let ok = window(owner, Load::Back(t), format!("Annulation : {name}"), place);
    ACTIVE.fetch_sub(1, Relaxed);
    ok
}

fn window(owner: isize, load: Load, title: String, place: String) -> bool {
    let mut m = MSG::default();
    let _ = unsafe { PeekMessageW(&mut m, None, WM_USER, WM_USER, PM_NOREMOVE) };
    let gauge = Arc::new(Gauge::default());
    if let Ok(mut v) = GAUGES.lock() {
        v.retain(|g| g.strong_count() > 0);
        v.push(Arc::downgrade(&gauge));
    }
    let (tx, rx) = channel();
    let (answer, back) = channel();
    let (line, g) = (Line { tx, thread: unsafe { GetCurrentThreadId() } }, gauge.clone());
    let name = title.clone();
    let hand = thread::spawn(move || {
        let ok = labour(load, &name, owner, &g, &line, &back);
        line.say(Say::Over);
        ok
    });
    let card = Card::new(owner, title, place, gauge.clone());
    let slot = (0..8u32).find(|i| SLOTS.fetch_or(1 << i, Relaxed) & (1 << i) == 0);
    if let Some(mut c) = card {
        c.settle(slot.unwrap_or(0));
        let h = c.panel.hwnd;
        CARD.set(Some(c));
        unsafe { SetTimer(Some(h), 1, 60, None) };
    }
    let send = |r: Reply| {
        let _ = answer.send(r);
    };
    loop {
        if !unsafe { GetMessageW(&mut m, None, 0, 0) }.as_bool() {
            break;
        }
        let mut over = false;
        while let Ok(s) = rx.try_recv() {
            over |= matches!(s, Say::Over);
            let shown = with(|c| c.hear(s)).is_some();
            if !shown && !over {
                send(Reply::Close);
            }
        }
        if over {
            break;
        }
        if m.hwnd.is_invalid() && m.message == NEWS {
            continue;
        }
        let press = match m.message {
            WM_LBUTTONUP => with(|c| c.up((m.lParam.0 as i16 as f32, (m.lParam.0 >> 16) as i16 as f32))).flatten(),
            WM_KEYDOWN if m.wParam.0 as u16 == VK_ESCAPE.0 => with(|c| (!matches!(c.phase, Phase::Work)).then_some(Press::Close)).flatten(),
            _ => None,
        };
        match press {
            Some(Press::Clash(c)) => send(Reply::Clash(c)),
            Some(Press::Retry) => send(Reply::Retry),
            Some(Press::Close) => send(Reply::Close),
            Some(Press::Stop) => {
                gauge.stop.store(true, Relaxed);
            }
            Some(Press::Pause) => {
                gauge.pause.fetch_xor(true, Relaxed);
            }
            None => {}
        }
        unsafe {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    drop(answer);
    let ok = hand.join().unwrap_or(false);
    if let Some(c) = CARD.take() {
        let _ = unsafe { DestroyWindow(c.panel.hwnd) };
    }
    if let Some(i) = slot {
        SLOTS.fetch_and(!(1 << i), Relaxed);
    }
    ok
}

fn with<R>(f: impl FnOnce(&mut Card) -> R) -> Option<R> {
    CARD.with(|c| c.try_borrow_mut().ok().and_then(|mut c| c.as_mut().map(f)))
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = || (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    match m {
        WM_TIMER => {
            with(Card::tick);
        }
        WM_LBUTTONDOWN => {
            with(|c| c.down(at()));
        }
        WM_MOUSEMOVE => {
            with(|c| c.motion(at()));
        }
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
}

impl Card {
    fn new(owner: isize, title: String, place: String, gauge: Arc<Gauge>) -> Option<Self> {
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: GetModuleHandleW(None).ok()?.into(),
                lpszClassName: CLASS,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                ..Default::default()
            };
            RegisterClassW(&class);
        }
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(HWND(owner as *mut _), &mut r) };
        let all = screen::monitors();
        let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        let monitor = all.iter().find(|m| r.right > r.left && m.contains(x, y)).or(all.iter().find(|m| m.primary)).or(all.first())?.clone();
        let glass = look::config().verre;
        let back = glass.actif.then(|| screen::shared(&monitor, &all, glass.flou)).flatten().map(|b| b.0);
        Some(Self {
            panel: Panel::new(CLASS, "Transfert SHADE", WS_EX_NOACTIVATE).ok()?,
            brush: police::brush()?,
            ink: if text_is_dark(&glass, back.as_deref()) { Color::INK } else { Color::WHITE },
            accent: Color::hex(&glass.accent).unwrap_or(Color::WHITE),
            k: monitor.dpi,
            glass,
            back,
            monitor,
            title,
            place,
            phase: Phase::Work,
            gauge,
            pace: Pace::default(),
            born: Instant::now(),
            hits: Vec::new(),
            hot: None,
            grab: None,
        })
    }

    fn settle(&mut self, slot: u32) {
        let (m, k) = (self.monitor.work, self.k);
        let (w, h, e) = ((WIDE * k) as i32, (136.0 * k) as i32, (16.0 * k) as i32);
        let y = m.bottom - e - (h + e / 2) * (slot as i32 + 1);
        self.panel.at = [m.right - w - e, y.max(m.top + e), w, h];
    }

    // [CPI-09]
    fn hear(&mut self, s: Say) {
        self.phase = match s {
            Say::Ask(n) => Phase::Ask(n),
            Say::Refused(t) => Phase::Refused(t),
            Say::End { failed, links } => Phase::End(failed, links),
            Say::Going => Phase::Work,
            Say::Over => return,
        };
        self.pace = Pace::default();
        self.draw();
        self.panel.show(true);
    }

    fn tick(&mut self) {
        if self.born.elapsed().as_millis() < 400 && !self.panel.visible() {
            return;
        }
        if matches!(self.phase, Phase::Work) {
            if !self.gauge.pause.load(Relaxed) {
                self.pace.feed(self.born.elapsed().as_secs_f32(), self.gauge.done.load(Relaxed));
            }
            self.draw();
            self.panel.show(true);
        }
    }

    fn down(&mut self, p: (f32, f32)) {
        if !self.hits.iter().any(|h| h.0.has(p.0, p.1)) {
            self.grab = Some((cursor(), self.panel.at));
            unsafe { windows::Win32::UI::Input::KeyboardAndMouse::SetCapture(self.panel.hwnd) };
        }
    }

    fn up(&mut self, p: (f32, f32)) -> Option<Press> {
        if self.grab.take().is_some() {
            let _ = unsafe { ReleaseCapture() };
            return None;
        }
        self.hits.iter().find(|h| h.0.has(p.0, p.1)).map(|h| h.1)
    }

    fn motion(&mut self, p: (f32, f32)) {
        if let Some((from, at)) = self.grab {
            let c = cursor();
            self.panel.at = [at[0] + c.x - from.x, at[1] + c.y - from.y, at[2], at[3]];
            return self.draw();
        }
        let hot = self.hits.iter().find(|h| h.0.has(p.0, p.1)).map(|h| h.1);
        if hot != self.hot {
            self.hot = hot;
            self.draw();
        }
    }

    // [CPI-10]
    fn draw(&mut self) {
        let k = self.k;
        let [x, y, w, h] = self.panel.at;
        let need = match &self.phase {
            Phase::Work | Phase::Ask(_) | Phase::Refused(_) => 136.0,
            Phase::End(v, _) => 136.0 + 20.0 * v.len().min(4).saturating_sub(1) as f32,
        };
        let need = (need * k) as i32;
        let at = [x, y + h - need, w, need];
        let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: 0 };
        self.panel.begin(at, (self.glass.arrondi * k).min(28.0 * k), &skin);
        let (ink, accent, hot) = (self.ink, self.accent, self.hot);
        let (f, b) = (&mut self.panel.frame, &mut self.brush);
        let (wide, tall) = (w as f32, need as f32);
        f.fill(Box2::new(0.0, 0.0, wide, tall), Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 0.22 });
        self.hits.clear();
        let (left, room) = (20.0 * k, wide - 40.0 * k);
        let mut put = |b: &mut Brush, y: f32, s: f32, t: &str, a: Align, bold: bool, c: Color, room: f32| {
            let t = b.elide(t, s * k, bold, room);
            f.text(b, if a == Align::Right { wide - left } else { left }, y * k, s * k, &t, a, bold, c);
        };
        let mut buttons: Vec<(&str, Press, bool)> = Vec::new();
        let g = &self.gauge;
        let mut bar = None;
        match &self.phase {
            Phase::Work => {
                put(b, 30.0, 14.0, &self.title, Align::Left, true, ink, room);
                let (done, total) = (g.done.load(Relaxed), g.total.load(Relaxed));
                let (files, all) = (g.files.load(Relaxed), g.count.load(Relaxed));
                let part = if total > 0 { done as f32 / total as f32 } else { files as f32 / all.max(1) as f32 };
                let name = g.name.lock().map(|n| n.clone()).unwrap_or_default();
                let to = format!("Vers {}{}{name}", self.place, if name.is_empty() { "" } else { "  ·  " });
                put(b, 51.0, 12.5, if all == 0 { "Préparation…" } else { &to }, Align::Left, false, ink.alpha(0.65), room);
                if all > 0 {
                    bar = Some(part.clamp(0.0, 1.0));
                    let paused = g.pause.load(Relaxed);
                    let mut t = if total > 0 { format!("{} sur {}", weight(done.min(total)), weight(total)) } else { String::new() };
                    if paused {
                        t += "  ·  en pause";
                    } else if self.pace.speed > 1.0 {
                        t += &format!("  ·  {}/s", weight(self.pace.speed as u64));
                        if let Some(l) = self.pace.left(total.saturating_sub(done)) {
                            t += &format!("  ·  {l}");
                        }
                    }
                    put(b, 94.0, 12.5, &t, Align::Left, false, ink.alpha(0.8), room - 70.0 * k);
                    put(b, 94.0, 12.5, &format!("{files} / {all}"), Align::Right, false, ink.alpha(0.55), room);
                    buttons.push((if paused { "Reprendre" } else { "Pause" }, Press::Pause, false));
                }
                buttons.push(("Arrêter", Press::Stop, false));
            }
            Phase::Ask(n) => {
                let t = if *n == 1 { "Un fichier existe déjà".into() } else { format!("{} existent déjà", count(*n, "fichier", "fichiers")) };
                put(b, 30.0, 14.0, &t, Align::Left, true, ink, room);
                put(b, 53.0, 12.5, &format!("Dans « {} ». Que faut-il faire ?", self.place), Align::Left, false, ink.alpha(0.7), room);
                buttons.extend([
                    ("Remplacer", Press::Clash(Clash::Replace), false),
                    ("Garder les deux", Press::Clash(Clash::Both), true),
                    ("Ignorer", Press::Clash(Clash::Skip), false),
                    ("Annuler", Press::Close, false),
                ]);
            }
            Phase::Refused(t) => {
                put(b, 30.0, 14.0, &self.title, Align::Left, true, ink, room);
                let (one, two) = b.wrap(t, 12.5 * k, room);
                put(b, 53.0, 12.5, &one, Align::Left, false, ink.alpha(0.8), room);
                put(b, 70.0, 12.5, &two, Align::Left, false, ink.alpha(0.8), room);
                buttons.push(("Fermer", Press::Close, true));
            }
            Phase::End(v, links) => {
                let t = match v.len() {
                    0 => format!("{} non copiés", count(*links, "raccourci de dossier (lien)", "liens")),
                    1 => "Un fichier n’a pas pu être transféré".into(),
                    n => format!("{} n’ont pas pu être transférés", count(n, "fichier", "fichiers")),
                };
                put(b, 30.0, 14.0, &t, Align::Left, true, ink, room);
                if v.is_empty() {
                    put(b, 53.0, 12.5, "Les originaux sont toujours à leur place.", Align::Left, false, ink.alpha(0.7), room);
                }
                for (i, (n, e)) in v.iter().take(4).enumerate() {
                    let t = if i == 3 && v.len() > 4 { format!("et {} autres…", v.len() - 3) } else { format!("{n} : {e}") };
                    put(b, 53.0 + 20.0 * i as f32, 12.5, &t, Align::Left, false, ink.alpha(0.7), room);
                }
                if !v.is_empty() {
                    buttons.push(("Réessayer", Press::Retry, true));
                }
                buttons.push(("Fermer", Press::Close, v.is_empty()));
            }
        }
        if let Some(p) = bar {
            let r = Box2::new(left, 64.0 * k, room, 7.0 * k);
            f.round(b, r, 3.5 * k, ink.alpha(0.16));
            f.round(b, Box2::new(r.x, r.y, (r.w * p).max(r.h), r.h), 3.5 * k, accent);
        }
        let mut x = wide - left;
        for (t, p, main) in buttons.into_iter().rev() {
            let bw = b.width(t, 12.5 * k, main) + 26.0 * k;
            x -= bw;
            let r = Box2::new(x, tall - 36.0 * k, bw, 26.0 * k);
            let over = hot == Some(p);
            f.round(b, r, 9.0 * k, if main { accent.alpha(if over { 0.8 } else { 0.6 }) } else { ink.alpha(if over { 0.2 } else { 0.1 }) });
            f.text(b, r.x + bw / 2.0, r.y + 17.5 * k, 12.5 * k, t, Align::Center, main, ink);
            self.hits.push((r, p));
            x -= 7.0 * k;
        }
        if matches!(self.phase, Phase::Work) {
            let d = if self.title.starts_with('C') { icons::COPY } else { icons::EXTERNAL };
            f.icon(b, d, left, tall - 31.0 * k, 16.0 * k, accent, false);
        }
        self.panel.present();
    }
}

#[cfg(test)]
mod tests {
    use shade_core::transfer::BIG;

    use super::*;

    fn scene(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("shade-copie-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for p in ["a/été/sous", "b"] {
            fs::create_dir_all(d.join(p)).unwrap();
        }
        fs::write(d.join("a/été/sous/1.txt"), "un").unwrap();
        fs::write(d.join("a/note.txt"), "note").unwrap();
        d
    }

    fn go(d: &Path, v: &[&str], mv: bool, c: Clash) -> shade_core::transfer::Report {
        let l = |p: PathBuf| PathBuf::from(long(&p).to_os_string());
        let v: Vec<PathBuf> = v.iter().map(|p| l(d.join(p))).collect();
        let g = Gauge::default();
        let mut p = plan(&v, &l(d.join("b")), mv, &System, &g).unwrap();
        run(&mut p, c, &System, &g)
    }

    fn lock(p: &Path, on: bool) {
        let a = if on { FILE_ATTRIBUTE_READONLY } else { FILE_ATTRIBUTE_NORMAL };
        unsafe { SetFileAttributesW(&wide(p), a) }.unwrap();
    }

    #[test]
    fn copie_et_flux_secondaire() {
        let d = scene("copie");
        fs::write(d.join("a/note.txt:Zone.Identifier"), "zone").unwrap();
        let r = go(&d, &["a/été", "a/note.txt"], false, Clash::Skip);
        assert!(r.failed.is_empty(), "{:?}", r.failed);
        assert_eq!(fs::read_to_string(d.join("b/été/sous/1.txt")).unwrap(), "un");
        assert_eq!(fs::read_to_string(d.join("b/note.txt:Zone.Identifier")).unwrap(), "zone");
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn copie_sur_place_dans_un_partage() {
        let d = scene("partage");
        let far = d.to_string_lossy().replacen("C:\\", "\\\\localhost\\C$\\", 1);
        let far = long_dir(Path::new(&far)).join("a");
        if !far.is_dir() {
            return;
        }
        for base in [far.clone(), PathBuf::from(format!("{}\\", far.display()))] {
            let g = Gauge::default();
            let mut p = plan(&[far.join("note.txt")], &base, false, &System, &g).unwrap();
            assert_eq!(p.clashes(), 0);
            assert!(run(&mut p, Clash::Skip, &System, &g).failed.is_empty());
        }
        assert!(d.join("a\\note - Copie (2).txt").exists());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn jamais_windows_sur_le_reseau() {
        assert!(!denied(Path::new("\\\\?\\UNC\\localhost\\C$\\Windows")));
        assert!(!denied(&long_dir(&std::env::temp_dir())));
    }

    fn long_dir(p: &Path) -> PathBuf {
        PathBuf::from(long(p).to_os_string())
    }

    #[test]
    fn remplace_un_fichier_protege() {
        let d = scene("protege");
        fs::write(d.join("b/note.txt"), "ancien").unwrap();
        lock(&d.join("b/note.txt"), true);
        assert!(go(&d, &["a/note.txt"], false, Clash::Replace).failed.is_empty());
        assert_eq!(fs::read_to_string(d.join("b/note.txt")).unwrap(), "note");
        assert_eq!(fs::read_dir(d.join("b")).unwrap().count(), 1);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn fichier_ouvert_ailleurs() {
        let d = scene("ouvert");
        let f = fs::OpenOptions::new().read(true).share_mode(0).open(d.join("a/note.txt")).unwrap();
        let r = go(&d, &["a/note.txt", "a/été"], false, Clash::Skip);
        assert_eq!((r.failed.len(), r.done), (1, 1));
        assert!(r.failed[0].1.contains("autre programme"), "{}", r.failed[0].1);
        drop(f);
        assert!(!d.join("b/note.txt").exists());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn deplacement_sur_le_meme_disque() {
        let d = scene("deplace");
        assert!(System.joined(&d.join("a/note.txt"), &d.join("b")) && !System.joined(Path::new("C:\\a\\b"), Path::new("\\\\x\\y\\z")));
        assert!(go(&d, &["a/été"], true, Clash::Skip).failed.is_empty());
        assert!(d.join("b/été/sous/1.txt").exists() && !d.join("a/été").exists());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn gros_fichier_arrete_en_route() {
        let d = scene("gros");
        fs::File::create(d.join("a/gros.bin")).unwrap().set_len(BIG * 40).unwrap();
        let g = Arc::new(Gauge::default());
        let mut p = plan(&[d.join("a/gros.bin")], &d.join("b"), false, &System, &g).unwrap();
        let s = g.clone();
        let t = thread::spawn(move || {
            while s.done.load(Relaxed) == 0 {
                thread::yield_now();
            }
            s.stop.store(true, Relaxed);
        });
        let r = run(&mut p, Clash::Skip, &System, &g);
        t.join().unwrap();
        assert!(r.stopped && (r.done == 1 || !d.join("b/gros.bin").exists()));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    #[ignore = "mesure"]
    fn mesure() {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let d = scene("mesure");
        for i in 0..5000 {
            let p = d.join(format!("a\\petits\\{}", i % 50));
            fs::create_dir_all(&p).unwrap();
            fs::write(p.join(format!("{i}.bin")), vec![i as u8; 4000 + i * 3]).unwrap();
        }
        fs::create_dir(d.join("a\\gros")).unwrap();
        fs::write(d.join("a\\gros\\film.bin"), (0..1usize << 30).map(|i| ((i * 7) >> 3) as u8).collect::<Vec<_>>()).unwrap();
        for what in ["petits", "gros"] {
            for tour in 0..2 {
                let from = d.join("a").join(what);
                for shade in [tour == 0, tour != 0] {
                    let to = d.join(format!("b\\{what}-{tour}-{shade}"));
                    fs::create_dir(&to).unwrap();
                    let t = Instant::now();
                    if shade {
                        let g = Gauge::default();
                        let mut p = plan(std::slice::from_ref(&from), &to, false, &System, &g).unwrap();
                        assert!(run(&mut p, Clash::Skip, &System, &g).failed.is_empty());
                    } else {
                        ops::classic(HWND::default(), &Job::Copy(vec![from.clone()], to));
                    }
                    println!("MESURE {what} {} {} ms", if shade { "SHADE" } else { "Windows" }, t.elapsed().as_millis());
                }
            }
        }
        fs::remove_dir_all(d).unwrap();
    }
}
