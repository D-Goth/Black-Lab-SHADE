use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use shade_core::history::{self, Busy, Fact, Names, PACE, Point};
use shade_core::tasks::TasksConfig;
use shade_win::sys;
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows::Win32::System::WindowsProgramming::QueryUnbiasedInterruptTime;

use super::mesure::{Sampler, State};

const MOST: u64 = 256 << 20;

static ON: AtomicBool = AtomicBool::new(false);
static TURN: AtomicU64 = AtomicU64::new(0);
static PEN: Mutex<()> = Mutex::new(());

pub fn config_path() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("taches.json"))
}

pub fn config() -> TasksConfig {
    config_path().map(|p| TasksConfig::load(&p)).unwrap_or_default()
}

// [HIW-01]
pub fn dir() -> Option<PathBuf> {
    match std::env::var_os("SHADE_REGLAGES") {
        Some(p) => PathBuf::from(p).parent().map(|d| d.join("historique")),
        None => std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("SHADE").join("historique")),
    }
}

pub fn now() -> u32 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as u32)
}

// [HIW-02]
pub fn local(at: u32) -> SYSTEMTIME {
    let n = (at as u64 + 11_644_473_600) * 10_000_000;
    let f = FILETIME { dwLowDateTime: n as u32, dwHighDateTime: (n >> 32) as u32 };
    let (mut u, mut l) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        let _ = FileTimeToSystemTime(&f, &mut u);
        if SystemTimeToTzSpecificLocalTime(None, &u, &mut l).is_err() {
            return u;
        }
    }
    l
}

fn awake() -> u64 {
    let mut t = 0;
    let _ = unsafe { QueryUnbiasedInterruptTime(&mut t) };
    t / 10_000_000
}

fn write(at: u32, b: &[u8]) {
    let Some(d) = dir() else { return };
    let _pen = PEN.lock();
    let _ = std::fs::create_dir_all(&d).and_then(|_| history::append(&history::file(&d, at / 86_400), b));
}

// [HIW-03]
pub fn start() {
    if !config().historique || ON.swap(true, Ordering::SeqCst) {
        return;
    }
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || record(turn));
}

pub fn stop() {
    if ON.swap(false, Ordering::SeqCst) {
        let t = now();
        write(t, &history::fact(t, Fact::Stop));
    }
}

// [HIW-04]
fn close_last(t: u32) {
    let Some(d) = dir() else { return };
    let Some(last) = history::unfinished(&history::range(&d, t.saturating_sub(40 * 86_400), t)) else { return };
    let boot = t.saturating_sub((unsafe { GetTickCount64() } / 1000) as u32);
    write(last, &history::fact(last, if boot > last { Fact::Crash } else { Fact::Stop }));
}

pub fn tops(s: &State) -> Vec<Busy> {
    let mut m: HashMap<&str, (f32, u64)> = HashMap::new();
    for p in &s.procs {
        let e = m.entry(p.name()).or_default();
        *e = (e.0 + p.cpu, e.1 + p.memory);
    }
    let mut v: Vec<Busy> = m.into_iter().map(|(n, (cpu, b))| Busy { name: n.into(), cpu, memory: (b >> 10).min(u32::MAX as u64) as u32 }).collect();
    v.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.memory.cmp(&a.memory)));
    let mut rest = v.split_off(v.len().min(6));
    rest.sort_by_key(|b| std::cmp::Reverse(b.memory));
    v.extend(rest.into_iter().take(4));
    v
}

// [HIW-05]
fn record(turn: u64) {
    let mine = || ON.load(Ordering::SeqCst) && TURN.load(Ordering::SeqCst) == turn;
    let t = now();
    close_last(t);
    write(t, &history::fact(t, Fact::Start));
    let mut s = Sampler::new();
    let (mut names, mut day) = (Names::default(), 0);
    s.take();
    for n in 0u64.. {
        let (from, slept) = (Instant::now(), awake());
        while from.elapsed().as_secs() < PACE as u64 {
            std::thread::sleep(Duration::from_millis(250));
            if !mine() {
                return;
            }
        }
        let (late, active) = (from.elapsed().as_secs().saturating_sub(PACE as u64), awake().saturating_sub(slept + PACE as u64));
        let t = now();
        if active >= 3 {
            write(t, &history::fact(t, Fact::Stuck(active.min(65_535) as u16)));
        } else if late >= 10 {
            write(t, &history::fact(t, Fact::Asleep(late.min(65_535) as u16)));
        }
        if t / 86_400 != day {
            day = t / 86_400;
            names = Names::default();
            if let Some(d) = dir() {
                history::prune(&d, day, config().jours, MOST);
            }
        }
        let x = s.take();
        let (disk, read, w) = x.disk();
        let (rx, tx) = x.net();
        let mut b = history::point(&Point {
            at: t,
            cpu: x.cpu,
            mem: x.mem.part(),
            disk,
            gpu: x.gpu(),
            read: read as u32,
            write: w as u32,
            rx: rx as u32,
            tx: tx as u32,
        });
        if n.is_multiple_of(2) {
            b.extend(names.tops(t, &tops(&x)));
        }
        if !mine() {
            return;
        }
        write(t, &b);
    }
}

// [HIW-06]
pub fn erase() {
    let Some(d) = dir() else { return };
    let _pen = PEN.lock();
    for (_, p, _) in history::days(&d) {
        let _ = std::fs::remove_file(p);
    }
    TURN.fetch_add(1, Ordering::SeqCst);
    ON.store(false, Ordering::SeqCst);
}
