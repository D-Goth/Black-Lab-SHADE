use std::cmp::Ordering;
use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::ConfigError;

// [GDT-01]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Proc {
    pub pid: u32,
    pub start: i64,
    pub file: String,
    pub path: String,
    pub title: String,
    pub maker: String,
    pub version: String,
    pub note: String,
    pub threads: u32,
    pub handles: u32,
    pub memory: u64,
    pub cpu: f32,
    pub read: f64,
    pub write: f64,
    pub gpu: f32,
    pub window: bool,
    pub session: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Col {
    Nom,
    #[default]
    Cpu,
    Memoire,
    Lecture,
    Ecriture,
    Gpu,
}

pub const COLS: [(Col, &str); 5] = [(Col::Cpu, "CPU"), (Col::Memoire, "Mémoire"), (Col::Lecture, "Lecture"), (Col::Ecriture, "Écriture"), (Col::Gpu, "GPU")];

impl Proc {
    pub fn name(&self) -> &str {
        if self.title.is_empty() { &self.file } else { &self.title }
    }

    pub fn value(&self, c: Col) -> f64 {
        match c {
            Col::Nom => 0.0,
            Col::Cpu => self.cpu as f64,
            Col::Memoire => self.memory as f64,
            Col::Lecture => self.read,
            Col::Ecriture => self.write,
            Col::Gpu => self.gpu as f64,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    App,
    Back,
    System,
}

impl Kind {
    pub fn label(self) -> &'static str {
        ["Applications", "Arrière-plan", "Windows"][self as usize]
    }
}

// [GDT-10]
pub fn engine(n: &str) -> String {
    let k: String = n.chars().filter(|c| c.is_alphabetic()).collect::<String>().to_lowercase();
    match k.as_str() {
        "d" => "3D".into(),
        "videodecode" => "Décodage vidéo".into(),
        "videoencode" => "Encodage vidéo".into(),
        "videocodec" => "Codec vidéo".into(),
        "videoprocessing" => "Traitement vidéo".into(),
        "copy" => "Copie".into(),
        k if k.contains("compute") => "Calcul".into(),
        _ => n.trim().into(),
    }
}

// [GDT-02]
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub key: String,
    pub name: String,
    pub file: String,
    pub path: String,
    pub kind: Kind,
    pub items: Vec<usize>,
    pub v: [f64; 5],
}

impl Group {
    pub fn value(&self, c: Col) -> f64 {
        COLS.iter().position(|x| x.0 == c).map_or(0.0, |i| self.v[i])
    }
}

fn home(path: &str) -> bool {
    let p = path.to_lowercase();
    p.is_empty() || p.get(1..).is_some_and(|r| r.starts_with(":\\windows\\"))
}

pub fn key_of(p: &Proc) -> String {
    if p.path.is_empty() { p.file.to_lowercase() } else { p.path.to_lowercase() }
}

fn order(a: f64, b: f64, down: bool) -> Ordering {
    if down { b.total_cmp(&a) } else { a.total_cmp(&b) }
}

// [GDT-03]
pub fn groups(all: &[Proc], by: Col, down: bool, query: &str) -> Vec<Group> {
    let q = query.trim().to_lowercase();
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut v: Vec<Group> = Vec::new();
    for (i, p) in all.iter().enumerate() {
        let key = key_of(p);
        let hit = q.is_empty() || p.pid.to_string() == q || [&p.file, &p.title, &p.path, &p.note].into_iter().any(|t| t.to_lowercase().contains(&q));
        if !hit {
            continue;
        }
        let n = *at.entry(key.clone()).or_insert_with(|| {
            v.push(Group { key, name: p.name().to_string(), file: p.file.clone(), path: p.path.clone(), kind: Kind::System, items: Vec::new(), v: [0.0; 5] });
            v.len() - 1
        });
        let g = &mut v[n];
        let kind = if p.window {
            Kind::App
        } else if home(&p.path) {
            Kind::System
        } else {
            Kind::Back
        };
        g.kind = if g.items.is_empty() { kind } else { g.kind.min(kind) };
        g.items.push(i);
        for (t, (c, _)) in g.v.iter_mut().zip(COLS) {
            *t += p.value(c);
        }
    }
    let name = |a: &str, b: &str| a.to_lowercase().cmp(&b.to_lowercase());
    v.sort_by(|a, b| {
        let same = name(&a.name, &b.name).then(a.key.cmp(&b.key));
        let by = match by {
            Col::Nom if down => same.reverse(),
            Col::Nom => same,
            c => order(a.value(c), b.value(c), down).then(same),
        };
        a.kind.cmp(&b.kind).then(by)
    });
    for g in &mut v {
        g.items.sort_by(|a, b| {
            let (a, b) = (&all[*a], &all[*b]);
            if by == Col::Nom { a.pid.cmp(&b.pid) } else { order(a.value(by), b.value(by), down).then(a.pid.cmp(&b.pid)) }
        });
    }
    v
}

fn comma(t: String) -> String {
    t.replace('.', ",")
}

// [GDT-04]
pub fn percent(v: f64) -> String {
    match v {
        v if v < 0.05 => "–".into(),
        v if v >= 99.95 => format!("{v:.0} %"),
        v => comma(format!("{v:.1} %")),
    }
}

pub fn size(b: f64) -> String {
    let m = b / 1_048_576.0;
    comma(if m >= 1000.0 { format!("{:.1} Go", m / 1024.0) } else { format!("{m:.1} Mo") })
}

pub fn rate(b: f64) -> String {
    let k = b / 1024.0;
    match k {
        k if k < 0.5 => "–".into(),
        k if k < 1000.0 => format!("{k:.0} Ko/s"),
        k if k < 1_024_000.0 => comma(format!("{:.1} Mo/s", k / 1024.0)),
        k => comma(format!("{:.1} Go/s", k / 1_048_576.0)),
    }
}

pub fn show(c: Col, v: f64) -> String {
    match c {
        Col::Memoire => size(v),
        Col::Lecture | Col::Ecriture => rate(v),
        _ => percent(v),
    }
}

// [GDT-05]
pub fn heat(c: Col, v: f64) -> f32 {
    (match c {
        Col::Nom => 0.0,
        Col::Cpu | Col::Gpu => (v / 40.0).sqrt(),
        Col::Memoire => (v / 4.3e9).sqrt(),
        Col::Lecture | Col::Ecriture => (v / 2.0e8).sqrt(),
    } as f32)
        .clamp(0.0, 1.0)
}

pub fn span(secs: u64) -> String {
    let (d, h, m) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60);
    match (d, h, m) {
        (0, 0, 0) => format!("{secs} s"),
        (0, 0, m) => format!("{m} min"),
        (0, h, m) => format!("{h} h {m:02}"),
        (d, h, _) => format!("{d} j {h} h"),
    }
}

// [GDT-06]
pub fn program(line: &str) -> String {
    let t = line.trim();
    if let Some(r) = t.strip_prefix('"') {
        return r.split('"').next().unwrap_or_default().to_string();
    }
    let low = t.to_lowercase();
    match low.find(".exe") {
        Some(i) if t.is_char_boundary(i + 4) => t[..i + 4].to_string(),
        _ => t.split_whitespace().next().unwrap_or_default().to_string(),
    }
}

// [GDT-07]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TasksConfig {
    pub fenetre: Option<[i32; 4]>,
    pub agrandie: bool,
    pub epingle: bool,
    pub tri: Col,
    pub decroissant: bool,
    pub historique: bool,
    pub jours: u32,
}

impl Default for TasksConfig {
    fn default() -> Self {
        Self { fenetre: None, agrandie: false, epingle: false, tri: Col::Cpu, decroissant: true, historique: false, jours: 30 }
    }
}

impl TasksConfig {
    pub fn load(p: &Path) -> Self {
        let mut c: Self = std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        c.jours = c.jours.clamp(1, 30);
        c.fenetre = c.fenetre.filter(|r| r[2] >= 400 && r[3] >= 300);
        c
    }

    pub fn save(&self, p: &Path) -> Result<(), ConfigError> {
        crate::config::write_json(self, p)
    }
}

// [GDT-08]
#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    End(Vec<(u32, i64)>),
    Service(Verb, String),
    Startup(bool, String, String),
    Task(bool, String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verb {
    Start,
    Stop,
    Again,
}

pub const PLACES: [&str; 3] = ["Run", "Run32", "StartupFolder"];

fn hexed(t: &str) -> String {
    t.bytes().map(|b| format!("{b:02x}")).collect()
}

fn unhexed(t: &str) -> Option<String> {
    if !t.len().is_multiple_of(2) || !t.is_ascii() || t.len() > 4000 {
        return None;
    }
    let b: Option<Vec<u8>> = (0..t.len()).step_by(2).map(|i| u8::from_str_radix(&t[i..i + 2], 16).ok()).collect();
    String::from_utf8(b?).ok().filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
}

impl Order {
    // [GDT-09]
    pub fn args(&self) -> String {
        let on = |b: &bool| if *b { "oui" } else { "non" };
        match self {
            Order::End(v) => format!("fin {}", v.iter().map(|(p, s)| format!("{p}:{s}")).collect::<Vec<_>>().join(",")),
            Order::Service(v, n) => format!("service {} {}", ["lancer", "arreter", "relancer"][*v as usize], hexed(n)),
            Order::Startup(b, place, n) => format!("demarrage {} {place} {}", on(b), hexed(n)),
            Order::Task(b, n) => format!("tache {} {}", on(b), hexed(n)),
        }
    }

    pub fn parse(a: &[String]) -> Option<Self> {
        let a: Vec<&str> = a.iter().map(String::as_str).collect();
        let on = |t: &str| match t {
            "oui" => Some(true),
            "non" => Some(false),
            _ => None,
        };
        match a.as_slice() {
            ["fin", v] => {
                let one = |t: &str| t.split_once(':').and_then(|(p, s)| Some((p.parse().ok()?, s.parse().ok()?)));
                v.split(',').map(one).collect::<Option<Vec<_>>>().map(Order::End)
            }
            ["service", v, n] => {
                let v = match *v {
                    "lancer" => Verb::Start,
                    "arreter" => Verb::Stop,
                    "relancer" => Verb::Again,
                    _ => return None,
                };
                Some(Order::Service(v, unhexed(n)?))
            }
            ["demarrage", b, place, n] if PLACES.contains(place) => Some(Order::Startup(on(b)?, place.to_string(), unhexed(n)?)),
            ["tache", b, n] => Some(Order::Task(on(b)?, unhexed(n)?)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: u32, path: &str, cpu: f32, memory: u64, window: bool) -> Proc {
        Proc { pid, path: path.into(), file: path.rsplit('\\').next().unwrap_or(path).into(), cpu, memory, window, ..Default::default() }
    }

    fn all() -> Vec<Proc> {
        vec![
            p(4, "System", 0.1, 100, false),
            p(10, "C:\\Apps\\chrome.exe", 1.0, 500, true),
            p(11, "C:\\Apps\\Chrome.exe", 3.0, 200, false),
            p(20, "D:\\jeu.exe", 40.0, 9000, true),
            p(30, "C:\\Windows\\System32\\svchost.exe", 0.0, 50, false),
            p(40, "C:\\Outils\\fond.exe", 0.0, 60, false),
        ]
    }

    #[test]
    fn regroupement_et_tri() {
        let mut a = all();
        a[0].path = String::new();
        let g = groups(&a, Col::Cpu, true, "");
        let names: Vec<&str> = g.iter().map(|g| g.file.as_str()).collect();
        assert_eq!(names, ["jeu.exe", "chrome.exe", "fond.exe", "System", "svchost.exe"]);
        assert_eq!((g[1].items.clone(), g[1].v[0], g[1].v[1]), (vec![2, 1], 4.0, 700.0));
        assert_eq!(g.iter().map(|g| g.kind).collect::<Vec<_>>(), [Kind::App, Kind::App, Kind::Back, Kind::System, Kind::System]);
        let g = groups(&a, Col::Memoire, false, "");
        assert_eq!((g[0].file.as_str(), g[0].items.clone()), ("chrome.exe", vec![2, 1]));
        assert_eq!(groups(&a, Col::Nom, false, "").first().map(|g| g.file.clone()).as_deref(), Some("chrome.exe"));
    }

    #[test]
    fn recherche() {
        let mut a = all();
        a[4].note = "Dnscache".into();
        assert_eq!(groups(&a, Col::Cpu, true, "dnsc").len(), 1);
        assert_eq!(groups(&a, Col::Cpu, true, "20")[0].file, "jeu.exe");
        assert_eq!(groups(&a, Col::Cpu, true, " APPS ")[0].items.len(), 2);
        assert!(groups(&a, Col::Cpu, true, "rien").is_empty());
    }

    #[test]
    fn valeurs_affichees() {
        assert_eq!([percent(0.0), percent(3.26), percent(100.0)], ["–", "3,3 %", "100 %"]);
        assert_eq!([size(1048576.0), size(1.4e9)], ["1,0 Mo", "1,3 Go"]);
        assert_eq!([rate(10.0), rate(4096.0), rate(3.0e6)], ["–", "4 Ko/s", "2,9 Mo/s"]);
        assert_eq!([span(12), span(720), span(18_720), span(1_000_800)], ["12 s", "12 min", "5 h 12", "11 j 14 h"]);
        assert_eq!((heat(Col::Cpu, 1e9), heat(Col::Memoire, 0.0)), (1.0, 0.0));
    }

    #[test]
    fn programme_d_une_commande() {
        assert_eq!(program("\"C:\\A b\\x.exe\" -y"), "C:\\A b\\x.exe");
        assert_eq!(program("C:\\Program Files\\x.EXE /s"), "C:\\Program Files\\x.EXE");
        assert_eq!(program("%windir%\\x.cmd /s"), "%windir%\\x.cmd");
        assert_eq!(program(""), "");
    }

    #[test]
    fn ordres_transmis_avec_les_droits() {
        let v = [
            Order::End(vec![(12, 133), (15, 9)]),
            Order::Service(Verb::Again, "Mon service & \"co\"".into()),
            Order::Startup(false, "Run32".into(), "Été".into()),
            Order::Task(true, "\\Dossier\\Tâche".into()),
        ];
        for o in v {
            let a: Vec<String> = o.args().split(' ').map(String::from).collect();
            assert_eq!(Order::parse(&a), Some(o));
        }
        for bad in ["fin", "fin 12", "fin a:b", "service effacer 61", "service lancer 6", "service lancer 0a", "demarrage oui Ailleurs 61", "tache peut 61", ""]
        {
            let a: Vec<String> = bad.split(' ').map(String::from).collect();
            assert_eq!(Order::parse(&a), None, "{bad}");
        }
    }
}
