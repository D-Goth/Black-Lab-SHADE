use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::{ConfigError, write_json};

// [PLN-01]
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DeskConfig {
    pub places: BTreeMap<String, (u16, u16)>,
    pub masquees: Option<bool>,
}

impl DeskConfig {
    pub fn load(p: &Path) -> Self {
        std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, p: &Path) -> Result<(), ConfigError> {
        write_json(self, p)
    }
}

// [PLN-02]
pub fn place(names: &[String], saved: &BTreeMap<String, (u16, u16)>, cols: u16, rows: u16) -> Vec<(u16, u16)> {
    let (cols, rows) = (cols.max(1), rows.max(1));
    let mut used = HashSet::new();
    let mut v: Vec<Option<(u16, u16)>> = names.iter().map(|n| saved.get(n).copied().filter(|p| p.0 < cols && p.1 < rows && used.insert(*p))).collect();
    let mut free = (0..u16::MAX).flat_map(|c| (0..rows).map(move |r| (c, r)));
    for p in v.iter_mut().filter(|p| p.is_none()) {
        *p = free.by_ref().find(|s| !used.contains(s));
    }
    v.into_iter().flatten().collect()
}

// [PLN-03]
#[derive(Debug, Default)]
pub struct Falls(Vec<u64>);

impl Falls {
    pub fn again(&mut self, now: u64) -> bool {
        self.0.push(now);
        self.0.retain(|t| now.saturating_sub(*t) <= 60);
        self.0.len() < 3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icones_du_bureau() {
        let n: Vec<String> = ["a", "b", "c", "d"].map(Into::into).into();
        assert_eq!(place(&n, &BTreeMap::new(), 5, 3), [(0, 0), (0, 1), (0, 2), (1, 0)]);
        let s = BTreeMap::from([("c".to_string(), (0, 0)), ("d".to_string(), (0, 0)), ("a".to_string(), (90, 0))]);
        assert_eq!(place(&n, &s, 5, 3), [(0, 1), (0, 2), (0, 0), (1, 0)]);
        assert_eq!(place(&n, &BTreeMap::new(), 1, 1).len(), 4);
    }

    #[test]
    fn trois_plantages_en_une_minute() {
        let mut f = Falls::default();
        assert!(f.again(100) && f.again(110) && !f.again(120));
        let mut f = Falls::default();
        assert!(f.again(0) && f.again(50) && f.again(100) && f.again(200));
    }
}
