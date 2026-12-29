use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::config::is_web_url;

pub const KEPT: usize = 30;

// [SUR-01]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub nom: String,
    pub adresse: String,
}

// [SUR-02]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Watch {
    pub cibles: Vec<Target>,
    pub minutes: u32,
}

impl Default for Watch {
    fn default() -> Self {
        Self { cibles: Vec::new(), minutes: 5 }
    }
}

// [SUR-03]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe {
    Web(String),
    Port(String, u16),
}

// [SUR-04]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Health {
    Up,
    Warn,
    Down,
    #[default]
    Unknown,
}

// [SUR-05]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Site {
    pub target: String,
    pub name: String,
    pub health: Health,
    pub note: String,
    pub past: VecDeque<Health>,
}

pub fn probe(a: &str) -> Option<Probe> {
    if is_web_url(a) {
        return Some(Probe::Web(a.into()));
    }
    if a.contains("://") || a.is_empty() || a.len() > 200 || !a.chars().all(|c| c.is_ascii_alphanumeric() || "-._:/".contains(c)) {
        return None;
    }
    match a.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() && !h.contains([':', '/']) => Some(Probe::Port(h.into(), p.parse().ok().filter(|p| *p > 0)?)),
        Some(_) => None,
        None => Some(Probe::Web(format!("https://{a}"))),
    }
}

// [SUR-06]
pub fn from_text(t: &str) -> (Vec<Target>, Vec<String>) {
    let (mut v, mut bad): (Vec<Target>, Vec<String>) = Default::default();
    for l in t.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (n, a) = l.split_once(" = ").or_else(|| l.split_once('=').filter(|(n, _)| !n.contains("://"))).unwrap_or(("", l));
        let (n, a) = (n.trim(), a.trim());
        if probe(a).is_none() {
            bad.push(l.into());
            continue;
        }
        if v.iter().all(|t| t.adresse != a) {
            v.push(Target { nom: if n.is_empty() { short(a) } else { n.chars().take(60).collect() }, adresse: a.into() });
        }
    }
    v.truncate(20);
    (v, bad)
}

pub fn to_text(v: &[Target]) -> String {
    v.iter().map(|t| format!("{} = {}", t.nom, t.adresse)).collect::<Vec<_>>().join("\n")
}

fn short(a: &str) -> String {
    let a = a.split_once("://").map_or(a, |x| x.1);
    a.trim_start_matches("www.").trim_end_matches('/').to_string()
}

// [SUR-07]
pub fn judge(code: u32) -> Health {
    match code {
        200..=399 | 401 | 403 => Health::Up,
        400..=499 => Health::Warn,
        _ => Health::Down,
    }
}

impl Site {
    // [SUR-08]
    pub fn push(&mut self, h: Health, note: String) {
        (self.health, self.note) = (h, note);
        self.past.push_back(h);
        while self.past.len() > KEPT {
            self.past.pop_front();
        }
    }
}

pub fn summary(v: &[Site]) -> (usize, usize) {
    (v.iter().filter(|s| s.health == Health::Up).count(), v.iter().filter(|s| s.health == Health::Down).count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adresses_a_surveiller() {
        assert_eq!(probe("https://black-lab.fr/"), Some(Probe::Web("https://black-lab.fr/".into())));
        assert_eq!(probe("black-lab.fr"), Some(Probe::Web("https://black-lab.fr".into())));
        assert_eq!(probe("192.168.1.164:5432"), Some(Probe::Port("192.168.1.164".into(), 5432)));
        for a in ["", "ftp://x", "file:///c:/", "a b", "nas:0", "nas:99999", ":80", "a:b:1", "javascript:alert(1)"] {
            assert_eq!(probe(a), None, "{a}");
        }
    }

    #[test]
    fn liste_en_texte() {
        let (v, bad) = from_text(
            "Site = https://black-lab.fr/?a=b\n\nhttps://www.exemple.fr/\nNAS=192.168.1.164:445\nftp://non\nhttps://x.fr/?a=b\nhttps://www.exemple.fr/",
        );
        assert_eq!(v.iter().map(|t| t.nom.as_str()).collect::<Vec<_>>(), ["Site", "exemple.fr", "NAS", "x.fr/?a=b"]);
        assert_eq!((v[0].adresse.as_str(), bad), ("https://black-lab.fr/?a=b", vec!["ftp://non".to_string()]));
        assert_eq!(from_text(&to_text(&v)).0, v);
    }

    #[test]
    fn etat_et_historique() {
        assert_eq!([200, 302, 401, 404, 500, 0].map(judge), [Health::Up, Health::Up, Health::Up, Health::Warn, Health::Down, Health::Down]);
        let mut s = Site::default();
        (0..50).for_each(|i| s.push(if i == 49 { Health::Down } else { Health::Up }, String::new()));
        assert_eq!((s.past.len(), s.health, summary(&[s.clone()])), (KEPT, Health::Down, (0, 1)));
    }
}
