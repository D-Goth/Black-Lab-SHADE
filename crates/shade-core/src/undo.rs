use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::bin::Gone;
use crate::files::fold;
use crate::transfer::{Report, Step};

pub const MOST: usize = 100_000;
const DEEP: usize = 40;

// [ANU-01]
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub path: PathBuf,
    pub size: u64,
    pub at: Option<SystemTime>,
}

impl Made {
    pub fn read(p: &Path) -> Option<Self> {
        let m = fs::symlink_metadata(p).ok().filter(|m| !m.is_dir())?;
        Some(Self { path: p.into(), size: m.len(), at: m.modified().ok() })
    }

    fn same(&self) -> bool {
        Self::read(&self.path).as_ref() == Some(self)
    }
}

// [ANU-02]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trip {
    pub dirs: Vec<(PathBuf, PathBuf)>,
    pub fresh: Vec<PathBuf>,
    pub steps: Vec<Step>,
    pub made: Vec<Made>,
    pub replaced: usize,
}

impl Trip {
    pub fn add(&mut self, r: &mut Report) {
        self.fresh.append(&mut r.fresh);
        for s in r.made.drain(..) {
            if s.0.taken {
                self.replaced += 1;
            } else {
                self.made.extend(s.1);
                self.steps.push(s.0);
            }
        }
    }

    pub fn empty(&self) -> bool {
        self.steps.is_empty() && self.fresh.is_empty() && self.replaced == 0
    }

    fn weight(&self) -> usize {
        self.dirs.len() + self.steps.len() + self.made.len()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Deed {
    Moved(Trip),
    Made(Trip),
    Thrown(Vec<PathBuf>, u64),
    Fixed(&'static str),
}

impl Deed {
    fn weight(&self) -> usize {
        match self {
            Deed::Moved(t) | Deed::Made(t) => t.weight(),
            Deed::Thrown(v, _) => v.len(),
            Deed::Fixed(_) => 0,
        }
    }
}

// [ANU-03]
#[derive(Debug, Default)]
pub struct Pile(Vec<(String, Deed)>);

impl Pile {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    pub fn push(&mut self, name: String, d: Deed) {
        let d = if d.weight() > MOST { Deed::Fixed("Il y a trop de fichiers pour revenir en arrière.") } else { d };
        self.0.push((name, d));
        while self.0.len() > DEEP || self.0.iter().map(|d| d.1.weight()).sum::<usize>() > MOST {
            self.0.remove(0);
        }
    }

    pub fn pop(&mut self) -> Option<(String, Deed)> {
        self.0.pop()
    }

    pub fn last(&self) -> Option<&str> {
        self.0.last().map(|d| d.0.as_str())
    }
}

// [ANU-04]
#[derive(Debug, Default, PartialEq)]
pub struct Sweep {
    pub trash: Vec<PathBuf>,
    pub kept: usize,
}

pub fn sweep(t: &Trip) -> Sweep {
    let known: HashMap<&Path, &Made> = t.made.iter().map(|m| (m.path.as_path(), m)).collect();
    let fresh: HashSet<&Path> = t.fresh.iter().map(PathBuf::as_path).collect();
    let mut s = Sweep::default();
    let mut whole: Vec<&Path> = Vec::new();
    for d in t.fresh.iter().filter(|d| d.parent().is_none_or(|p| !fresh.contains(p)) && d.is_dir()) {
        if pure(d, &known, &fresh) {
            whole.push(d);
        }
    }
    s.trash.extend(whole.iter().map(|d| d.to_path_buf()));
    for m in t.made.iter().filter(|m| !whole.iter().any(|d| m.path.starts_with(d))) {
        if m.same() {
            s.trash.push(m.path.clone());
        } else if fs::symlink_metadata(&m.path).is_ok() {
            s.kept += 1;
        }
    }
    s
}

fn pure(d: &Path, known: &HashMap<&Path, &Made>, fresh: &HashSet<&Path>) -> bool {
    let mut todo = vec![d.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(list) = fs::read_dir(&d) else { return false };
        for e in list {
            let Ok(p) = e.map(|e| e.path()) else { return false };
            if fresh.contains(p.as_path()) && fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir()) {
                todo.push(p);
            } else if !known.get(p.as_path()).is_some_and(|m| m.same()) {
                return false;
            }
        }
    }
    true
}

// [ANU-05]
pub fn lost(want: &[PathBuf], since: u64, all: &[Gone]) -> (Vec<usize>, usize) {
    let mut near: HashMap<String, usize> = HashMap::new();
    for (i, g) in all.iter().enumerate().filter(|(_, g)| g.time >= since) {
        let at = near.entry(fold(&g.from)).or_insert(i);
        if g.time > all[*at].time {
            *at = i;
        }
    }
    let v: Vec<usize> = want.iter().filter_map(|p| near.get(&fold(&p.to_string_lossy())).copied()).collect();
    let missing = want.len() - v.len();
    (v, missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("shade-annuler-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("neuf/sous")).unwrap();
        fs::create_dir_all(d.join("ancien")).unwrap();
        for p in ["neuf/a", "neuf/sous/b", "ancien/c", "ancien/vieux"] {
            fs::write(d.join(p), p).unwrap();
        }
        d
    }

    fn trip(d: &Path) -> Trip {
        let made = ["neuf/a", "neuf/sous/b", "ancien/c"].iter().filter_map(|p| Made::read(&d.join(p))).collect();
        Trip { fresh: vec![d.join("neuf"), d.join("neuf/sous")], made, ..Default::default() }
    }

    #[test]
    fn seulement_ce_qui_a_ete_copie() {
        let d = scene("pur");
        assert_eq!(sweep(&trip(&d)), Sweep { trash: vec![d.join("neuf"), d.join("ancien/c")], kept: 0 });
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn garde_ce_qui_a_change_ou_a_ete_ajoute() {
        let d = scene("change");
        let t = trip(&d);
        fs::write(d.join("neuf/sous/b"), "modifié depuis").unwrap();
        assert_eq!(sweep(&t), Sweep { trash: vec![d.join("neuf/a"), d.join("ancien/c")], kept: 1 });
        let d2 = scene("ajout");
        let t = trip(&d2);
        fs::write(d2.join("neuf/sous/perso"), "à garder").unwrap();
        let s = sweep(&t);
        assert_eq!(s.trash, [d2.join("neuf/a"), d2.join("neuf/sous/b"), d2.join("ancien/c")]);
        fs::remove_file(d2.join("ancien/c")).unwrap();
        assert_eq!((sweep(&t).trash.len(), sweep(&t).kept), (2, 0));
        fs::remove_dir_all(d).unwrap();
        fs::remove_dir_all(d2).unwrap();
    }

    #[test]
    fn retrouve_dans_la_corbeille() {
        let g = |from: &str, time| Gone { size: 1, time, from: from.into() };
        let all = [g("C:\\a.txt", 5), g("C:\\A.txt", 20), g("C:\\a.txt", 15), g("C:\\b", 3)];
        assert_eq!(lost(&["C:\\a.txt".into(), "C:\\b".into()], 10, &all), (vec![1], 1));
    }

    #[test]
    fn pile_bornee() {
        let mut p = Pile::default();
        (0..60).for_each(|i| p.push(i.to_string(), Deed::Fixed("")));
        assert_eq!((p.0.len(), p.last()), (DEEP, Some("59")));
        p.push("gros".into(), Deed::Thrown(vec![PathBuf::new(); MOST + 1], 0));
        assert!(matches!(p.pop(), Some((n, Deed::Fixed(_))) if n == "gros"));
        p.push("un".into(), Deed::Thrown(vec![PathBuf::new(); MOST], 0));
        p.push("deux".into(), Deed::Thrown(vec![PathBuf::new(); 10], 0));
        assert_eq!((p.0.len(), p.last()), (1, Some("deux")));
    }
}
