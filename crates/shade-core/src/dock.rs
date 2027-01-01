use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::{ConfigError, write_json};
use crate::files::{fold, natural};

// [DCK-01]
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pin {
    pub nom: String,
    pub cible: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub programme: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub appid: String,
}

impl Pin {
    pub fn new(nom: &str, cible: &str) -> Self {
        Self { nom: nom.into(), cible: cible.into(), ..Default::default() }
    }

    pub fn is_web(&self) -> bool {
        crate::config::is_web_url(&self.cible)
    }
}

pub const FAVOURITES: usize = 18;
pub const ACROSS: usize = 6;

// [DCK-22]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    #[default]
    Bas,
    Haut,
    Gauche,
    Droite,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::Bas, Side::Haut, Side::Gauche, Side::Droite];

    pub fn label(self) -> &'static str {
        ["En bas", "En haut", "À gauche", "À droite"][self as usize]
    }

    pub fn flat(self) -> bool {
        matches!(self, Side::Bas | Side::Haut)
    }
}

// [DCK-23]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MenuSize {
    Compact,
    #[default]
    Normal,
    Grand,
}

impl MenuSize {
    pub const ALL: [MenuSize; 3] = [MenuSize::Compact, MenuSize::Normal, MenuSize::Grand];

    pub fn label(self) -> &'static str {
        ["Compacte", "Normale", "Grande"][self as usize]
    }

    pub fn rows(self, lines: usize, room: usize) -> usize {
        [6, 9, 13][self as usize].max(lines * 2 + 3).min(room.max(lines * 2 + 1))
    }
}

// [DCK-02]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DockConfig {
    pub remplacer_barre: bool,
    pub corbeille: bool,
    pub bulle_son: bool,
    pub touche_windows: bool,
    pub taille: f32,
    pub cote: Side,
    pub cacher: bool,
    pub menu: MenuSize,
    pub epingles: Option<Vec<Pin>>,
    pub ia: Vec<Pin>,
    pub favoris: Vec<Pin>,
    pub zone: Option<Vec<String>>,
    pub utilises: HashMap<String, u32>,
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            remplacer_barre: false,
            corbeille: true,
            bulle_son: true,
            touche_windows: true,
            taille: 36.0,
            cote: Side::Bas,
            cacher: false,
            menu: MenuSize::Normal,
            epingles: None,
            ia: vec![
                Pin::new("Claude", "https://claude.ai"),
                Pin::new("ChatGPT", "https://chatgpt.com"),
                Pin::new("Gemini", "https://gemini.google.com"),
                Pin::new("Le Chat", "https://chat.mistral.ai"),
            ],
            favoris: Vec::new(),
            zone: None,
            utilises: HashMap::new(),
        }
    }
}

impl DockConfig {
    // [DCK-20]
    pub fn favourite(&mut self, nom: &str, cible: &str) {
        match self.favoris.iter().position(|p| p.cible == cible) {
            Some(i) => {
                self.favoris.remove(i);
            }
            None if self.favoris.len() < FAVOURITES => self.favoris.push(Pin::new(nom, cible)),
            None => {}
        }
    }

    pub fn shift(&mut self, i: usize, right: bool) {
        let to = if right { i + 1 } else { i.wrapping_sub(1) };
        if i < self.favoris.len() && to < self.favoris.len() {
            self.favoris.swap(i, to);
        }
    }

    // [DCK-03]
    pub fn load(p: &Path) -> Result<Self, ConfigError> {
        match std::fs::read_to_string(p) {
            Ok(t) => Ok(serde_json::from_str::<Self>(t.trim_start_matches('\u{feff}'))?.sanitize()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn sanitize(mut self) -> Self {
        self.taille = if self.taille.is_finite() { self.taille.clamp(20.0, 72.0) } else { 36.0 };
        self.ia.retain(|p| !p.cible.is_empty());
        self.ia.truncate(30);
        if let Some(v) = &mut self.epingles {
            v.retain(|p| !p.cible.is_empty());
            v.truncate(60);
        }
        self
    }

    pub fn save(&self, p: &Path) -> Result<(), ConfigError> {
        write_json(self, p)
    }

    // [DCK-04]
    pub fn used(&mut self, id: &str) {
        let n = self.utilises.entry(id.to_string()).or_insert(0);
        *n = n.saturating_add(1);
    }
}

// [DCK-05]
pub fn pins_to_text(v: &[Pin]) -> String {
    v.iter().map(|p| format!("{} = {}", p.nom, p.cible)).collect::<Vec<_>>().join("\n")
}

pub fn pins_from_text(t: &str) -> Vec<Pin> {
    t.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(n, c)| Pin::new(n.trim(), c.trim().trim_matches('"')))
        .filter(|p| !p.nom.is_empty() && !p.cible.is_empty())
        .collect()
}

// [DCK-06]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Task {
    pub hwnd: isize,
    pub title: String,
    pub exe: String,
    pub appid: String,
}

impl Task {
    pub fn packaged(&self) -> bool {
        self.appid.contains('!') || self.appid.starts_with("shade:")
    }

    pub fn key(&self) -> String {
        if self.packaged() || self.exe.is_empty() { fold(&self.appid) } else { fold(&self.exe) }
    }
}

// [DCK-07]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Item {
    pub key: String,
    pub pin: Pin,
    pub pinned: Option<usize>,
    pub windows: Vec<(isize, String)>,
}

fn same(p: &Pin, t: &Task) -> bool {
    let eq = |a: &str, b: &str| !a.is_empty() && fold(a) == fold(b);
    eq(&p.appid, &t.appid) || !t.packaged() && eq(&p.programme, &t.exe)
}

// [DCK-08]
pub fn merge(pins: &[Pin], tasks: &[Task], order: &mut Vec<String>) -> Vec<Item> {
    let mut v: Vec<Item> =
        pins.iter().enumerate().map(|(i, p)| Item { key: format!("pin:{}", fold(&p.cible)), pin: p.clone(), pinned: Some(i), windows: Vec::new() }).collect();
    let n = v.len();
    let mut free: Vec<Item> = Vec::new();
    for t in tasks {
        let win = (t.hwnd, t.title.clone());
        if let Some(i) = v[..n].iter_mut().find(|i| same(&i.pin, t)) {
            i.windows.push(win);
            continue;
        }
        let key = t.key();
        if let Some(i) = free.iter_mut().find(|i| i.key == key) {
            i.windows.push(win);
            continue;
        }
        let cible = if t.appid.starts_with("shade:") {
            t.appid.clone()
        } else if t.packaged() || t.exe.is_empty() {
            format!("shell:AppsFolder\\{}", t.appid)
        } else {
            t.exe.clone()
        };
        let nom = Path::new(&t.exe.replace('\\', "/"))
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|_| !t.packaged())
            .unwrap_or(if t.appid.starts_with("shade:") { "Fichiers".into() } else { t.title.clone() });
        free.push(Item { key, pin: Pin { nom, cible, programme: t.exe.clone(), appid: t.appid.clone() }, pinned: None, windows: vec![win] });
    }
    order.retain(|k| free.iter().any(|i| i.key == *k));
    for i in free.iter().rev() {
        if !order.contains(&i.key) {
            order.push(i.key.clone());
        }
    }
    free.sort_by_key(|i| order.iter().position(|k| *k == i.key));
    v.extend(free);
    v
}

// [DCK-09]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Click {
    Launch,
    Show(isize),
    Minimize(isize),
    Choose,
}

pub fn click(windows: &[(isize, String)], front: isize, reduced: bool) -> Click {
    let inside = windows.iter().any(|w| w.0 == front);
    match windows {
        [] => Click::Launch,
        [w] if inside && !reduced => Click::Minimize(w.0),
        [_, _, ..] if inside => Click::Choose,
        [w, ..] => Click::Show(w.0),
    }
}

// [DCK-10]
pub fn slot(centers: &[f32], x: f32) -> usize {
    centers.iter().filter(|c| **c < x).count()
}

pub fn reorder<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from < v.len() {
        let t = v.remove(from);
        v.insert(to.min(v.len()), t);
    }
}

// [DCK-11]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct App {
    pub name: String,
    pub id: String,
    folded: String,
}

impl App {
    pub fn new(name: &str, id: &str) -> Self {
        Self { name: name.into(), id: id.into(), folded: fold(name) }
    }
}

// [DCK-12]
pub fn rank(apps: &[App], query: &str, used: &HashMap<String, u32>) -> Vec<usize> {
    let q = fold(query.trim());
    let score = |a: &App| -> Option<u8> {
        let f = &a.folded;
        let mut words = f.split(|c: char| !c.is_alphanumeric());
        if q.is_empty() || f.starts_with(&q) {
            Some(0)
        } else if words.any(|w| w.starts_with(&q)) {
            Some(1)
        } else if f.contains(&q) || q.split_whitespace().all(|w| f.contains(w)) {
            Some(2)
        } else {
            let initials: String = f.split_whitespace().filter_map(|w| w.chars().next()).collect();
            (q.len() > 1 && initials.starts_with(&q)).then_some(3)
        }
    };
    let mut v: Vec<(usize, u8, u32)> = apps.iter().enumerate().filter_map(|(i, a)| Some((i, score(a)?, used.get(&a.id).copied().unwrap_or(0)))).collect();
    v.sort_by(|a, b| a.1.cmp(&b.1).then(b.2.cmp(&a.2)).then_with(|| natural(&apps[a.0].folded, &apps[b.0].folded)));
    v.into_iter().map(|r| r.0).collect()
}

// [DCK-13]
pub fn is_noise(name: &str) -> bool {
    let f = fold(name);
    ["desinstall", "uninstall", "lisez-moi", "readme", "release notes"].iter().any(|n| f.contains(n))
}

// [DCK-14]
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct WinTap {
    down: bool,
    other: bool,
}

impl WinTap {
    pub fn key(&mut self, win: bool, press: bool) -> bool {
        match (win, press) {
            (true, true) if !self.down => (self.down, self.other) = (true, false),
            (true, false) => return std::mem::take(&mut self.down) && !self.other,
            (false, true) => self.other = true,
            _ => {}
        }
        false
    }

    pub fn held(&self) -> bool {
        self.down
    }

    pub fn mark(&mut self) {
        self.other = true;
    }
}

// [DCK-24]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Along {
    Start,
    Mid(i32),
    End,
}

pub fn beside(side: Side, bar: [i32; 4], m: [i32; 4], (w, h): (i32, i32), along: Along, gap: i32, edge: i32) -> (i32, i32) {
    let place = |at: i32, len: i32, size: i32, lo: i32, hi: i32| {
        let p = match along {
            Along::Start => at,
            Along::Mid(c) => c - size / 2,
            Along::End => at + len - size,
        };
        p.min(hi - size - edge).max(lo + edge)
    };
    let [x, y, bw, bh] = bar;
    match side {
        Side::Bas => (place(x, bw, w, m[0], m[2]), (y - h - gap).max(m[1])),
        Side::Haut => (place(x, bw, w, m[0], m[2]), y + bh + gap),
        Side::Gauche => (x + bw + gap, place(y, bh, h, m[1], m[3])),
        Side::Droite => (x - w - gap, place(y, bh, h, m[1], m[3])),
    }
}

// [DCK-25]
pub fn seat(side: Side, area: [i32; 4], m: [i32; 4], (w, h): (i32, i32), gap: i32) -> (i32, i32) {
    let (x, y) = (m[0] + (m[2] - m[0] - w) / 2, area[1] + (area[3] - area[1] - h) / 2);
    match side {
        Side::Bas => (x, area[3] - gap - h),
        Side::Haut => (x, area[1] + gap),
        Side::Gauche => (area[0] + gap, y),
        Side::Droite => (area[2] - gap - w, y),
    }
}

// [DCK-26]
pub fn left_free(side: Side, mut area: [i32; 4], bar: [i32; 4], gap: i32) -> [i32; 4] {
    match side {
        Side::Bas => area[3] = bar[1] - gap,
        Side::Haut => area[1] = bar[1] + bar[3] + gap,
        Side::Gauche => area[0] = bar[0] + bar[2] + gap,
        Side::Droite => area[2] = bar[0] - gap,
    }
    area
}

// [DCK-27]
pub fn tuck(side: Side, bar: [i32; 4], m: [i32; 4], part: f32) -> (i32, i32) {
    let go = |d: i32| (d as f32 * part).round() as i32;
    match side {
        Side::Bas => (0, go(m[3] - bar[1])),
        Side::Haut => (0, go(m[1] - bar[1] - bar[3])),
        Side::Gauche => (go(m[0] - bar[0] - bar[2]), 0),
        Side::Droite => (go(m[2] - bar[0]), 0),
    }
}

// [DCK-28]
pub fn cut(at: [i32; 4], off: (i32, i32), m: Option<[i32; 4]>) -> Option<([i32; 4], (i32, i32))> {
    let (x, y) = (at[0] + off.0, at[1] + off.1);
    let m = m.filter(|_| off != (0, 0)).unwrap_or([i32::MIN, i32::MIN, i32::MAX, i32::MAX]);
    let (l, t) = (x.max(m[0]), y.max(m[1]));
    let (w, h) = ((x + at[2]).min(m[2]) - l, (y + at[3]).min(m[3]) - t);
    (w > 0 && h > 0).then_some(([l, t, w, h], (l - x, t - y)))
}

// [DCK-29]
pub fn at_edge(side: Side, m: [i32; 4], bar: [i32; 4], (x, y): (i32, i32), band: i32) -> bool {
    if x < m[0] || y < m[1] || x >= m[2] || y >= m[3] {
        return false;
    }
    let near = match side {
        Side::Bas => m[3] - 1 - y,
        Side::Haut => y - m[1],
        Side::Gauche => x - m[0],
        Side::Droite => m[2] - 1 - x,
    };
    let (p, at, len) = if side.flat() { (x, bar[0], bar[2]) } else { (y, bar[1], bar[3]) };
    near < band && p >= at && p < at + len
}

// [DCK-30]
pub fn fit(want: [i32; 4], r: [i32; 4]) -> Option<[i32; 4]> {
    let over = [want[0] - r[0], want[1] - r[1], r[2] - want[2], r[3] - want[3]];
    let count = |d: i32| over.iter().filter(|o| **o == d).count();
    let d = over.into_iter().filter(|d| (0..=32).contains(d)).max_by_key(|d| (count(*d), -d)).filter(|d| count(*d) >= 2)?;
    let to = [want[0] - d, want[1] - d, want[2] + d, want[3] + d];
    (to != r).then_some(to)
}

// [DCK-31]
pub fn cell_at((x, y): (f32, f32), (w, h): (f32, f32), across: usize, n: usize) -> usize {
    let col = ((x / w).floor().max(0.0) as usize).min(across - 1);
    let row = (y / h).floor().max(0.0) as usize;
    (row * across + col).min(n.saturating_sub(1))
}

// [DCK-21]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Desktop,
    Full,
    Above,
    Window,
}

pub fn buried(stack: impl IntoIterator<Item = Layer>) -> bool {
    stack.into_iter().find(|l| *l != Layer::Above) == Some(Layer::Full)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(h: isize, exe: &str, appid: &str) -> Task {
        Task { hwnd: h, title: format!("f{h}"), exe: exe.into(), appid: appid.into() }
    }

    #[test]
    fn fenetres_rangees_par_application() {
        let mut p = Pin::new("Code", "C:\\Code.lnk");
        p.programme = "C:\\code.exe".into();
        let mut o = Vec::new();
        let host = "C:\\Windows\\ApplicationFrameHost.exe";
        let t =
            [task(1, "C:\\Code.exe", "vscode"), task(2, "D:\\été.exe", ""), task(3, "D:\\ÉTÉ.exe", ""), task(4, host, "Calc!App"), task(5, host, "Photo!App")];
        let v = merge(std::slice::from_ref(&p), &t, &mut o);
        assert_eq!(v.iter().map(|i| i.windows.len()).collect::<Vec<_>>(), [1, 1, 1, 2]);
        assert_eq!(v[1].pin.cible, "shell:AppsFolder\\Photo!App");
        let mut r = t.to_vec();
        r.reverse();
        let w = merge(&[p], &r, &mut o);
        assert_eq!(v.iter().map(|i| &i.key).collect::<Vec<_>>(), w.iter().map(|i| &i.key).collect::<Vec<_>>(), "l’ordre ne change pas avec le premier plan");
    }

    #[test]
    fn clics() {
        let w = |n: isize| (1..=n).map(|i| (i, String::new())).collect::<Vec<_>>();
        assert_eq!(click(&[], 0, false), Click::Launch);
        assert_eq!(click(&w(1), 1, false), Click::Minimize(1));
        assert_eq!(click(&w(1), 1, true), Click::Show(1));
        assert_eq!(click(&w(1), 9, false), Click::Show(1));
        assert_eq!(click(&w(2), 9, false), Click::Show(1));
        assert_eq!(click(&w(2), 2, false), Click::Choose);
    }

    #[test]
    fn recherche_d_applications() {
        let a: Vec<App> = ["Éditeur de texte", "Visual Studio Code", "Explorateur", "Codeur"].iter().map(|n| App::new(n, n)).collect();
        let mut u = HashMap::new();
        assert_eq!(rank(&a, "code", &u), [3, 1]);
        assert_eq!(rank(&a, "edit", &u), [0]);
        assert_eq!(rank(&a, "vsc", &u), [1]);
        assert!(rank(&a, "zzz", &u).is_empty());
        u.insert("Visual Studio Code".into(), 4);
        assert_eq!(rank(&a, "", &u), [1, 3, 0, 2]);
    }

    #[test]
    fn touche_windows_seule() {
        let mut t = WinTap::default();
        assert!(!t.key(true, true) && !t.key(true, true) && t.key(true, false));
        assert!(!t.key(true, true) && !t.key(false, true) && !t.key(false, false) && !t.key(true, false));
        t.key(true, true);
        t.mark();
        assert!(!t.key(true, false));
        assert!(!t.key(true, false));
    }

    #[test]
    fn listes_et_ordre() {
        let v = pins_from_text("Claude = https://claude.ai\n\nrien\nLocal = \"C:\\ia.exe\" ");
        assert_eq!(v.len(), 2);
        assert_eq!(pins_from_text(&pins_to_text(&v)), v);
        assert_eq!(pins_from_text("A = https://x.fr/?a=1")[0].cible, "https://x.fr/?a=1");
        let mut o = vec![0, 1, 2, 3];
        reorder(&mut o, 0, slot(&[20.0, 30.0, 40.0], 35.0));
        assert_eq!(o, [1, 2, 0, 3]);
        assert!(is_noise("Désinstaller Truc") && !is_noise("Steam"));
        let d: DockConfig = serde_json::from_str("{\"taille\": 500}").unwrap();
        assert_eq!(d.sanitize().taille, 72.0);
    }

    #[test]
    fn la_barre_reste_sous_un_plein_ecran() {
        use Layer::*;
        assert!(buried([Full, Window, Desktop]));
        assert!(buried([Above, Full, Desktop]));
        assert!(!buried([Window, Full, Desktop]));
        assert!(!buried([Desktop, Full]));
        assert!(!buried([Above]) && !buried([]));
    }

    const M: [i32; 4] = [0, 0, 1920, 1080];

    fn bar(side: Side) -> [i32; 4] {
        let (w, h) = if side.flat() { (600, 58) } else { (58, 600) };
        let (x, y) = seat(side, M, M, (w, h), 8);
        [x, y, w, h]
    }

    #[test]
    fn barre_sur_les_quatre_bords() {
        assert_eq!(Side::ALL.map(bar), [[660, 1014, 600, 58], [660, 8, 600, 58], [8, 240, 58, 600], [1854, 240, 58, 600]]);
        assert_eq!(Side::ALL.map(|s| left_free(s, M, bar(s), 8)), [[0, 0, 1920, 1006], [0, 74, 1920, 1080], [74, 0, 1920, 1080], [0, 0, 1846, 1080]]);
        let go = |s, a| beside(s, bar(s), M, (400, 300), a, 10, 8);
        assert_eq!(Side::ALL.map(|s| go(s, Along::Start)), [(660, 704), (660, 76), (76, 240), (1444, 240)]);
        assert_eq!(go(Side::Bas, Along::Mid(100)), (8, 704));
        assert_eq!(go(Side::Droite, Along::End), (1444, 540));
        assert_eq!(beside(Side::Bas, bar(Side::Bas), M, (400, 2000), Along::Start, 10, 8).1, 0);
    }

    #[test]
    fn barre_cachee_au_bord() {
        for s in Side::ALL {
            let b = bar(s);
            assert_eq!(cut(b, tuck(s, b, M, 0.0), Some(M)), Some((b, (0, 0))));
            assert_eq!(cut(b, tuck(s, b, M, 1.0), Some(M)), None, "{s:?}");
            let (v, from) = cut(b, tuck(s, b, M, 0.5), Some(M)).unwrap();
            assert!(v[0] >= 0 && v[1] >= 0 && v[0] + v[2] <= 1920 && v[1] + v[3] <= 1080);
            assert_eq!(from != (0, 0), matches!(s, Side::Haut | Side::Gauche));
        }
        assert!(at_edge(Side::Bas, M, bar(Side::Bas), (900, 1079), 3) && !at_edge(Side::Bas, M, bar(Side::Bas), (900, 1070), 3));
        assert!(!at_edge(Side::Bas, M, bar(Side::Bas), (20, 1079), 3) && !at_edge(Side::Bas, M, bar(Side::Bas), (900, 1080), 3));
        assert!(at_edge(Side::Haut, M, bar(Side::Haut), (900, 0), 3) && at_edge(Side::Droite, M, bar(Side::Droite), (1919, 500), 3));
    }

    #[test]
    fn fenetres_agrandies_suivent_la_barre() {
        let (bas, gauche) = ([0, 0, 1920, 1006], [74, 0, 1920, 1080]);
        assert_eq!(fit(gauche, [-8, -8, 1928, 1014]), Some([66, -8, 1928, 1088]));
        assert_eq!(fit(bas, [66, -8, 1928, 1088]), Some([-8, -8, 1928, 1014]));
        assert_eq!(fit(bas, [-8, -8, 1928, 1004]), Some([-8, -8, 1928, 1014]));
        assert_eq!(fit(bas, [-8, -8, 1928, 1014]), None);
        assert_eq!(fit(bas, [0, 0, 1920, 1080]), Some([0, 0, 1920, 1006]));
        assert_eq!(fit(bas, [200, 300, 900, 800]), None);
    }

    #[test]
    fn hauteur_du_menu_et_favoris() {
        let rows = |s: MenuSize, l| s.rows(l, 30);
        assert_eq!(MenuSize::ALL.map(|s| rows(s, 0)), [6, 9, 13]);
        assert_eq!((rows(MenuSize::Compact, 3), MenuSize::Grand.rows(0, 8), MenuSize::Grand.rows(3, 2)), (9, 8, 7));
        let at = |x, y| cell_at((x, y), (70.0, 88.0), 6, 8);
        assert_eq!([at(-5.0, -5.0), at(75.0, 10.0), at(900.0, 10.0), at(10.0, 100.0), at(300.0, 400.0)], [0, 1, 5, 6, 7]);
        let d: DockConfig = serde_json::from_str(r#"{"cote":"gauche","cacher":true,"menu":"grand"}"#).unwrap();
        assert_eq!((d.cote, d.cacher, d.menu), (Side::Gauche, true, MenuSize::Grand));
    }
}
