mod capsule;
mod filament;
mod pellicule;
mod sky;

use std::time::Instant;

use tiny_skia::{ColorU8, Pixmap};

use crate::assist::{Gauge, State, Usage, ago, span};
use crate::buddy::{self, RATE, Sprites, sway};
use crate::config::{Glass, Kind, Style};
use crate::feeds::{Forecast, Headline, Quote, Sky};
use crate::glass::{Backdrop, Shape, halo, render, text_is_dark};
use crate::icons;
use crate::moon::Heaven;
use crate::paint::{Align, Canvas, Color};
use crate::spectrum::Levels;
use crate::watch::{Health, KEPT, Site, summary};

pub const TILE_H: f32 = 260.0;
pub const DISC: f32 = 160.0;
const GAP: f32 = 6.0;

// [MOD-01]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drive {
    pub name: String,
    pub used: f32,
    pub free: String,
}

// [MOD-02]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Moment {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub weekday: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

// [MOD-03]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub progress: f32,
    pub playing: bool,
    pub video: bool,
}

// [MOD-04]
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Remote<T> {
    #[default]
    Unset,
    Loading,
    Failed,
    Ready(T),
}

// [MOD-05]
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub now: Moment,
    pub phase: f32,
    pub net_when: Option<Instant>,
    pub cpu: f32,
    pub cpu_name: String,
    pub ram: f32,
    pub ram_text: String,
    pub gpu: Option<f32>,
    pub gpu_name: String,
    pub drives: Vec<Drive>,
    pub net_in: f32,
    pub net_out: f32,
    pub net_hist: Vec<(f32, f32)>,
    pub host: String,
    pub ip_local: String,
    pub ip_public: Remote<String>,
    pub uptime: String,
    pub track: Option<Track>,
    pub volume: f32,
    pub muted: bool,
    pub mic_muted: bool,
    pub weather: Remote<Forecast>,
    pub heaven: Remote<Heaven>,
    pub news: Remote<Vec<Headline>>,
    pub news_at: usize,
    pub quotes: Remote<Vec<Quote>>,
    pub tickers: usize,
    pub usage: Remote<Usage>,
    pub sites: Remote<Vec<Site>>,
    pub clock: u64,
    pub copying: bool,
    pub still: bool,
    pub media: Levels,
    pub mic: Levels,
}

// [MOD-06]
pub struct Look {
    pub fg: Color,
    pub accent: Color,
    pub bare: bool,
    pub logos: Option<[Pixmap; 2]>,
    pub buddy: Option<Sprites>,
}

impl Look {
    // [MOD-26]
    pub fn new(png: &[u8]) -> Self {
        let ink = |mut p: Pixmap| {
            for c in p.pixels_mut() {
                *c = ColorU8::from_rgba(20, 20, 22, c.alpha()).premultiply();
            }
            p
        };
        Self { fg: Color::WHITE, accent: Color::WHITE, bare: false, buddy: None, logos: Pixmap::decode_png(png).ok().map(|p| [p.clone(), ink(p)]) }
    }
}

const DAYS: [&str; 7] = ["dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi"];
const MONTHS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

fn day(m: &Moment) -> &'static str {
    DAYS[m.weekday as usize % 7]
}

fn month(m: &Moment) -> &'static str {
    MONTHS[(m.month.max(1) as usize - 1) % 12]
}

// [MOD-07]
pub fn discs(k: Kind, drives: usize) -> usize {
    match k {
        Kind::Clock | Kind::System => 3,
        Kind::Disk => drives.clamp(1, 6),
        Kind::Stocks => drives.clamp(1, 20),
        Kind::Usage | Kind::Moon => 2,
        _ => 1,
    }
}

// [MOD-43]
pub fn count(k: Kind, d: &Snapshot) -> usize {
    if k == Kind::Stocks { d.tickers } else { d.drives.len() }
}

fn orb(k: Kind, i: usize) -> (f32, f32) {
    let (x, y) = match k {
        Kind::System => (0, i),
        Kind::Stocks => (i / 5, i % 5),
        _ => (i, 0),
    };
    (x as f32 * (DISC + GAP), y as f32 * (DISC + GAP))
}

fn columns(n: usize, rows: usize) -> f32 {
    n.clamp(1, 20).div_ceil(rows) as f32
}

// [MOD-08]
pub fn size(k: Kind, s: Style, drives: usize) -> (f32, f32) {
    match s {
        Style::Monolith => (
            match k {
                Kind::Clock => 280.0,
                Kind::Disk => 360.0,
                Kind::Sites | Kind::Moon => 330.0,
                Kind::System => 440.0,
                Kind::Rss => 440.0,
                Kind::Stocks => 230.0 * columns(drives, 4),
                Kind::Ip | Kind::Usage | Kind::Buddy => 230.0,
                _ => 200.0,
            },
            TILE_H,
        ),
        Style::Orbit => {
            let far = (0..discs(k, drives)).map(|i| orb(k, i)).fold((0.0f32, 0.0f32), |a, b| (a.0.max(b.0), a.1.max(b.1)));
            (far.0 + DISC, far.1 + DISC)
        }
        Style::Filament => match k {
            Kind::Clock => (588.0, 196.0),
            Kind::System => (588.0, 132.0),
            Kind::Disk => (588.0, 28.0 + 44.0 * drives.clamp(1, 6) as f32),
            Kind::Usage => (588.0, 164.0),
            Kind::Sites => (588.0, 222.0),
            Kind::Weather => (400.0, 270.0),
            Kind::Media => (400.0, 162.0),
            Kind::Mic => (400.0, 92.0),
            Kind::Volume => (400.0, 78.0),
            Kind::Network => (400.0, 178.0),
            Kind::Ip => (400.0, 176.0),
            Kind::Date => (400.0, 162.0),
            Kind::Moon => (390.0, 178.0),
            Kind::Rss => (400.0, 238.0),
            Kind::Stocks => (400.0 * columns(drives, 8), (22.0 + 52.0 * drives.min(8) as f32).max(92.0)),
            Kind::Buddy => (230.0, TILE_H),
        },
        Style::Capsule => {
            let far = |p: &(f32, f32, f32)| (p.0 + p.2, p.1 + capsule::PILL);
            capsule::pills(k, drives).iter().map(far).fold((0.0, 0.0), |a, b| (a.0.max(b.0), a.1.max(b.1)))
        }
        Style::Pellicule => (
            pellicule::PITCH
                * match k {
                    Kind::Stocks => 9.0 * columns(drives, 4),
                    Kind::Clock | Kind::Weather | Kind::Usage => 9.0,
                    Kind::Disk | Kind::System | Kind::Sites | Kind::Moon => 11.0,
                    Kind::Rss => 13.0,
                    Kind::Mic | Kind::Volume => 7.0,
                    _ => 8.0,
                },
            pellicule::FILM,
        ),
    }
}

// [MOD-09]
pub fn shapes(k: Kind, s: Style, drives: usize, scale: f32) -> Vec<Shape> {
    match s {
        Style::Monolith | Style::Filament => {
            let (w, h) = size(k, s, drives);
            vec![Shape::Tile { x: 0.0, y: 0.0, w: w * scale, h: h * scale }]
        }
        Style::Orbit => (0..discs(k, drives))
            .map(|i| {
                let ((x, y), r) = (orb(k, i), DISC / 2.0);
                Shape::Disc { x: (x + r) * scale, y: (y + r) * scale, r: r * scale }
            })
            .collect(),
        Style::Capsule => {
            capsule::pills(k, drives).into_iter().map(|(x, y, w)| Shape::Tile { x: x * scale, y: y * scale, w: w * scale, h: capsule::PILL * scale }).collect()
        }
        Style::Pellicule => Vec::new(),
    }
}

// [MOD-36]
pub fn base(pix: &mut Pixmap, back: Option<&Backdrop>, origin: (f32, f32), k: Kind, s: Style, drives: usize, bare: bool, g: &Glass, scale: f32) {
    match s {
        _ if bare => pix.fill(tiny_skia::Color::from_rgba8(0, 0, 0, 1)),
        Style::Pellicule => pellicule::film(pix, back, origin, size(k, s, drives).0, g, scale),
        Style::Capsule => render(pix, back, origin, &shapes(k, s, drives, scale), &Glass { arrondi: capsule::PILL / 2.0, ..g.clone() }, scale),
        _ => render(pix, back, origin, &shapes(k, s, drives, scale), g, scale),
    }
}

// [MOD-37]
pub fn ink(bare: bool, back: Option<&Backdrop>, spot: (f32, f32, f32, f32), g: &Glass) -> Color {
    let dark = if bare { back.is_some_and(|b| b.under(spot).luminance() > 0.3) } else { text_is_dark(g, back) };
    if dark { Color::INK } else { Color::WHITE }
}

// [MOD-38]
pub fn row(k: Kind, s: Style, y: f32) -> Option<usize> {
    let (top, step) = match (k, s) {
        (Kind::Rss, Style::Monolith) => (52.0, 48.0),
        (Kind::Rss, Style::Filament) => (14.0, 54.0),
        (Kind::Rss, Style::Pellicule) => (60.0, 42.0),
        (Kind::Sites, Style::Monolith) => (44.0, 45.0),
        (Kind::Sites, Style::Filament) => (14.0, 50.0),
        (Kind::Sites, Style::Pellicule) => (58.0, 42.0),
        _ => return None,
    };
    let n = ((y - top) / step).floor();
    (0.0..4.0).contains(&n).then_some(n as usize)
}

// [MOD-10]
pub fn animated(k: Kind) -> bool {
    matches!(k, Kind::Media | Kind::Mic)
}

// [MOD-29]
pub fn busiest(engines: impl IntoIterator<Item = (String, f64)>) -> f32 {
    let mut sums = std::collections::HashMap::new();
    for (name, v) in engines {
        let engine = name.find("luid_").map(|i| name[i..].to_string()).unwrap_or(name);
        *sums.entry(engine).or_insert(0.0) += v.max(0.0);
    }
    sums.into_values().fold(0.0, f64::max).min(100.0) as f32
}

// [MOD-30]
pub fn beat(hz: u32) -> u32 {
    let hz = hz.clamp(24, 1000);
    1_000_000 * hz.div_ceil(75) / hz
}

// [MOD-27]
pub fn gliding(k: Kind, s: Style, variant: usize) -> bool {
    s != Style::Orbit && k == Kind::Network || s == Style::Monolith && k == Kind::System && variant == 0
}

// [MOD-11]
pub fn draw(c: &mut Canvas, k: Kind, s: Style, variant: usize, d: &Snapshot, l: &Look) {
    let mut p = Pen { c, d, l, v: variant };
    match s {
        Style::Monolith => p.tile(k),
        Style::Orbit => p.orbit(k),
        Style::Filament => p.filament(k),
        Style::Capsule => p.capsule(k),
        Style::Pellicule => p.pellicule(k),
    }
    if l.bare {
        halo(p.c.pix, l.fg, p.c.t.sx);
    }
}

// [MOD-39]
fn machine(d: &Snapshot) -> [(&'static str, Option<f32>, &str); 3] {
    [("CPU", Some(d.cpu), &d.cpu_name), ("RAM", Some(d.ram), &d.ram_text), ("GPU", d.gpu, &d.gpu_name)]
}

fn address(d: &Snapshot) -> [(&'static str, String); 4] {
    let ext = match &d.ip_public {
        Remote::Ready(s) => s.clone(),
        Remote::Unset => "désactivée".into(),
        _ => "…".into(),
    };
    [("Machine", d.host.clone()), ("Interne", d.ip_local.clone()), ("Externe", ext), ("Actif", d.uptime.clone())]
}

// [MOD-40]
fn blend(lv: Levels, i: usize, n: usize) -> f32 {
    let last = lv.0.len() - 1;
    let t = i as f32 * last as f32 / (n.max(2) - 1) as f32;
    let a = (t as usize).min(last);
    let f = t - a as f32;
    (lv.0[a] * (1.0 - f) + lv.0[(a + 1).min(last)] * f).clamp(0.0, 1.0)
}

fn mirror(lv: Levels, i: usize, n: usize) -> f32 {
    blend(lv, (2 * i).abs_diff(n.max(1) - 1), n)
}

fn lowest(v: &[f32]) -> f32 {
    if v.is_empty() { 0.0 } else { v.iter().cloned().fold(f32::MAX, f32::min) }
}

fn title(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn past(s: &Site, n: usize) -> Option<Health> {
    (n + s.past.len()).checked_sub(KEPT).and_then(|n| s.past.get(n)).copied()
}

// [MOD-41]
fn waiting(s: &Remote<()>) -> (&'static str, &'static str) {
    match s {
        Remote::Unset => ("À configurer :", "clic droit, Services"),
        Remote::Loading => ("Chargement…", ""),
        _ => ("Indisponible,", "nouvel essai bientôt"),
    }
}

// [MOD-42]
fn working(u: &Usage, now: u64, fg: Color, ac: Color) -> (&'static str, Color) {
    match u.state(now) {
        Some((State::Attend, _)) => ("Attend votre réponse", Color::AMBER),
        Some((State::Travaille, _)) => ("Travaille", ac),
        Some((State::Erreur, _)) => ("Arrêt sur erreur", Color::RED),
        Some(_) => ("Terminé", Color::GREEN),
        None => ("Au repos", fg.alpha(0.4)),
    }
}

// [MOD-12]
struct Pen<'a, 'b> {
    c: &'a mut Canvas<'b>,
    d: &'a Snapshot,
    l: &'a Look,
    v: usize,
}

fn pct(v: f32) -> String {
    format!("{:.0}%", v.clamp(0.0, 100.0))
}

// [MOD-13]
pub fn rate(bytes: f32) -> String {
    let b = bytes.max(0.0);
    if b < 1000.0 {
        format!("{b:.0} o/s")
    } else if b < 1e6 {
        format!("{:.0} Ko/s", b / 1e3)
    } else {
        format!("{:.1} Mo/s", b / 1e6).replace('.', ",")
    }
}

// [MOD-14]
pub fn clip(t: &str, n: usize) -> String {
    if t.chars().count() <= n { t.to_string() } else { t.chars().take(n.saturating_sub(1)).collect::<String>().trim_end().to_string() + "…" }
}

// [MOD-15]
pub fn wrap(t: &str, n: usize, lines: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut words = t.split(' ').peekable();
    while let Some(w) = words.next() {
        let len = out.last().map(|l| l.chars().count()).unwrap_or(0);
        if len > 0 && len + 1 + w.chars().count() > n {
            if out.len() == lines {
                let rest = format!("{} {w}", out[lines - 1]);
                out[lines - 1] = clip(&format!("{rest} {}", words.collect::<Vec<_>>().join(" ")), n);
                return out;
            }
            out.push(String::new());
        }
        if let Some(l) = out.last_mut() {
            if !l.is_empty() {
                l.push(' ');
            }
            l.push_str(&clip(w, n));
        }
    }
    out
}

fn sky_icon(s: Sky) -> &'static str {
    match s {
        Sky::Clear => icons::SUN,
        Sky::Partly => icons::PARTLY,
        Sky::Cloud => icons::CLOUD,
        Sky::Fog => icons::FOG,
        Sky::Rain => icons::RAIN,
        Sky::Snow => icons::SNOW,
        Sky::Storm => icons::STORM,
    }
}

fn price(q: &Quote) -> String {
    let v = q.price;
    let s = match v {
        1000.0.. => format!("{v:.0}"),
        _ if v <= 0.0 => return "Introuvable".into(),
        _ if v < 1.0 || v < 100.0 && q.symbol.contains('/') => format!("{v:.4}"),
        _ => format!("{v:.2}"),
    };
    format!("{} {}", s.replace('.', ","), q.currency)
}

fn change(q: &Quote) -> String {
    if q.price > 0.0 { format!("{:+.1}%", q.change).replace('.', ",") } else { String::new() }
}

impl Pen<'_, '_> {
    fn mid(&mut self, x: f32, y: f32, s: f32, t: &str, bold: bool, c: Color) {
        self.c.text(x, y, s, t, Align::Center, bold, c);
    }

    // [MOD-16]
    fn title(&mut self, x: f32, y: f32, t: &str) {
        let c = self.l.fg.alpha(0.85);
        self.mid(x, y, 16.0, &t.to_uppercase(), false, c);
        self.c.rect(x - 15.0, y + 8.0, 30.0, 2.0, self.l.accent);
    }

    // [MOD-17]
    fn ring(&mut self, x: f32, y: f32, r: f32, v: f32, w: f32, col: Color) {
        self.c.arc(x, y, r, 0.0, 360.0, w, self.l.fg.alpha(0.1));
        self.c.arc(x, y, r, -90.0, v.clamp(0.0, 1.0) * 360.0, w, col);
    }

    // [MOD-18]
    fn bullseye(&mut self, x: f32, y: f32, lv: Levels) {
        let base = if self.v == 1 { -90.0 } else { 90.0 };
        for (i, v) in lv.0.iter().take(6).enumerate() {
            let v = v.clamp(0.0, 1.0);
            let col = if i % 2 == 0 { self.l.accent } else { self.l.fg.alpha(0.8) };
            self.c.arc(x, y, 67.0 - i as f32 * 8.0, base - v * 180.0, v * 360.0, 2.6, col);
        }
    }

    // [MOD-19]
    fn vox(&mut self, x: f32, y: f32, dx: f32, w: f32, h: f32, dy: f32, lv: Levels) {
        let mut b = [lv.0[0], lv.0[1], lv.0[2]];
        if self.v == 3 {
            b.reverse();
        }
        for (i, v) in [b[0], b[1], b[2], b[1], b[0]].into_iter().enumerate() {
            let n = ((v * 10.0) as i32).min(9);
            for q in 0..n {
                let col = self.l.accent.alpha((75.0 + q as f32 * 22.5) / 255.0);
                self.c.rect(x + i as f32 * dx, y - q as f32 * dy, w, h, col);
                if q > 0 {
                    self.c.rect(x + i as f32 * dx, y + q as f32 * dy, w, h, col);
                }
            }
        }
    }

    // [MOD-20]
    fn state(&mut self, x: f32, y: f32, what: &str, s: &Remote<()>) {
        let (a, b) = match s {
            Remote::Unset => ("À configurer", what),
            Remote::Loading => ("Chargement…", ""),
            _ => ("Indisponible", "Nouvel essai bientôt"),
        };
        let c = self.l.fg;
        self.mid(x, y, 14.0, a, true, c);
        for (i, l) in wrap(b, 16, 2).iter().enumerate() {
            self.mid(x, y + 20.0 + i as f32 * 16.0, 13.0, l, false, c.alpha(0.7));
        }
    }

    fn logo(&mut self, x: f32, y: f32) {
        if let Some(l) = &self.l.logos {
            self.c.image(&l[(self.l.fg.luminance() < 0.5) as usize], x, y, 20.0);
        }
    }

    fn hand(&mut self, a: f32, len: f32, n: usize, col: Color) {
        for i in 1..=n {
            let r = i as f32 * len / n as f32;
            self.c.disc(140.0 + a.sin() * r, 130.0 - a.cos() * r, 2.6, col);
        }
    }

    // [MOD-21]
    fn tile(&mut self, k: Kind) {
        let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
        let soft = fg.alpha(0.75);
        let (w, _) = size(k, Style::Monolith, count(k, d));
        let m = w / 2.0;
        match k {
            Kind::Moon => self.sky(Style::Monolith, 0),
            Kind::Clock if self.v == 1 => {
                let n = &d.now;
                self.mid(m, 92.0, 84.0, &format!("{:02}:{:02}", n.hour, n.minute), true, fg);
                self.mid(m, 166.0, 70.0, &n.year.to_string(), true, fg.alpha(0.45));
                self.mid(m, 206.0, 16.0, &format!("{} {} {}", day(n), n.day, month(n)).to_uppercase(), false, soft);
                self.c.rect(m - 20.0, 218.0, 40.0, 2.0, ac);
            }
            Kind::Clock => {
                let n = &d.now;
                let turn = std::f32::consts::TAU;
                for i in 0..12 {
                    let a = i as f32 * turn / 12.0;
                    self.c.disc(140.0 + a.sin() * 106.0, 130.0 - a.cos() * 106.0, if i % 3 == 0 { 4.6 } else { 3.2 }, fg);
                }
                self.hand((n.hour as f32 % 12.0 + n.minute as f32 / 60.0) * turn / 12.0, 58.0, 7, ac);
                self.hand((n.minute as f32 + n.second as f32 / 60.0) * turn / 60.0, 88.0, 11, fg);
                self.mid(m, 86.0, 19.0, &format!("{} {} {}", clip3(day(n)), n.day, clip3(month(n))), true, fg);
                self.mid(m, 198.0, 24.0, &format!("{:02}:{:02}", n.hour, n.minute), true, fg);
            }
            Kind::Date => {
                let n = &d.now;
                self.title(m, 30.0, month(n));
                self.mid(m, 142.0, 84.0, &n.day.to_string(), true, fg);
                self.week(28.0, 24.0, 186.0, 16.0);
                self.mid(m, 222.0, 18.0, &n.year.to_string(), false, soft);
            }
            Kind::Disk if self.v > 0 => {
                self.title(m, 28.0, "Stockage");
                let n = d.drives.len().clamp(1, 6);
                let step = 200.0 / n as f32;
                for (i, v) in d.drives.iter().take(6).enumerate() {
                    let y = 46.0 + step * (i as f32 + 0.5);
                    let col = if v.used > 80.0 { ac } else { fg };
                    self.c.text(20.0, y - 1.0, 17.0, &v.name, Align::Left, true, ac);
                    self.c.text(56.0, y - 1.0, 13.0, &format!("{} libres", v.free), Align::Left, false, soft);
                    self.c.text(340.0, y - 1.0, 15.0, &pct(v.used), Align::Right, true, col);
                    self.meter(20.0, y + 7.0, 320.0, v.used / 100.0, col);
                }
            }
            Kind::Disk => {
                self.title(m, 28.0, "Stockage");
                let n = d.drives.len().min(6);
                let top = if n <= 3 { 0 } else { n / 2 };
                for (i, v) in d.drives.iter().take(6).enumerate() {
                    let (row, col, cnt) = if i < top { (0, i, top) } else { (1, i - top, n - top) };
                    let x = m + (col as f32 - (cnt as f32 - 1.0) / 2.0) * 112.0;
                    let y = if top == 0 { 134.0 } else { 82.0 + row as f32 * 100.0 };
                    self.ring(x, y, 32.0, v.used / 100.0, 5.0, if v.used > 80.0 { ac } else { fg });
                    self.mid(x, y - 1.0, 17.0, &v.name, true, ac);
                    self.mid(x, y + 16.0, 14.0, &pct(v.used), true, fg);
                    self.mid(x, y + 54.0, 14.0, &v.free, false, soft);
                }
            }
            Kind::System => {
                self.title(m, 30.0, "Dashboard");
                let g = d.gpu.map(pct).unwrap_or_else(|| "—".into());
                let rows = [("CPU", pct(d.cpu), &d.cpu_name), ("RAM", pct(d.ram), &d.ram_text), ("GPU", g, &d.gpu_name)];
                for (i, (n, v, s)) in rows.iter().enumerate() {
                    let x = 82.0 + i as f32 * 138.0;
                    self.c.arc(x, 130.0, 61.0, 0.0, 360.0, 2.5, ac);
                    self.mid(x, 130.0, 38.0, v, true, fg);
                    self.mid(x, 150.0, 13.0, &clip(s, 13), false, soft);
                    self.mid(x, 176.0, 15.0, n, false, fg);
                }
                if self.v == 1 {
                    return self.logo(w - 20.0, 240.0);
                }
                let pos = (d.phase * 9.0) % 22.0;
                let pos = if pos > 11.0 { 22.0 - pos } else { pos };
                for i in 0..12 {
                    let a = (1.0 - (i as f32 - pos).abs() * 0.28).max(0.14);
                    self.c.rrect(148.0 + i as f32 * 12.2, 220.0, 9.0, 11.0, 1.5, ac.alpha(a));
                }
            }
            Kind::Media => {
                let t = d.track.clone().unwrap_or_default();
                let bars = self.v > 1;
                self.title(m, if bars { 18.0 } else { 28.0 }, "Média");
                let y = if bars { 220.0 } else { 62.0 };
                let name = if t.title.is_empty() { "Aucune lecture".to_string() } else { clip(&t.title, 21) };
                self.mid(m, y, 13.0, &name, true, fg);
                self.mid(m, y + 16.0, 13.0, &clip(&t.artist, 21), false, soft);
                if bars {
                    self.vox(42.0, 115.0, 26.0, 12.0, 8.0, 10.0, d.media);
                    self.c.rect(28.0, 244.0, 144.0, 3.0, fg.alpha(0.12));
                    self.c.rect(28.0, 244.0, 144.0 * t.progress.clamp(0.0, 1.0), 3.0, ac);
                } else {
                    self.target(m, 164.0, &t);
                }
            }
            Kind::Mic => {
                self.title(m, 30.0, "Micro");
                if d.mic_muted {
                    self.c.icon(icons::MIC_OFF, m, 144.0, 54.0, fg, false);
                } else if self.v > 1 {
                    self.vox(42.0, 134.0, 26.0, 12.0, 8.0, 10.0, d.mic);
                } else {
                    self.bullseye(m, 154.0, d.mic);
                    self.c.icon(icons::MIC, m, 154.0, 24.0, fg, false);
                }
            }
            Kind::Volume => {
                self.title(m, 30.0, "Volume");
                let v = if d.muted { 0.0 } else { d.volume };
                self.ring(m, 136.0, 54.0, v, 7.0, ac);
                self.c.icon(if d.muted { icons::VOLUME_OFF } else { icons::VOLUME }, m, 136.0, 42.0, fg, false);
                self.mid(m, 222.0, 18.0, &pct(v * 100.0), true, fg);
            }
            Kind::Weather => {
                self.title(m, 30.0, "Météo");
                match &d.weather {
                    Remote::Ready(f) => {
                        self.c.icon(sky_icon(f.sky), m, 68.0, 44.0, ac, f.sky == Sky::Cloud);
                        self.mid(m, 122.0, 32.0, &format!("{:.0}°C", f.now), true, fg);
                        self.mid(m, 144.0, 15.0, f.sky.label(), false, soft);
                        for (i, (n, hi, lo, s)) in f.days.iter().enumerate() {
                            let (x, col) = (28.0 + i as f32 * 48.0, if i % 2 == 1 { ac } else { fg });
                            self.mid(x, 176.0, 14.0, n, false, col);
                            self.c.icon(sky_icon(*s), x, 192.0, 18.0, col, false);
                            self.mid(x, 219.0, 14.0, &format!("{hi:.0}°"), false, col);
                            self.mid(x, 237.0, 14.0, &format!("{lo:.0}°"), false, col.alpha(0.75));
                        }
                    }
                    s => self.state(m, 130.0, "Clic droit, Services", &s.kind()),
                }
            }
            Kind::Network => {
                self.title(m, 30.0, "Réseau");
                for (i, (n, v, col)) in [("Reçu", d.net_in, fg), ("Émis", d.net_out, ac)].into_iter().enumerate() {
                    let y = 72.0 + i as f32 * 96.0;
                    self.c.text(20.0, y, 14.0, n, Align::Left, false, soft);
                    self.c.text(180.0, y, 17.0, &rate(v), Align::Right, true, col);
                    let h: Vec<f32> = d.net_hist.iter().map(|p| if i == 0 { p.0 } else { p.1 }).collect();
                    self.flow(20.0, y + 14.0, 160.0, 50.0, &h, col);
                }
            }
            Kind::Ip => {
                let ext = match &d.ip_public {
                    Remote::Ready(s) => s.as_str(),
                    Remote::Unset => "désactivée",
                    _ => "…",
                };
                for (i, (n, v)) in [("Machine", d.host.as_str()), ("Interne", &d.ip_local), ("Externe", ext), ("Actif", &d.uptime)].into_iter().enumerate() {
                    let y = 44.0 + i as f32 * 50.0;
                    self.c.text(18.0, y, 14.0, n, Align::Left, false, soft);
                    let v = clip(v, 15);
                    let used = self.c.font.fit(n, 14.0, false).1;
                    let wide = self.c.font.fit(&v, 15.0, true).1.max(1.0);
                    self.c.text(212.0, y, 15.0 * ((184.0 - used) / wide).min(1.0), &v, Align::Right, true, fg);
                    if i < 3 {
                        self.c.rect(18.0, y + 18.0, 194.0, 1.0, fg.alpha(0.14));
                    }
                }
            }
            Kind::Rss => {
                self.title(m, 30.0, "Flux RSS");
                match &d.news {
                    Remote::Ready(v) if !v.is_empty() => {
                        for i in 0..4.min(v.len()) {
                            let h = &v[(d.news_at + i) % v.len()];
                            let y = 70.0 + i as f32 * 48.0;
                            self.c.text(18.0, y, 13.0, &clip(&h.source, 40), Align::Left, true, ac);
                            self.c.text(18.0, y + 19.0, 14.0, &clip(&h.title, 47), Align::Left, false, fg);
                        }
                    }
                    s => self.state(m, 130.0, "Clic droit, Services", &s.kind()),
                }
            }
            Kind::Stocks => {
                self.title(m, 30.0, "Bourse");
                match &d.quotes {
                    Remote::Ready(v) if !v.is_empty() => {
                        self.board(v, 4, (230.0, 48.0), |p, q, up| {
                            let col = if up { Color::GREEN } else { ac };
                            p.c.text(16.0, 72.0, 14.0, &clip(&q.symbol, 9), Align::Left, true, fg);
                            p.c.text(16.0, 90.0, 13.0, &price(q), Align::Left, false, soft);
                            p.spark(112.0, 64.0, 46.0, 24.0, &q.trend, 1.6, col, lowest(&q.trend));
                            p.c.text(216.0, 80.0, 14.0, &change(q), Align::Right, true, col);
                        });
                    }
                    s => self.state(m, 130.0, "Clic droit, Services", &s.kind()),
                }
            }
            Kind::Sites => {
                self.title(m, 30.0, "Services web");
                match &d.sites {
                    Remote::Ready(v) if !v.is_empty() => {
                        for i in 0..4.min(v.len()) {
                            let at = if v.len() > 4 { d.news_at + i } else { i };
                            let s = &v[at % v.len()];
                            let y = 62.0 + i as f32 * 45.0;
                            let col = self.health(s.health);
                            self.c.disc(22.0, y - 4.5, 4.0, col);
                            self.c.text(34.0, y, 14.0, &clip(&s.name, 22), Align::Left, true, fg);
                            self.c.text(312.0, y, 13.0, &clip(&s.note, 13), Align::Right, false, if s.health == Health::Up { soft } else { col });
                            for n in 0..KEPT {
                                let h = (n + s.past.len()).checked_sub(KEPT).and_then(|n| s.past.get(n));
                                let c = h.map_or(fg.alpha(0.1), |h| self.health(*h).alpha(0.85));
                                self.c.rrect(18.0 + n as f32 * 9.84, y + 9.0, 7.0, 11.0, 1.5, c);
                            }
                        }
                        let (up, down) = summary(v);
                        let t = if down > 0 { format!("{up} en ligne  ·  {down} en panne") } else { format!("{up} en ligne sur {}", v.len()) };
                        self.mid(m, 247.0, 12.0, &t, false, if down > 0 { Color::RED } else { soft });
                    }
                    s => self.state(m, 130.0, "Clic droit, Services", &s.kind()),
                }
            }
            Kind::Buddy => {
                let (_, what, place) = buddy::mood(d);
                if self.v == 1 {
                    self.buddy(m, 106.0);
                    self.mid(m, 228.0, 15.0, what, true, fg);
                    self.mid(m, 246.0, 12.0, &clip(&place, 28), false, soft);
                    return;
                }
                self.buddy(m, 86.0);
                self.mid(m, 185.0, 15.0, what, true, fg);
                self.mid(m, 201.0, 12.0, &clip(&place, 28), false, soft);
                let u = if let Remote::Ready(u) = &d.usage { (u.cinq_heures, u.sept_jours) } else { (None, None) };
                for (i, (n, g)) in [("5 h", u.0), ("7 j", u.1)].into_iter().enumerate() {
                    let y = 224.0 + i as f32 * 20.0;
                    let (t, v, col) = self.gauge(g);
                    self.c.text(20.0, y, 12.0, n, Align::Left, false, soft);
                    self.c.text(210.0, y, 12.0, &t, Align::Right, true, col);
                    self.c.rrect(50.0, y - 7.0, 118.0, 5.0, 2.5, fg.alpha(0.12));
                    if v > 0.0 {
                        self.c.rrect(50.0, y - 7.0, (118.0 * v).max(5.0), 5.0, 2.5, col);
                    }
                }
            }
            Kind::Usage => {
                self.title(m, 30.0, "Usage IA");
                match &d.usage {
                    Remote::Ready(u) => {
                        for (i, (n, g)) in [("5 heures", u.cinq_heures), ("7 jours", u.sept_jours)].into_iter().enumerate() {
                            let y = 76.0 + i as f32 * 58.0;
                            let (t, v, col) = self.gauge(g);
                            self.c.text(18.0, y, 14.0, n, Align::Left, false, soft);
                            self.c.text(212.0, y, 24.0, &t, Align::Right, true, col);
                            self.c.rrect(18.0, y + 9.0, 194.0, 6.0, 3.0, fg.alpha(0.12));
                            if v > 0.0 {
                                self.c.rrect(18.0, y + 9.0, (194.0 * v).max(6.0), 6.0, 3.0, col);
                            }
                            self.c.text(18.0, y + 30.0, 12.0, &rest(g, d.clock), Align::Left, false, soft);
                        }
                        let trend: Vec<f32> = u.courbe.iter().map(|p| p.1).collect();
                        self.spark(18.0, 180.0, 194.0, 24.0, &trend, 1.8, ac, 0.0);
                        let (t, col) = working(u, d.clock, fg, ac);
                        self.c.disc(22.0, 221.0, 4.0, col);
                        self.c.text(33.0, 226.0, 14.0, t, Align::Left, false, fg);
                        self.c.text(
                            18.0,
                            246.0,
                            11.0,
                            &if u.releve == 0 { "Lancez Claude Code".into() } else { format!("Relevé {}", ago(u.releve, d.clock)) },
                            Align::Left,
                            false,
                            soft,
                        );
                    }
                    s => self.state(m, 130.0, if matches!(s, Remote::Loading) { "" } else { "Clic droit, Services" }, &s.kind()),
                }
            }
        }
        if !matches!(
            k,
            Kind::Disk
                | Kind::Weather
                | Kind::Network
                | Kind::Ip
                | Kind::Rss
                | Kind::Stocks
                | Kind::Media
                | Kind::Usage
                | Kind::Sites
                | Kind::Buddy
                | Kind::Moon
        ) {
            self.logo(w - 20.0, 240.0);
        }
    }

    // [MOD-44]
    fn board(&mut self, v: &[Quote], rows: usize, (dx, dy): (f32, f32), row: impl Fn(&mut Self, &Quote, bool)) {
        let keep = self.c.t;
        for (i, q) in v.iter().enumerate().take(self.d.tickers.min(20)) {
            self.c.t = keep.pre_translate((i / rows) as f32 * dx, (i % rows) as f32 * dy);
            row(self, q, q.change >= 0.0);
        }
        self.c.t = keep;
    }

    // [MOD-22]
    fn target(&mut self, x: f32, y: f32, t: &Track) {
        let (fg, ac) = (self.l.fg, self.l.accent);
        let base = if self.v == 1 { -90.0 } else { 90.0 };
        let p = t.progress.clamp(0.0, 1.0);
        self.c.arc(x, y, 76.0, 0.0, 360.0, 2.0, fg.alpha(0.1));
        self.c.arc(x, y, 76.0, base - p * 180.0, p * 360.0, 2.4, ac);
        self.bullseye(x, y, self.d.media);
        let col = ac.alpha(if t.playing { 1.0 } else { 0.5 });
        self.c.arc(x, y, 13.0, 0.0, 360.0, 2.0, col);
        self.c.icon(if t.playing { icons::PAUSE } else { icons::PLAY }, x, y, 13.0, col, false);
    }

    // [MOD-23]
    fn spark(&mut self, x: f32, y: f32, w: f32, h: f32, v: &[f32], line: f32, col: Color, floor: f32) {
        if v.len() < 2 {
            return;
        }
        let hi = v.iter().cloned().fold(floor, f32::max);
        let span = (hi - floor).max(f32::EPSILON);
        let step = w / (v.len() - 1) as f32;
        let pts: Vec<_> = v.iter().enumerate().map(|(i, p)| (x + i as f32 * step, y + h - (p - floor) / span * h)).collect();
        self.c.polyline(&pts, line, col);
    }

    // [MOD-28]
    fn flow(&mut self, x: f32, y: f32, w: f32, h: f32, v: &[f32], col: Color) {
        if v.len() < 4 {
            return;
        }
        let frac = self.d.net_when.map(|t| t.elapsed().as_secs_f32().min(1.0)).unwrap_or(0.0);
        let hi = v.iter().cloned().fold(f32::EPSILON, f32::max);
        let n = v.len() - 2;
        let step = w / n as f32;
        let at = |t: f32| {
            let i = (t as usize).min(v.len() - 2);
            let f = t - i as f32;
            (x + (t - frac) * step, y + h - (v[i] * (1.0 - f) + v[i + 1] * f) / hi * h)
        };
        let mut pts = vec![at(frac)];
        pts.extend((1..=n).map(|i| at(i as f32)));
        pts.push(at(n as f32 + frac));
        self.c.polyline(&pts, 2.0, col);
    }

    fn week(&mut self, x: f32, step: f32, y: f32, s: f32) {
        let now = (self.d.now.weekday + 6) % 7;
        for (i, l) in ["L", "M", "M", "J", "V", "S", "D"].into_iter().enumerate() {
            let on = i as u32 == now;
            let col = if on { self.l.accent } else { self.l.fg.alpha(0.7) };
            self.mid(x + i as f32 * step, y, s, l, on, col);
        }
    }

    // [MOD-24]
    fn orbit(&mut self, k: Kind) {
        let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
        let soft = fg.alpha(0.75);
        let keep = self.c.t;
        for i in 0..discs(k, count(k, d)) {
            let (x, y) = orb(k, i);
            self.c.t = keep.pre_translate(x, y);
            match k {
                Kind::Moon => self.sky(Style::Orbit, i),
                Kind::Clock => {
                    let (n, v) = [("Heures", d.now.hour), ("Minutes", d.now.minute), ("Secondes", d.now.second)][i];
                    self.title(80.0, 40.0, n);
                    self.mid(80.0, 107.0, 62.0, &format!("{v:02}"), true, fg);
                }
                Kind::System => {
                    let g = d.gpu.map(pct).unwrap_or_else(|| "—".into());
                    let (n, v, s) = [("CPU", pct(d.cpu), &d.cpu_name), ("RAM", pct(d.ram), &d.ram_text), ("GPU", g, &d.gpu_name)][i].clone();
                    self.title(80.0, 40.0, n);
                    self.mid(80.0, 100.0, 50.0, &v, true, fg);
                    self.mid(80.0, 126.0, 13.0, &clip(s, 13), false, soft);
                }
                Kind::Disk => {
                    if let Some(v) = d.drives.get(i) {
                        if self.v == 2 {
                            for n in 0..40 {
                                let on = (n as f32) < v.used * 0.4;
                                self.c.arc(80.0, 80.0, 73.0, -90.0 + n as f32 * 9.0, 5.5, 8.0, if on { ac } else { fg.alpha(0.13) });
                            }
                        } else {
                            self.ring(80.0, 80.0, 75.0, v.used / 100.0, 5.0, ac);
                        }
                        self.title(80.0, 42.0, &v.name);
                        self.mid(80.0, 100.0, 46.0, &pct(v.used), true, fg);
                        self.mid(80.0, 124.0, 14.0, &v.free, false, soft);
                    }
                }
                Kind::Media => {
                    let t = d.track.clone().unwrap_or_default();
                    if self.v > 1 {
                        self.title(80.0, 24.0, "Média");
                        self.vox(32.0, 78.0, 22.0, 8.0, 4.0, 5.0, d.media);
                        self.c.rect(45.0, 134.0, 70.0, 3.0, fg.alpha(0.12));
                        self.c.rect(45.0, 134.0, 70.0 * t.progress.clamp(0.0, 1.0), 3.0, ac);
                    } else {
                        self.target(80.0, 80.0, &t);
                    }
                }
                Kind::Mic if d.mic_muted || self.v > 1 => {
                    self.title(80.0, 24.0, "Micro");
                    if d.mic_muted {
                        self.c.icon(icons::MIC_OFF, 80.0, 82.0, 38.0, fg, false);
                    } else {
                        self.vox(32.0, 78.0, 22.0, 8.0, 4.0, 5.0, d.mic);
                    }
                    self.logo(80.0, 136.0);
                }
                Kind::Mic => {
                    self.bullseye(80.0, 80.0, d.mic);
                    self.c.icon(icons::MIC, 80.0, 80.0, 24.0, fg, false);
                }
                Kind::Volume => {
                    let v = if d.muted { 0.0 } else { d.volume };
                    self.ring(80.0, 80.0, 73.0, v, 6.0, ac);
                    self.title(80.0, 40.0, "Volume");
                    self.c.icon(if d.muted { icons::VOLUME_OFF } else { icons::VOLUME }, 80.0, 84.0, 44.0, fg, false);
                    self.mid(80.0, 130.0, 16.0, &pct(v * 100.0), true, fg);
                }
                Kind::Weather => match &d.weather {
                    Remote::Ready(f) => {
                        self.c.icon(sky_icon(f.sky), 80.0, 38.0, 42.0, ac, f.sky == Sky::Cloud);
                        self.mid(80.0, 100.0, 44.0, &format!("{:.0}°C", f.now), true, fg);
                        self.mid(80.0, 126.0, 15.0, f.sky.label(), false, soft);
                    }
                    s => {
                        self.title(80.0, 40.0, "Météo");
                        self.state(80.0, 78.0, "Clic droit, Services", &s.kind());
                    }
                },
                Kind::Network => {
                    self.title(80.0, 40.0, "Réseau");
                    self.mid(80.0, 82.0, 17.0, &format!("↓ {}", rate(d.net_in)), true, fg);
                    self.mid(80.0, 112.0, 17.0, &format!("↑ {}", rate(d.net_out)), true, ac);
                }
                Kind::Ip => {
                    self.title(80.0, 40.0, "Système");
                    self.mid(80.0, 72.0, 15.0, &clip(&d.host, 14), true, fg);
                    self.mid(80.0, 93.0, 14.0, &d.ip_local, false, fg);
                    if let Remote::Ready(s) = &d.ip_public {
                        self.mid(80.0, 112.0, 14.0, &clip(s, 15), false, ac);
                    }
                    self.mid(80.0, 132.0, 13.0, &d.uptime, false, soft);
                }
                Kind::Date => {
                    self.title(80.0, 36.0, month(&d.now));
                    self.mid(80.0, 96.0, 56.0, &d.now.day.to_string(), true, fg);
                    self.week(38.0, 14.0, 118.0, 13.0);
                    self.mid(80.0, 140.0, 14.0, &d.now.year.to_string(), false, soft);
                }
                Kind::Rss => {
                    self.title(80.0, 32.0, "RSS");
                    match &d.news {
                        Remote::Ready(v) if !v.is_empty() => {
                            let h = &v[d.news_at % v.len()];
                            for (i, l) in wrap(&h.title, 15, 4).iter().enumerate() {
                                self.mid(80.0, 62.0 + i as f32 * 17.0, 13.0, l, false, fg);
                            }
                            self.mid(80.0, 137.0, 13.0, &clip(&h.source, 11), true, ac);
                        }
                        s => self.state(80.0, 78.0, "Clic droit, Services", &s.kind()),
                    }
                }
                Kind::Stocks => match &d.quotes {
                    Remote::Ready(v) if !v.is_empty() => {
                        let Some(q) = v.get(i) else { continue };
                        let col = if q.change >= 0.0 { Color::GREEN } else { ac };
                        self.title(80.0, 36.0, &clip(&q.symbol, 10));
                        self.mid(80.0, 78.0, if q.price > 0.0 { 26.0 } else { 15.0 }, price(q).split(' ').next().unwrap_or_default(), true, fg);
                        self.spark(45.0, 88.0, 70.0, 22.0, &q.trend, 1.8, col, lowest(&q.trend));
                        self.mid(80.0, 132.0, 16.0, &change(q), true, col);
                    }
                    s => {
                        self.title(80.0, 40.0, "Bourse");
                        self.state(80.0, 78.0, "Clic droit, Services", &s.kind());
                    }
                },
                Kind::Sites => {
                    self.title(80.0, 40.0, "Services");
                    match &d.sites {
                        Remote::Ready(v) if !v.is_empty() => {
                            let (up, down) = summary(v);
                            let col = if down > 0 { Color::RED } else { ac };
                            self.ring(80.0, 80.0, 75.0, up as f32 / v.len() as f32, 5.0, col);
                            self.mid(80.0, 98.0, 40.0, &format!("{up}/{}", v.len()), true, fg);
                            let t = v.iter().find(|s| s.health == Health::Down).map_or("en ligne".into(), |s| clip(&s.name, 14));
                            self.mid(80.0, 122.0, 13.0, &t, false, if down > 0 { col } else { soft });
                        }
                        s => self.state(80.0, 78.0, "Clic droit, Services", &s.kind()),
                    }
                }
                Kind::Buddy => {
                    if self.v == 0
                        && let Remote::Ready(u) = &d.usage
                    {
                        let (_, v, col) = self.gauge(u.cinq_heures);
                        self.ring(80.0, 80.0, 75.0, v, 5.0, col);
                    }
                    self.buddy(80.0, 70.0);
                    self.mid(80.0, 137.0, 11.0, buddy::mood(d).1, true, fg);
                }
                Kind::Usage => {
                    self.title(80.0, 42.0, ["5 heures", "7 jours"][i]);
                    match &d.usage {
                        Remote::Ready(u) => {
                            let g = [u.cinq_heures, u.sept_jours][i];
                            let (t, v, col) = self.gauge(g);
                            self.ring(80.0, 80.0, 75.0, v, 5.0, col);
                            self.mid(80.0, 100.0, 42.0, &t, true, fg);
                            self.mid(80.0, 122.0, 12.0, &rest(g, d.clock).replace("Remise à zéro dans ", ""), false, soft);
                        }
                        s => self.state(80.0, 82.0, "Clic droit, Services", &s.kind()),
                    }
                }
            }
        }
        self.c.t = keep;
    }

    // [MOD-35]
    fn buddy(&mut self, x: f32, y: f32) {
        let l = self.l;
        let Some(s) = &l.buddy else { return };
        let w = sway(s.pose, if self.d.still { 0 } else { (self.d.phase * RATE) as u32 });
        s.draw(self.c, x, y, w);
        if let Remote::Ready(h) = &self.d.heaven
            && buddy::mood(self.d).1 == buddy::GAZE
        {
            let r = s.size as f32 / self.c.t.sx * 0.11;
            self.globe(x + 2.9 * r, y - 2.7 * r, r, h);
        }
    }

    // [MOD-33]
    fn meter(&mut self, x: f32, y: f32, w: f32, v: f32, col: Color) {
        let (v, off) = (v.clamp(0.0, 1.0), self.l.fg.alpha(0.12));
        if self.v == 2 {
            let n = (w / 8.0) as usize;
            for i in 0..n {
                let on = (i as f32 + 0.5) < v * n as f32;
                self.c.rrect(x + i as f32 * 8.0, y - 1.0, 5.5, 10.0, 1.5, if on { col } else { off });
            }
        } else {
            self.c.rrect(x, y, w, 7.0, 3.5, off);
            self.c.rrect(x, y, (w * v).max(7.0), 7.0, 3.5, col);
        }
    }

    // [MOD-34]
    fn health(&self, h: Health) -> Color {
        match h {
            Health::Up => Color::GREEN,
            Health::Warn => Color::AMBER,
            Health::Down => Color::RED,
            Health::Unknown => self.l.fg.alpha(0.35),
        }
    }

    // [MOD-31]
    fn gauge(&self, g: Option<Gauge>) -> (String, f32, Color) {
        match g.and_then(|g| g.live(self.d.clock)) {
            Some(p) => (pct(p), p / 100.0, level(p, self.l.accent)),
            None => ("—".into(), 0.0, self.l.fg.alpha(0.5)),
        }
    }
}

impl<T> Remote<T> {
    // [MOD-25]
    pub fn kind(&self) -> Remote<()> {
        match self {
            Remote::Unset => Remote::Unset,
            Remote::Loading => Remote::Loading,
            Remote::Failed => Remote::Failed,
            Remote::Ready(_) => Remote::Failed,
        }
    }
}

// [MOD-32]
pub fn level(p: f32, accent: Color) -> Color {
    match p {
        90.0.. => Color::RED,
        75.0.. => Color::AMBER,
        _ => accent,
    }
}

fn rest(g: Option<Gauge>, now: u64) -> String {
    match g.filter(|g| g.fin > now) {
        Some(g) => format!("Remise à zéro dans {}", span(g.fin - now)),
        None => "Pas de relevé".into(),
    }
}

fn clip3(s: &str) -> String {
    s.chars().take(3).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::Font;
    use tiny_skia::Transform;

    #[test]
    fn cadence_calee_sur_l_ecran() {
        let fps = |hz| (1_000_000.0 / beat(hz) as f32).round() as u32;
        assert_eq!([60, 75, 120, 144, 165, 240].map(fps), [60, 75, 60, 72, 55, 60]);
        assert!(beat(0) > 0);
    }

    #[test]
    fn carte_graphique_comme_le_gestionnaire_des_taches() {
        let e = |p: u32, n: u32, v: f64| (format!("pid_{p}_luid_0x0_0xC5_phys_0_eng_{n}_engtype_3D"), v);
        assert_eq!(busiest([e(1, 0, 60.0), e(2, 0, 12.5), e(1, 3, 47.5)]), 72.5);
        assert_eq!(busiest([e(1, 0, 90.0), e(2, 0, 30.0)]), 100.0);
        assert_eq!(busiest([]), 0.0);
    }

    #[test]
    fn decoupage_du_texte() {
        let l = wrap("Un très long titre qui ne tient pas dans le cercle du tout", 15, 3);
        assert_eq!(l.len(), 3);
        assert!(l.iter().all(|x| x.chars().count() <= 15), "{l:?}");
        assert!(l[2].ends_with('…'));
        assert_eq!(wrap("court", 15, 3), ["court"]);
        assert_eq!(clip("éàè", 2), "é…");
    }

    #[test]
    fn debits() {
        assert_eq!(rate(396.0), "396 o/s");
        assert_eq!(rate(1_250_000.0), "1,2 Mo/s");
    }

    #[test]
    fn ligne_visee_dans_les_styles_en_liste() {
        for s in [Style::Monolith, Style::Filament, Style::Pellicule] {
            for k in [Kind::Rss, Kind::Sites] {
                let h = size(k, s, 1).1;
                let seen: Vec<usize> = (0..h as i32).filter_map(|y| row(k, s, y as f32)).collect();
                assert!((0..4).all(|n| seen.contains(&n)) && row(k, s, -1.0).is_none(), "{k:?} {s:?}");
            }
        }
        assert_eq!((row(Kind::Rss, Style::Capsule, 30.0), row(Kind::Clock, Style::Monolith, 90.0)), (None, None));
    }

    #[test]
    fn encre_sans_fond_selon_l_image() {
        let mut p = Pixmap::new(100, 40).unwrap();
        p.fill(tiny_skia::Color::BLACK);
        let mut white = tiny_skia::Paint::default();
        white.set_color_rgba8(255, 255, 255, 255);
        p.fill_rect(tiny_skia::Rect::from_xywh(50.0, 0.0, 50.0, 40.0).unwrap(), &white, Transform::identity(), None);
        let b = Backdrop::new(p, 1, 0.0);
        let at = |x| ink(true, Some(&b), (x, 0.0, 50.0, 40.0), &Glass::default());
        assert_eq!((at(0.0), at(50.0)), (Color::WHITE, Color::INK));
    }

    #[test]
    fn chaque_module_se_dessine_meme_vide() {
        let mut f = Font::doto().unwrap();
        let look = Look { fg: Color::WHITE, accent: Color::GREEN, bare: false, logos: None, buddy: None };
        for d in [
            Snapshot::default(),
            Snapshot { drives: vec![Drive::default(); 9], news: Remote::Ready(vec![]), quotes: Remote::Ready(vec![]), ..Default::default() },
            Snapshot {
                tickers: 13,
                quotes: Remote::Ready(vec![Quote { symbol: "EUR/PLN".into(), price: 0.0, change: 0.0, currency: String::new(), trend: vec![] }; 13]),
                ..Default::default()
            },
        ] {
            for k in Kind::ALL {
                for s in Style::ALL {
                    for v in 0..k.variants().len().max(1) {
                        let (w, h) = size(k, s, count(k, &d));
                        let mut p = Pixmap::new(w as u32, h as u32).unwrap();
                        base(&mut p, None, (0.0, 0.0), k, s, count(k, &d), false, &Glass::default(), 1.0);
                        assert!(p.pixels().iter().any(|c| c.alpha() > 0), "{k:?} {s:?}");
                        draw(&mut Canvas { pix: &mut p, font: &mut f, t: Transform::identity() }, k, s, v, &d, &look);
                    }
                }
            }
        }
    }
}
