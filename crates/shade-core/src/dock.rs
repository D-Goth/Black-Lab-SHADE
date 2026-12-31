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

// [DCK-02]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DockConfig {
    pub remplacer_barre: bool,
    pub corbeille: bool,
    pub bulle_son: bool,
    pub touche_windows: bool,
    pub taille: f32,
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
}
