use std::collections::HashMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const PACE: u32 = 5;
const HEAD: &[u8; 8] = b"SHADEH1\n";

// [HIS-01]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    pub at: u32,
    pub cpu: f32,
    pub mem: f32,
    pub disk: f32,
    pub gpu: f32,
    pub read: u32,
    pub write: u32,
    pub rx: u32,
    pub tx: u32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Busy {
    pub name: String,
    pub cpu: f32,
    pub memory: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fact {
    Start,
    Stop,
    Stuck(u16),
    Asleep(u16),
    Crash,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Day {
    pub points: Vec<Point>,
    pub tops: Vec<(u32, Vec<Busy>)>,
    pub facts: Vec<(u32, Fact)>,
}

// [HIS-02]
#[derive(Default)]
pub struct Names {
    ids: HashMap<String, u16>,
}

fn part(v: f32) -> [u8; 2] {
    ((v.clamp(0.0, 100.0) * 100.0) as u16).to_le_bytes()
}

pub fn point(p: &Point) -> Vec<u8> {
    let mut b = vec![1u8];
    b.extend(p.at.to_le_bytes());
    [p.cpu, p.mem, p.disk, p.gpu].iter().for_each(|v| b.extend(part(*v)));
    [p.read, p.write, p.rx, p.tx].iter().for_each(|v| b.extend(v.to_le_bytes()));
    b
}

pub fn fact(at: u32, f: Fact) -> Vec<u8> {
    let (k, n) = match f {
        Fact::Start => (0u8, 0u16),
        Fact::Stop => (1, 0),
        Fact::Stuck(n) => (2, n),
        Fact::Asleep(n) => (3, n),
        Fact::Crash => (4, 0),
    };
    let mut b = vec![4u8];
    b.extend(at.to_le_bytes());
    b.push(k);
    b.extend(n.to_le_bytes());
    b
}

impl Names {
    // [HIS-03]
    pub fn tops(&mut self, at: u32, v: &[Busy]) -> Vec<u8> {
        let mut b = Vec::new();
        let mut rows = Vec::new();
        for x in v.iter().take(255) {
            let mut n = x.name.as_str();
            while n.len() > 120 {
                n = &n[..(0..120).rev().find(|i| n.is_char_boundary(*i)).unwrap_or(0)];
            }
            let next = self.ids.len() as u16;
            if !self.ids.contains_key(n) {
                if next == u16::MAX {
                    continue;
                }
                self.ids.insert(n.to_string(), next);
                b.push(2);
                b.extend(next.to_le_bytes());
                b.push(n.len() as u8);
                b.extend(n.as_bytes());
            }
            rows.extend(self.ids[n].to_le_bytes());
            rows.extend(part(x.cpu));
            rows.extend(x.memory.to_le_bytes());
        }
        b.push(3);
        b.extend(at.to_le_bytes());
        b.push((rows.len() / 8) as u8);
        b.extend(rows);
        b
    }
}

struct Cursor<'a>(&'a [u8]);

impl Cursor<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (a, b) = self.0.split_at_checked(N)?;
        self.0 = b;
        a.try_into().ok()
    }
    fn byte(&mut self) -> Option<u8> {
        self.take::<1>().map(|b| b[0])
    }
    fn half(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }
    fn word(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    fn part(&mut self) -> Option<f32> {
        self.half().map(|v| v as f32 / 100.0)
    }
}

// [HIS-04]
pub fn read(b: &[u8]) -> Day {
    let mut d = Day::default();
    let Some(rest) = b.strip_prefix(HEAD) else { return d };
    let mut names: HashMap<u16, String> = HashMap::new();
    let mut c = Cursor(rest);
    while one(&mut c, &mut d, &mut names).is_some() {}
    d
}

fn one(c: &mut Cursor, d: &mut Day, names: &mut HashMap<u16, String>) -> Option<()> {
    match c.byte()? {
        1 => {
            let at = c.word()?;
            let [cpu, mem, disk, gpu] = [c.part()?, c.part()?, c.part()?, c.part()?];
            let [read, write, rx, tx] = [c.word()?, c.word()?, c.word()?, c.word()?];
            d.points.push(Point { at, cpu, mem, disk, gpu, read, write, rx, tx });
        }
        2 => {
            let (id, n) = (c.half()?, c.byte()? as usize);
            let (a, b) = c.0.split_at_checked(n)?;
            c.0 = b;
            names.insert(id, String::from_utf8_lossy(a).into_owned());
        }
        3 => {
            let (at, n) = (c.word()?, c.byte()?);
            let mut v = Vec::new();
            for _ in 0..n {
                let (id, cpu, memory) = (c.half()?, c.part()?, c.word()?);
                v.push(Busy { name: names.get(&id).cloned().unwrap_or_default(), cpu, memory });
            }
            d.tops.push((at, v));
        }
        4 => {
            let (at, k, n) = (c.word()?, c.byte()?, c.half()?);
            let f = match k {
                0 => Fact::Start,
                1 => Fact::Stop,
                2 => Fact::Stuck(n),
                3 => Fact::Asleep(n),
                4 => Fact::Crash,
                _ => return None,
            };
            d.facts.push((at, f));
        }
        _ => return None,
    }
    Some(())
}

// [HIS-05]
pub fn file(dir: &Path, day: u32) -> PathBuf {
    dir.join(format!("{day:06}.historique"))
}

pub fn days(dir: &Path) -> Vec<(u32, PathBuf, u64)> {
    let mut v: Vec<(u32, PathBuf, u64)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let n = (p.extension()? == "historique").then(|| p.file_stem()?.to_str()?.parse().ok())??;
            Some((n, p, e.metadata().ok()?.len()))
        })
        .collect();
    v.sort();
    v
}

pub fn append(p: &Path, b: &[u8]) -> io::Result<()> {
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p)?;
    if f.metadata()?.len() == 0 {
        f.write_all(HEAD)?;
    }
    f.write_all(b)
}

// [HIS-06]
pub fn prune(dir: &Path, today: u32, keep: u32, most: u64) {
    let v = days(dir);
    let mut total: u64 = v.iter().map(|d| d.2).sum();
    for (n, p, len) in v {
        if n + keep <= today || (total > most && n < today) {
            let _ = std::fs::remove_file(p);
            total -= len;
        }
    }
}

pub fn range(dir: &Path, from: u32, to: u32) -> Day {
    let mut d = Day::default();
    for (n, p, _) in days(dir) {
        if n >= from / 86_400 && n <= to / 86_400 {
            let x = std::fs::read(p).map(|b| read(&b)).unwrap_or_default();
            d.points.extend(x.points);
            d.tops.extend(x.tops);
            d.facts.extend(x.facts);
        }
    }
    let inside = |t: u32| t >= from && t <= to;
    d.points.retain(|p| inside(p.at));
    d.tops.retain(|p| inside(p.0));
    d.facts.retain(|p| inside(p.0));
    d
}

// [HIS-07]
pub fn unfinished(d: &Day) -> Option<u32> {
    let last = d.points.last().map(|p| p.at).max(d.facts.last().map(|f| f.0))?;
    (!matches!(d.facts.last(), Some((t, Fact::Stop)) if *t >= last)).then_some(last)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Metric {
    Cpu,
    Memory,
    Disk,
    Net,
    Gpu,
}

impl Point {
    pub fn value(&self, m: Metric) -> f32 {
        match m {
            Metric::Cpu => self.cpu,
            Metric::Memory => self.mem,
            Metric::Disk => self.disk,
            Metric::Net => (self.rx + self.tx) as f32,
            Metric::Gpu => self.gpu,
        }
    }
}

// [HIS-08]
pub fn plot(v: &[Point], m: Metric, from: u32, to: u32, n: usize) -> Vec<Option<(f32, f32)>> {
    let mut sum = vec![(0.0f32, 0.0f32, 0u32); n.max(1)];
    let wide = (to.saturating_sub(from)).max(1) as f64;
    for p in v.iter().filter(|p| p.at >= from && p.at <= to) {
        let i = (((p.at - from) as f64 / wide * n as f64) as usize).min(sum.len() - 1);
        let x = p.value(m);
        sum[i] = (sum[i].0 + x, sum[i].1.max(x), sum[i].2 + 1);
    }
    let mut out: Vec<Option<(f32, f32)>> = sum.into_iter().map(|(s, top, k)| (k > 0).then_some((s / k as f32, top))).collect();
    let reach = (PACE as f64 * 2.5 / wide * n as f64).ceil() as usize;
    let mut last: Option<usize> = None;
    for i in 0..out.len() {
        if out[i].is_some() {
            if let Some(a) = last.filter(|a| i - a > 1 && i - a <= reach) {
                let v = out[a];
                out[a + 1..i].fill(v);
            }
            last = Some(i);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(t: u32, cpu: f32) -> Point {
        Point { at: t, cpu, mem: 40.0, disk: 1.5, gpu: 3.0, read: 10, write: 20, rx: 30, tx: 40 }
    }

    fn busy(n: &str, cpu: f32) -> Busy {
        Busy { name: n.into(), cpu, memory: 1234 }
    }

    #[test]
    fn relecture_fidele() {
        let mut names = Names::default();
        let mut b = HEAD.to_vec();
        b.extend(fact(100, Fact::Start));
        b.extend(point(&at(105, 12.5)));
        b.extend(names.tops(105, &[busy("chrome.exe", 4.0), busy("été.exe", 1.0)]));
        let long = b.len();
        b.extend(names.tops(110, &[busy("été.exe", 2.0)]));
        assert_eq!(b.len() - long, 6 + 8);
        b.extend(fact(120, Fact::Stuck(9)));
        let d = read(&b);
        assert_eq!(d.points, [at(105, 12.5)]);
        assert_eq!(d.tops[1], (110, vec![busy("été.exe", 2.0)]));
        assert_eq!(d.facts, [(100, Fact::Start), (120, Fact::Stuck(9))]);
        for cut in 0..b.len() {
            assert!(read(&b[..cut]).points.len() <= 1);
        }
        b[8] = 99;
        assert_eq!(read(&b), Day::default());
        assert_eq!(read(b"autre chose"), Day::default());
    }

    #[test]
    fn noms_trop_longs() {
        let mut names = Names::default();
        let mut b = HEAD.to_vec();
        b.extend(names.tops(1, &[busy(&"é".repeat(200), 1.0)]));
        let n = &read(&b).tops[0].1[0].name;
        assert!(n.len() <= 120 && n.starts_with('é'));
    }

    #[test]
    fn conservation() {
        let d = std::env::temp_dir().join(format!("shade-historique-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for n in 10..20 {
            append(&file(&d, n), &point(&at(n * 86_400 + 60, 1.0))).unwrap();
        }
        std::fs::write(d.join("notes.txt"), "x").unwrap();
        assert_eq!(range(&d, 12 * 86_400, 13 * 86_400 + 100).points.len(), 2);
        prune(&d, 19, 5, u64::MAX);
        assert_eq!(days(&d).iter().map(|d| d.0).collect::<Vec<_>>(), [15, 16, 17, 18, 19]);
        prune(&d, 19, 30, 60);
        assert_eq!(days(&d).last().unwrap().0, 19);
        assert!(days(&d).len() < 5 && d.join("notes.txt").exists());
        for (_, p, _) in days(&d) {
            std::fs::remove_file(p).unwrap();
        }
        std::fs::remove_file(d.join("notes.txt")).unwrap();
        std::fs::remove_dir(d).unwrap();
    }

    #[test]
    fn arret_brutal() {
        let mut d = Day { points: vec![at(50, 1.0)], facts: vec![(10, Fact::Start)], ..Default::default() };
        assert_eq!(unfinished(&d), Some(50));
        d.facts.push((52, Fact::Stop));
        assert_eq!(unfinished(&d), None);
        assert_eq!(unfinished(&Day::default()), None);
    }

    #[test]
    fn courbe() {
        let v = [at(0, 10.0), at(5, 30.0), at(90, 50.0)];
        let p = plot(&v, Metric::Cpu, 0, 100, 10);
        assert_eq!(p[0], Some((20.0, 30.0)));
        assert_eq!((p[5], p[9]), (None, Some((50.0, 50.0))));
        let p = plot(&[at(0, 1.0), at(5, 2.0), at(10, 3.0)], Metric::Cpu, 0, 10, 100);
        assert!(p.iter().all(Option::is_some));
        assert_eq!(plot(&[], Metric::Net, 5, 5, 0), [None]);
    }
}
