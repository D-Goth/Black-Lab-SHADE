use std::collections::HashMap;

use shade_core::files::weight;
use shade_core::history::{Fact, Metric, plot};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::tasks::{COLS, Col, Proc, Verb, heat, percent, rate, show, size, span};
use shade_core::ui::{Box2, Brush, Frame};

use super::demarrage::Place;
use super::liens::Link;
use super::*;

const SIDE: f32 = 196.0;
const TOP: f32 = 70.0;
const ROW: f32 = 34.0;
const HEAD: f32 = 28.0;
const CARD: f32 = 56.0;
const PULSE: &str = "M 22 12 L 18 12 L 15 21 L 9 3 L 6 12 L 2 12";
const CHIP: &str =
    "M 6 6 L 18 6 L 18 18 L 6 18 Z M 9 2 L 9 6 M 15 2 L 15 6 M 9 18 L 9 22 M 15 18 L 15 22 M 2 9 L 6 9 M 2 15 L 6 15 M 18 9 L 22 9 M 18 15 L 22 15";
const DOWN: &str = "M 6 9 L 12 15 L 18 9";
const RISE: &str = "M 6 15 L 12 9 L 18 15";
const HOURS: &str = "M 12 3 C 16.97 3 21 7.03 21 12 C 21 16.97 16.97 21 12 21 C 7.03 21 3 16.97 3 12 C 3 7.03 7.03 3 12 3 Z M 12 7 L 12 12 L 15.5 14";
const NAMES: [(&str, &str); PAGES] = [
    ("Processus", icons::ROWS),
    ("Performances", PULSE),
    ("Démarrage", icons::POWER),
    ("Services", icons::SETTINGS),
    ("Connexions", icons::NET),
    ("Historique", HOURS),
    ("Ce PC", icons::MONITOR),
];
const HINTS: [&str; PAGES] = ["Nom, PID, chemin ou service", "", "Nom ou commande", "Nom, description ou PID", "Programme, adresse ou port", "", ""];

pub fn link_key(l: &Link) -> String {
    format!("{} {} {} {} {} {}", l.pid, l.kind, l.near, l.port, l.far, l.to)
}

// [GED-01]
struct Pen {
    f: Frame,
    b: Brush,
    k: f32,
    ink: Color,
    accent: Color,
    hits: Vec<(Box2, Hit)>,
    hot: Option<Hit>,
}

impl Pen {
    fn at(&self, r: Box2) -> Box2 {
        Box2::new(r.x * self.k, r.y * self.k, r.w * self.k, r.h * self.k)
    }

    fn text(&mut self, x: f32, y: f32, s: f32, t: &str, a: Align, bold: bool, alpha: f32) -> f32 {
        let (k, c) = (self.k, self.ink.alpha(alpha));
        self.f.text(&mut self.b, x * k, y * k, s * k, t, a, bold, c) / k
    }

    fn fit(&mut self, x: f32, y: f32, s: f32, t: &str, a: Align, bold: bool, alpha: f32, room: f32) -> f32 {
        let t = self.b.elide(t, s * self.k, bold, (room * self.k).max(1.0));
        self.text(x, y, s, &t, a, bold, alpha)
    }

    fn round(&mut self, r: Box2, rad: f32, c: Color) {
        let r = self.at(r);
        self.f.round(&mut self.b, r, rad * self.k, c);
    }

    fn fill(&mut self, r: Box2, c: Color) {
        let r = self.at(r);
        self.f.fill(Box2::new(r.x, r.y, r.w.max(1.0), r.h.max(1.0)), c);
    }

    fn icon(&mut self, d: &'static str, x: f32, y: f32, s: f32, c: Color) {
        let k = self.k;
        self.f.icon(&mut self.b, d, x * k, y * k, s * k, c, false);
    }

    fn clip(&mut self, r: Option<Box2>) {
        let r = r.map(|r| self.at(r));
        self.f.clip(r);
    }

    fn hit(&mut self, r: Box2, h: Hit) -> bool {
        self.hits.push((r, h));
        self.hot == Some(h)
    }

    // [GED-02]
    fn plot(&mut self, r: Box2, v: impl ExactSizeIterator<Item = f32>, c: Color, whole: bool) {
        let v: Vec<f32> = v.collect();
        if v.is_empty() {
            return;
        }
        let r = self.at(r);
        let keep = mesure::KEEP;
        let n = (keep - 1) as f32;
        let gap = keep.saturating_sub(v.len()) as f32;
        let at = |x: f32| {
            let p = x / r.w * n - gap;
            if p < 0.0 {
                return None;
            }
            let i = (p as usize).min(v.len() - 1);
            let (a, b) = (v[i], v[(i + 1).min(v.len() - 1)]);
            Some(r.y + r.h - (a + (b - a) * (p - i as f32).clamp(0.0, 1.0)).clamp(0.0, 1.0) * r.h)
        };
        let line = if whole { 1.8 } else { 1.3 } * self.k.max(1.0);
        let mut old = None;
        for px in 0..r.w as i32 {
            let Some(y) = at(px as f32) else { continue };
            let o: f32 = old.unwrap_or(y);
            let (lo, hi) = (y.min(o), (y.max(o) + line).min(r.y + r.h));
            self.f.fill(Box2::new(r.x + px as f32, y, 1.0, r.y + r.h - y), c.alpha(0.13));
            self.f.fill(Box2::new(r.x + px as f32, lo.min(r.y + r.h - line), 1.0, (hi - lo).max(line)), c);
            old = Some(y);
        }
    }

    fn button(&mut self, r: Box2, d: &'static str, t: &str, main: bool, on: bool, h: Hit) {
        let hot = on && self.hit(r, h);
        let c = match (main, on) {
            (true, true) => self.accent.alpha(if hot { 1.0 } else { 0.85 }),
            _ => self.ink.alpha(if hot { 0.18 } else { 0.1 }),
        };
        self.round(r, 10.0, c);
        let a = if on { 1.0 } else { 0.35 };
        let ink = self.ink.alpha(0.9 * a);
        self.icon(d, r.x + 11.0, r.y + (r.h - 14.0) / 2.0, 14.0, ink);
        self.fit(r.x + 31.0, r.y + r.h / 2.0 + 5.0, 12.5, t, Align::Left, main, a, r.w - 36.0);
    }

    fn switch(&mut self, x: f32, y: f32, on: bool, h: Hit) {
        let r = Box2::new(x, y, 42.0, 24.0);
        let hot = self.hit(r, h);
        let c = if on { self.accent } else { self.ink.alpha(if hot { 0.3 } else { 0.2 }) };
        self.round(r, 12.0, c);
        self.round(Box2::new(r.x + if on { 21.0 } else { 3.0 }, r.y + 3.0, 18.0, 18.0), 9.0, Color::WHITE);
    }
}

fn top_of(v: impl Iterator<Item = f32>, floor: f32) -> f32 {
    v.fold(floor, f32::max) * 1.1
}

impl App {
    // [GED-03]
    pub(super) fn draw(&mut self) {
        let Some(b) = self.brush.take() else { return };
        let f = std::mem::replace(&mut self.frame, Frame::new(1, 1));
        let (w, h) = (f.w as f32 / self.k, f.h as f32 / self.k);
        let mut p = Pen { f, b, k: self.k, ink: self.ink, accent: self.accent, hits: Vec::new(), hot: self.hot };
        self.shell(&mut p, w, h);
        let room = Box2::new(SIDE + 18.0, TOP, w - SIDE - 36.0, h - TOP - 44.0);
        self.view = room;
        self.full = 0.0;
        match self.page {
            PROCS => self.processes(&mut p, room),
            PERF => self.performance(&mut p, room),
            START => self.startup(&mut p, room),
            SERVICES => self.services(&mut p, room),
            LINKS => self.links(&mut p, room),
            PAST => self.past(&mut p, room),
            _ => self.computer(&mut p, room),
        }
        p.clip(None);
        if self.full > self.view.h + 1.0 {
            let v = self.view;
            let tall = (v.h * v.h / self.full).max(30.0);
            let part = self.scroll[self.page] / (self.full - v.h);
            let c = self.ink.alpha(if self.bar.is_some() { 0.5 } else { 0.25 });
            p.round(Box2::new(v.x + v.w - 9.0, v.y + (v.h - tall) * part, 5.0, tall), 2.5, c);
        }
        let most = (self.full - self.view.h).max(0.0);
        let s = &mut self.scroll[self.page];
        if *s > most {
            *s = most;
            let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
        }
        let big = unsafe { IsZoomed(self.hwnd) }.as_bool();
        let r = if big { 0.0 } else { self.glass.arrondi.min(32.0) * self.k };
        p.f.outline(r, if big { 0.0 } else { 1.0 }, self.ink.alpha(0.2));
        (self.frame, self.brush, self.hits) = (p.f, Some(p.b), p.hits);
    }

    // [GED-04]
    fn shell(&mut self, p: &mut Pen, w: f32, h: f32) {
        let dark = Color { r: 255 - self.ink.r, g: 255 - self.ink.g, b: 255 - self.ink.b, a: 1.0 };
        p.fill(Box2::new(0.0, 0.0, w, h), dark.alpha(0.22));
        p.fill(Box2::new(0.0, 0.0, SIDE, h), dark.alpha(0.24));
        p.text(24.0, 38.0, 17.0, "SHADE", Align::Left, true, 1.0);
        let accent = self.accent;
        p.fill(Box2::new(24.0, 48.0, 26.0, 2.0), accent);
        for (i, (n, d)) in NAMES.into_iter().enumerate() {
            let r = Box2::new(12.0, 68.0 + i as f32 * 42.0, SIDE - 24.0, 36.0);
            let hot = p.hit(r, Hit::Page(i));
            let on = i == self.page;
            if on || hot {
                p.round(r, 11.0, if on { accent.alpha(0.34) } else { p.ink.alpha(0.07) });
            }
            let c = if on { accent } else { p.ink.alpha(0.75) };
            p.icon(d, 26.0, r.y + 9.0, 18.0, c);
            p.text(56.0, r.y + 23.5, 14.0, n, Align::Left, on, if on { 1.0 } else { 0.85 });
        }
        let used = p.text(SIDE + 26.0, 41.0, 21.0, NAMES[self.page].0, Align::Left, true, 1.0);
        let hint = HINTS[self.page];
        if !hint.is_empty() {
            let x = (w / 2.0 - 70.0).max(SIDE + 50.0 + used);
            let find = Box2::new(x, 17.0, 340.0f32.min(w - x - 180.0), 36.0);
            let hot = p.hit(find, Hit::Find);
            let c = p.ink.alpha(if self.typing || hot { 0.14 } else { 0.09 });
            p.round(find, 12.0, c);
            let c = p.ink.alpha(0.55);
            p.icon(icons::SEARCH, find.x + 13.0, find.y + 10.0, 16.0, c);
            let t = self.query.text();
            let (tx, ty) = (find.x + 40.0, find.y + 23.0);
            if t.is_empty() && !self.typing {
                p.fit(tx, ty, 13.5, hint, Align::Left, false, 0.5, find.w - 100.0);
                p.text(find.x + find.w - 14.0, ty, 12.0, "Ctrl+F", Align::Right, false, 0.35);
            } else {
                let k = p.k;
                let wide = |p: &mut Pen, n: usize| p.b.width(&self.query.head(n), 13.5 * k, false) / k;
                let (a, z) = self.query.span();
                p.clip(Some(Box2::new(tx, find.y, find.w - 76.0, find.h)));
                if a != z && self.typing {
                    let (l, r) = (wide(p, a), wide(p, z));
                    p.fill(Box2::new(tx + l, find.y + 9.0, r - l, 18.0), accent.alpha(0.45));
                }
                p.text(tx, ty, 13.5, &t, Align::Left, false, 1.0);
                if self.typing {
                    let c = wide(p, self.query.caret);
                    let ink = p.ink;
                    p.fill(Box2::new(tx + c, find.y + 9.0, 1.3, 18.0), ink);
                }
                p.clip(None);
                let r = Box2::new(find.x + find.w - 32.0, find.y + 6.0, 24.0, 24.0);
                let hot = p.hit(r, Hit::Wipe);
                let c = p.ink.alpha(if hot { 1.0 } else { 0.55 });
                p.icon(icons::CLOSE, r.x + 5.0, r.y + 5.0, 14.0, c);
            }
        }
        let big = unsafe { IsZoomed(self.hwnd) }.as_bool();
        let all =
            [(icons::CLOSE, Hit::Close), (if big { icons::RESTORE } else { icons::SQUARE }, Hit::Grow), (icons::MINUS, Hit::Shrink), (icons::PIN, Hit::Pin)];
        for (n, (d, h)) in all.into_iter().enumerate() {
            let r = Box2::new(w - 42.0 - n as f32 * 38.0, 19.0, 32.0, 32.0);
            if p.hit(r, h) {
                let c = if n == 0 { accent.alpha(0.6) } else { p.ink.alpha(0.14) };
                p.round(r, 9.0, c);
            }
            let c = if h == Hit::Pin && self.cfg.epingle { accent } else { p.ink.alpha(0.85) };
            p.icon(d, r.x + 8.0, r.y + 8.0, 16.0, c);
        }
        let y = h - 18.0;
        let s = &self.state;
        if self.fresh {
            let t = format!("Allumé depuis {}      {} processus  ·  {} fils", span(s.uptime), s.procs.len(), s.threads);
            p.fit(SIDE + 26.0, y, 12.0, &t, Align::Left, false, 0.55, w - SIDE - 270.0);
        }
        let r = Box2::new(w - 206.0, y - 18.0, 192.0, 28.0);
        let hot = p.hit(r, Hit::Pause);
        if hot {
            let c = p.ink.alpha(0.08);
            p.round(r, 9.0, c);
        }
        let c = if self.pause { p.ink.alpha(0.4) } else { accent };
        p.round(Box2::new(r.x + 10.0, y - 8.0, 7.0, 7.0), 3.5, c);
        p.text(r.x + 24.0, y, 12.0, if self.pause { "Mesures en pause" } else { "Mesure chaque seconde" }, Align::Left, false, 0.7);
        let c = p.ink.alpha(0.7);
        p.icon(if self.pause { icons::PLAY } else { icons::PAUSE }, r.x + r.w - 24.0, y - 12.0, 14.0, c);
    }

    fn line(&self, k: &str, i: usize, top: f32) -> impl ExactSizeIterator<Item = f32> + use<> {
        let v: Vec<f32> = self.trend(k).map(|s| s.iter().map(|x| x[i] / top.max(1e-6)).collect()).unwrap_or_default();
        v.into_iter()
    }

    fn peak(&self, k: &str, floor: f32) -> f32 {
        top_of(self.trend(k).into_iter().flatten().map(|x| x[0].max(x[1])), floor)
    }

    // [GED-05]
    fn tiles(&self, p: &mut Pen, x: f32, w: f32) {
        let s = &self.state;
        let (disk, read, write) = s.disk();
        let (rx, tx) = s.net();
        let zero = |t: String| if t == "–" { "0 Ko/s".to_string() } else { t };
        let net = zero(rate(rx + tx));
        let (net, unit) = net.split_once(' ').unwrap_or((&net, ""));
        let g = |b: u64| format!("{:.1}", b as f64 / 1_073_741_824.0).replace('.', ",");
        let vram: (u64, u64) = s.cards.iter().fold((0, 0), |a, c| (a.0 + c.used, a.1.max(c.total)));
        let v = [
            ("Processeur", format!("{:.0}", s.cpu), " %".to_string(), format!("{:.2} GHz", s.mhz / 1000.0).replace('.', ","), "cpu", 100.0),
            ("Mémoire", g(s.mem.total - s.mem.free), format!(" / {} Go", g(s.mem.total)), format!("{} Go libres", g(s.mem.free)), "mem", 100.0),
            ("Disque", format!("{disk:.0}"), " %".into(), format!("L {}   É {}", zero(rate(read)), zero(rate(write))), "disk", 100.0),
            ("Réseau", net.to_string(), format!(" {unit}"), format!("R {}   É {}", zero(rate(rx)), zero(rate(tx))), "net", self.peak("net", 100_000.0)),
            (
                "Carte graphique",
                format!("{:.0}", s.gpu()),
                s.cards
                    .iter()
                    .max_by(|a, b| a.load.total_cmp(&b.load))
                    .and_then(|c| c.parts.first())
                    .filter(|t| t.1 >= 5.0)
                    .map_or(" %".into(), |t| format!(" %  {}", t.0)),
                if vram.1 > 0 { format!("{} / {} Go", g(vram.0), g(vram.1)) } else { String::new() },
                "gpu",
                100.0,
            ),
        ];
        let cw = (w - 40.0) / 5.0;
        for (i, (n, big, unit, more, key, top)) in v.into_iter().enumerate() {
            let r = Box2::new(x + i as f32 * (cw + 10.0), TOP, cw, 112.0);
            let c = p.ink.alpha(0.06);
            p.round(r, 14.0, c);
            let accent = p.accent;
            p.plot(Box2::new(r.x + 6.0, r.y + 82.0, r.w - 12.0, 26.0), self.line(key, 0, top), accent, false);
            p.fit(r.x + 15.0, r.y + 23.0, 12.5, n, Align::Left, false, 0.65, r.w - 24.0);
            let k = p.text(r.x + 15.0, r.y + 53.0, 25.0, &big, Align::Left, true, 1.0);
            p.fit(r.x + 15.0 + k, r.y + 53.0, 13.0, &unit, Align::Left, false, 0.7, r.w - 24.0 - k);
            p.fit(r.x + 15.0, r.y + 76.0, 11.5, &more, Align::Left, false, 0.7, r.w - 24.0);
        }
    }

    fn line_tall(l: &Line) -> f32 {
        if matches!(l, Line::Title(_)) { HEAD + 6.0 } else { ROW }
    }

    pub(super) fn row_at(&self, i: usize) -> (f32, f32) {
        match self.page {
            PROCS => (self.lines[..i].iter().map(Self::line_tall).sum(), Self::line_tall(&self.lines[i])),
            START => {
                let place = |i: usize| self.entries[self.order[i]].place;
                let turns = (1..=i).filter(|j| place(*j) != place(j - 1)).count() as f32;
                (self.above() + 32.0 + CARD * i as f32 + turns * 44.0, CARD)
            }
            _ => (i as f32 * ROW, ROW),
        }
    }

    // [GED-06]
    fn processes(&mut self, p: &mut Pen, room: Box2) {
        self.tiles(p, room.x, room.w);
        let side = if room.w > 940.0 { 286.0 } else { 0.0 };
        let y = room.y + 124.0;
        let t = Box2::new(room.x, y, room.w - if side > 0.0 { side + 12.0 } else { 0.0 }, room.h - 124.0);
        let c = p.ink.alpha(0.05);
        p.round(t, 14.0, c);
        let (accent, ink) = (self.accent, self.ink);
        let step = ((t.w - 260.0) / 5.0).clamp(58.0, 88.0);
        let at = |i: usize| t.x + t.w - 22.0 - (4 - i) as f32 * step;
        let n = self.groups.iter().map(|g| g.items.len()).sum::<usize>();
        let head = Box2::new(t.x, t.y, at(0) - step - t.x, 48.0);
        let hot = p.hit(head, Hit::Sort(0));
        let used = p.text(t.x + 18.0, t.y + 29.0, 13.0, &format!("{n} processus"), Align::Left, true, if hot { 1.0 } else { 0.95 });
        if self.cfg.tri == Col::Nom {
            p.icon(if self.cfg.decroissant { DOWN } else { RISE }, t.x + 24.0 + used, t.y + 18.0, 12.0, accent);
        }
        for (i, (c, name)) in COLS.into_iter().enumerate() {
            let on = self.cfg.tri == c;
            let hot = p.hit(Box2::new(at(i) - step + 8.0, t.y, step, 48.0), Hit::Sort(i + 1));
            let sum: f64 = self.groups.iter().map(|g| g.v[i]).sum();
            let sum = if c == Col::Memoire {
                percent(self.state.mem.part() as f64)
            } else if c == Col::Gpu {
                percent(self.state.gpu() as f64)
            } else {
                show(c, sum)
            };
            p.text(at(i), t.y + 21.0, 13.0, &sum, Align::Right, true, 1.0);
            p.text(at(i) - if on { 14.0 } else { 0.0 }, t.y + 38.0, 11.5, name, Align::Right, false, if on || hot { 1.0 } else { 0.55 });
            if on {
                p.icon(if self.cfg.decroissant { DOWN } else { RISE }, at(i) - 11.0, t.y + 28.0, 12.0, accent);
            }
        }
        p.fill(Box2::new(t.x, t.y + 48.0, t.w, 1.0), ink.alpha(0.12));
        self.view = Box2::new(t.x, t.y + 50.0, t.w, t.h - 56.0);
        self.full = self.lines.iter().map(Self::line_tall).sum::<f32>() + 6.0;
        let view = self.view;
        p.clip(Some(view));
        let mut y = view.y - self.scroll[PROCS];
        for (i, l) in self.lines.iter().enumerate() {
            let tall = Self::line_tall(l);
            if y + tall < view.y || y > view.y + view.h {
                y += tall;
                continue;
            }
            let (g, one) = match l {
                Line::Title(s) => {
                    p.text(t.x + 18.0, y + 22.0, 12.0, s, Align::Left, true, 0.55);
                    y += tall;
                    continue;
                }
                Line::Group(g) => (&self.groups[*g], None),
                Line::Child(g, x) => (&self.groups[*g], self.state.procs.get(*x)),
            };
            let picked = self.pick.key == g.key && self.pick.one == one.map(|x| (x.pid, x.start));
            let r = Box2::new(t.x + 8.0, y + 1.0, t.w - 20.0, tall - 2.0);
            let hot = p.hit(r, Hit::Row(i));
            if picked || hot {
                p.round(r, 10.0, if picked { accent.alpha(0.30) } else { ink.alpha(0.05) });
            }
            let left = t.x + 18.0 + if one.is_some() { 26.0 } else { 0.0 };
            if one.is_none() && g.items.len() > 1 {
                let b = Box2::new(left - 6.0, y + 4.0, 24.0, 26.0);
                let hot = p.hit(b, Hit::Fold(i));
                p.icon(if self.unfolded.contains(&g.key) { DOWN } else { icons::CHEVRON }, left - 2.0, y + 10.0, 14.0, ink.alpha(if hot { 1.0 } else { 0.55 }));
            }
            let px = (18.0 * p.k).round();
            let art = (!g.path.is_empty()).then(|| self.icons.get(&g.path, px as u32, || g.path.clone())).flatten();
            match art {
                Some(img) => p.f.image(img, (left + 20.0) * p.k, (y + 8.0) * p.k),
                None => p.icon(if g.path.is_empty() { icons::SETTINGS } else { icons::APP }, left + 20.0, y + 8.0, 18.0, ink.alpha(0.6)),
            }
            let room = at(0) - step - left - 34.0;
            let (name, more) = match one {
                Some(x) => (if x.note.is_empty() { x.name() } else { &x.note }, format!("PID {}", x.pid)),
                None => (g.name.as_str(), if g.items.len() > 1 { format!("×{}", g.items.len()) } else { g.file.clone() }),
            };
            let k = p.fit(left + 48.0, y + 22.0, 13.5, name, Align::Left, one.is_none(), 0.97, room);
            if room - k > 40.0 {
                p.fit(left + 58.0 + k, y + 22.0, 12.0, &more, Align::Left, false, 0.45, room - k - 14.0);
            }
            for (i, (c, _)) in COLS.into_iter().enumerate() {
                let v = one.map_or(g.v[i], |x| x.value(c));
                let (t, h) = (show(c, v), heat(c, v));
                if h > 0.12 && !picked {
                    p.round(Box2::new(at(i) - step + 14.0, y + 4.0, step - 8.0, tall - 8.0), 7.0, accent.alpha(h * 0.55));
                }
                p.text(at(i), y + 22.0, 13.0, &t, Align::Right, false, if t == "–" { 0.3 } else { 0.95 });
            }
            y += tall;
        }
        if self.fresh && self.lines.is_empty() {
            p.text(view.x + view.w / 2.0, view.y + 60.0, 13.5, "Aucun processus ne correspond.", Align::Center, false, 0.6);
        }
        p.clip(None);
        if side > 0.0 {
            self.about(p, Box2::new(t.x + t.w + 12.0, t.y, side, t.h));
        }
    }

    // [GED-07]
    fn about(&mut self, p: &mut Pen, r: Box2) {
        let (accent, ink) = (self.accent, self.ink);
        p.round(r, 14.0, ink.alpha(0.05));
        let Some(t) = self.target() else {
            p.icon(icons::ROWS, r.x + r.w / 2.0 - 13.0, r.y + r.h / 2.0 - 44.0, 26.0, ink.alpha(0.35));
            p.text(r.x + r.w / 2.0, r.y + r.h / 2.0 + 6.0, 13.0, "Choisissez un programme", Align::Center, false, 0.55);
            return;
        };
        let px = (30.0 * p.k).round() as u32;
        match (!t.path.is_empty()).then(|| self.icons.get(&t.path, px, || t.path.clone())).flatten() {
            Some(img) => p.f.image(img, (r.x + 20.0) * p.k, (r.y + 22.0) * p.k),
            None => p.icon(icons::APP, r.x + 20.0, r.y + 22.0, 30.0, accent),
        }
        let first: &Proc = &t.all[0];
        let born = t.all.iter().map(|x| x.start).filter(|s| *s > 0).min().map(|s| journal::now() as i64 - (s / 10_000_000 - 11_644_473_600)).unwrap_or(0);
        let n = t.all.len();
        let sub = if n > 1 { format!("{n} processus") } else { format!("PID {}", first.pid) };
        p.fit(r.x + 62.0, r.y + 35.0, 15.5, &t.name, Align::Left, true, 1.0, r.w - 78.0);
        p.fit(r.x + 62.0, r.y + 53.0, 12.0, &format!("{sub}  ·  depuis {}", span(born.max(0) as u64)), Align::Left, false, 0.6, r.w - 78.0);
        let key = match self.pick.one {
            Some((a, b)) => format!("*{a}:{b}"),
            None => format!("*{}", self.pick.key),
        };
        let cpu: f32 = t.all.iter().map(|x| x.cpu).sum();
        let mem: u64 = t.all.iter().map(|x| x.memory).sum();
        let top = |i: usize, floor: f32| top_of(self.trend(&key).into_iter().flatten().map(|x| x[i]), floor);
        let gap = if r.h > 520.0 { 92.0 } else { 62.0 };
        for (i, (n, v, m)) in [("Processeur", percent(cpu as f64), top(0, 5.0)), ("Mémoire", size(mem as f64), top(1, 1e7) * 1.4)].into_iter().enumerate() {
            let b = Box2::new(r.x + 16.0, r.y + 76.0 + i as f32 * gap, r.w - 32.0, gap - 10.0);
            p.round(b, 11.0, ink.alpha(0.06));
            p.plot(Box2::new(b.x + 4.0, b.y + 28.0, b.w - 8.0, b.h - 32.0), self.line(&key, i, m), accent, false);
            p.text(b.x + 12.0, b.y + 21.0, 12.0, n, Align::Left, false, 0.65);
            p.text(b.x + b.w - 12.0, b.y + 21.0, 13.0, &v, Align::Right, true, 1.0);
        }
        let base = r.y + r.h - 92.0;
        let mut y = r.y + 76.0 + 2.0 * gap + 22.0;
        let sum = |f: fn(&Proc) -> u32| t.all.iter().map(f).sum::<u32>().to_string();
        let rows = [
            ("Version", first.version.clone()),
            ("Éditeur", first.maker.clone()),
            ("Service", if n == 1 { first.note.clone() } else { String::new() }),
            ("Priorité", agir::rank(first.pid, first.start).to_string()),
            ("Fils", sum(|x| x.threads)),
            ("Poignées", sum(|x| x.handles)),
            ("Dossier", t.path.rsplit_once('\\').map(|x| x.0.to_string()).unwrap_or_default()),
        ];
        for (a, b) in rows.iter().filter(|x| !x.1.is_empty()) {
            if y > base - 12.0 {
                break;
            }
            let k = p.text(r.x + 18.0, y, 12.5, a, Align::Left, false, 0.55);
            p.fit(r.x + r.w - 18.0, y, 12.5, b, Align::Right, false, 0.95, r.w - 48.0 - k);
            y += 25.0;
        }
        let bw = (r.w - 42.0) / 2.0;
        let known = !t.path.is_empty();
        let all = [
            ("Emplacement", icons::FOLDER, false, known, Do::Folder),
            ("Priorité", icons::TREND, false, true, Do::Rank),
            ("Redémarrer", icons::REFRESH, false, known, Do::Again),
            ("Fin de tâche", icons::CLOSE, true, true, Do::End),
        ];
        for (i, (n, d, main, on, x)) in all.into_iter().enumerate() {
            p.button(Box2::new(r.x + 16.0 + (i % 2) as f32 * (bw + 10.0), base + (i / 2) as f32 * 42.0, bw, 34.0), d, n, main, on, Hit::Do(x));
        }
    }

    // [GED-08]
    pub(super) fn sides(&self) -> Vec<(String, String, String, &'static str)> {
        let s = &self.state;
        let g = |b: u64| format!("{:.1}", b as f64 / 1_073_741_824.0).replace('.', ",");
        let mut v = vec![
            ("cpu".to_string(), "Processeur".to_string(), format!("{:.0} %  ·  {:.2} GHz", s.cpu, s.mhz / 1000.0).replace('.', ","), CHIP),
            ("mem".into(), "Mémoire".into(), format!("{} / {} Go  ·  {:.0} %", g(s.mem.total - s.mem.free), g(s.mem.total), s.mem.part()), icons::ROWS),
        ];
        for c in &s.cards {
            let t = if c.total > 0 { format!("{:.0} %  ·  {} / {} Go", c.load, g(c.used), g(c.total)) } else { format!("{:.0} %", c.load) };
            v.push((format!("gpu:{}", c.luid), "Carte graphique".into(), t, icons::MONITOR));
        }
        let zero = |x: f64| if x < 512.0 { "0 Ko/s".into() } else { rate(x) };
        v.extend(s.nets.iter().map(|n| (format!("net:{}", n.name), n.name.clone(), format!("R {}  ·  É {}", zero(n.rx), zero(n.tx)), icons::NET)));
        v.extend(s.disks.iter().map(|d| {
            let n = if d.letters.is_empty() { format!("Disque {}", d.index) } else { format!("Disque {}", d.letters) };
            let t = if d.silent() {
                "Ne répond pas".to_string()
            } else {
                let heat = d.temp.map(|c| format!("{c} °C")).unwrap_or_default();
                [d.bus.to_string(), format!("{:.0} %", d.active), heat].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("  ·  ")
            };
            (format!("disk{}", d.index), n, t, icons::DRIVE)
        }));
        v
    }

    // [GED-09]
    fn performance(&mut self, p: &mut Pen, room: Box2) {
        let (accent, ink) = (self.accent, self.ink);
        let list = self.sides();
        if !list.iter().any(|s| s.0 == self.side) {
            self.side = "cpu".into();
        }
        self.view = Box2::new(room.x, room.y, 280.0, room.h);
        self.full = list.len() as f32 * 72.0 - 8.0;
        p.clip(Some(self.view));
        for (i, (key, n, m, d)) in list.iter().enumerate() {
            let r = Box2::new(room.x, room.y + i as f32 * 72.0 - self.scroll[PERF], 268.0, 64.0);
            if r.y + r.h < room.y || r.y > room.y + room.h {
                continue;
            }
            let on = *key == self.side;
            let hot = p.hit(r.meet(self.view), Hit::Side(i));
            p.round(r, 13.0, if on { accent.alpha(0.30) } else { ink.alpha(if hot { 0.09 } else { 0.05 }) });
            let bad = m == "Ne répond pas";
            p.icon(
                d,
                r.x + 15.0,
                r.y + 22.0,
                20.0,
                if bad {
                    Color::AMBER
                } else if on {
                    ink
                } else {
                    ink.alpha(0.7)
                },
            );
            p.fit(r.x + 48.0, r.y + 28.0, 13.5, n, Align::Left, true, 1.0, 140.0);
            p.fit(r.x + 48.0, r.y + 46.0, 12.0, m, Align::Left, false, 0.65, 146.0);
            if !on && !bad {
                let top = if key.starts_with("net:") { self.peak(key, 100_000.0) } else { 100.0 };
                p.plot(Box2::new(r.x + r.w - 70.0, r.y + 16.0, 56.0, 32.0), self.line(key, 0, top), accent, false);
            }
        }
        p.clip(None);
        let r = Box2::new(room.x + 292.0, room.y, room.w - 292.0, room.h);
        p.round(r, 14.0, ink.alpha(0.05));
        let key = self.side.clone();
        let title = list.iter().find(|s| s.0 == key).map(|s| s.1.clone()).unwrap_or_default();
        let s = self.state.clone();
        let g = Box2::new(r.x + 24.0, r.y + 78.0, r.w - 48.0, (r.h * 0.31).clamp(120.0, 300.0));
        let mut big: Vec<(String, &str)> = Vec::new();
        let mut small: Vec<(&str, String)> = Vec::new();
        let mut name = String::new();
        let mut y = g.y + g.h + 30.0;
        let zero = |x: f64| if x < 512.0 { "0 Ko/s".to_string() } else { rate(x) };
        let go = |b: u64| if b == 0 { String::new() } else { weight(b) };
        if key == "cpu" {
            name.clone_from(&s.cpu_name);
            self.chart(p, g, "Utilisation, 60 secondes", &[(&key, 0)], 100.0, "100 %");
            p.text(g.x, y, 12.0, "Cœurs logiques", Align::Left, false, 0.55);
            let n = s.cores.len().max(1);
            let cols = if n <= 4 {
                n
            } else if n <= 16 {
                8
            } else if n <= 32 {
                16
            } else {
                24
            };
            let rows = n.div_ceil(cols);
            let tall = ((r.y + r.h - y - 170.0) / rows as f32 - 8.0).clamp(18.0, 54.0);
            let cw = (g.w - (cols - 1) as f32 * 8.0) / cols as f32;
            for i in 0..s.cores.len() {
                let b = Box2::new(g.x + (i % cols) as f32 * (cw + 8.0), y + 10.0 + (i / cols) as f32 * (tall + 8.0), cw, tall);
                p.round(b, 8.0, ink.alpha(0.05));
                p.plot(Box2::new(b.x + 2.0, b.y + 2.0, b.w - 4.0, b.h - 4.0), self.line(&format!("core{i}"), 0, 100.0), accent, false);
            }
            y += 10.0 + rows as f32 * (tall + 8.0) + 10.0;
            big.push((format!("{:.0} %", s.cpu), "Utilisation"));
            big.push((format!("{:.2} GHz", s.mhz / 1000.0).replace('.', ","), "Vitesse"));
            big.push((s.procs.len().to_string(), "Processus"));
            big.push((s.threads.to_string(), "Fils"));
            big.push((span(s.uptime), "Allumé depuis"));
            small.push(("Processeurs logiques", n.to_string()));
            small.push(("Vitesse de base", format!("{:.2} GHz", s.base as f32 / 1000.0).replace('.', ",")));
            small.push(("Poignées", s.handles.to_string()));
        } else if key == "mem" {
            name = weight(s.mem.total);
            self.chart(p, g, "Mémoire utilisée, 60 secondes", &[(&key, 0)], 100.0, &weight(s.mem.total));
            big.push((weight(s.mem.total - s.mem.free), "Utilisée"));
            big.push((weight(s.mem.free), "Disponible"));
            big.push((weight(s.mem.commit), "Validée"));
            big.push((weight(s.mem.cached), "En cache"));
            small.push(("Limite de validation", weight(s.mem.limit)));
            small.push(("Réserve paginée", weight(s.mem.paged)));
            small.push(("Réserve non paginée", weight(s.mem.nonpaged)));
        } else if let Some(c) = s.cards.iter().find(|c| key == format!("gpu:{}", c.luid)) {
            name.clone_from(&c.name);
            self.chart(p, g, "Utilisation, 60 secondes", &[(&key, 0)], 100.0, "100 %");
            if c.total > 0 {
                let b = Box2::new(g.x, y + 10.0, g.w, (g.h * 0.6).min(r.y + r.h - y - 120.0));
                self.chart(p, b, "Mémoire dédiée", &[(&format!("vram:{}", c.luid), 0)], 100.0, &weight(c.total));
                y += b.h + 30.0;
            }
            big.push((format!("{:.0} %", c.load), "Utilisation"));
            if let Some(t) = c.parts.first().filter(|t| t.1 >= 1.0) {
                big.push((t.0.clone(), "Partie la plus occupée"));
            }
            big.push((weight(c.used), "Mémoire utilisée"));
            big.push((go(c.total), "Mémoire dédiée"));
            small.extend(c.parts.iter().take(6).map(|t| (t.0.as_str(), format!("{:.0} %", t.1))));
        } else if let Some(n) = s.nets.iter().find(|n| key == format!("net:{}", n.name)) {
            name.clone_from(&n.about);
            let top = self.peak(&key, 100_000.0);
            self.chart(p, g, "Débit, 60 secondes  ·  réception, envoi en clair", &[(&key, 0), (&key, 1)], top, &rate(top as f64));
            big.push((zero(n.rx), "Réception"));
            big.push((zero(n.tx), "Envoi"));
            if n.speed > 0 && n.speed < u64::MAX {
                small.push(("Vitesse du lien", format!("{} Mbit/s", n.speed / 1_000_000)));
            }
        } else if let Some(d) = s.disks.iter().find(|d| key == format!("disk{}", d.index)) {
            name.clone_from(&d.model);
            if d.silent() {
                p.icon(icons::DRIVE, g.x + g.w / 2.0 - 16.0, g.y + 30.0, 32.0, Color::AMBER);
                p.text(g.x + g.w / 2.0, g.y + 92.0, 15.0, "Ce disque ne répond pas", Align::Center, true, 1.0);
                p.text(
                    g.x + g.w / 2.0,
                    g.y + 116.0,
                    13.0,
                    "Windows le voit, mais ne lit plus sa capacité. Sauvegardez ce qui peut l’être.",
                    Align::Center,
                    false,
                    0.7,
                );
            } else {
                self.chart(p, g, "Temps d’activité, 60 secondes", &[(&key, 0)], 100.0, "100 %");
                let rk = format!("rate{}", d.index);
                let top = self.peak(&rk, 1_000_000.0);
                let b = Box2::new(g.x, y + 10.0, g.w, (g.h * 0.6).min(r.y + r.h - y - 130.0));
                self.chart(p, b, "Débit  ·  lecture, écriture en clair", &[(&rk, 0), (&rk, 1)], top, &rate(top as f64));
                y += b.h + 30.0;
                big.push((format!("{:.0} %", d.active), "Activité"));
                big.push((zero(d.read), "Lecture"));
                big.push((zero(d.write), "Écriture"));
                big.push((format!("{:.1} ms", d.wait).replace('.', ","), "Temps de réponse"));
                if let Some(t) = d.temp {
                    big.push((format!("{t} °C"), "Température"));
                }
            }
            small.push(("Numéro", d.index.to_string()));
            small.push(("Capacité", go(d.size)));
            small.push(("Type", d.bus.to_string()));
            small.push(("Numéro de série", d.serial.clone()));
        }
        let k = p.text(r.x + 24.0, r.y + 38.0, 19.0, &title, Align::Left, true, 1.0);
        p.fit(r.x + r.w - 24.0, r.y + 37.0, 13.5, &name, Align::Right, false, 0.8, r.w - 80.0 - k);
        big.retain(|b| !b.0.is_empty());
        let bw = g.w / big.len().max(4) as f32;
        for (i, (a, b)) in big.iter().enumerate() {
            p.fit(g.x + i as f32 * bw, y + 22.0, 20.0, a, Align::Left, true, 1.0, bw - 8.0);
            p.fit(g.x + i as f32 * bw, y + 42.0, 12.0, b, Align::Left, false, 0.55, bw - 8.0);
        }
        small.retain(|s| !s.1.is_empty());
        let cols = if small.len() == 4 { 2 } else { 3 };
        for (i, (a, b)) in small.iter().enumerate() {
            let (cx, cy) = (g.x + (i % cols) as f32 * (g.w / cols as f32), y + 78.0 + (i / cols) as f32 * 26.0);
            if cy < r.y + r.h - 8.0 {
                let k = p.text(cx, cy, 12.5, a, Align::Left, false, 0.55);
                p.fit(cx + k + 10.0, cy, 12.5, b, Align::Left, true, 0.95, g.w / cols as f32 - k - 18.0);
            }
        }
    }

    fn chart(&self, p: &mut Pen, g: Box2, name: &str, v: &[(&str, usize)], top: f32, most: &str) {
        let (accent, ink) = (self.accent, self.ink);
        p.text(g.x, g.y - 8.0, 12.0, name, Align::Left, false, 0.55);
        p.text(g.x + g.w, g.y - 8.0, 12.0, most, Align::Right, false, 0.55);
        p.round(g, 11.0, ink.alpha(0.05));
        for i in 1..4 {
            p.fill(Box2::new(g.x, g.y + g.h * i as f32 / 4.0, g.w, 1.0), ink.alpha(0.07));
        }
        for (i, (k, n)) in v.iter().enumerate() {
            p.plot(Box2::new(g.x + 3.0, g.y + 3.0, g.w - 6.0, g.h - 5.0), self.line(k, *n, top), if i == 0 { accent } else { ink.alpha(0.75) }, true);
        }
    }

    fn above(&self) -> f32 {
        if self.query.is_empty() { CARD + 44.0 } else { 0.0 }
    }

    // [GED-10]
    fn startup(&mut self, p: &mut Pen, room: Box2) {
        let (accent, ink) = (self.accent, self.ink);
        self.full = self.order.len().checked_sub(1).map_or(self.above(), |i| self.row_at(i).0 + CARD) + 12.0;
        p.clip(Some(room));
        let mut y = room.y - self.scroll[START];
        let w = room.w - 14.0;
        if self.query.is_empty() {
            p.text(room.x + 8.0, y + 20.0, 12.5, "Bureau", Align::Left, true, 0.6);
            let r = Box2::new(room.x, y + 32.0, w, CARD);
            p.round(r, 14.0, ink.alpha(0.055));
            let on = depart::on();
            p.icon(icons::DESKTOP, r.x + 20.0, r.y + 18.0, 20.0, if on { accent } else { ink.alpha(0.5) });
            p.text(r.x + 56.0, r.y + 25.0, 14.0, "Black-Lab SHADE", Align::Left, true, if on { 1.0 } else { 0.7 });
            p.text(r.x + 56.0, r.y + 43.0, 12.0, "À la place de l’Explorateur, à chaque ouverture de session", Align::Left, false, 0.55);
            p.switch(r.x + r.w - 62.0, r.y + 16.0, on, Hit::Toggle(usize::MAX));
        }
        y += self.above();
        let mut last = None;
        for (i, n) in self.order.iter().enumerate() {
            let e = &self.entries[*n];
            if last != Some(e.place) {
                let t = match e.place {
                    Place::Mine => "Programmes de votre compte",
                    Place::Machine => "Tous les comptes",
                    Place::Task => "Tâches planifiées à l’ouverture de session",
                };
                p.text(room.x + 8.0, y + 20.0, 12.5, t, Align::Left, true, 0.6);
                y += 44.0 - 12.0;
                let count = self.order[i..].iter().take_while(|k| self.entries[**k].place == e.place).count();
                p.round(Box2::new(room.x, y, w, count as f32 * CARD), 14.0, ink.alpha(0.055));
            } else {
                p.fill(Box2::new(room.x + 16.0, y, w - 32.0, 1.0), ink.alpha(0.09));
            }
            let r = Box2::new(room.x, y, w, CARD);
            let next = self.order.get(i + 1).map(|k| self.entries[*k].place);
            last = Some(e.place);
            if r.y + r.h > room.y && r.y < room.y + room.h {
                let picked = self.chosen.as_deref() == Some(&e.key);
                let hot = p.hit(r, Hit::Row(i));
                if picked || hot {
                    p.round(Box2::new(r.x + 6.0, r.y + 4.0, r.w - 12.0, r.h - 8.0), 10.0, if picked { accent.alpha(0.22) } else { ink.alpha(0.04) });
                }
                let px = (20.0 * p.k).round() as u32;
                match (!e.missing && !e.path.is_empty()).then(|| self.icons.get(&e.path, px, || e.path.clone())).flatten() {
                    Some(img) => p.f.image(img, (r.x + 20.0) * p.k, (r.y + 18.0) * p.k),
                    None => p.icon(icons::APP, r.x + 20.0, r.y + 18.0, 20.0, ink.alpha(0.5)),
                }
                let room = r.w - 150.0;
                let k = p.fit(r.x + 56.0, r.y + 25.0, 14.0, &e.name, Align::Left, true, if e.on { 1.0 } else { 0.7 }, room - 130.0);
                if e.missing {
                    let b = Box2::new(r.x + 68.0 + k, r.y + 11.0, 112.0, 20.0);
                    p.round(b, 8.0, Color::AMBER.alpha(0.25));
                    p.text(b.x + b.w / 2.0, b.y + 14.5, 11.5, "Fichier manquant", Align::Center, false, 0.95);
                }
                p.fit(r.x + 56.0, r.y + 43.0, 12.0, &e.line, Align::Left, false, 0.55, room);
                p.switch(r.x + r.w - 62.0, r.y + 16.0, e.on, Hit::Toggle(*n));
            }
            y += CARD;
            if next.is_some_and(|x| x != e.place) {
                y += 12.0;
            }
        }
        p.clip(None);
    }

    // [GED-11]
    fn table(&mut self, p: &mut Pen, t: Box2, cols: &[(&str, f32, Align)], rows: &dyn Fn(usize) -> (Vec<String>, Option<Color>), foot: &str) {
        let (accent, ink) = (self.accent, self.ink);
        p.round(t, 14.0, ink.alpha(0.05));
        let whole: f32 = cols.iter().map(|c| c.1).sum();
        let mut x = t.x + 12.0;
        let edges: Vec<(f32, f32)> = cols
            .iter()
            .map(|c| {
                let w = (t.w - 36.0) * c.1 / whole;
                x += w;
                (x - w, w)
            })
            .collect();
        let (by, down) = self.sorts[self.page];
        for (i, (n, _, a)) in cols.iter().enumerate() {
            let (cx, cw) = edges[i];
            let hot = p.hit(Box2::new(cx, t.y, cw, 40.0), Hit::Sort(i));
            let on = i == by;
            let right = *a == Align::Right;
            let k = p.fit(if right { cx + cw - 16.0 } else { cx + 6.0 }, t.y + 25.0, 12.0, n, *a, on, if on || hot { 1.0 } else { 0.55 }, cw - 24.0);
            if on {
                p.icon(if down { DOWN } else { RISE }, if right { cx + cw - 14.0 } else { cx + 9.0 + k }, t.y + 15.0, 12.0, accent);
            }
        }
        p.fill(Box2::new(t.x, t.y + 40.0, t.w, 1.0), ink.alpha(0.12));
        self.view = Box2::new(t.x, t.y + 42.0, t.w, t.h - 42.0 - 34.0);
        self.full = self.order.len() as f32 * ROW;
        let (view, scroll) = (self.view, self.scroll[self.page]);
        p.clip(Some(view));
        let first = (scroll / ROW) as usize;
        let count = (view.h / ROW) as usize + 2;
        for i in first..(first + count).min(self.order.len()) {
            let y = view.y + i as f32 * ROW - scroll;
            let r = Box2::new(t.x + 8.0, y + 1.0, t.w - 20.0, ROW - 2.0);
            let picked = self.chosen.is_some() && self.name_at(self.order[i]) == self.chosen;
            let hot = p.hit(r, Hit::Row(i));
            if picked || hot {
                p.round(r, 10.0, if picked { accent.alpha(0.30) } else { ink.alpha(0.05) });
            }
            let (cells, dot) = rows(self.order[i]);
            for (j, c) in cells.iter().enumerate() {
                let ((cx, cw), a) = (edges[j], cols[j].2);
                let mut left = if a == Align::Right { cx + cw - 16.0 } else { cx + 6.0 };
                let mut wide = cw - 22.0;
                if cols[j].0 == "État"
                    && let Some(d) = dot
                {
                    p.round(Box2::new(left, y + 14.0, 7.0, 7.0), 3.5, d);
                    left += 14.0;
                    wide -= 14.0;
                }
                p.fit(left, y + 22.0, 13.0, c, a, j == 0, if j == 0 { 0.97 } else { 0.8 }, wide);
            }
        }
        p.clip(None);
        if self.order.is_empty() {
            let t = if self.query.is_empty() { "Lecture en cours…" } else { "Rien ne correspond." };
            p.text(view.x + view.w / 2.0, view.y + 60.0, 13.5, t, Align::Center, false, 0.6);
        }
        p.fill(Box2::new(t.x, t.y + t.h - 32.0, t.w, 1.0), ink.alpha(0.09));
        p.fit(t.x + 18.0, t.y + t.h - 11.0, 12.0, foot, Align::Left, false, 0.55, t.w - 36.0);
    }

    // [GED-12]
    fn services(&mut self, p: &mut Pen, room: Box2) {
        use Align::{Left, Right};
        let all = self.services.clone();
        let on = all.iter().filter(|s| s.state == 4).count();
        let cols = [("Service", 3.0, Left), ("Nom", 1.7, Left), ("PID", 0.8, Right), ("État", 1.2, Left), ("Démarrage", 1.5, Left), ("Description", 3.6, Left)];
        let row = |i: usize| {
            let s: &Service = &all[i];
            let pid = if s.pid == 0 { String::new() } else { s.pid.to_string() };
            let c = if s.state == 4 { Color::GREEN } else { Color::WHITE.alpha(0.3) };
            (vec![s.title.clone(), s.name.clone(), pid, s.state().into(), s.start.into(), s.about.clone()], Some(c))
        };
        let picked = self.chosen.as_ref().and_then(|c| all.iter().find(|s| s.name == *c)).cloned();
        self.table(p, Box2::new(room.x, room.y, room.w, room.h - 46.0), &cols, &row, &format!("{on} services en cours sur {}", all.len()));
        let y = room.y + room.h - 36.0;
        let state = picked.as_ref().map_or(0, |s| s.state);
        let can = picked.as_ref().is_some_and(|s| s.state == 1 && s.start != "Désactivé");
        for (i, (n, d, ok, v)) in [
            ("Démarrer", icons::PLAY, can, Verb::Start),
            ("Arrêter", icons::SQUARE, state == 4, Verb::Stop),
            ("Relancer", icons::REFRESH, state == 4, Verb::Again),
        ]
        .into_iter()
        .enumerate()
        {
            p.button(Box2::new(room.x + i as f32 * 122.0, y, 112.0, 34.0), d, n, false, ok, Hit::Do(Do::Service(v)));
        }
        let t = picked.map_or("Choisissez un service. Windows demandera les droits d’administrateur.".to_string(), |s| s.title);
        p.fit(room.x + 380.0, y + 22.0, 12.5, &t, Align::Left, false, 0.6, room.w - 380.0);
    }

    // [GED-13]
    fn links(&mut self, p: &mut Pen, room: Box2) {
        use Align::{Left, Right};
        let ink = self.ink;
        let names: HashMap<u32, String> = self.state.procs.iter().map(|p| (p.pid, p.name().to_string())).collect();
        let all = self.links.clone();
        let n = |f: &dyn Fn(&&Link) -> bool| all.iter().filter(f).count();
        let foot = format!(
            "En écoute {}  ·  Établies {}  ·  UDP {}      Double-clic : voir le processus",
            n(&|l| l.state == 2),
            n(&|l| l.state == 5),
            n(&|l| l.kind.starts_with("UDP"))
        );
        let cols = [
            ("Programme", 2.8, Left),
            ("PID", 0.8, Right),
            ("Protocole", 1.0, Left),
            ("Adresse locale", 2.0, Left),
            ("Port", 0.8, Right),
            ("Adresse distante", 2.0, Left),
            ("Port", 0.8, Right),
            ("État", 1.2, Left),
        ];
        let row = |i: usize| {
            let l = &all[i];
            let port = |p: u16| if p == 0 { String::new() } else { p.to_string() };
            let c = match l.state {
                0 => None,
                2 => Some(ink.alpha(0.75)),
                5 => Some(Color::GREEN),
                _ => Some(Color::WHITE.alpha(0.3)),
            };
            let who = names.get(&l.pid).cloned().unwrap_or_else(|| "–".into());
            (vec![who, l.pid.to_string(), l.kind.into(), l.near.clone(), port(l.port), l.far.clone(), port(l.to), l.state().into()], c)
        };
        self.table(p, room, &cols, &row, &foot);
    }

    // [GED-14]
    fn past(&mut self, p: &mut Pen, room: Box2) {
        let (accent, ink) = (self.accent, self.ink);
        let on = self.cfg.historique;
        let top = Box2::new(room.x, room.y, room.w, 54.0);
        p.round(top, 14.0, ink.alpha(0.055));
        p.text(top.x + 18.0, top.y + 23.0, 13.5, if on { "Enregistrement en cours" } else { "Enregistrement coupé" }, Align::Left, true, 1.0);
        let t = "Une mesure toutes les 5 s et les programmes les plus gourmands, sur ce PC seulement. Rien n’est envoyé.";
        p.fit(top.x + 18.0, top.y + 41.0, 12.0, t, Align::Left, false, 0.55, top.w - 350.0);
        p.switch(top.x + top.w - 60.0, top.y + 15.0, on, Hit::Do(Do::Record));
        let keep = if self.cfg.jours == 1 { "Gardé 1 jour".to_string() } else { format!("Gardé {} jours", self.cfg.jours) };
        p.button(Box2::new(top.x + top.w - 210.0, top.y + 10.0, 136.0, 34.0), icons::CALENDAR, &keep, false, true, Hit::Do(Do::Keep));
        p.button(
            Box2::new(top.x + top.w - 318.0, top.y + 10.0, 98.0, 34.0),
            icons::TRASH,
            "Effacer",
            false,
            !self.past.day.points.is_empty(),
            Hit::Do(Do::Erase),
        );
        let y = top.y + 66.0;
        let tabs = |p: &mut Pen, x: f32, v: &[&str], now: usize, hit: fn(usize) -> Hit| {
            let mut x = x;
            for (i, n) in v.iter().enumerate() {
                let w = p.b.width(n, 12.5 * p.k, false) / p.k + 24.0;
                let r = Box2::new(x, y, w, 30.0);
                let hot = p.hit(r, hit(i));
                p.round(r, 10.0, if i == now { accent.alpha(0.34) } else { ink.alpha(if hot { 0.12 } else { 0.06 }) });
                p.text(x + w / 2.0, y + 20.0, 12.5, n, Align::Center, false, if i == now { 1.0 } else { 0.8 });
                x += w + 6.0;
            }
            x
        };
        let m = self.past.metric as usize;
        let x = tabs(p, room.x, &["Processeur", "Mémoire", "Disque", "Réseau", "Carte graphique"], m, Hit::Metric);
        tabs(p, x + 20.0, &SPANS.map(|s| s.0), self.past.span, Hit::Span);
        let low = 236.0f32.min(room.h * 0.4);
        let g = Box2::new(room.x, y + 60.0, room.w, room.h - 66.0 - 60.0 - low - 36.0);
        let (from, to) = (self.past.from, self.past.to);
        let d = &self.past.day;
        let metric = self.past.metric;
        let v = plot(&d.points, metric, from, to, (g.w * p.k) as usize);
        let most = if metric == Metric::Net { top_of(d.points.iter().map(|x| x.value(metric)), 100_000.0) } else { 100.0 };
        p.text(g.x + 4.0, g.y - 8.0, 12.0, "Moyenne, et pointes en clair", Align::Left, false, 0.55);
        p.text(g.x + g.w - 4.0, g.y - 8.0, 12.0, &if metric == Metric::Net { rate(most as f64) } else { "100 %".into() }, Align::Right, false, 0.55);
        p.round(g, 11.0, ink.alpha(0.05));
        for i in 1..4 {
            p.fill(Box2::new(g.x, g.y + g.h * i as f32 / 4.0, g.w, 1.0), ink.alpha(0.07));
        }
        let a = p.at(g);
        let mut old: Option<f32> = None;
        for (i, x) in v.iter().enumerate() {
            let Some((mean, peak)) = x else {
                old = None;
                continue;
            };
            let up = |v: f32| a.y + a.h - (v / most).clamp(0.0, 1.0) * (a.h - 4.0);
            let (y, z) = (up(*mean), up(*peak));
            let left = a.x + i as f32;
            p.f.fill(Box2::new(left, z, 1.0, y - z), ink.alpha(0.16));
            p.f.fill(Box2::new(left, y, 1.0, a.y + a.h - y), accent.alpha(0.13));
            let o = old.unwrap_or(y);
            p.f.fill(Box2::new(left, y.min(o) - 1.0, 1.0, (y - o).abs() + 1.8 * p.k), accent);
            old = Some(y);
        }
        let place = |t: u32| g.x + (t.saturating_sub(from)) as f32 / (to - from).max(1) as f32 * g.w;
        let mut busy = f32::MIN;
        for (t, f) in &d.facts {
            let (n, c) = match f {
                Fact::Crash => ("Arrêt brutal du PC".to_string(), Color::RED),
                Fact::Stuck(s) => (format!("Figé {s} s"), Color::AMBER),
                Fact::Asleep(s) => (format!("Veille {}", span(*s as u64)), ink.alpha(0.5)),
                Fact::Stop => ("Arrêt".into(), ink.alpha(0.5)),
                Fact::Start => continue,
            };
            let x = place(*t);
            p.fill(Box2::new(x, g.y, 1.5, g.h), c);
            let w = p.b.width(&n, 11.5 * p.k, false) / p.k;
            let left = (x + 6.0).min(g.x + g.w - w - 6.0);
            if left > busy + 8.0 {
                p.text(left, g.y + 18.0, 11.5, &n, Align::Left, false, 0.85);
                busy = left + w;
            }
        }
        let clock = |t: u32, long: bool| {
            let l = journal::local(t);
            if long { format!("{:02}/{:02} {:02}:{:02}", l.wDay, l.wMonth, l.wHour, l.wMinute) } else { format!("{:02}:{:02}", l.wHour, l.wMinute) }
        };
        let parts = [5u32, 6, 6, 6, 7, 6][self.past.span];
        for i in 0..=parts {
            let t = from + ((to - from) as u64 * i as u64 / parts as u64) as u32;
            let a = if i == 0 {
                Align::Left
            } else if i == parts {
                Align::Right
            } else {
                Align::Center
            };
            p.text(g.x + g.w * i as f32 / parts as f32, g.y + g.h + 18.0, 11.5, &clock(t, self.past.span > 2), a, false, 0.5);
        }
        p.hit(g, Hit::Graph);
        let at = self.past.at.unwrap_or(to).clamp(from, to);
        if self.past.at.is_some() {
            p.fill(Box2::new(place(at), g.y, 1.5, g.h), ink.alpha(0.9));
        }
        let r = Box2::new(room.x, g.y + g.h + 36.0, room.w, low);
        p.round(r, 14.0, ink.alpha(0.05));
        let i = d.points.partition_point(|x| x.at <= at);
        let near = d.points[..i].last().filter(|x| at - x.at < 60.max((to - from) / 200));
        let l = journal::local(near.map_or(at, |x| x.at));
        let when = format!("{:02}/{:02}, {:02}:{:02}:{:02}", l.wDay, l.wMonth, l.wHour, l.wMinute, l.wSecond);
        p.text(r.x + 18.0, r.y + 28.0, 14.0, &when, Align::Left, true, 1.0);
        let Some(x) = near else {
            let t = match (on, d.points.is_empty()) {
                (false, true) => "Activez l’enregistrement pour retrouver ce que faisait le PC avant un gel ou une panne.",
                (true, true) => "Les premières mesures arrivent dans quelques secondes.",
                _ => "Aucune mesure à ce moment : SHADE était fermé, ou le PC éteint.",
            };
            p.text(r.x + r.w / 2.0, r.y + r.h / 2.0 + 8.0, 13.5, t, Align::Center, false, 0.65);
            return;
        };
        let zero = |v: u32| if v < 512 { "0 Ko/s".to_string() } else { rate(v as f64) };
        let t = format!(
            "Processeur {:.0} %   Mémoire {:.0} %   Disque {:.0} % (L {}, É {})   Réseau R {}, É {}   GPU {:.0} %",
            x.cpu,
            x.mem,
            x.disk,
            zero(x.read),
            zero(x.write),
            zero(x.rx),
            zero(x.tx),
            x.gpu
        );
        p.fit(r.x + 170.0, r.y + 28.0, 12.5, &t, Align::Left, false, 0.7, r.w - 188.0);
        let i = d.tops.partition_point(|t| t.0 <= x.at + 5);
        let Some((_, all)) = d.tops[..i].last().filter(|t| x.at.abs_diff(t.0) < 60) else { return };
        let cols = if r.w > 760.0 { 2 } else { 1 };
        let cw = (r.w - 36.0) / cols as f32;
        let rows = ((r.h - 48.0) / 26.0) as usize;
        for (i, b) in all.iter().take(rows * cols).enumerate() {
            let (cx, cy) = (r.x + 18.0 + (i / rows) as f32 * cw, r.y + 60.0 + (i % rows) as f32 * 26.0);
            p.fit(cx, cy, 13.0, &b.name, Align::Left, false, 0.95, cw - 190.0);
            p.text(cx + cw - 110.0, cy, 13.0, &percent(b.cpu as f64), Align::Right, false, if b.cpu < 0.05 { 0.35 } else { 0.95 });
            p.text(cx + cw - 24.0, cy, 13.0, &size(b.memory as f64 * 1024.0), Align::Right, false, 0.8);
        }
    }

    // [GED-15]
    fn computer(&mut self, p: &mut Pen, room: Box2) {
        let (accent, ink) = (self.accent, self.ink);
        let cols = if room.w > 820.0 { 2 } else { 1 };
        let cw = (room.w - 14.0 - (cols - 1) as f32 * 12.0) / cols as f32;
        let mut y = vec![0.0f32; cols];
        p.clip(Some(room));
        for (t, rows) in &self.cards {
            let c = (0..cols).min_by(|a, b| y[*a].total_cmp(&y[*b])).unwrap_or(0);
            let r = Box2::new(room.x + c as f32 * (cw + 12.0), room.y + y[c] - self.scroll[PC], cw, 52.0 + rows.len() as f32 * 28.0);
            p.round(r, 14.0, ink.alpha(0.055));
            p.text(r.x + 20.0, r.y + 28.0, 14.0, t, Align::Left, true, 1.0);
            p.fill(Box2::new(r.x + 20.0, r.y + 36.0, 18.0, 2.0), accent);
            for (i, (a, b)) in rows.iter().enumerate() {
                let ly = r.y + 60.0 + i as f32 * 28.0;
                let k = p.fit(r.x + 20.0, ly, 13.0, a, Align::Left, false, 0.6, r.w * 0.45);
                p.fit(r.x + r.w - 20.0, ly, 13.0, b, Align::Right, false, 0.97, r.w - 56.0 - k);
            }
            y[c] += r.h + 12.0;
        }
        p.clip(None);
        self.full = y.into_iter().fold(0.0, f32::max);
    }
}
