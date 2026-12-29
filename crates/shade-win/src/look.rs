use std::sync::Mutex;

use shade_core::config::{ACCENTS, Config, ConfigError, Glass, TINTS};
use shade_core::icons;

use crate::menu::Row;
use crate::{bus, sys};

// [ASP-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Look {
    Accent(&'static str),
    Tint(&'static str),
    Hardness(f32),
    Blur(f32),
    Radius(f32),
    Glass,
}

const HARD: [(&str, f32); 6] = [("Très clair", 25.0), ("Clair", 45.0), ("Fumé", 62.0), ("Sombre", 80.0), ("Très sombre", 92.0), ("Opaque", 100.0)];

// [ASP-05]
pub fn change(f: impl FnOnce(&mut Config)) {
    if let Err(e) = edit(f) {
        sys::alert(&e.to_string());
    }
}

pub fn config() -> Config {
    sys::config_path().and_then(|p| Config::load(&p).ok()).unwrap_or_default()
}

// [ASP-02]
pub fn edit(f: impl FnOnce(&mut Config)) -> Result<(), ConfigError> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock();
    let Some(p) = sys::config_path() else { return Ok(()) };
    let mut c = Config::load(&p)?;
    f(&mut c);
    c.sanitize().save(&p)?;
    bus::tell(bus::LOOK);
    Ok(())
}

// [ASP-03]
pub fn rows<A>(g: &Glass, f: impl Fn(Look) -> A) -> Row<A> {
    let steps = |v: &[f32], now: f32, k: fn(f32) -> Look| v.iter().map(|s| Row::new(&format!("{s:.0} px"), f(k(*s))).check((now - s).abs() < 0.5)).collect();
    Row::sub(
        "Apparence",
        vec![
            Row::sub("Accent", ACCENTS.iter().map(|(n, c)| Row::new(n, f(Look::Accent(c))).check(g.accent.eq_ignore_ascii_case(c)).dot(c)).collect()),
            Row::sub("Teinte", TINTS.iter().map(|(n, c)| Row::new(n, f(Look::Tint(c))).check(g.teinte.eq_ignore_ascii_case(c)).dot(c)).collect()),
            Row::sub("Dureté du verre", HARD.iter().map(|(n, h)| Row::new(n, f(Look::Hardness(*h))).check((g.durete - h).abs() < 3.0)).collect()),
            Row::sub("Flou", steps(&[0.0, 10.0, 22.0, 35.0, 50.0], g.flou, Look::Blur)),
            Row::sub("Arrondi", steps(&[0.0, 8.0, 14.0, 20.0, 32.0, 48.0], g.arrondi, Look::Radius)),
            Row::Line,
            Row::new("Effet de verre", f(Look::Glass)).check(g.actif),
        ],
    )
    .icon(icons::PALETTE)
}

// [ASP-04]
pub fn apply(l: Look) {
    let r = edit(|c| match l {
        Look::Accent(v) => c.verre.accent = v.into(),
        Look::Tint(v) => c.verre.teinte = v.into(),
        Look::Hardness(v) => c.verre.durete = v,
        Look::Blur(v) => c.verre.flou = v,
        Look::Radius(v) => c.verre.arrondi = v,
        Look::Glass => c.verre.actif = !c.verre.actif,
    });
    if let Err(e) = r {
        sys::alert(&e.to_string());
    }
}
