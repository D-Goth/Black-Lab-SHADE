use std::collections::HashSet;
use std::path::PathBuf;

use shade_core::archive::steps;
use shade_core::files::{Entry, Sort, fold, place_name, sort};
use shade_core::net::{self, Spot};
use shade_core::ui::Edit;
use shade_core::views::View;

use super::scan::flat;

// [ONG-01]
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Loading,
    Ready,
    Failed(String, bool),
}

// [ONG-02]
pub struct Tab {
    pub path: PathBuf,
    pub back: Vec<PathBuf>,
    pub next: Vec<PathBuf>,
    pub all: Vec<Entry>,
    pub view: Vec<u32>,
    pub picked: HashSet<Box<str>>,
    pub focus: usize,
    pub anchor: usize,
    pub scroll: f32,
    pub aim: f32,
    pub filter: Edit,
    pub search: Option<String>,
    pub state: State,
    pub id: u64,
    pub fresh: Option<Vec<Entry>>,
    pub wanted: Option<String>,
    pub show: Option<View>,
    pub zip: Option<(PathBuf, String)>,
    pub twin: Option<Box<Tab>>,
    pub right: bool,
    kept: Option<Box<str>>,
}

impl Tab {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            back: Vec::new(),
            next: Vec::new(),
            all: Vec::new(),
            view: Vec::new(),
            picked: HashSet::new(),
            focus: 0,
            anchor: 0,
            scroll: 0.0,
            aim: 0.0,
            filter: Edit::default(),
            search: None,
            state: State::Loading,
            id: 0,
            fresh: None,
            wanted: None,
            show: None,
            zip: None,
            twin: None,
            right: false,
            kept: None,
        }
    }

    // [ONG-03]
    pub fn title(&self) -> String {
        if let Some(s) = &self.search {
            return format!("« {s} »");
        }
        if self.path.as_os_str().is_empty() {
            return "Ce PC".into();
        }
        let p = self.path.to_string_lossy();
        match net::spot(&p) {
            Spot::Net => "Réseau".into(),
            Spot::Bin => "Corbeille".into(),
            _ => self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| place_name(&p)),
        }
    }

    // [ONG-11]
    pub fn label(&self) -> String {
        match &self.twin {
            Some(t) if self.right => format!("{}  |  {}", t.title(), self.title()),
            Some(t) => format!("{}  |  {}", self.title(), t.title()),
            None => self.title(),
        }
    }

    // [ONG-12]
    pub fn flip(&mut self) -> bool {
        let Some(mut t) = self.twin.take() else { return false };
        t.right = !self.right;
        std::mem::swap(self, &mut t);
        self.twin = Some(t);
        true
    }

    // [ONG-13]
    pub fn picks(&self) -> Option<(PathBuf, Vec<Vec<String>>)> {
        let (zip, inner) = self.zip.as_ref()?;
        let base = steps(inner);
        let some = !self.picked.is_empty();
        if !some && base.is_empty() && self.filter.is_empty() && self.search.is_none() {
            return Some((zip.clone(), Vec::new()));
        }
        let v = self.view.iter().map(|i| &self.all[*i as usize]).filter(|e| !some || self.picked.contains(&e.name));
        Some((zip.clone(), v.map(|e| base.iter().cloned().chain(steps(&e.name)).collect()).collect()))
    }

    // [ONG-04]
    pub fn clear(&mut self) {
        self.all.clear();
        self.view.clear();
        self.picked.clear();
        (self.focus, self.anchor, self.scroll, self.aim) = (0, 0, 0.0, 0.0);
        self.fresh = None;
        self.state = State::Loading;
    }

    // [ONG-09]
    pub fn replace(&mut self, v: Vec<Entry>) {
        self.kept = self.current().map(|e| e.name.clone());
        self.view.clear();
        self.all = v;
        let names: HashSet<Box<str>> = self.all.iter().map(|e| e.name.clone()).filter(|n| self.picked.contains(n)).collect();
        self.picked = names;
    }

    // [ONG-05]
    pub fn arrange(&mut self, by: Sort, down: bool, hidden: bool) {
        let keep = self.kept.take().or_else(|| self.current().map(|e| e.name.clone()));
        sort(&mut self.all, by, down);
        let want = if self.search.is_some() { String::new() } else { fold(&self.filter.text()) };
        self.view.clear();
        self.view.extend((0..self.all.len() as u32).filter(|i| {
            let e = &self.all[*i as usize];
            (hidden || !e.hidden) && e.matches(&want)
        }));
        let target = self.wanted.as_deref().map(Into::into).or(keep);
        if let Some(i) = target.and_then(|n: Box<str>| self.find(&n)) {
            self.focus = i;
            if self.wanted.take().is_some() {
                self.only(i);
            }
        }
        self.focus = self.focus.min(self.view.len().saturating_sub(1));
        self.anchor = self.anchor.min(self.view.len().saturating_sub(1));
    }

    pub fn find(&self, n: &str) -> Option<usize> {
        self.view.iter().position(|i| &*self.all[*i as usize].name == n)
    }

    pub fn at(&self, row: usize) -> Option<&Entry> {
        self.view.get(row).and_then(|i| self.all.get(*i as usize))
    }

    pub fn current(&self) -> Option<&Entry> {
        self.at(self.focus)
    }

    pub fn full(&self, e: &Entry) -> PathBuf {
        self.path.join(&*e.name)
    }

    // [ONG-06]
    pub fn chosen(&self) -> Vec<PathBuf> {
        self.view.iter().map(|i| &self.all[*i as usize]).filter(|e| self.picked.contains(&e.name)).map(|e| self.full(e)).collect()
    }

    pub fn weigh(&self) -> (usize, u64) {
        let it = self.view.iter().map(|i| &self.all[*i as usize]).filter(|e| self.picked.contains(&e.name));
        it.fold((0, 0), |a, e| (a.0 + 1, a.1 + if e.dir { 0 } else { e.size }))
    }

    pub fn only(&mut self, i: usize) {
        self.picked.clear();
        if let Some(n) = self.at(i).map(|e| e.name.clone()) {
            self.picked.insert(n);
        }
        (self.focus, self.anchor) = (i, i);
    }

    // [ONG-07]
    pub fn pick(&mut self, i: usize, ctrl: bool, shift: bool) {
        if i >= self.view.len() {
            return;
        }
        if shift {
            if !ctrl {
                self.picked.clear();
            }
            for k in self.anchor.min(i)..=self.anchor.max(i) {
                if let Some(n) = self.at(k).map(|e| e.name.clone()) {
                    self.picked.insert(n);
                }
            }
            self.focus = i;
        } else if ctrl {
            if let Some(n) = self.at(i).map(|e| e.name.clone())
                && !self.picked.remove(&n)
            {
                self.picked.insert(n);
            }
            (self.focus, self.anchor) = (i, i);
        } else {
            self.only(i);
        }
    }

    pub fn everything(&mut self) {
        self.picked = self.view.iter().map(|i| self.all[*i as usize].name.clone()).collect();
    }

    // [ONG-08]
    pub fn parent(&self) -> Option<PathBuf> {
        if self.search.is_some() {
            return Some(self.path.clone());
        }
        net::parent(&self.path.to_string_lossy()).map(PathBuf::from)
    }

    // [ONG-10]
    pub fn flat(&self) -> bool {
        self.zip.is_some() || flat(&self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab() -> Tab {
        let mut t = Tab::new("C:\\x".into());
        t.all = ["b.txt", "a.txt", "C.txt", "d.txt"].iter().map(|n| Entry::new(n, 10, 0, false, *n == "d.txt", false)).collect();
        t.arrange(Sort::Nom, false, false);
        t
    }

    #[test]
    fn dossier_vide_par_une_suppression() {
        let e = |n: &str| Entry::new(n, 1, 0, false, false, false);
        let mut t = Tab::new("C:\\x".into());
        t.all = vec![e("a"), e("b"), e("c")];
        t.arrange(Sort::Nom, false, false);
        t.only(2);
        t.replace(vec![e("c"), e("a")]);
        t.arrange(Sort::Nom, false, false);
        assert_eq!((t.focus, t.chosen().len()), (1, 1), "l’élément choisi reste choisi");
        t.replace(Vec::new());
        t.arrange(Sort::Nom, false, false);
        assert!(t.current().is_none() && t.picked.is_empty() && t.focus == 0);
    }

    #[test]
    fn deux_volets_dans_un_onglet() {
        let mut t = tab();
        assert!(!t.flip());
        t.twin = Some(Box::new(Tab { right: true, ..Tab::new("D:\\y".into()) }));
        assert_eq!(t.label(), "x  |  y");
        assert!(t.flip());
        assert_eq!((t.title().as_str(), t.label().as_str(), t.right, t.twin.as_ref().unwrap().right), ("y", "x  |  y", true, false));
        t.flip();
        assert_eq!((t.title().as_str(), t.right, t.view.len()), ("x", false, 3));
    }

    #[test]
    fn choix_dans_une_archive() {
        let mut t = tab();
        assert_eq!(t.picks(), None);
        t.zip = Some(("C:\\a.zip".into(), String::new()));
        assert_eq!(t.picks().unwrap().1.len(), 0, "rien de choisi à la racine : toute l’archive");
        t.zip = Some(("C:\\a.zip".into(), "été".into()));
        assert_eq!(t.picks().unwrap().1.len(), 3);
        t.only(0);
        assert_eq!(t.picks().unwrap().1, [["été".to_string(), "a.txt".into()]]);
        assert!(t.flat());
    }

    #[test]
    fn selection() {
        let mut t = tab();
        assert_eq!(t.view.len(), 3);
        t.pick(0, false, false);
        t.pick(2, false, true);
        assert_eq!(t.weigh(), (3, 30));
        t.pick(1, true, false);
        assert_eq!(t.chosen(), [PathBuf::from("C:\\x").join("a.txt"), PathBuf::from("C:\\x").join("C.txt")]);
        t.pick(99, false, false);
        assert_eq!(t.weigh().0, 2);
    }

    #[test]
    fn le_tri_garde_l_element_courant() {
        let mut t = tab();
        t.pick(0, false, false);
        t.arrange(Sort::Nom, true, true);
        assert_eq!(&*t.current().unwrap().name, "a.txt");
        t.filter = Edit::new("zzz");
        t.arrange(Sort::Nom, false, true);
        assert!(t.current().is_none() && t.view.is_empty());
    }

    #[test]
    fn un_dossier_cree_est_choisi() {
        let mut t = tab();
        t.wanted = Some("b.txt".into());
        t.arrange(Sort::Nom, false, false);
        assert_eq!((t.focus, t.weigh().0), (1, 1));
    }
}
