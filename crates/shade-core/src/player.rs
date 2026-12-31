use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::ConfigError;
use crate::files::{Family, extension, family};
use crate::ui::Box2;

// [LEC-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Audio,
    Video,
}

pub fn kind(name: &str) -> Option<Kind> {
    match family(extension(name)) {
        Family::Audio => Some(Kind::Audio),
        Family::Video => Some(Kind::Video),
        _ => match extension(name).to_ascii_lowercase().as_str() {
            "m2ts" | "mts" | "mpeg" | "vob" | "ogv" | "3gp" | "divx" | "asf" => Some(Kind::Video),
            "ac3" | "dts" | "ape" | "wv" | "mka" | "aif" => Some(Kind::Audio),
            _ => None,
        },
    }
}

// [LEC-02]
pub fn stream(name: &str, head: &[u8]) -> bool {
    !extension(name).eq_ignore_ascii_case("ts") || head.first() == Some(&0x47)
}

// [LEC-03]
pub fn clock(s: f64) -> String {
    let s = if s.is_finite() { s.max(0.0) as u64 } else { 0 };
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

// [LEC-04]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    pub volume: f32,
    pub muet: bool,
    pub reprise: bool,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self { volume: 0.8, muet: false, reprise: false }
    }
}

impl PlayerConfig {
    pub fn load(p: &Path) -> Self {
        let mut c: Self = std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        c.volume = if c.volume.is_finite() { c.volume.clamp(0.0, 1.0) } else { 0.8 };
        c
    }

    pub fn save(&self, p: &Path) -> Result<(), ConfigError> {
        crate::config::write_json(self, p)
    }
}

// [LEC-07]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Marks(pub Vec<Mark>);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mark {
    pub fichier: String,
    pub temps: f64,
}

impl Marks {
    pub fn load(p: &Path) -> Self {
        std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self, p: &Path) -> Result<(), ConfigError> {
        crate::config::write_json(self, p)
    }

    pub fn of(&self, file: &str) -> Option<f64> {
        self.0.iter().find(|m| m.fichier == file).map(|m| m.temps).filter(|t| t.is_finite() && *t > 0.0)
    }

    // [LEC-08]
    pub fn note(&mut self, file: &str, time: f64, length: f64) {
        self.0.retain(|m| m.fichier != file);
        if length >= 120.0 && time >= 20.0 && time < length * 0.95 {
            self.0.insert(0, Mark { fichier: file.into(), temps: (time * 10.0).round() / 10.0 });
        }
        self.0.truncate(100);
    }
}

// [LEC-09]
pub const CLAIMED: [(&str, Kind); 21] = [
    ("mp4", Kind::Video),
    ("mkv", Kind::Video),
    ("avi", Kind::Video),
    ("mov", Kind::Video),
    ("webm", Kind::Video),
    ("wmv", Kind::Video),
    ("flv", Kind::Video),
    ("m4v", Kind::Video),
    ("mpg", Kind::Video),
    ("mpeg", Kind::Video),
    ("m2ts", Kind::Video),
    ("ogv", Kind::Video),
    ("3gp", Kind::Video),
    ("mp3", Kind::Audio),
    ("flac", Kind::Audio),
    ("wav", Kind::Audio),
    ("ogg", Kind::Audio),
    ("opus", Kind::Audio),
    ("m4a", Kind::Audio),
    ("aac", Kind::Audio),
    ("wma", Kind::Audio),
];

// [LEC-10]
pub fn quality(w: u32, h: u32) -> String {
    let (long, short) = (w.max(h), w.min(h));
    match long {
        0 => String::new(),
        7680.. => "8K".into(),
        6000.. => "6K".into(),
        5120.. => "5K".into(),
        3840.. => "4K".into(),
        2560.. => "2K (1440p)".into(),
        2048.. => "2K".into(),
        1920.. => "1080p".into(),
        1280 => "720p".into(),
        _ => format!("{short}p"),
    }
}

// [LEC-11]
pub fn cadence(thousandths: u32) -> String {
    let t = format!("{:.2}", thousandths as f64 / 1000.0);
    let t = t.trim_end_matches('0').trim_end_matches('.').replace('.', ",");
    if thousandths == 0 { String::new() } else { format!("{t} images/s") }
}

// [LEC-05]
pub fn part(b: Box2, x: f32) -> f32 {
    ((x - b.x) / b.w.max(1.0)).clamp(0.0, 1.0)
}

// [LEC-06]
pub fn corner(w: i32, h: i32, r: f32, alpha: f32) -> Vec<u8> {
    let (fw, fh) = (w as f32, h as f32);
    let edge = |v: f32, size: f32| (r - v).max(v - (size - r)).max(0.0);
    let mut out = Vec::with_capacity((w.max(0) * h.max(0)) as usize);
    for y in 0..h {
        let dy = edge(y as f32 + 0.5, fh);
        for x in 0..w {
            let d = edge(x as f32 + 0.5, fw).hypot(dy);
            out.push(((r - d + 0.5).clamp(0.0, 1.0) * alpha * 255.0) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genres() {
        assert_eq!(kind("Film.MKV"), Some(Kind::Video));
        assert_eq!(kind("a.m2ts"), Some(Kind::Video));
        assert_eq!(kind("a.flac"), Some(Kind::Audio));
        assert_eq!(kind("a.txt"), None);
        assert!(stream("a.ts", &[0x47, 0]) && !stream("a.ts", b"import") && !stream("a.ts", &[]) && stream("a.mp4", &[]));
    }

    #[test]
    fn heures() {
        assert_eq!(clock(0.0), "0:00");
        assert_eq!(clock(65.9), "1:05");
        assert_eq!(clock(3725.0), "1:02:05");
        assert_eq!(clock(f64::NAN), "0:00");
    }

    #[test]
    fn reglages() {
        let p = std::env::temp_dir().join(format!("shade-lecteur-{}.json", std::process::id()));
        std::fs::write(&p, "{\"volume\":7}").unwrap();
        assert_eq!(PlayerConfig::load(&p), PlayerConfig { volume: 1.0, ..Default::default() });
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn reprises() {
        let mut m = Marks::default();
        m.note("a", 50.0, 600.0);
        m.note("b", 5.0, 600.0);
        m.note("c", 50.0, 90.0);
        assert_eq!((m.of("a"), m.of("b"), m.of("c")), (Some(50.0), None, None));
        m.note("a", 590.0, 600.0);
        assert_eq!(m.of("a"), None);
        (0..150).for_each(|i| m.note(&i.to_string(), 60.0, 600.0));
        assert_eq!((m.0.len(), m.0[0].fichier.as_str()), (100, "149"));
    }

    #[test]
    fn types_declares() {
        assert!(CLAIMED.iter().all(|(e, k)| kind(&format!("x.{e}")) == Some(*k)));
    }

    #[test]
    fn definition_et_cadence() {
        let v = [(7680, 4320), (2160, 3840), (2560, 1440), (1920, 1080), (1920, 800), (1280, 544), (1440, 1080), (720, 576), (0, 0)];
        assert_eq!(v.map(|(w, h)| quality(w, h)), ["8K", "4K", "2K (1440p)", "1080p", "1080p", "720p", "1080p", "576p", ""]);
        assert_eq!([60_000, 59_940, 23_976, 29_800, 0].map(cadence), ["60 images/s", "59,94 images/s", "23,98 images/s", "29,8 images/s", ""]);
    }

    #[test]
    fn coins() {
        let m = corner(40, 20, 8.0, 1.0);
        assert_eq!((m[0], m[20], m[10 * 40]), (0, 255, 255));
        assert_eq!(part(Box2::new(10.0, 0.0, 100.0, 1.0), 60.0), 0.5);
    }
}
