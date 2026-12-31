use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::c_void;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use shade_core::modules::busiest;
use shade_core::tasks::{Proc, engine};
use shade_win::sys::{reg_text, wide};
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS};
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE, HWND, LPARAM, UNICODE_STRING};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, QueryDosDeviceW, VerQueryValueW};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::*;
use windows::Win32::System::Performance::*;
use windows::Win32::System::ProcessStatus::{K32GetPerformanceInfo, PERFORMANCE_INFORMATION};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId};
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR, w};

use super::services;
use crate::dock::tasks::shown;

pub const KEEP: usize = 61;
const CPU: &str = "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0";

#[derive(Debug, Clone, Default)]
pub struct Disk {
    pub index: u32,
    pub letters: String,
    pub model: String,
    pub serial: String,
    pub bus: &'static str,
    pub size: u64,
    pub removable: bool,
    pub temp: Option<i16>,
    pub active: f32,
    pub read: f64,
    pub write: f64,
    pub wait: f64,
    pub known: bool,
}

impl Disk {
    pub fn silent(&self) -> bool {
        !self.known || self.size == 0 && !self.removable
    }
}

#[derive(Debug, Clone, Default)]
pub struct Net {
    pub name: String,
    pub about: String,
    pub speed: u64,
    pub rx: f64,
    pub tx: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Card {
    pub name: String,
    pub luid: String,
    pub total: u64,
    pub used: u64,
    pub load: f32,
    pub parts: Vec<(String, f32)>,
}

#[derive(Debug, Clone, Default)]
pub struct Mem {
    pub total: u64,
    pub free: u64,
    pub cached: u64,
    pub commit: u64,
    pub limit: u64,
    pub paged: u64,
    pub nonpaged: u64,
}

impl Mem {
    pub fn part(&self) -> f32 {
        if self.total == 0 { 0.0 } else { (1.0 - self.free as f64 / self.total as f64) as f32 * 100.0 }
    }
}

// [MES-01]
#[derive(Debug, Clone, Default)]
pub struct State {
    pub procs: Vec<Proc>,
    pub cpu: f32,
    pub cores: Vec<f32>,
    pub base: u32,
    pub mhz: f32,
    pub cpu_name: String,
    pub mem: Mem,
    pub disks: Vec<Disk>,
    pub nets: Vec<Net>,
    pub cards: Vec<Card>,
    pub threads: u32,
    pub handles: u32,
    pub uptime: u64,
}

impl State {
    pub fn disk(&self) -> (f32, f64, f64) {
        self.disks.iter().fold((0.0, 0.0, 0.0), |a, d| (d.active.max(a.0), a.1 + d.read, a.2 + d.write))
    }

    pub fn net(&self) -> (f64, f64) {
        self.nets.iter().fold((0.0, 0.0), |a, n| (a.0 + n.rx, a.1 + n.tx))
    }

    pub fn gpu(&self) -> f32 {
        self.cards.iter().map(|c| c.load).fold(0.0, f32::max)
    }
}

pub type Series = HashMap<String, VecDeque<[f32; 2]>>;

pub fn push(s: &mut Series, key: &str, v: [f32; 2]) {
    let q = s.entry(key.to_string()).or_insert_with(|| VecDeque::with_capacity(KEEP));
    if q.len() >= KEEP {
        q.pop_front();
    }
    q.push_back(v);
}

#[repr(C)]
struct Raw {
    next: u32,
    threads: u32,
    private: i64,
    faults: u32,
    peak_threads: u32,
    cycles: u64,
    start: i64,
    user: i64,
    kernel: i64,
    name: UNICODE_STRING,
    priority: i32,
    pid: usize,
    parent: usize,
    handles: u32,
    session: u32,
    more: [usize; 12],
    ops: [i64; 3],
    bytes: [i64; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Core {
    idle: i64,
    kernel: i64,
    user: i64,
    dpc: i64,
    interrupt: i64,
    count: u32,
}

// [MES-02]
fn ask(class: i32, buf: &mut Vec<u64>) -> Option<usize> {
    for _ in 0..8 {
        let mut n = 0u32;
        let r = unsafe { NtQuerySystemInformation(SYSTEM_INFORMATION_CLASS(class), buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut n) };
        if r.is_ok() {
            return Some(n as usize);
        }
        if r.0 as u32 != 0xC000_0004 {
            return None;
        }
        buf.resize((n as usize / 8 + 8192).max(buf.len() * 2), 0);
    }
    None
}

#[derive(Clone, Copy, Default)]
struct Past {
    busy: i64,
    read: i64,
    write: i64,
}

type About = (String, String, String);

pub struct Sampler {
    buf: Vec<u64>,
    past: HashMap<(u32, i64), Past>,
    paths: HashMap<(u32, i64), String>,
    abouts: Arc<Mutex<HashMap<String, About>>>,
    asks: Sender<String>,
    asked: HashSet<String>,
    cores: Vec<Core>,
    at: Option<Instant>,
    nets: HashMap<u64, (u64, u64)>,
    gpu: Option<Counters>,
    speed: Option<Counters>,
    cards: Vec<Card>,
    disks: Arc<Mutex<Vec<Disk>>>,
    alive: Arc<AtomicBool>,
    names: HashMap<u32, String>,
    base: u32,
    cpu_name: String,
    turn: u64,
}

impl Drop for Sampler {
    fn drop(&mut self) {
        self.alive.store(false, Ordering::Relaxed);
    }
}

// [MES-03]
struct Counters {
    query: PDH_HQUERY,
    list: Vec<PDH_HCOUNTER>,
}

unsafe impl Send for Counters {}

impl Counters {
    fn open(paths: &[PCWSTR]) -> Option<Self> {
        let mut c = Self { query: PDH_HQUERY::default(), list: Vec::new() };
        unsafe {
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut c.query) != 0 {
                return None;
            }
            for p in paths {
                let mut h = PDH_HCOUNTER::default();
                if PdhAddEnglishCounterW(c.query, *p, 0, &mut h) != 0 {
                    return None;
                }
                c.list.push(h);
            }
            PdhCollectQueryData(c.query);
        }
        Some(c)
    }

    fn collect(&self) -> bool {
        unsafe { PdhCollectQueryData(self.query) == 0 }
    }

    fn read(&self, i: usize) -> Vec<(String, f64)> {
        let Some(h) = self.list.get(i).copied() else { return Vec::new() };
        unsafe {
            let (mut size, mut n) = (0, 0);
            if PdhGetFormattedCounterArrayW(h, PDH_FMT_DOUBLE, &mut size, &mut n, None) != PDH_MORE_DATA || size > 16_000_000 {
                return Vec::new();
            }
            let item = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut buf = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); size as usize / item + 1];
            size = (buf.len() * item) as u32;
            if PdhGetFormattedCounterArrayW(h, PDH_FMT_DOUBLE, &mut size, &mut n, Some(buf.as_mut_ptr())) != 0 {
                return Vec::new();
            }
            let good = buf.iter().take(n as usize).filter(|v| v.FmtValue.CStatus <= 1);
            good.map(|v| (v.szName.to_string().unwrap_or_default(), v.FmtValue.Anonymous.doubleValue)).collect()
        }
    }
}

impl Drop for Counters {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query) };
    }
}

fn graphics() -> Option<Counters> {
    Counters::open(&[w!("\\GPU Engine(*)\\Utilization Percentage"), w!("\\GPU Adapter Memory(*)\\Dedicated Usage")])
}

// [MES-04]
fn cards() -> Vec<Card> {
    let mut v: Vec<Card> = Vec::new();
    let Ok(f) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else { return v };
    for i in 0..16 {
        let Ok(a) = (unsafe { f.EnumAdapters1(i) }) else { break };
        let Ok(d) = (unsafe { a.GetDesc1() }) else { continue };
        let luid = format!("luid_0x{:08x}_0x{:08x}", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart);
        if d.Flags & 2 == 0 && (d.VendorId, d.DeviceId) != (0x1414, 0x8C) && !v.iter().any(|c| c.luid == luid) {
            v.push(Card { name: wide(&d.Description), luid, total: d.DedicatedVideoMemory as u64, ..Default::default() });
        }
    }
    v
}

// [MES-05]
fn about(path: &str) -> About {
    unsafe {
        let p = HSTRING::from(path);
        let n = GetFileVersionInfoSizeW(&p, None);
        let mut b = vec![0u8; n as usize];
        if n == 0 || GetFileVersionInfoW(&p, None, n, b.as_mut_ptr().cast()).is_err() {
            return About::default();
        }
        let look = |k: &str| {
            let (mut at, mut len) = (std::ptr::null_mut::<c_void>(), 0u32);
            (VerQueryValueW(b.as_ptr().cast(), &HSTRING::from(k), &mut at, &mut len).as_bool() && !at.is_null() && len > 0).then_some((at, len))
        };
        let Some((t, n)) = look("\\VarFileInfo\\Translation") else { return About::default() };
        if n < 4 {
            return About::default();
        }
        let (l, c) = (t.cast::<u16>().read_unaligned(), t.cast::<u16>().add(1).read_unaligned());
        let text = |k: &str| {
            let v = look(&format!("\\StringFileInfo\\{l:04x}{c:04x}\\{k}"));
            v.map(|(p, n)| wide(std::slice::from_raw_parts(p.cast::<u16>(), n as usize))).unwrap_or_default()
        };
        (text("FileDescription"), text("CompanyName"), text("ProductVersion"))
    }
}

fn path_of(pid: u32) -> String {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let (mut b, mut n) = ([0u16; 1024], 1024);
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(p);
        if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() }
    }
}

fn windowed() -> HashSet<u32> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        if shown(h) {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
            unsafe { &mut *(out.0 as *mut HashSet<u32>) }.insert(pid);
        }
        true.into()
    }
    let mut v = HashSet::new();
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut v as isize)) };
    v
}

fn tag<'a>(n: &'a str, k: &str) -> Option<&'a str> {
    let r = &n[n.find(k)? + k.len()..];
    Some(r.split('_').next().unwrap_or(r))
}

// [MES-12]
fn parts<'a>(v: impl Iterator<Item = &'a (String, f64)>) -> Vec<(String, f32)> {
    let mut all: HashMap<String, Vec<(String, f64)>> = HashMap::new();
    for x in v {
        all.entry(engine(tag(&x.0, "engtype_").unwrap_or_default())).or_default().push(x.clone());
    }
    let mut v: Vec<(String, f32)> = all.into_iter().map(|(n, x)| (n, busiest(x))).filter(|p| !p.0.is_empty()).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v
}

impl Sampler {
    // [MES-06]
    pub fn new() -> Self {
        let (asks, rx) = channel::<String>();
        let abouts: Arc<Mutex<HashMap<String, About>>> = Arc::default();
        let known = abouts.clone();
        thread::spawn(move || {
            while let Ok(p) = rx.recv() {
                let a = about(&p);
                if let Ok(mut k) = known.lock() {
                    k.insert(p, a);
                }
            }
        });
        let (disks, alive) = (Arc::default(), Arc::new(AtomicBool::new(true)));
        watch_disks(&disks, &alive);
        let mut base = 0u32;
        let mut len = 4u32;
        let _ =
            unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, &HSTRING::from(CPU), w!("~MHz"), RRF_RT_REG_DWORD, None, Some((&raw mut base).cast()), Some(&mut len)) };
        Self {
            buf: vec![0; 65_536],
            past: HashMap::new(),
            paths: HashMap::new(),
            abouts,
            asks,
            asked: HashSet::new(),
            cores: Vec::new(),
            at: None,
            nets: HashMap::new(),
            gpu: graphics(),
            speed: Counters::open(&[w!("\\Processor Information(_Total)\\% Processor Performance")]),
            cards: cards(),
            disks,
            alive,
            names: HashMap::new(),
            base,
            cpu_name: reg_text(HKEY_LOCAL_MACHINE, CPU, "ProcessorNameString").unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" "),
            turn: 0,
        }
    }

    // [MES-07]
    pub fn take(&mut self) -> State {
        let dt = self.at.map_or(0.0, |t| t.elapsed().as_secs_f64());
        self.at = Some(Instant::now());
        self.turn += 1;
        if self.turn % 15 == 1 {
            self.names = services::by_process();
            if self.turn > 1 {
                self.gpu = graphics();
            }
        }
        let mut s = State { base: self.base, cpu_name: self.cpu_name.clone(), uptime: unsafe { GetTickCount64() } / 1000, ..Default::default() };
        self.processor(&mut s);
        memory(&mut s);
        self.network(&mut s, dt);
        let load = self.graphics(&mut s);
        s.disks = self.disks.lock().map(|d| d.clone()).unwrap_or_default();
        self.processes(&mut s, dt, &load);
        s
    }

    fn processor(&mut self, s: &mut State) {
        let mut b = vec![0u64; size_of::<Core>() / 8 * 256];
        let Some(n) = ask(8, &mut b) else { return };
        let all = unsafe { std::slice::from_raw_parts(b.as_ptr().cast::<Core>(), n / size_of::<Core>()) }.to_vec();
        let (mut idle, mut total) = (0, 0);
        for (c, p) in all.iter().zip(&self.cores) {
            let (i, t) = (c.idle - p.idle, c.kernel + c.user - p.kernel - p.user);
            (idle, total) = (idle + i, total + t);
            s.cores.push(if t > 0 { ((1.0 - i as f64 / t as f64) * 100.0).clamp(0.0, 100.0) as f32 } else { 0.0 });
        }
        s.cpu = if total > 0 { ((1.0 - idle as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32 } else { 0.0 };
        self.cores = all;
        let part = self.speed.as_ref().filter(|c| c.collect()).and_then(|c| c.read(0).first().map(|v| v.1)).filter(|v| *v > 0.0).unwrap_or(100.0);
        s.mhz = (self.base as f64 * part / 100.0) as f32;
    }

    fn network(&mut self, s: &mut State, dt: f64) {
        let mut t: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if unsafe { GetIfTable2(&mut t) } != ERROR_SUCCESS || t.is_null() {
            return;
        }
        let rows = unsafe { std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize) };
        let mut now = HashMap::new();
        for r in rows.iter().filter(|r| r.OperStatus == IfOperStatusUp && matches!(r.Type, 6 | 71) && r.InterfaceAndOperStatusFlags._bitfield & 1 != 0) {
            let id = unsafe { r.InterfaceLuid.Value };
            let old = self.nets.get(&id).copied().unwrap_or((r.InOctets, r.OutOctets));
            let per = |a: u64, b: u64| if dt > 0.0 { a.saturating_sub(b) as f64 / dt } else { 0.0 };
            now.insert(id, (r.InOctets, r.OutOctets));
            s.nets.push(Net {
                name: wide(&r.Alias),
                about: wide(&r.Description),
                speed: r.ReceiveLinkSpeed,
                rx: per(r.InOctets, old.0),
                tx: per(r.OutOctets, old.1),
            });
        }
        self.nets = now;
        unsafe { FreeMibTable(t.cast()) };
    }

    // [MES-08]
    fn graphics(&mut self, s: &mut State) -> HashMap<u32, f32> {
        let mut load: HashMap<u32, HashMap<String, f64>> = HashMap::new();
        s.cards = self.cards.clone();
        if let Some(c) = self.gpu.as_ref().filter(|c| c.collect()) {
            let v = c.read(0);
            for (n, x) in v.iter().filter(|x| x.1 > 0.0) {
                if let Some(pid) = tag(n, "pid_").and_then(|p| p.parse().ok()) {
                    *load.entry(pid).or_default().entry(tag(n, "engtype_").unwrap_or_default().to_string()).or_default() += x;
                }
            }
            let used = c.read(1);
            for card in &mut s.cards {
                let mine = |n: &str| n.to_lowercase().contains(&card.luid);
                card.load = busiest(v.iter().filter(|x| mine(&x.0)).cloned());
                card.parts = parts(v.iter().filter(|x| mine(&x.0)));
                card.used = used.iter().filter(|x| mine(&x.0)).map(|x| x.1 as u64).sum();
            }
        }
        load.into_iter().map(|(p, m)| (p, m.into_values().fold(0.0, f64::max).min(100.0) as f32)).collect()
    }

    // [MES-09]
    fn processes(&mut self, s: &mut State, dt: f64, gpu: &HashMap<u32, f32>) {
        let mut buf = std::mem::take(&mut self.buf);
        let got = ask(5, &mut buf);
        let shown = windowed();
        let cpus = self.cores.len().max(1) as f64;
        let mut past = HashMap::with_capacity(self.past.len());
        let mut at = 0usize;
        let end = got.unwrap_or(0).min(buf.len() * 8);
        while at + size_of::<Raw>() <= end {
            let r = unsafe { &*buf.as_ptr().cast::<u8>().add(at).cast::<Raw>() };
            let pid = r.pid as u32;
            if pid != 0 {
                let id = (pid, r.start);
                let now = Past { busy: r.user + r.kernel, read: r.bytes[0], write: r.bytes[1] };
                let old = self.past.get(&id).copied().unwrap_or(now);
                let per = |a: i64, b: i64| if dt > 0.0 { (a - b).max(0) as f64 / dt } else { 0.0 };
                past.insert(id, now);
                let file = if r.name.Buffer.is_null() {
                    String::new()
                } else {
                    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(r.name.Buffer.0, r.name.Length as usize / 2) })
                };
                let path = self.paths.entry(id).or_insert_with(|| path_of(pid)).clone();
                if !path.is_empty() && self.asked.insert(path.clone()) {
                    let _ = self.asks.send(path.clone());
                }
                s.threads += r.threads;
                s.handles += r.handles;
                s.procs.push(Proc {
                    pid,
                    start: r.start,
                    title: if pid == 4 { "Système".into() } else { String::new() },
                    note: self.names.get(&pid).cloned().unwrap_or_default(),
                    file,
                    path,
                    threads: r.threads,
                    handles: r.handles,
                    memory: r.private.max(0) as u64,
                    cpu: (per(now.busy, old.busy) / 100_000.0 / cpus).min(100.0) as f32,
                    read: per(now.read, old.read),
                    write: per(now.write, old.write),
                    gpu: gpu.get(&pid).copied().unwrap_or(0.0),
                    window: shown.contains(&pid),
                    session: r.session,
                    ..Default::default()
                });
            }
            if r.next == 0 {
                break;
            }
            at += r.next as usize;
        }
        self.buf = buf;
        if got.is_none() {
            return;
        }
        self.paths.retain(|k, _| past.contains_key(k));
        self.past = past;
        if let Ok(k) = self.abouts.lock() {
            for p in &mut s.procs {
                if let Some((t, m, v)) = k.get(&p.path) {
                    p.title.clone_from(t);
                    p.maker.clone_from(m);
                    p.version.clone_from(v);
                }
            }
        }
    }
}

fn memory(s: &mut State) {
    let mut p = PERFORMANCE_INFORMATION { cb: size_of::<PERFORMANCE_INFORMATION>() as u32, ..Default::default() };
    if unsafe { K32GetPerformanceInfo(&mut p, p.cb) }.as_bool() {
        let b = |n: usize| n as u64 * p.PageSize as u64;
        s.mem = Mem {
            total: b(p.PhysicalTotal),
            free: b(p.PhysicalAvailable),
            cached: b(p.SystemCache),
            commit: b(p.CommitTotal),
            limit: b(p.CommitLimit),
            paged: b(p.KernelPaged),
            nonpaged: b(p.KernelNonpaged),
        };
    }
}

fn present() -> Vec<u32> {
    let mut b = vec![0u16; 65_536];
    let n = unsafe { QueryDosDeviceW(PCWSTR::null(), Some(&mut b)) } as usize;
    let mut v: Vec<u32> =
        b[..n.min(b.len())].split(|c| *c == 0).filter_map(|w| String::from_utf16_lossy(w).strip_prefix("PhysicalDrive").and_then(|i| i.parse().ok())).collect();
    v.sort_unstable();
    v
}

fn control<T: Default>(f: &std::fs::File, code: u32, ask: Option<STORAGE_PROPERTY_QUERY>, room: usize) -> Option<(T, Vec<u64>)> {
    let mut b = vec![0u64; room.max(size_of::<T>()) / 8 + 2];
    let mut n = 0;
    let q = ask.as_ref().map(|a| (a as *const STORAGE_PROPERTY_QUERY).cast::<c_void>());
    let len = if q.is_some() { size_of::<STORAGE_PROPERTY_QUERY>() as u32 } else { 0 };
    let out = (Some(b.as_mut_ptr().cast::<c_void>()), (b.len() * 8) as u32);
    unsafe { DeviceIoControl(HANDLE(f.as_raw_handle()), code, q, len, out.0, out.1, Some(&mut n), None) }.ok()?;
    Some((unsafe { b.as_ptr().cast::<T>().read_unaligned() }, b))
}

fn property(id: STORAGE_PROPERTY_ID) -> Option<STORAGE_PROPERTY_QUERY> {
    Some(STORAGE_PROPERTY_QUERY { PropertyId: id, QueryType: PropertyStandardQuery, ..Default::default() })
}

// [MES-10]
fn identity(index: u32) -> Option<Disk> {
    let f = std::fs::OpenOptions::new().access_mode(0).open(format!("\\\\.\\PhysicalDrive{index}")).ok()?;
    let (d, raw) = control::<STORAGE_DEVICE_DESCRIPTOR>(&f, IOCTL_STORAGE_QUERY_PROPERTY, property(StorageDeviceProperty), 2048)?;
    let bytes: Vec<u8> = raw.iter().flat_map(|w| w.to_le_bytes()).collect();
    let text = |at: u32| {
        let t = bytes.get(at as usize..).filter(|_| at > 0).unwrap_or_default();
        String::from_utf8_lossy(&t[..t.iter().position(|b| *b == 0).unwrap_or(0)]).trim().to_string()
    };
    let size = control::<DISK_GEOMETRY_EX>(&f, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, None, 512).map_or(0, |g| g.0.DiskSize.max(0) as u64);
    let heat = control::<STORAGE_TEMPERATURE_DATA_DESCRIPTOR>(&f, IOCTL_STORAGE_QUERY_PROPERTY, property(StorageDeviceTemperatureProperty), 512);
    let bus = match d.BusType.0 {
        3 => "ATA",
        7 => "USB",
        8 => "RAID",
        11 => "SATA",
        12 | 13 => "Carte mémoire",
        14 | 15 => "Virtuel",
        17 => "NVMe",
        _ => "",
    };
    Some(Disk {
        index,
        model: text(d.ProductIdOffset),
        serial: text(d.SerialNumberOffset),
        bus,
        size,
        removable: d.RemovableMedia,
        temp: heat.filter(|h| h.0.InfoCount > 0).map(|h| h.0.TemperatureInfo[0].Temperature).filter(|t| (1..150).contains(t)),
        known: true,
        ..Default::default()
    })
}

// [MES-11]
fn watch_disks(out: &Arc<Mutex<Vec<Disk>>>, alive: &Arc<AtomicBool>) {
    let (shared, live) = (out.clone(), alive.clone());
    thread::spawn(move || {
        let busy: Arc<Mutex<HashSet<u32>>> = Arc::default();
        for turn in 0u32.. {
            if !live.load(Ordering::Relaxed) {
                return;
            }
            if turn.is_multiple_of(20) {
                let now = present();
                if let Ok(mut v) = shared.lock() {
                    v.retain(|d| now.contains(&d.index));
                    for i in &now {
                        if !v.iter().any(|d| d.index == *i) {
                            v.push(Disk { index: *i, ..Default::default() });
                        }
                    }
                    v.sort_by_key(|d| d.index);
                }
                for i in now {
                    if busy.lock().is_ok_and(|mut b| b.insert(i)) {
                        let (shared, busy) = (shared.clone(), busy.clone());
                        thread::spawn(move || {
                            let d = identity(i);
                            if let Ok(mut v) = shared.lock()
                                && let Some(x) = v.iter_mut().find(|x| x.index == i)
                            {
                                let old = std::mem::take(x);
                                *x = match d {
                                    Some(d) => Disk { letters: old.letters, active: old.active, read: old.read, write: old.write, wait: old.wait, ..d },
                                    None => Disk { known: false, ..old },
                                };
                            }
                            if let Ok(mut b) = busy.lock() {
                                b.remove(&i);
                            }
                        });
                    }
                }
            }
            thread::sleep(Duration::from_millis(1000));
        }
    });
    let (shared, live) = (out.clone(), alive.clone());
    thread::spawn(move || {
        let paths = [
            w!("\\PhysicalDisk(*)\\% Idle Time"),
            w!("\\PhysicalDisk(*)\\Disk Read Bytes/sec"),
            w!("\\PhysicalDisk(*)\\Disk Write Bytes/sec"),
            w!("\\PhysicalDisk(*)\\Avg. Disk sec/Transfer"),
        ];
        let mut c = Counters::open(&paths);
        for turn in 1u32.. {
            thread::sleep(Duration::from_millis(1000));
            if !live.load(Ordering::Relaxed) {
                return;
            }
            let v: Vec<Vec<(String, f64)>> = match c.as_ref().filter(|c| c.collect()) {
                Some(c) => (0..4).map(|i| c.read(i)).collect(),
                None => vec![Vec::new(); 4],
            };
            if let Ok(mut all) = shared.lock() {
                for d in all.iter_mut() {
                    let get = |i: usize| v[i].iter().find(|x| x.0.split(' ').next().and_then(|n| n.parse().ok()) == Some(d.index));
                    let val = |i: usize| get(i).map(|x| x.1);
                    if let Some(n) = get(0) {
                        d.letters = n.0.split(' ').skip(1).collect::<Vec<_>>().join(" ");
                    }
                    d.active = val(0).map_or(0.0, |i| (100.0 - i).clamp(0.0, 100.0) as f32);
                    (d.read, d.write, d.wait) = (val(1).unwrap_or(0.0), val(2).unwrap_or(0.0), val(3).unwrap_or(0.0) * 1000.0);
                }
            }
            if turn.is_multiple_of(30) {
                c = Counters::open(&paths);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesures_du_pc() {
        let mut s = Sampler::new();
        s.take();
        let end = Instant::now() + Duration::from_millis(1500);
        let mut n = 0u64;
        while Instant::now() < end {
            n = n.wrapping_mul(31).wrapping_add(7);
        }
        let from = Instant::now();
        let t = s.take();
        println!("MESURE relevé complet : {:.1} ms, {} processus, {n}", from.elapsed().as_secs_f32() * 1000.0, t.procs.len());
        let me = t.procs.iter().find(|p| p.pid == std::process::id()).unwrap();
        println!("MESURE {me:?}");
        assert!(me.cpu > 1.0 && me.memory > 100_000 && me.threads > 0 && me.path.to_lowercase().ends_with(&me.file.to_lowercase()));
        assert!(t.procs.iter().any(|p| p.pid == 4) && !t.cores.is_empty() && t.cpu > 0.0 && t.cpu <= 100.0);
        assert!(t.mem.total > 1 << 30 && t.mem.free < t.mem.total && t.base > 0 && t.mhz > 0.0);
        println!("MESURE {:?} {:?} {:?} {:?}", t.disks, t.nets, t.cards, t.mem);
        assert!(!t.disks.is_empty() && me.cpu <= 100.0 / t.cores.len() as f32 + 5.0);
    }
}
