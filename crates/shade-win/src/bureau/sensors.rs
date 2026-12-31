use std::collections::VecDeque;
use std::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use shade_core::config::Config;
use shade_core::modules::{Drive, Snapshot, Track, busiest};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Sessions,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Media::MediaPlaybackType;
use windows::Win32::Foundation::{ERROR_SUCCESS, FILETIME};
use windows::Win32::Graphics::Gdi::{DISPLAY_DEVICEW, EnumDisplayDevicesW};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData,
    PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::System::SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::System::WindowsProgramming::{DRIVE_FIXED, DRIVE_REMOTE, DRIVE_REMOVABLE, GetComputerNameW};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

use super::Life;
use shade_win::sys::{reg_text, wide};

// [SEN-01]
pub fn start(snap: Arc<Mutex<Snapshot>>, cfg: Arc<Mutex<Config>>, life: Life) {
    let s = snap.clone();
    thread::spawn(move || watch(&s, life));
    let (s, c) = (snap.clone(), cfg.clone());
    thread::spawn(move || disks(&s, &c, life));
    let s = snap.clone();
    thread::spawn(move || graphics(&s, life));
    thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        while life.on() {
            let t = now_playing();
            if let Ok(mut s) = snap.lock() {
                s.track = t;
            }
            thread::sleep(Duration::from_millis(1000));
        }
    });
}

// [SEN-02]
fn watch(snap: &Mutex<Snapshot>, life: Life) {
    let (cpu_name, gpu_name, host) = (cpu_name(), gpu_name(), host());
    let mut prev = cpu_times();
    let (mut bytes, mut at) = (traffic(), Instant::now());
    let mut hist: VecDeque<(f32, f32)> = VecDeque::from(vec![(0.0, 0.0); 40]);
    for turn in 0u64.. {
        thread::sleep(Duration::from_millis(if turn == 0 { 250 } else { 1000 }));
        if !life.on() {
            return;
        }
        let t = cpu_times();
        let (idle, total) = (t.0.wrapping_sub(prev.0) as f32, t.1.wrapping_sub(prev.1) as f32);
        prev = t;
        let now = traffic();
        let dt = at.elapsed().as_secs_f32().max(0.05);
        at = Instant::now();
        let (rx, tx) = (now.0.saturating_sub(bytes.0) as f32 / dt, now.1.saturating_sub(bytes.1) as f32 / dt);
        bytes = now;
        hist.pop_front();
        hist.push_back((rx, tx));
        let (ram, ram_text) = memory();
        let ip = (turn % 15 == 0).then(local_ip);
        let Ok(mut s) = snap.lock() else { return };
        s.cpu = if total > 0.0 { (1.0 - idle / total).clamp(0.0, 1.0) * 100.0 } else { 0.0 };
        s.cpu_name.clone_from(&cpu_name);
        s.gpu_name.clone_from(&gpu_name);
        s.host.clone_from(&host);
        (s.ram, s.ram_text) = (ram, ram_text);
        (s.net_in, s.net_out) = (rx, tx);
        s.net_hist = hist.iter().copied().collect();
        s.net_when = Some(at);
        s.uptime = uptime();
        if let Some(i) = ip {
            s.ip_local = i;
        }
    }
}

// [SEN-12]
fn disks(snap: &Mutex<Snapshot>, cfg: &Mutex<Config>, life: Life) {
    let mut hidden = Vec::new();
    for turn in 0u64.. {
        if !life.on() {
            return;
        }
        let hide = cfg.lock().map(|c| c.disques_masques.clone()).unwrap_or_default();
        if turn % 15 == 0 || hide != hidden {
            let d = drives(&hide);
            let Ok(mut s) = snap.lock() else { return };
            s.drives = d;
        }
        hidden = hide;
        thread::sleep(Duration::from_millis(1000));
    }
}

// [SEN-13]
fn graphics(snap: &Mutex<Snapshot>, life: Life) {
    let mut gpu = Gpu::open();
    for turn in 1u64.. {
        thread::sleep(Duration::from_millis(1000));
        if !life.on() {
            return;
        }
        let g = gpu.as_ref().and_then(Gpu::read);
        if let Ok(mut s) = snap.lock() {
            s.gpu = g;
        }
        if turn % 15 == 0 {
            gpu = Gpu::open();
        }
    }
}

fn ticks(f: FILETIME) -> u64 {
    (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64
}

// [SEN-03]
fn cpu_times() -> (u64, u64) {
    let (mut i, mut k, mut u) = Default::default();
    let _ = unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) };
    (ticks(i), ticks(k) + ticks(u))
}

// [SEN-04]
fn memory() -> (f32, String) {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut m) }.is_err() {
        return (0.0, String::new());
    }
    let g = |v: u64| v as f64 / 1_073_741_824.0;
    let t = format!("{:.1} / {:.0} Go", g(m.ullTotalPhys - m.ullAvailPhys), g(m.ullTotalPhys));
    (m.dwMemoryLoad as f32, t.replace('.', ","))
}

// [SEN-05]
pub fn letters() -> Vec<String> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| format!("{}:", (b'A' + i) as char))
        .filter(|n| matches!(unsafe { GetDriveTypeW(&HSTRING::from(format!("{n}\\"))) }, DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_REMOTE))
        .collect()
}

fn drives(hidden: &[String]) -> Vec<Drive> {
    letters()
        .into_iter()
        .filter(|n| !hidden.contains(n))
        .filter_map(|name| {
            let root = HSTRING::from(format!("{name}\\"));
            let (mut free, mut total) = (0u64, 0u64);
            unsafe { GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None) }.ok()?;
            (total > 0).then(|| Drive { name, used: (1.0 - free as f64 / total as f64) as f32 * 100.0, free: capacity(free) })
        })
        .collect()
}

fn capacity(b: u64) -> String {
    let g = b as f64 / 1_073_741_824.0;
    if g >= 1000.0 { format!("{:.1} To", g / 1024.0).replace('.', ",") } else { format!("{g:.0} Go") }
}

// [SEN-06]
fn traffic() -> (u64, u64) {
    let mut t: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    if unsafe { GetIfTable2(&mut t) } != ERROR_SUCCESS || t.is_null() {
        return (0, 0);
    }
    let rows = unsafe { std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize) };
    let sum = rows
        .iter()
        .filter(|r| r.OperStatus == IfOperStatusUp && matches!(r.Type, 6 | 71) && r.InterfaceAndOperStatusFlags._bitfield & 1 != 0)
        .fold((0, 0), |a, r| (a.0 + r.InOctets, a.1 + r.OutOctets));
    unsafe { FreeMibTable(t.cast()) };
    sum
}

// [SEN-07]
struct Gpu {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}

impl Gpu {
    fn open() -> Option<Self> {
        let mut g = Gpu { query: Default::default(), counter: Default::default() };
        unsafe {
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut g.query) != 0
                || PdhAddEnglishCounterW(g.query, w!("\\GPU Engine(*)\\Utilization Percentage"), 0, &mut g.counter) != 0
            {
                return None;
            }
            PdhCollectQueryData(g.query);
        }
        Some(g)
    }

    fn read(&self) -> Option<f32> {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let (mut size, mut n) = (0, 0);
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_DOUBLE, &mut size, &mut n, None) != PDH_MORE_DATA || size > 16_000_000 {
                return None;
            }
            let item = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut buf = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); size as usize / item + 1];
            size = (buf.len() * item) as u32;
            if PdhGetFormattedCounterArrayW(self.counter, PDH_FMT_DOUBLE, &mut size, &mut n, Some(buf.as_mut_ptr())) != 0 {
                return None;
            }
            let good = buf.iter().take(n as usize).filter(|v| v.FmtValue.CStatus <= 1);
            Some(busiest(good.map(|v| (v.szName.to_string().unwrap_or_default(), v.FmtValue.Anonymous.doubleValue))))
        }
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query) };
    }
}

// [SEN-08]
fn cpu_name() -> String {
    let n = reg_text(HKEY_LOCAL_MACHINE, "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0", "ProcessorNameString").unwrap_or_default();
    short(&n, &["AMD", "Intel(R)", "Intel", "Core(TM)", "CPU", "Processor", "(R)", "(TM)"])
}

fn gpu_name() -> String {
    let mut d = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), 0, &mut d, 0) }.as_bool() {
        return String::new();
    }
    short(&wide(&d.DeviceString), &["NVIDIA", "GeForce", "AMD", "Radeon", "Intel(R)", "(TM)", "Graphics"])
}

fn short(n: &str, noise: &[&str]) -> String {
    let n = noise.iter().fold(n.to_string(), |s, w| s.replace(w, " "));
    let n = n.split('@').next().unwrap_or_default();
    n.split_whitespace().filter(|w| !w.ends_with("-Core")).collect::<Vec<_>>().join(" ")
}

fn host() -> String {
    let mut b = [0u16; 256];
    let mut n = b.len() as u32;
    let _ = unsafe { GetComputerNameW(Some(PWSTR(b.as_mut_ptr())), &mut n) };
    wide(&b)
}

// [SEN-09]
fn local_ip() -> String {
    let ip = UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect("192.0.2.1:9").and_then(|_| s.local_addr()));
    ip.map(|a| a.ip().to_string()).unwrap_or_else(|_| "hors ligne".into())
}

fn uptime() -> String {
    let m = unsafe { GetTickCount64() } / 60_000;
    if m >= 1440 { format!("{} j {} h", m / 1440, m / 60 % 24) } else { format!("{} h {:02}", m / 60, m % 60) }
}

fn session() -> windows::core::Result<Session> {
    Sessions::RequestAsync()?.join()?.GetCurrentSession()
}

// [SEN-10]
fn now_playing() -> Option<Track> {
    let s = session().ok()?;
    let p = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let progress =
        s.GetTimelineProperties().and_then(|t| Ok((t.Position()?.Duration, t.EndTime()?.Duration))).map(|(a, b)| if b > 0 { a as f32 / b as f32 } else { 0.0 });
    Some(Track {
        title: p.Title().map(|t| t.to_string()).unwrap_or_default(),
        artist: p.Artist().map(|t| t.to_string()).unwrap_or_default(),
        progress: progress.unwrap_or(0.0),
        playing: s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|v| v == Status::Playing),
        video: s.GetPlaybackInfo().and_then(|i| i.PlaybackType()?.Value()).is_ok_and(|v| v == MediaPlaybackType::Video),
    })
}

// [SEN-11]
pub fn toggle_play() {
    thread::spawn(|| {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let _ = session().and_then(|s| s.TryTogglePlayPauseAsync()?.join());
    });
}
