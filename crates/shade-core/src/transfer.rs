use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};

use crate::files::{extension, fold};
use crate::undo::{Made, Trip};

pub const BIG: u64 = 16 << 20;

// [TRF-01]
#[derive(Default)]
pub struct Gauge {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub files: AtomicU64,
    pub count: AtomicU64,
    pub stop: AtomicBool,
    pub pause: AtomicBool,
    pub name: Mutex<String>,
}

impl Gauge {
    pub fn stopped(&self) -> bool {
        self.stop.load(Relaxed)
    }

    pub fn wait(&self) -> bool {
        while self.pause.load(Relaxed) && !self.stopped() {
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        !self.stopped()
    }
}

// [TRF-02]
pub trait Disk: Sync {
    fn copy(&self, from: &Path, to: &Path, g: &Gauge) -> io::Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn replace(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn folder(&self, like: &Path, to: &Path) -> io::Result<()>;
    fn remove(&self, p: &Path) -> io::Result<()>;
    fn same(&self, a: &Path, b: &Path) -> bool;
    fn joined(&self, a: &Path, b: &Path) -> bool;
    fn room(&self, dir: &Path) -> u64;
    fn lanes(&self, from: &Path, to: &Path) -> usize;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clash {
    Replace,
    Both,
    Skip,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Inside(String),
    Room { need: u64, free: u64 },
    Stopped,
    Unread(PathBuf, String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub from: PathBuf,
    pub to: PathBuf,
    pub size: u64,
    pub whole: bool,
    pub taken: bool,
}

// [TRF-03]
#[derive(Debug, Default)]
pub struct Plan {
    pub dirs: Vec<(PathBuf, PathBuf)>,
    pub steps: Vec<Step>,
    pub links: usize,
    pub moving: bool,
    keep: HashSet<PathBuf>,
    used: HashSet<String>,
}

impl Plan {
    pub fn again(self, failed: &[(Step, String)]) -> Self {
        Self { steps: failed.iter().map(|f| f.0.clone()).collect(), ..self }
    }

    // [TRF-13]
    pub fn back(t: Trip, g: &Gauge) -> Self {
        let turn = |s: Step| {
            let taken = there(&s.from).is_some() && key(&s.from) != key(&s.to);
            Step { from: s.to, to: s.from, taken, ..s }
        };
        let fresh: HashSet<PathBuf> = t.fresh.into_iter().collect();
        let dirs: Vec<(PathBuf, PathBuf)> = t.dirs.into_iter().map(|(a, b)| (b, a)).collect();
        let keep = dirs.iter().map(|d| &d.0).filter(|d| !fresh.contains(*d)).cloned().collect();
        let steps: Vec<Step> = t.steps.into_iter().map(turn).collect();
        let own: HashSet<&Path> = dirs.iter().map(|d| d.1.as_path()).collect();
        let above: HashSet<&Path> =
            own.iter().copied().chain(steps.iter().map(|s| s.to.as_path())).filter_map(Path::parent).filter(|p| !own.contains(p)).collect();
        for d in above {
            let _ = fs::create_dir_all(d);
        }
        g.total.store(steps.iter().map(|s| s.size).sum(), Relaxed);
        g.count.store(steps.len() as u64, Relaxed);
        Self { dirs, steps, moving: true, keep, ..Default::default() }
    }

    pub fn clashes(&self) -> usize {
        self.steps.iter().filter(|s| s.taken).count()
    }
}

fn name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn key(p: &Path) -> String {
    fold(&p.to_string_lossy())
}

fn there(p: &Path) -> Option<fs::Metadata> {
    fs::symlink_metadata(p).ok()
}

// [TRF-04]
fn unused(to: &Path, dir: bool, used: &HashSet<String>, label: impl Fn(usize) -> String) -> PathBuf {
    let n = name(to);
    let e = if dir { "" } else { extension(&n) };
    let (stem, dot) = if e.is_empty() { (n.as_str(), "") } else { (&n[..n.len() - e.len() - 1], ".") };
    let base = to.parent().unwrap_or(to);
    (1..).map(|i| base.join(format!("{stem}{}{dot}{e}", label(i)))).find(|p| there(p).is_none() && !used.contains(&key(p))).unwrap_or_else(|| to.into())
}

pub fn vacant(to: &Path, dir: bool) -> PathBuf {
    if there(to).is_none() { to.into() } else { unused(to, dir, &HashSet::new(), numbered) }
}

fn numbered(i: usize) -> String {
    format!(" ({})", i + 1)
}

fn duplicate(i: usize) -> String {
    if i == 1 { " - Copie".into() } else { format!(" - Copie ({i})") }
}

fn real(p: &Path) -> Vec<String> {
    let p = fs::canonicalize(p).unwrap_or_else(|_| p.into());
    p.components().map(|c| fold(&c.as_os_str().to_string_lossy())).collect()
}

// [TRF-05]
pub fn plan(items: &[PathBuf], to: &Path, moving: bool, d: &dyn Disk, g: &Gauge) -> Result<Plan, Refusal> {
    let mut p = Plan { moving, ..Default::default() };
    let into = real(to);
    let mut need = 0;
    for from in items {
        let Some(m) = there(from) else { return Err(Refusal::Unread(from.clone(), "Cet élément n’existe plus.".into())) };
        let dir = m.is_dir() && !m.is_symlink();
        let home = from.parent().is_some_and(|h| real(h) == into);
        if home && moving {
            continue;
        }
        if dir && into.starts_with(&real(from)) {
            return Err(Refusal::Inside(name(from)));
        }
        let mut goal = to.join(name(from));
        if home {
            goal = unused(&goal, dir, &p.used, duplicate);
        }
        let near = moving && d.joined(from, to);
        if near && there(&goal).is_none() && !p.used.contains(&key(&goal)) {
            p.used.insert(key(&goal));
            p.steps.push(Step { from: from.clone(), to: goal, size: 0, whole: true, taken: false });
            continue;
        }
        walk(&mut p, from.clone(), goal, near, g, &mut need)?;
    }
    let free = d.room(to);
    if need > free {
        return Err(Refusal::Room { need, free });
    }
    g.total.store(p.steps.iter().map(|s| s.size).sum(), Relaxed);
    g.count.store(p.steps.len() as u64, Relaxed);
    Ok(p)
}

// [TRF-06]
fn walk(p: &mut Plan, from: PathBuf, to: PathBuf, near: bool, g: &Gauge, need: &mut u64) -> Result<(), Refusal> {
    let mut todo = vec![(from, to)];
    while let Some((from, mut to)) = todo.pop() {
        if g.stopped() {
            return Err(Refusal::Stopped);
        }
        let unread = |e: io::Error| Refusal::Unread(from.clone(), e.to_string());
        let m = fs::symlink_metadata(&from).map_err(unread)?;
        if m.is_symlink() && !near {
            p.links += 1;
            continue;
        }
        let dir = m.is_dir() && !m.is_symlink();
        let old = there(&to);
        let folder = old.as_ref().is_some_and(|o| o.is_dir());
        if dir {
            if old.is_some() && !folder {
                to = unused(&to, true, &p.used, numbered);
            }
            let list = fs::read_dir(&from).map_err(unread)?;
            for e in list {
                let e = e.map_err(unread)?;
                todo.push((e.path(), to.join(e.file_name())));
            }
            p.dirs.push((from, to));
            continue;
        }
        if folder || p.used.contains(&key(&to)) {
            to = unused(&to, false, &p.used, numbered);
        }
        let taken = there(&to).is_some();
        let size = if near { 0 } else { m.len() };
        *need += size;
        p.used.insert(key(&to));
        p.steps.push(Step { from, to, size, whole: near, taken });
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct Report {
    pub failed: Vec<(Step, String)>,
    pub skipped: usize,
    pub done: usize,
    pub stopped: bool,
    pub fresh: Vec<PathBuf>,
    pub made: Vec<(Step, Option<Made>)>,
}

// [TRF-07]
pub fn fatal(code: i32) -> bool {
    matches!(code, 21 | 39 | 53 | 55 | 59 | 64 | 67 | 112 | 121 | 1167 | 1231 | 1232)
}

struct Run<'a> {
    disk: &'a dyn Disk,
    gauge: &'a Gauge,
    clash: Clash,
    moving: bool,
    halt: Mutex<Option<String>>,
    failed: Mutex<Vec<(Step, String)>>,
    skipped: AtomicUsize,
    done: AtomicUsize,
    made: Mutex<Vec<(Step, Option<Made>)>>,
}

// [TRF-12]
pub fn reason(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(5) => "accès refusé".into(),
        Some(32 | 33) => "ouvert dans un autre programme".into(),
        Some(39 | 112) => "disque plein".into(),
        Some(223) => "trop gros pour ce type de disque".into(),
        Some(21 | 1167) => "disque débranché".into(),
        Some(53 | 55 | 59 | 64 | 67 | 121 | 1231 | 1232) => "connexion réseau perdue".into(),
        _ if e.kind() == io::ErrorKind::AlreadyExists => "un fichier du même nom vient d’arriver".into(),
        _ => {
            let t = e.to_string();
            t.split(" (os error").next().unwrap_or(&t).trim_end_matches('.').to_string()
        }
    }
}

// [TRF-08]
pub fn run(p: &mut Plan, clash: Clash, d: &dyn Disk, g: &Gauge) -> Report {
    if clash == Clash::Both {
        for i in 0..p.steps.len() {
            if p.steps[i].taken {
                let to = unused(&p.steps[i].to, false, &p.used, numbered);
                p.used.insert(key(&to));
                (p.steps[i].to, p.steps[i].taken) = (to, false);
            }
        }
    }
    let steps = std::mem::take(&mut p.steps);
    let r = Run {
        disk: d,
        gauge: g,
        clash,
        moving: p.moving,
        halt: Mutex::new(None),
        failed: Mutex::new(Vec::new()),
        skipped: AtomicUsize::new(0),
        done: AtomicUsize::new(0),
        made: Mutex::new(Vec::new()),
    };
    let mut fresh = Vec::new();
    for (from, to) in &p.dirs {
        if g.wait() && !to.is_dir() && d.folder(from, to).is_ok() {
            fresh.push(to.clone());
        }
    }
    let lanes = p.dirs.first().map(|x| (&x.0, &x.1)).or(steps.first().map(|s| (&s.from, &s.to))).map_or(1, |(a, b)| d.lanes(a, b)).max(1);
    let (big, small): (Vec<Step>, Vec<Step>) = steps.into_iter().partition(|s| s.size >= BIG);
    let next = AtomicUsize::new(0);
    let small = &small;
    let lane = || {
        while let Some(s) = small.get(next.fetch_add(1, Relaxed)) {
            r.one(s);
        }
    };
    std::thread::scope(|t| {
        if lanes > 1 && !big.is_empty() {
            t.spawn(|| big.iter().for_each(|s| r.one(s)));
        }
        for _ in 1..lanes.min(small.len()) {
            t.spawn(lane);
        }
        lane();
        if lanes == 1 {
            big.iter().for_each(|s| r.one(s));
        }
    });
    if p.moving && !g.stopped() {
        for (from, _) in p.dirs.iter().rev().filter(|d| !p.keep.contains(&d.0)) {
            let _ = fs::remove_dir(from);
        }
    }
    Report {
        failed: r.failed.into_inner().unwrap_or_default(),
        skipped: r.skipped.into_inner(),
        done: r.done.into_inner(),
        stopped: g.stopped(),
        fresh,
        made: r.made.into_inner().unwrap_or_default(),
    }
}

impl Run<'_> {
    // [TRF-09]
    fn one(&self, s: &Step) {
        if !self.gauge.wait() {
            return;
        }
        if let Some(e) = self.halt.lock().ok().and_then(|h| h.clone()) {
            return self.fail(s, e);
        }
        if let Ok(mut n) = self.gauge.name.lock() {
            *n = name(&s.from);
        }
        if s.taken && (self.clash == Clash::Skip || self.disk.same(&s.from, &s.to)) {
            self.skipped.fetch_add(1, Relaxed);
            self.gauge.done.fetch_add(s.size, Relaxed);
            self.gauge.files.fetch_add(1, Relaxed);
            return;
        }
        match self.carry(s) {
            Ok(()) => {
                let m = (!self.moving && !s.taken).then(|| Made::read(&s.to)).flatten();
                if let Ok(mut v) = self.made.lock() {
                    v.push((s.clone(), m));
                }
                self.done.fetch_add(1, Relaxed);
                self.gauge.files.fetch_add(1, Relaxed);
            }
            Err(_) if self.gauge.stopped() => {}
            Err(e) => {
                let t = reason(&e);
                if e.raw_os_error().is_some_and(fatal)
                    && let Ok(mut h) = self.halt.lock()
                {
                    h.get_or_insert(t.clone());
                }
                self.fail(s, t);
            }
        }
    }

    fn fail(&self, s: &Step, e: String) {
        if let Ok(mut f) = self.failed.lock() {
            f.push((s.clone(), e));
        }
    }

    // [TRF-10]
    fn carry(&self, s: &Step) -> io::Result<()> {
        if s.whole {
            return if s.taken { self.disk.replace(&s.from, &s.to) } else { self.disk.rename(&s.from, &s.to) };
        }
        let before = fs::metadata(&s.from)?;
        if s.taken {
            let part = unused(&s.to.with_file_name(format!("{}.shade-copie", name(&s.to))), true, &HashSet::new(), |i| i.to_string());
            let r = self.disk.copy(&s.from, &part, self.gauge).and_then(|_| check(&before, &part)).and_then(|_| self.disk.replace(&part, &s.to));
            if r.is_err() {
                let _ = self.disk.remove(&part);
            }
            r?;
        } else {
            self.disk.copy(&s.from, &s.to, self.gauge)?;
            if let Err(e) = check(&before, &s.to) {
                let _ = self.disk.remove(&s.to);
                return Err(e);
            }
        }
        if self.moving {
            let now = fs::metadata(&s.from)?;
            if now.len() != before.len() || now.modified().ok() != before.modified().ok() || self.disk.same(&s.from, &s.to) {
                return Err(io::Error::other("Le fichier a changé pendant le déplacement. L’original est gardé."));
            }
            self.disk.remove(&s.from)?;
        }
        Ok(())
    }
}

fn check(before: &fs::Metadata, to: &Path) -> io::Result<()> {
    if fs::metadata(to)?.len() == before.len() { Ok(()) } else { Err(io::Error::other("La copie n’a pas la bonne taille.")) }
}

// [TRF-11]
#[derive(Debug, Default)]
pub struct Pace {
    last: Option<(f32, u64)>,
    pub speed: f32,
}

impl Pace {
    pub fn feed(&mut self, at: f32, done: u64) {
        let Some((t, n)) = self.last else {
            self.last = Some((at, done));
            return;
        };
        if at - t < 0.25 {
            return;
        }
        let now = done.saturating_sub(n) as f32 / (at - t);
        self.speed = if self.speed == 0.0 { now } else { self.speed * 0.75 + now * 0.25 };
        self.last = Some((at, done));
    }

    pub fn left(&self, rest: u64) -> Option<String> {
        if self.speed < 1.0 {
            return None;
        }
        let s = (rest as f32 / self.speed).ceil() as u64;
        Some(match s {
            0..=1 => "presque fini".into(),
            2..=59 => format!("{s} s"),
            60..=3599 => format!("{} min {:02} s", s / 60, s % 60),
            _ => format!("{} h {:02} min", s / 3600, s % 3600 / 60),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Test {
        joined: bool,
        room: u64,
        lanes: usize,
        broken: &'static str,
        code: i32,
    }

    const OK: Test = Test { joined: false, room: u64::MAX, lanes: 4, broken: "", code: 5 };

    impl Disk for Test {
        fn copy(&self, from: &Path, to: &Path, g: &Gauge) -> io::Result<()> {
            if !self.broken.is_empty() && name(from).contains(self.broken) {
                return Err(io::Error::from_raw_os_error(self.code));
            }
            if there(to).is_some() {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            g.done.fetch_add(fs::copy(from, to)?, Relaxed);
            Ok(())
        }
        fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
            if there(to).is_some() { Err(io::ErrorKind::AlreadyExists.into()) } else { fs::rename(from, to) }
        }
        fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
            fs::rename(from, to)
        }
        fn folder(&self, _: &Path, to: &Path) -> io::Result<()> {
            fs::create_dir(to)
        }
        fn remove(&self, p: &Path) -> io::Result<()> {
            fs::remove_file(p)
        }
        fn same(&self, a: &Path, b: &Path) -> bool {
            matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
        }
        fn joined(&self, _: &Path, _: &Path) -> bool {
            self.joined
        }
        fn room(&self, _: &Path) -> u64 {
            self.room
        }
        fn lanes(&self, _: &Path, _: &Path) -> usize {
            self.lanes
        }
    }

    struct Dir(PathBuf);

    impl Dir {
        fn new(n: &str) -> Self {
            let d = std::env::temp_dir().join(format!("shade-transfert-{n}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            for p in ["a/films/vide", "a/films/serie", "b"] {
                fs::create_dir_all(d.join(p)).unwrap();
            }
            for (p, t) in [("a/films/1.txt", "un"), ("a/films/serie/2.txt", "deux"), ("a/note.txt", "note")] {
                fs::write(d.join(p), t).unwrap();
            }
            Self(d)
        }
        fn at(&self, p: &str) -> PathBuf {
            self.0.join(p)
        }
        fn read(&self, p: &str) -> String {
            fs::read_to_string(self.at(p)).unwrap_or_default()
        }
        fn go(&self, v: &[&str], mv: bool, c: Clash, d: &Test) -> Report {
            let v: Vec<PathBuf> = v.iter().map(|p| self.at(p)).collect();
            let g = Gauge::default();
            let mut p = plan(&v, &self.at("b"), mv, d, &g).unwrap();
            run(&mut p, c, d, &g)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn tree(d: &Path) -> Vec<String> {
        let (mut v, mut todo) = (Vec::new(), vec![d.to_path_buf()]);
        while let Some(p) = todo.pop() {
            for e in fs::read_dir(p).unwrap().flatten() {
                v.push(format!("{} {}", e.path().display(), fs::read_to_string(e.path()).unwrap_or_default()));
                if e.path().is_dir() {
                    todo.push(e.path());
                }
            }
        }
        v.sort();
        v
    }

    fn forth(d: &Dir, joined: bool, clash: Clash) -> Trip {
        let (k, g) = (Test { joined, ..OK }, Gauge::default());
        let mut p = plan(&[d.at("a/films"), d.at("a/note.txt")], &d.at("b"), true, &k, &g).unwrap();
        let mut t = Trip { dirs: p.dirs.clone(), ..Default::default() };
        let mut r = run(&mut p, clash, &k, &g);
        assert!(r.failed.is_empty());
        t.add(&mut r);
        t
    }

    fn undo(t: Trip) -> Report {
        let g = Gauge::default();
        run(&mut Plan::back(t, &g), Clash::Both, &OK, &g)
    }

    #[test]
    fn deplacement_annule() {
        for (joined, merge) in [(false, false), (true, false), (false, true), (true, true)] {
            let d = Dir::new("annule");
            if merge {
                fs::create_dir_all(d.at("b/films/vide")).unwrap();
                fs::write(d.at("b/films/1.txt"), "autre").unwrap();
            }
            let before = tree(&d.0);
            let t = forth(&d, joined, Clash::Both);
            assert!(!d.at("a/films").exists() && tree(&d.0) != before);
            assert!(undo(t).failed.is_empty());
            assert_eq!(tree(&d.0), before, "{joined} {merge}");
        }
    }

    #[test]
    fn annuler_n_ecrase_rien() {
        let d = Dir::new("annule-place");
        let t = forth(&d, true, Clash::Skip);
        fs::write(d.at("a/note.txt"), "nouvelle").unwrap();
        assert!(undo(t).failed.is_empty());
        assert_eq!((d.read("a/note.txt"), d.read("a/note (2).txt"), d.read("a/films/serie/2.txt")), ("nouvelle".into(), "note".into(), "deux".into()));
        let d = Dir::new("annule-remplace");
        fs::write(d.at("b/note.txt"), "ancien").unwrap();
        let t = forth(&d, false, Clash::Replace);
        assert_eq!(t.replaced, 1);
        undo(t);
        assert_eq!((d.at("a/note.txt").exists(), d.read("b/note.txt")), (false, "note".into()));
    }

    #[test]
    fn annuler_vers_un_dossier_disparu() {
        let d = Dir::new("annule-parti");
        let t = forth(&d, true, Clash::Skip);
        fs::remove_dir_all(d.at("a")).unwrap();
        assert!(undo(t).failed.is_empty());
        assert_eq!((d.read("a/note.txt"), d.read("a/films/1.txt")), ("note".into(), "un".into()));
    }

    #[test]
    fn copie_entiere() {
        let d = Dir::new("copie");
        let r = d.go(&["a/films", "a/note.txt"], false, Clash::Skip, &OK);
        assert_eq!((r.done, r.failed.len(), r.skipped), (3, 0, 0));
        assert!(d.at("b/films/vide").is_dir());
        assert_eq!((d.read("b/films/serie/2.txt"), d.read("b/note.txt"), d.read("a/films/1.txt")), ("deux".into(), "note".into(), "un".into()));
    }

    #[test]
    fn copie_sur_place() {
        let d = Dir::new("place");
        for want in ["note - Copie.txt", "note - Copie (2).txt"] {
            let g = Gauge::default();
            let mut p = plan(&[d.at("a/note.txt")], &d.at("a"), false, &OK, &g).unwrap();
            run(&mut p, Clash::Replace, &OK, &g);
            assert_eq!(d.read(&format!("a/{want}")), "note");
        }
        let g = Gauge::default();
        assert!(plan(&[d.at("a/note.txt")], &d.at("a"), true, &OK, &g).unwrap().steps.is_empty());
        assert_eq!(d.read("a/note.txt"), "note");
    }

    #[test]
    fn conflits() {
        for (c, old, both) in [(Clash::Replace, "note", ""), (Clash::Skip, "ancien", ""), (Clash::Both, "ancien", "note")] {
            let d = Dir::new("conflit");
            fs::write(d.at("b/note.txt"), "ancien").unwrap();
            let r = d.go(&["a/note.txt"], true, c, &OK);
            assert_eq!((d.read("b/note.txt").as_str(), d.read("b/note (2).txt").as_str()), (old, both));
            assert_eq!((d.at("a/note.txt").exists(), r.skipped), (c == Clash::Skip, (c == Clash::Skip) as usize));
            assert_eq!(fs::read_dir(d.at("b")).unwrap().count(), if both.is_empty() { 1 } else { 2 });
        }
    }

    #[test]
    fn fichier_contre_dossier() {
        let d = Dir::new("genre");
        fs::write(d.at("b/films"), "fichier").unwrap();
        fs::create_dir(d.at("b/note.txt")).unwrap();
        let r = d.go(&["a/films", "a/note.txt"], false, Clash::Replace, &OK);
        assert_eq!((r.done, d.read("b/films").as_str()), (3, "fichier"));
        assert_eq!((d.read("b/films (2)/1.txt"), d.read("b/note (2).txt"), d.at("b/note.txt").is_dir()), ("un".into(), "note".into(), true));
    }

    #[test]
    fn memes_noms_de_deux_dossiers() {
        let d = Dir::new("jumeaux");
        fs::write(d.at("a/films/note.txt"), "autre").unwrap();
        for joined in [false, true] {
            let r = d.go(&["a/note.txt", "a/films/note.txt"], joined, Clash::Replace, &Test { joined, ..OK });
            assert_eq!(r.failed.len(), 0);
            let mut v = vec![d.read("b/note.txt"), d.read("b/note (2).txt")];
            v.sort();
            assert_eq!(v, ["autre", "note"]);
        }
    }

    #[test]
    fn deplacement() {
        for joined in [false, true] {
            let d = Dir::new("deplace");
            let r = d.go(&["a/films"], true, Clash::Skip, &Test { joined, ..OK });
            assert_eq!((r.failed.len(), d.at("a/films").exists()), (0, false));
            assert_eq!((d.read("b/films/serie/2.txt").as_str(), d.at("b/films/vide").is_dir()), ("deux", true));
        }
    }

    #[test]
    fn fusion_au_deplacement() {
        for joined in [false, true] {
            let d = Dir::new("fusion");
            fs::create_dir(d.at("b/films")).unwrap();
            fs::write(d.at("b/films/1.txt"), "ancien").unwrap();
            fs::write(d.at("b/films/3.txt"), "trois").unwrap();
            let r = d.go(&["a/films"], true, Clash::Skip, &Test { joined, ..OK });
            assert_eq!((r.skipped, r.failed.len()), (1, 0));
            assert_eq!((d.read("b/films/1.txt"), d.read("a/films/1.txt"), d.read("b/films/3.txt")), ("ancien".into(), "un".into(), "trois".into()));
            assert!(d.at("b/films/serie/2.txt").exists() && !d.at("a/films/serie").exists());
        }
    }

    #[test]
    fn echec_garde_l_original() {
        let d = Dir::new("echec");
        fs::create_dir(d.at("b/films")).unwrap();
        fs::write(d.at("b/films/1.txt"), "ancien").unwrap();
        let r = d.go(&["a/films", "a/note.txt"], true, Clash::Replace, &Test { broken: "1.txt", ..OK });
        assert_eq!((r.failed.len(), r.done), (1, 2));
        assert_eq!((d.read("a/films/1.txt"), d.read("b/films/1.txt"), d.read("b/note.txt")), ("un".into(), "ancien".into(), "note".into()));
        assert_eq!(fs::read_dir(d.at("b/films")).unwrap().count(), 3);
        let g = Gauge::default();
        let mut again = Plan { dirs: vec![(d.at("a/films"), d.at("b/films"))], moving: true, ..Default::default() }.again(&r.failed);
        run(&mut again, Clash::Replace, &OK, &g);
        assert_eq!((d.read("b/films/1.txt").as_str(), d.at("a/films").exists()), ("un", false));
    }

    #[test]
    fn disque_plein_arrete_tout() {
        let d = Dir::new("plein");
        let r = d.go(&["a/note.txt", "a/films"], false, Clash::Skip, &Test { broken: "note", code: 112, lanes: 1, ..OK });
        assert_eq!((r.failed.len() + r.done, !r.failed.is_empty()), (3, true));
        let g = Gauge::default();
        let e = plan(&[d.at("a/note.txt")], &d.at("b"), false, &Test { room: 2, ..OK }, &g).unwrap_err();
        assert_eq!(e, Refusal::Room { need: 4, free: 2 });
    }

    #[test]
    fn dossier_dans_lui_meme() {
        let d = Dir::new("boucle");
        let g = Gauge::default();
        for to in ["a/films", "a/films/serie"] {
            for mv in [false, true] {
                assert_eq!(plan(&[d.at("a/films")], &d.at(to), mv, &OK, &g).unwrap_err(), Refusal::Inside("films".into()));
            }
        }
        let e = plan(&[d.at("a/absent")], &d.at("b"), false, &OK, &g).unwrap_err();
        assert!(matches!(e, Refusal::Unread(..)));
    }

    #[cfg(unix)]
    #[test]
    fn meme_fichier_par_deux_chemins() {
        let d = Dir::new("alias");
        std::os::unix::fs::symlink(d.at("a"), d.at("alias")).unwrap();
        fs::remove_dir(d.at("b")).unwrap();
        std::os::unix::fs::symlink(d.at("a"), d.at("b")).unwrap();
        let r = d.go(&["alias/note.txt"], true, Clash::Replace, &OK);
        assert_eq!((r.done, d.read("a/note.txt").as_str()), (0, "note"));
    }

    #[cfg(unix)]
    #[test]
    fn liens_signales_et_gardes() {
        let d = Dir::new("liens");
        std::os::unix::fs::symlink(d.at("a/note.txt"), d.at("a/films/lien")).unwrap();
        let g = Gauge::default();
        let mut p = plan(&[d.at("a/films")], &d.at("b"), true, &OK, &g).unwrap();
        assert_eq!(p.links, 1);
        run(&mut p, Clash::Skip, &OK, &g);
        assert!(there(&d.at("a/films/lien")).is_some() && d.at("b/films/1.txt").exists());
    }

    #[test]
    fn arret() {
        let d = Dir::new("arret");
        let g = Gauge::default();
        let mut p = plan(&[d.at("a/note.txt")], &d.at("b"), true, &OK, &g).unwrap();
        g.stop.store(true, Relaxed);
        let r = run(&mut p, Clash::Skip, &OK, &g);
        assert!(r.stopped && r.done == 0 && d.at("a/note.txt").exists() && !d.at("b/note.txt").exists());
    }

    #[test]
    fn vitesse() {
        let mut p = Pace::default();
        p.feed(0.0, 0);
        p.feed(1.0, 100 << 20);
        assert_eq!(p.speed, (100 << 20) as f32);
        assert_eq!(p.left(500 << 20).as_deref(), Some("5 s"));
        assert_eq!(p.left(100 << 30).as_deref(), Some("17 min 04 s"));
        assert_eq!(Pace::default().left(5), None);
    }
}
