use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender};

use shade_core::assist::{Gauge, State};
use shade_core::dock::{Along, Item, Side, beside, seat, slot, tuck};
use shade_core::icons;
use shade_core::modules::level;
use shade_core::paint::{Align, Color};
use shade_core::tray::Icon;
use shade_core::ui::Box2;
use tiny_skia::Pixmap;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;

use super::app::{Dock, HERE, SUMS};
use super::apps::{Order, Picture};
use super::status::Net;
use shade_win::assist;
use shade_win::panel::Skin;

pub fn down(k: i32) -> bool {
    unsafe { GetKeyState(k) < 0 }
}

// [DOC-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spot {
    Start,
    App(usize),
    Ai,
    Drawer,
    Bin,
    Tray,
    Notice(usize),
    Net,
    Blue,
    Battery,
    Volume,
    Clock,
}

// [DOC-02]
pub struct Icons {
    pub tx: Sender<Order>,
    pub rx: Receiver<Picture>,
    pub names: HashMap<String, String>,
    done: HashMap<(String, u32), Option<Pixmap>>,
}

impl Icons {
    pub fn new((tx, rx): (Sender<Order>, Receiver<Picture>)) -> Self {
        Self { tx, rx, names: HashMap::new(), done: HashMap::new() }
    }

    pub fn get(&mut self, key: &str, size: u32, path: impl FnOnce() -> String) -> Option<&Pixmap> {
        let k = (key.to_string(), size);
        if !self.done.contains_key(&k) {
            if self.done.len() > 600 {
                self.done.clear();
            }
            let _ = self.tx.send((k.0.clone(), path(), size));
            self.done.insert(k.clone(), None);
        }
        self.done.get(&k).and_then(|p| p.as_ref())
    }

    pub fn receive(&mut self) -> bool {
        let mut any = false;
        while let Ok(p) = self.rx.try_recv() {
            if let Some(n) = p.name {
                self.names.insert(p.key.clone(), n);
            }
            self.done.insert((p.key, p.size), p.icon);
            any = true;
        }
        any
    }
}

const DAYS: [&str; 7] = ["dim.", "lun.", "mar.", "mer.", "jeu.", "ven.", "sam."];
const MONTHS: [&str; 12] = ["janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."];

// [DOC-03]
pub fn clock() -> (String, String) {
    let t = unsafe { GetLocalTime() };
    let month = MONTHS[(t.wMonth as usize).clamp(1, 12) - 1];
    (format!("{:02}:{:02}", t.wHour, t.wMinute), format!("{} {} {month}", DAYS[t.wDayOfWeek as usize % 7], t.wDay))
}

impl Dock {
    pub fn ink(&self) -> Color {
        if self.dark_text { Color::INK } else { Color::WHITE }
    }

    pub fn radius(&self) -> f32 {
        self.glass.arrondi * self.k
    }

    pub fn name_of(&self, i: &Item) -> String {
        match (i.pinned, self.icons.names.get(&i.key)) {
            (None, Some(n)) => n.clone(),
            _ => i.pin.nom.clone(),
        }
    }

    // [DOC-04]
    fn tools(&self) -> Vec<(Spot, &'static str)> {
        let mut v = vec![(Spot::Ai, icons::SPARK), (Spot::Drawer, icons::BLOCKS)];
        if self.cfg.corbeille {
            v.push((Spot::Bin, icons::TRASH));
        }
        if self.replacing() && self.notices(false).next().is_some() {
            v.push((Spot::Tray, icons::CARET));
        }
        v.extend(self.notices(true).map(|(i, _)| (Spot::Notice(i), icons::APP)));
        v.push((
            Spot::Net,
            match self.status.net {
                Net::Off => icons::OFFLINE,
                Net::Wired => icons::NET,
                Net::Wifi => icons::WIFI,
            },
        ));
        if self.center.blue {
            v.push((Spot::Blue, icons::BLUETOOTH));
        }
        if let Some((_, plugged)) = self.status.battery {
            v.push((Spot::Battery, if plugged { icons::CHARGE } else { icons::BATTERY }));
        }
        let mute = self.status.volume.is_none_or(|(v, m)| m || v == 0);
        v.push((Spot::Volume, if mute { icons::VOLUME_OFF } else { icons::VOLUME }));
        v
    }

    pub fn beside(&self, size: (i32, i32), along: Along, gap: i32) -> (i32, i32) {
        beside(self.cfg.cote, self.bar.at, self.monitor.sides(), size, along, gap, (8.0 * self.k) as i32)
    }

    // [DOC-13]
    pub fn middle(&self, z: Box2) -> i32 {
        if self.cfg.cote.flat() { self.bar.at[0] + (z.x + z.w / 2.0) as i32 } else { self.bar.at[1] + (z.y + z.h / 2.0) as i32 }
    }

    // [DOC-05]
    pub fn paint_bar(&mut self) {
        let k = self.k;
        let side = self.cfg.cote;
        let flat = side.flat();
        let tools = self.tools();
        let (hour, date) = clock();
        let date = if flat { date } else { date.split_once(' ').map(|d| d.1.to_string()).unwrap_or(date) };
        let size = self.brush.width(&hour, 14.0 * k, true).max(self.brush.width(&date, 11.0 * k, false));
        let clock_w = if flat { size + 24.0 * k } else { 46.0 * k };
        let (pad, gap) = (8.0 * k, 4.0 * k);
        let tool = 34.0 * k;
        let fixed = 2.0 * pad + tools.len() as f32 * tool + clock_w + 40.0 * k;
        let n = self.items.len() as f32 + 1.0;
        let m = self.monitor.clone();
        let all = if flat { m.rect.right - m.rect.left } else { self.area[3] - self.area[1] } as f32;
        let icon = (self.cfg.taille * k).min((all - 32.0 * k - fixed) / n - gap - 8.0 * k).max(12.0).floor();
        let cell = icon + 8.0 * k;
        let t = (icon + 22.0 * k).max(if flat { 44.0 * k } else { (size + 12.0 * k).max(50.0 * k) }).round();
        let long = (fixed + n * (cell + gap)).ceil();
        let (w, h) = if flat { (long, t) } else { (t, long) };
        let (x, y) = seat(side, self.area, m.sides(), (w as i32, h as i32), (8.0 * k) as i32);
        let r = self.radius().min(t / 2.0);
        let (ink, accent) = (self.ink(), self.accent());
        let skin = Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
        self.bar.begin([x, y, w as i32, h as i32], r, &skin);
        self.bar.bounds = Some(m.sides());
        self.bar.off = tuck(side, self.bar.at, m.sides(), self.tuck);
        self.hits.clear();
        let bx = |a: f32, c: f32, la: f32, lc: f32| if flat { Box2::new(a, c, la, lc) } else { Box2::new(c, a, lc, la) };
        let outer = matches!(side, Side::Bas | Side::Droite);
        let (f, b) = (&mut self.bar.frame, &mut self.brush);
        let ir = (r * 0.7).min(cell / 2.0);
        let cy = (t - cell) / 2.0;
        let glow = |s: Spot| if self.over == Some(s) { 0.12 } else { 0.0 };
        let mut at = pad;
        let z = bx(at, cy, cell, cell);
        let on = if self.open { 0.18 } else { glow(Spot::Start) };
        if on > 0.0 {
            f.round(b, z, ir, ink.alpha(on));
        }
        let gs = (icon * 0.66).round();
        f.icon(b, icons::GRID, z.x + (cell - gs) / 2.0, z.y + (cell - gs) / 2.0, gs, accent, true);
        self.hits.push((z, Spot::Start));
        at += cell + gap;
        let mut centers = Vec::new();
        for (i, it) in self.items.iter().enumerate() {
            let held = self.drag.filter(|d| d.moved && d.item == i);
            let lift = self.lift.get(i).copied().unwrap_or(0.0);
            let from = held.map(|d| (d.x - cell / 2.0).clamp(0.0, long - cell)).unwrap_or(at);
            let z = bx(at, cy, cell, cell);
            let front = it.windows.iter().any(|t| t.0 == self.front);
            let calls = it.windows.iter().any(|t| self.flash.contains(&t.0));
            let a = if front { 0.13 } else { 0.0 } + lift * 0.09;
            if calls {
                f.round(b, bx(from, cy, cell, cell), ir, accent.alpha(0.4));
            } else if a > 0.0 && held.is_none() {
                f.round(b, z, ir, ink.alpha(a));
            }
            let up = lift * 3.0 * k;
            let p = bx(from + 4.0 * k, cy + 4.0 * k + if outer { -up } else { up }, icon, icon);
            if it.pin.appid == HERE || it.pin.cible == SUMS {
                let (d, full) = if it.pin.cible == SUMS { (icons::CALC, false) } else { (icons::FOLDER, true) };
                f.icon(b, d, p.x, p.y, icon, accent, full);
            } else {
                match self.icons.get(&it.key, icon as u32, || it.pin.cible.clone()) {
                    Some(i) => f.image(i, p.x, p.y),
                    None => {
                        let t: String = it.pin.nom.chars().take(1).flat_map(char::to_uppercase).collect();
                        f.round(b, p, ir * 0.8, ink.alpha(0.14));
                        f.text(b, p.x + icon / 2.0, p.y + icon * 0.68, icon * 0.5, &t, Align::Center, true, ink);
                    }
                }
            }
            let n = it.windows.len().min(3);
            if n > 0 {
                let (dot, wide) = (4.0 * k, if front { 14.0 * k } else { 4.0 * k });
                let total = wide + (n - 1) as f32 * (dot + 2.0 * k);
                let mut dx = from + (cell - total) / 2.0;
                let dy = if outer { t - 6.5 * k } else { 3.5 * k };
                for j in 0..n {
                    let dw = if j == 0 { wide } else { dot };
                    f.round(b, bx(dx, dy, dw, 3.0 * k), 1.5 * k, if front { accent } else { ink.alpha(0.55) });
                    dx += dw + 2.0 * k;
                }
            }
            self.hits.push((z, Spot::App(i)));
            if it.pinned.is_some() && held.is_none() {
                centers.push(at + cell / 2.0);
            }
            at += cell + gap;
        }
        if let Some(d) = self.drag.filter(|d| d.moved) {
            let i = slot(&centers, d.x);
            let c = if i == 0 { centers.first().map(|c| c - cell / 2.0) } else { centers.get(i - 1).map(|c| c + cell / 2.0) };
            if let Some(c) = c {
                f.round(b, bx(c, cy, 2.0 * k, cell), k, accent);
            }
            self.target = i;
        }
        at += 6.0 * k;
        f.fill(bx(at, t * 0.26, k.max(1.0), t * 0.48), ink.alpha(0.16));
        at += 8.0 * k;
        for (s, d) in tools {
            let z = bx(at, (t - tool) / 2.0, tool, tool);
            if self.over == Some(s) {
                f.round(b, z, ir.min(tool / 2.0), ink.alpha(0.12));
            }
            match s {
                Spot::Notice(i) if self.zone.get(i).is_some_and(|z| z.picture.is_some()) => {
                    if let Some(p) = &self.zone[i].picture {
                        f.image(p, z.x + (tool - p.width() as f32) / 2.0, z.y + (tool - p.height() as f32) / 2.0);
                    }
                }
                Spot::Ai if self.watch.on => {
                    let t = assist::now();
                    let (cx, cy) = (z.x + tool / 2.0, z.y + tool / 2.0);
                    f.ring(cx, cy, 13.0 * k, 2.0 * k, 1.0, ink.alpha(0.16));
                    if let Some(p) = self.watch.usage.cinq_heures.and_then(|g| g.live(t)) {
                        f.ring(cx, cy, 13.0 * k, 2.0 * k, p / 100.0, level(p, accent));
                    }
                    f.icon(b, d, cx - 7.0 * k, cy - 7.0 * k, 14.0 * k, ink.alpha(0.88), false);
                    let dot = match self.watch.usage.state(t) {
                        Some((State::Attend, _)) => Some(Color::AMBER),
                        Some((State::Travaille, _)) => Some(accent),
                        Some((State::Erreur, _)) => Some(Color::RED),
                        Some((State::Fini, _)) => Some(Color::GREEN),
                        _ => None,
                    };
                    if let Some(c) = dot {
                        f.round(b, Box2::new(cx + 5.0 * k, cy - 14.0 * k, 9.0 * k, 9.0 * k), 4.5 * k, c);
                    }
                }
                _ => f.icon(b, d, z.x + 8.0 * k, z.y + 8.0 * k, 18.0 * k, ink.alpha(0.88), false),
            }
            self.hits.push((z, s));
            at += tool;
        }
        let deep = if flat { 38.0 * k } else { t - 8.0 * k };
        let z = bx(at + 4.0 * k, (t - deep) / 2.0, long - pad - at - 4.0 * k, deep);
        if self.over == Some(Spot::Clock) {
            f.round(b, z, ir.min(z.h.min(z.w) / 2.0), ink.alpha(0.12));
        }
        let (cx, mid) = (z.x + z.w / 2.0, z.y + z.h / 2.0);
        f.text(b, cx, mid - k, 14.0 * k, &hour, Align::Center, true, ink);
        f.text(b, cx, mid + 13.0 * k, 11.0 * k, &date, Align::Center, false, ink.alpha(0.7));
        if self.center.fresh > 0 {
            f.round(b, Box2::new(z.x + z.w - 10.0 * k, z.y + 3.0 * k, 7.0 * k, 7.0 * k), 3.5 * k, accent);
        }
        self.hits.push((z, Spot::Clock));
        self.shown_time = hour;
        self.bar.present();
    }

    // [DOC-06]
    pub fn label(&self) -> Option<String> {
        let s = self.over?;
        Some(match s {
            Spot::Start => "Applications".into(),
            Spot::App(i) => {
                let it = self.items.get(i)?;
                match it.windows.as_slice() {
                    [(_, t)] => t.clone(),
                    [] => self.name_of(it),
                    v => format!("{} : {} fenêtres", self.name_of(it), v.len()),
                }
            }
            Spot::Ai => {
                let t = assist::now();
                let u = &self.watch.usage;
                let part = |n: &str, g: Option<Gauge>| g.and_then(|g| g.live(t)).map(|p| format!("{n} : {p:.0} %"));
                let v: Vec<String> = [u.phrase(t), part("5 h", u.cinq_heures), part("7 jours", u.sept_jours)].into_iter().flatten().collect();
                if v.is_empty() { "Assistants IA".into() } else { v.join("  ·  ") }
            }
            Spot::Drawer => "Tiroir à modules".into(),
            Spot::Bin => "Corbeille".into(),
            Spot::Tray => "Autres icônes".into(),
            Spot::Notice(i) => self.zone.get(i).map(|z| z.tip.clone()).filter(|t| !t.is_empty())?,
            Spot::Net => match self.status.net {
                Net::Off => "Hors connexion",
                Net::Wired => "Réseau filaire",
                Net::Wifi => "Wi-Fi",
            }
            .into(),
            Spot::Blue => "Bluetooth".into(),
            Spot::Battery => self.status.battery.map(|(p, _)| format!("Batterie : {p} %"))?,
            Spot::Volume => match self.status.volume {
                Some((v, false)) => format!("Volume : {v} %"),
                Some(_) => "Son coupé".into(),
                None => "Aucune sortie audio".into(),
            },
            Spot::Clock if self.center.fresh > 0 => match self.center.fresh {
                1 => "1 nouvelle notification".into(),
                n => format!("{n} nouvelles notifications"),
            },
            Spot::Clock => return None,
        })
    }

    // [DOC-09]
    pub fn notices(&self, chosen: bool) -> impl Iterator<Item = (usize, &Icon)> {
        let list = self.cfg.zone.as_deref().unwrap_or_default();
        self.zone.iter().enumerate().filter(move |(_, z)| {
            !(self.center.blue && z.program.to_lowercase().ends_with("explorer.exe") && z.tip.to_lowercase().contains("bluetooth"))
                && !z.hidden
                && z.picture.is_some()
                && list.contains(&z.program) == chosen
        })
    }

    // [DOC-10]
    pub fn paint_rest(&mut self) {
        let v: Vec<(usize, Option<Pixmap>)> = self.notices(false).map(|(i, z)| (i, z.picture.clone())).collect();
        if v.is_empty() || !self.rest_open {
            self.rest_open = false;
            return self.rest.show(false);
        }
        let k = self.k;
        let (cell, pad) = (40.0 * k, 8.0 * k);
        let cols = v.len().min(5);
        let (w, h) = ((cols as f32 * cell + 2.0 * pad) as i32, (v.len().div_ceil(cols) as f32 * cell + 2.0 * pad) as i32);
        let m = self.monitor.clone();
        let mid = self.hits.iter().find(|h| h.1 == Spot::Tray).map(|h| self.middle(h.0)).unwrap_or(0);
        let (x, y) = self.beside((w, h), Along::Mid(mid), (8.0 * k) as i32);
        let at = [x, y, w, h];
        let (ink, r) = (self.ink(), self.radius().min(16.0 * k));
        let skin = Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
        self.rest.begin(at, r, &skin);
        self.rest_hits.clear();
        for (n, (i, p)) in v.into_iter().enumerate() {
            let z = Box2::new(pad + (n % cols) as f32 * cell, pad + (n / cols) as f32 * cell, cell, cell);
            if self.rest_over == Some(i) {
                self.rest.frame.round(&mut self.brush, z, r * 0.6, ink.alpha(0.13));
            }
            if let Some(p) = p {
                self.rest.frame.image(&p, z.x + (cell - p.width() as f32) / 2.0, z.y + (cell - p.height() as f32) / 2.0);
            }
            self.rest_hits.push((z, i));
        }
        self.rest.present();
        self.rest.show(true);
    }

    // [DOC-11]
    pub fn paint_bubble(&mut self) {
        let Some((b, _)) = self.bubble.clone() else { return self.toast.show(false) };
        let k = self.k;
        let size = 13.0 * k;
        let (w, h) = ((340.0 * k) as i32, (84.0 * k) as i32);
        let m = self.monitor.clone();
        let (x, y) = self.beside((w, h), Along::End, (8.0 * k) as i32);
        let (ink, r) = (self.ink(), self.radius().min(16.0 * k));
        let skin = Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
        self.toast.begin([x, y, w, h], r, &skin);
        let room = w as f32 - 32.0 * k;
        let t = self.brush.elide(&b.title, 14.0 * k, true, room);
        let (l1, l2) = self.brush.wrap(&b.text.replace(['\r', '\n'], " "), size, room);
        let f = &mut self.toast.frame;
        f.text(&mut self.brush, 16.0 * k, 26.0 * k, 14.0 * k, &t, Align::Left, true, ink);
        f.text(&mut self.brush, 16.0 * k, 48.0 * k, size, &l1, Align::Left, false, ink.alpha(0.85));
        f.text(&mut self.brush, 16.0 * k, 66.0 * k, size, &l2, Align::Left, false, ink.alpha(0.85));
        self.toast.present();
        self.toast.show(true);
    }

    // [DOC-07]
    pub fn paint_tip(&mut self) {
        let text = if self.tuck > 0.0
            || self.open
            || self.previews.item.is_some()
            || self.heard.is_some() && self.over == Some(Spot::Volume)
            || self.drag.is_some_and(|d| d.moved)
        {
            None
        } else {
            self.label()
        };
        let Some(t) = text else { return self.tip.show(false) };
        let Some(z) = self.hits.iter().find(|h| Some(h.1) == self.over).map(|h| h.0) else { return };
        let k = self.k;
        let t = t.replace(['\r', '\n'], "  ");
        let t = self.brush.elide(&t, 13.0 * k, false, 360.0 * k);
        let (w, h) = ((self.brush.width(&t, 13.0 * k, false) + 24.0 * k).ceil() as i32, (30.0 * k) as i32);
        let m = self.monitor.clone();
        let (x, y) = self.beside((w, h), Along::Mid(self.middle(z)), (8.0 * k) as i32);
        let (ink, r) = (self.ink(), self.radius().min(10.0 * k));
        let skin = Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
        self.tip.begin([x, y, w, h], r, &skin);
        self.tip.frame.text(&mut self.brush, w as f32 / 2.0, 20.0 * k, 13.0 * k, &t, Align::Center, false, ink);
        self.tip.present();
        self.tip.show(true);
    }

    // [DOC-12]
    pub fn paint_gauge(&mut self, level: u32, muted: bool) {
        let k = self.k;
        let (w, h) = ((236.0 * k) as i32, (44.0 * k) as i32);
        let m = self.monitor.clone();
        let c = if self.cfg.cote.flat() { m.rect.left + m.rect.right } else { m.rect.top + m.rect.bottom } / 2;
        let (x, y) = self.beside((w, h), Along::Mid(c), (12.0 * k) as i32);
        let (ink, accent, r) = (self.ink(), self.accent(), self.radius().min(h as f32 / 2.0));
        let skin = Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
        self.gauge.begin([x, y, w, h], r, &skin);
        let (f, b) = (&mut self.gauge.frame, &mut self.brush);
        let tone = if muted { ink.alpha(0.4) } else { accent };
        f.icon(b, if muted || level == 0 { icons::VOLUME_OFF } else { icons::VOLUME }, 16.0 * k, 13.0 * k, 18.0 * k, tone, false);
        let rail = Box2::new(46.0 * k, h as f32 / 2.0 - 3.0 * k, 128.0 * k, 6.0 * k);
        f.round(b, rail, 3.0 * k, ink.alpha(0.18));
        let part = rail.w * level.min(100) as f32 / 100.0;
        if part >= 1.0 {
            f.round(b, Box2::new(rail.x, rail.y, part.max(rail.h), rail.h), 3.0 * k, tone);
        }
        let t = if muted { "Muet".to_string() } else { format!("{level} %") };
        f.text(b, w as f32 - 16.0 * k, h as f32 / 2.0 + 5.0 * k, 13.0 * k, &t, Align::Right, true, ink);
        self.gauge.present();
        self.gauge.show(true);
    }

    // [DOC-08]
    pub fn ease(&mut self) -> bool {
        self.lift.resize(self.items.len(), 0.0);
        let mut moving = false;
        for (i, l) in self.lift.iter_mut().enumerate() {
            let to = if self.over == Some(Spot::App(i)) { 1.0 } else { 0.0 };
            let d = to - *l;
            if d.abs() < 0.02 {
                *l = to;
            } else {
                *l += d * 0.28;
                moving = true;
            }
        }
        moving
    }
}
