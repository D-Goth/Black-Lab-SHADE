use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::{ConfigError, write_json};
use crate::files::natural;
use crate::viewer::viewable;

// [FND-01]
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Wallpaper {
    pub path: String,
    pub position: i32,
    pub color: u32,
}

// [FND-02]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reel {
    pub actif: bool,
    pub dossier: String,
    pub minutes: u32,
    pub melange: bool,
    pub par_ecran: bool,
    pub derniere: String,
}

impl Default for Reel {
    fn default() -> Self {
        Self { actif: false, dossier: String::new(), minutes: 30, melange: true, par_ecran: true, derniere: String::new() }
    }
}

// [FND-03]
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Walls {
    pub ecrans: BTreeMap<String, Wallpaper>,
    pub empreinte: String,
    pub a_transmettre: bool,
    pub diaporama: Reel,
}

impl Walls {
    pub fn load(p: &Path) -> Self {
        let mut w: Self = std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        w.diaporama.minutes = w.diaporama.minutes.clamp(1, 1440);
        w
    }

    pub fn save(&self, p: &Path) -> Result<(), ConfigError> {
        write_json(self, p)
    }

    // [FND-04]
    pub fn known(&self, screen: &str, mark: &str) -> Option<&Wallpaper> {
        self.ecrans.get(screen).filter(|_| self.a_transmettre || self.empreinte == mark)
    }
}

pub fn style(position: i32) -> (&'static str, &'static str) {
    match position {
        0 => ("0", "0"),
        1 => ("0", "1"),
        2 => ("2", "0"),
        3 => ("6", "0"),
        5 => ("22", "0"),
        _ => ("10", "0"),
    }
}

pub fn position(style: &str, tile: &str) -> i32 {
    match (style.trim(), tile.trim()) {
        (_, "1") => 1,
        ("0", _) => 0,
        ("2", _) => 2,
        ("6", _) => 3,
        ("22", _) => 5,
        _ => 4,
    }
}

// [FND-05]
pub fn usable(name: &str) -> bool {
    let e = name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    viewable(name) && !matches!(e.as_str(), "gif" | "ico" | "dds")
}

pub fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.retain(|n| usable(n));
    v.sort_by(|a, b| natural(a, b));
    v
}

// [FND-06]
pub fn next<'a>(all: &'a [String], last: &str, taken: &[&str], dice: Option<u64>) -> Option<&'a String> {
    let from = all.iter().position(|n| n == last).map_or(0, |i| i + 1);
    let turn = all.iter().cycle().skip(from).take(all.len());
    let good: Vec<&String> = turn.clone().filter(|n| *n != last && !taken.contains(&n.as_str())).collect();
    match dice {
        Some(d) if !good.is_empty() => {
            let mixed = d.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29) >> 8;
            good.get((mixed % good.len() as u64) as usize).copied()
        }
        _ => good.first().copied().or(turn.clone().next()),
    }
}

// [FND-07]
pub fn mark(parts: &[Vec<u8>]) -> String {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for p in parts {
        for b in p.iter().chain(&[0xFF, 0x00]) {
            h = (h ^ *b as u64).wrapping_mul(0x0100_0000_01B3);
        }
    }
    format!("{h:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suite_du_diaporama() {
        let all = sorted(["b 10.jpg", "b 2.png", "note.txt", "a.webp", "z.gif"].map(String::from).into());
        assert_eq!(all, ["a.webp", "b 2.png", "b 10.jpg"]);
        assert_eq!(next(&all, "", &[], None).unwrap(), "a.webp");
        assert_eq!(next(&all, "b 10.jpg", &[], None).unwrap(), "a.webp");
        assert_eq!(next(&all, "a.webp", &["b 2.png"], None).unwrap(), "b 10.jpg");
        let seen: std::collections::HashSet<_> = (0..200).map(|d| next(&all, "a.webp", &[], Some(d)).unwrap().clone()).collect();
        assert_eq!(seen.len(), 2);
        assert_eq!(next(&all[..1], "a.webp", &["a.webp"], Some(3)).unwrap(), "a.webp");
        assert_eq!(next(&[], "", &[], None), None);
    }

    #[test]
    fn souvenir_valable_tant_que_windows_n_a_pas_change() {
        let mut w = Walls { empreinte: "x".into(), ..Default::default() };
        w.ecrans.insert("A".into(), Wallpaper { path: "p".into(), ..Default::default() });
        assert!(w.known("A", "x").is_some() && w.known("A", "y").is_none() && w.known("B", "x").is_none());
        w.a_transmettre = true;
        assert!(w.known("A", "y").is_some());
        assert!((0..6).all(|p| {
            let (s, t) = style(p);
            position(s, t) == p
        }));
        assert_ne!(mark(&[vec![1], vec![2]]), mark(&[vec![1, 2]]));
    }
}
