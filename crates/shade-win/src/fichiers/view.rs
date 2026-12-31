use std::path::{Path, PathBuf};

use shade_core::files::{Entry, Sort, count, face, place_name, type_name, weight};
use shade_core::icons;
use shade_core::net::{self, Spot};
use shade_core::paint::{Align, Color};
use shade_core::ui::{Box2, Edit};
use shade_core::views::{Plan, View, line};

use super::ops;
use super::scan::{Volume, date};
use super::tab::State;
use super::thumbs::{Kind, kind_of};
use super::win::{App, Focus};

// [VUE-19]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Deed {
    New,
    Extract,
    Cut,
    Copy,
    Paste,
    Rename,
    Trash,
    Restore,
    Empty,
    Sort,
    View,
    More,
}

// [VUE-01]
#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    Deed(Deed),
    Keep,
    Connect,
    Tab(usize),
    TabClose(usize),
    NewTab,
    Back,
    Next,
    Up,
    Refresh,
    Go(PathBuf),
    PathBox,
    Login,
    Filter,
    FilterClear,
    Column(Sort),
    Row(usize),
    Blank,
    Bar,
    Panel,
    Twin,
    Shut,
    Cut,
    Views,
    Stop,
    Menu,
    Min,
    Max,
    Close,
    Field,
}

const TABS: f32 = 42.0;
const TOOLS: f32 = 46.0;
pub const DEEDS: f32 = 40.0;
const HEAD: f32 = 30.0;
const FOOT: f32 = 28.0;
const PATH: f32 = 34.0;

struct Ink {
    fg: Color,
    soft: Color,
    faint: Color,
    hover: Color,
    accent: Color,
}

impl App {
    pub fn roof(&self) -> f32 {
        TABS + TOOLS + if self.cfg.actions { DEEDS } else { 0.0 }
    }

    // [VUE-02]
    pub fn ground(&self) -> Box2 {
        let (w, h) = (self.frame.w as f32 / self.k, self.frame.h as f32 / self.k);
        let left = if w > 660.0 { 206.0 } else { 0.0 };
        let right = if self.cfg.apercu && w > if self.double() { 1400.0 } else { 900.0 } { 290.0 } else { 0.0 };
        let top = self.roof() + HEAD;
        Box2::new(left, top, (w - left - right).max(50.0), (h - top - FOOT).max(20.0))
    }

    // [VUE-28]
    pub fn list_box(&self) -> Box2 {
        if self.double() { self.half(self.tabs[self.tab].right) } else { self.ground() }
    }

    fn cut_at(&self) -> f32 {
        let f = self.ground();
        (f.w * self.cfg.partage).min(f.w - 160.0).max(160.0).min(f.w * 0.8).round()
    }

    fn half(&self, right: bool) -> Box2 {
        let (f, c) = (self.ground(), self.cut_at());
        let (x, w) = if right { (f.x + c + 4.0, f.w - c - 4.0) } else { (f.x, c - 4.0) };
        Box2::new(x, f.y + PATH, w.max(40.0), (f.h - PATH).max(20.0))
    }

    pub fn far_box(&self, right: bool) -> Box2 {
        let l = self.half(right);
        Box2::new(l.x, l.y - HEAD - PATH, l.w, l.h + HEAD + PATH)
    }

    pub fn tab_width(&self) -> f32 {
        let w = self.frame.w as f32 / self.k;
        ((w - 260.0) / self.tabs.len().max(1) as f32).clamp(70.0, 210.0)
    }

    fn b(&self, r: Box2) -> Box2 {
        Box2::new(r.x * self.k, r.y * self.k, r.w * self.k, r.h * self.k)
    }

    fn fill(&mut self, r: Box2, c: Color) {
        let r = self.b(r);
        self.frame.fill(r, c);
    }

    fn round(&mut self, r: Box2, q: f32, c: Color) {
        let q = if q < 6.0 { q } else { q * self.glass.arrondi.min(36.0) / 20.0 };
        let (r, q) = (self.b(r), q * self.k);
        self.frame.round(&mut self.brush, r, q, c);
    }

    fn text(&mut self, x: f32, y: f32, s: f32, t: &str, a: Align, bold: bool, c: Color) {
        let k = self.k;
        self.frame.text(&mut self.brush, x * k, y * k, s * k, t, a, bold, c);
    }

    fn cut(&mut self, x: f32, y: f32, s: f32, t: &str, room: f32, bold: bool, c: Color) {
        let t = self.brush.elide(t, s, bold, room);
        self.text(x, y, s, &t, Align::Left, bold, c);
    }

    fn icon(&mut self, d: &'static str, x: f32, y: f32, s: f32, c: Color, full: bool) {
        let k = self.k;
        self.frame.icon(&mut self.brush, d, x * k, y * k, s * k, c, full);
    }

    fn clip(&mut self, r: Option<Box2>) {
        let r = r.map(|r| self.b(r));
        self.frame.clip(r);
    }

    fn zone(&mut self, r: Box2, h: Hit) -> bool {
        let on = r.has(self.mouse.0, self.mouse.1) && self.inside;
        self.hits.push((r, h));
        on
    }

    // [VUE-03]
    fn button(&mut self, r: Box2, d: &'static str, h: Hit, on: bool, ink: &Ink) {
        let hot = self.zone(r, h.clone());
        if hot && on {
            let c = if h == Hit::Close { Color { r: 232, g: 17, b: 35, a: 0.9 } } else { ink.hover };
            self.round(r, 8.0, c);
        }
        let s = if matches!(h, Hit::Min | Hit::Max | Hit::Close) { 14.0 } else { 17.0 };
        let c = if on { ink.fg } else { ink.faint };
        self.icon(d, r.x + (r.w - s) / 2.0, r.y + (r.h - s) / 2.0, s, c, false);
    }

    // [VUE-04]
    fn field(&mut self, r: Box2, e: &Edit, s: f32, hint: &str, live: bool, ink: &Ink) {
        self.clip(Some(r));
        let base = r.y + r.h / 2.0 + s * 0.35;
        let at = self.brush.width(&e.head(e.caret), s, false);
        let shift = if live { (at - r.w + 8.0).max(0.0) } else { 0.0 };
        let x = r.x - shift;
        if e.is_empty() {
            self.cut(x, base, s, hint, r.w, false, ink.faint);
        }
        if live {
            let (a, b) = e.span();
            if a != b {
                let (p, q) = (self.brush.width(&e.head(a), s, false), self.brush.width(&e.head(b), s, false));
                self.fill(Box2::new(x + p, r.y + 5.0, q - p, r.h - 10.0), ink.accent.alpha(0.5));
            }
            self.fill(Box2::new(x + at, r.y + 6.0, 1.5, r.h - 12.0), ink.fg);
        }
        self.text(x, base, s, &e.text(), Align::Left, false, ink.fg);
        self.clip(None);
    }

    // [VUE-05]
    pub fn draw(&mut self) {
        self.backdrop();
        self.hits.clear();
        let fg = if self.dark_text { Color::INK } else { Color::WHITE };
        let accent = Color::hex(&self.glass.accent).unwrap_or(Color::GREEN);
        let ink = Ink { fg, soft: fg.alpha(0.72), faint: fg.alpha(0.4), hover: fg.alpha(0.09), accent };
        let l = self.ground();
        let tint = Color::hex(&self.glass.teinte).unwrap_or(Color::INK);
        self.fill(Box2::new(l.x, l.y - HEAD, l.w, l.h + HEAD), tint.alpha(0.42));
        self.draw_tabs(&ink);
        self.draw_tools(&ink);
        if self.cfg.actions {
            self.draw_deeds(&ink);
        }
        if l.x > 0.0 {
            self.draw_side(&ink, l.x);
        }
        if self.double() {
            self.draw_far(&ink);
            self.draw_near(&ink, l);
        } else {
            self.draw_list(&ink, l);
        }
        let w = self.frame.w as f32 / self.k;
        if l.x + l.w < w - 1.0 {
            self.draw_panel(&ink, Box2::new(l.x + l.w, l.y - HEAD, w - l.x - l.w, l.h + HEAD));
        }
        self.draw_foot(&ink);
        if let Some(n) = self.carry {
            let t = format!("Extraire {}", count(n, "élément", "éléments"));
            let b = Box2::new(self.mouse.0 + 14.0, self.mouse.1 - 6.0, self.brush.width(&t, 13.0, true) + 24.0, 28.0);
            self.round(b, 8.0, ink.accent.alpha(0.9));
            self.text(b.x + 12.0, b.y + 19.0, 13.0, &t, Align::Left, true, Color::WHITE);
        }
        self.thumbs.flush();
        let r = if self.maxed { 0.0 } else { self.glass.arrondi.min(32.0) * self.k };
        let line = if self.maxed { 0.0 } else { 1.0 };
        self.frame.outline(r, line, fg.alpha(0.2));
    }

    // [VUE-29]
    fn draw_far(&mut self, ink: &Ink) {
        let own = std::mem::take(&mut self.hits);
        let (band, bar, active) = (self.band.take(), self.bar.take(), std::mem::replace(&mut self.active, false));
        self.across(|a| {
            let l = a.list_box();
            a.draw_head(ink, l, false);
            a.draw_list(ink, l);
        });
        (self.band, self.bar, self.active, self.hits) = (band, bar, active, own);
    }

    fn draw_near(&mut self, ink: &Ink, f: Box2) {
        let l = self.list_box();
        self.draw_head(ink, l, true);
        self.draw_list(ink, l);
        let z = Box2::new(f.x + self.cut_at() - 4.0, f.y - HEAD, 8.0, f.h + HEAD);
        let hot = self.zone(z, Hit::Cut) || self.cutting;
        self.fill(Box2::new(z.x + 3.5, z.y, if hot { 2.0 } else { 1.0 }, z.h), if hot { ink.accent } else { ink.fg.alpha(0.14) });
    }

    // [VUE-30]
    fn draw_head(&mut self, ink: &Ink, l: Box2, live: bool) {
        let r = Box2::new(l.x, l.y - HEAD - PATH, l.w, PATH);
        self.fill(r, ink.fg.alpha(if live { 0.07 } else { 0.02 }));
        self.fill(Box2::new(r.x, r.y, r.w, 2.0), if live { ink.accent } else { ink.fg.alpha(0.08) });
        self.crumbs(Box2::new(r.x + 4.0, r.y + 1.0, r.w - 40.0, 34.0), ink);
        self.button(Box2::new(r.x + r.w - 32.0, r.y + 6.0, 24.0, 24.0), icons::CLOSE, Hit::Shut, true, ink);
    }

    // [VUE-06]
    fn draw_tabs(&mut self, ink: &Ink) {
        let w = self.frame.w as f32 / self.k;
        let tw = self.tab_width();
        for i in 0..self.tabs.len() {
            let r = Box2::new(8.0 + i as f32 * tw, 7.0, tw - 4.0, 32.0);
            let on = i == self.tab;
            let hot = self.zone(r, Hit::Tab(i));
            if on || hot {
                self.round(r, 9.0, ink.fg.alpha(if on { 0.14 } else { 0.07 }));
            }
            let t = self.tabs[i].label();
            let d = if self.tabs[i].search.is_some() {
                icons::SEARCH
            } else if self.tabs[i].twin.is_some() {
                icons::SPLIT
            } else if self.tabs[i].zip.is_some() {
                icons::ARCHIVE
            } else {
                match net::spot(&self.tabs[i].path.to_string_lossy()) {
                    Spot::Pc => icons::MONITOR,
                    Spot::Net => icons::NET,
                    Spot::Bin => icons::TRASH,
                    Spot::Host => icons::SERVER,
                    Spot::Folder => icons::FOLDER,
                }
            };
            self.icon(d, r.x + 10.0, r.y + 8.5, 15.0, if on { ink.accent } else { ink.soft }, true);
            let room = r.w - if on || hot { 60.0 } else { 40.0 };
            self.cut(r.x + 32.0, r.y + 21.0, 13.5, &t, room, on, if on { ink.fg } else { ink.soft });
            if on || hot {
                self.button(Box2::new(r.x + r.w - 27.0, r.y + 5.0, 22.0, 22.0), icons::CLOSE, Hit::TabClose(i), true, ink);
            }
        }
        let x = 10.0 + self.tabs.len() as f32 * tw;
        self.button(Box2::new(x, 8.0, 32.0, 30.0), icons::PLUS, Hit::NewTab, true, ink);
        let max = if self.maxed { icons::RESTORE } else { icons::SQUARE };
        for (i, (d, h)) in [(icons::MINUS, Hit::Min), (max, Hit::Max), (icons::CLOSE, Hit::Close)].into_iter().enumerate() {
            self.button(Box2::new(w - 132.0 + i as f32 * 42.0, 6.0, 40.0, 32.0), d, h, true, ink);
        }
    }

    // [VUE-07]
    fn draw_tools(&mut self, ink: &Ink) {
        let w = self.frame.w as f32 / self.k;
        let y = TABS + 6.0;
        let t = &self.tabs[self.tab];
        let (b, n, u) = (!t.back.is_empty(), !t.next.is_empty(), t.parent().is_some());
        for (i, (d, h, on)) in
            [(icons::LEFT, Hit::Back, b), (icons::RIGHT, Hit::Next, n), (icons::UP, Hit::Up, u), (icons::REFRESH, Hit::Refresh, true)].into_iter().enumerate()
        {
            self.button(Box2::new(8.0 + i as f32 * 36.0, y, 34.0, 34.0), d, h, on, ink);
        }
        let fw = (w * 0.24).clamp(120.0, 260.0);
        let p = Box2::new(158.0, y, (w - 158.0 - fw - 172.0).max(60.0), 34.0);
        let live = self.focus == Focus::Path;
        self.round(p, 10.0, ink.fg.alpha(if live { 0.15 } else { 0.08 }));
        self.zone(p, if live { Hit::Field } else { Hit::PathBox });
        if live {
            let e = self.path_edit.clone();
            self.field(Box2::new(p.x + 12.0, p.y, p.w - 24.0, p.h), &e, 14.0, "Chemin", true, ink);
        } else {
            self.crumbs(p, ink);
        }
        let f = Box2::new(p.x + p.w + 8.0, y, fw, 34.0);
        let live = self.focus == Focus::Filter;
        self.round(f, 10.0, ink.fg.alpha(if live { 0.15 } else { 0.08 }));
        self.zone(f, Hit::Filter);
        self.icon(icons::SEARCH, f.x + 10.0, f.y + 9.5, 15.0, ink.soft, false);
        let e = self.tabs[self.tab].filter.clone();
        let hint = if live { "Entrée : sous-dossiers" } else { "Filtrer" };
        self.field(Box2::new(f.x + 33.0, f.y, f.w - 64.0, f.h), &e, 14.0, hint, live, ink);
        if !e.is_empty() || self.tabs[self.tab].search.is_some() {
            self.button(Box2::new(f.x + f.w - 29.0, f.y + 5.0, 24.0, 24.0), icons::CLOSE, Hit::FilterClear, true, ink);
        }
        self.button(Box2::new(w - 154.0, y, 34.0, 34.0), icons::SPLIT, Hit::Twin, true, ink);
        if self.double() {
            self.round(Box2::new(w - 146.0, y + 31.0, 18.0, 2.5), 1.2, ink.accent);
        }
        let d = self.plan().view.icon();
        self.button(Box2::new(w - 118.0, y, 34.0, 34.0), d, Hit::Views, true, ink);
        self.button(Box2::new(w - 82.0, y, 34.0, 34.0), icons::PANEL, Hit::Panel, true, ink);
        self.button(Box2::new(w - 46.0, y, 34.0, 34.0), icons::SETTINGS, Hit::Menu, true, ink);
    }

    // [VUE-08]
    fn crumbs(&mut self, p: Box2, ink: &Ink) {
        let path = self.tabs[self.tab].path.to_string_lossy().into_owned();
        let v: Vec<(String, PathBuf)> = net::crumbs(&path).into_iter().map(|(n, p)| (n, p.into())).collect();
        let size = 14.0;
        let widths: Vec<f32> = v.iter().map(|(t, _)| self.brush.width(t, size, false).min(220.0) + 16.0).collect();
        let mut from = 0;
        while from + 1 < v.len() && widths[from..].iter().sum::<f32>() + (v.len() - from) as f32 * 14.0 > p.w - 16.0 {
            from += 1;
        }
        self.clip(Some(p));
        let mut x = p.x + 6.0;
        for i in from..v.len() {
            let r = Box2::new(x, p.y + 4.0, widths[i], p.h - 8.0);
            if self.zone(r, Hit::Go(v[i].1.clone())) {
                self.round(r, 7.0, ink.hover);
            }
            let c = if i + 1 == v.len() { ink.fg } else { ink.soft };
            let t = v[i].0.clone();
            self.cut(x + 8.0, p.y + 22.0, size, &t, widths[i] - 15.0, false, c);
            x += widths[i];
            if i + 1 < v.len() {
                self.icon(icons::CHEVRON, x, p.y + 11.0, 12.0, ink.faint, false);
                x += 14.0;
            }
        }
        self.clip(None);
    }

    // [VUE-09]
    fn draw_side(&mut self, ink: &Ink, w: f32) {
        let h = self.frame.h as f32 / self.k;
        let here = self.tabs[self.tab].path.clone();
        let area = Box2::new(0.0, self.roof(), w, h - self.roof());
        self.clip(Some(area));
        let mut y = area.y + 2.0 - self.side;
        let mut rows: Vec<(String, &'static str, PathBuf, Option<f32>)> = vec![("Ce PC".into(), icons::MONITOR, PathBuf::new(), None)];
        rows.extend(self.places.iter().map(|(n, d, p)| (n.clone(), *d, p.clone(), None)));
        y = self.side_rows(ink, y, w, rows, &here);
        y = self.side_title(ink, y, w, "Favoris", Some(Hit::Keep));
        let fav = self.cfg.favoris.clone();
        let rows: Vec<_> =
            fav.iter().map(|p| (place_name(p), if p.starts_with("\\\\") { icons::SERVER } else { icons::STAR }, PathBuf::from(p), None)).collect();
        if rows.is_empty() {
            self.cut(18.0, y + 18.0, 12.5, "Glissez un dossier ici", w - 30.0, false, ink.faint);
            y += 28.0;
        }
        y = self.side_rows(ink, y, w, rows, &here);
        if let Some((p, n)) = self.hold.as_ref().and_then(|h| Some((h.path.clone(), h.to?))) {
            let v = self.fav_rows();
            let at = v.get(n).map(|r| r.y - 2.0).or(v.last().map(|r| r.y + r.h));
            if let Some(at) = at {
                self.round(Box2::new(14.0, at, w - 28.0, 3.0), 1.5, ink.accent);
            }
            let name = place_name(&p.display().to_string());
            let tag = Box2::new((self.mouse.0 + 12.0).min(w - 60.0), self.mouse.1 - 10.0, w - 40.0, 26.0);
            self.round(tag, 8.0, ink.accent.alpha(0.55));
            self.cut(tag.x + 10.0, tag.y + 18.0, 13.0, &name, tag.w - 20.0, false, ink.fg);
        }
        let near = self.volumes.iter().filter(|v| v.kind != 4).map(|v| (v.title(), icons::DRIVE, PathBuf::from(&v.root), Some(v.used()))).collect();
        y = self.side_title(ink, y, w, "Disques", None);
        y = self.side_rows(ink, y, w, near, &here);
        let far = self.volumes.iter().filter(|v| v.kind == 4).map(|v| (v.title(), icons::SERVER, PathBuf::from(&v.root), Some(v.used()))).collect();
        y = self.side_title(ink, y, w, "Réseau", Some(Hit::Connect));
        let mut hosts = vec![("Réseau local".into(), icons::NET, PathBuf::from(net::ROOT), None)];
        hosts.extend(self.cfg.machines.iter().map(|m| (m.clone(), icons::SERVER, PathBuf::from(format!("{}{m}", net::ROOT)), None)));
        y = self.side_rows(ink, y, w, hosts, &here);
        y = self.side_rows(ink, y, w, far, &here);
        self.side_room = (y + self.side - area.y - area.h + 8.0).max(0.0);
        self.clip(None);
    }

    // [VUE-20]
    fn side_title(&mut self, ink: &Ink, y: f32, w: f32, t: &str, add: Option<Hit>) -> f32 {
        let y = y + 6.0;
        self.fill(Box2::new(16.0, y, w - 32.0, 1.0), ink.fg.alpha(0.12));
        self.text(18.0, y + 21.0, 12.0, t, Align::Left, true, ink.soft);
        if let Some(h) = add {
            self.button(Box2::new(w - 38.0, y + 5.0, 24.0, 24.0), icons::PLUS, h, true, ink);
        }
        y + 31.0
    }

    fn side_rows(&mut self, ink: &Ink, mut y: f32, w: f32, rows: Vec<(String, &'static str, PathBuf, Option<f32>)>, here: &Path) -> f32 {
        for (n, d, p, used) in rows {
            let r = Box2::new(8.0, y, w - 16.0, if used.is_some() { 40.0 } else { 32.0 });
            let on = p == here;
            if self.zone(r, Hit::Go(p)) || on {
                self.round(r, 9.0, if on { ink.accent.alpha(0.26) } else { ink.hover });
            }
            self.icon(d, r.x + 10.0, r.y + 8.0, 16.0, if on { ink.fg } else { ink.soft }, false);
            self.cut(r.x + 35.0, r.y + 21.0, 13.5, &n, r.w - 44.0, false, ink.fg);
            if let Some(u) = used {
                let b = Box2::new(r.x + 35.0, r.y + 29.0, r.w - 47.0, 4.0);
                self.round(b, 2.0, ink.fg.alpha(0.14));
                self.round(Box2::new(b.x, b.y, (b.w * u).max(4.0), 4.0), 2.0, if u > 0.9 { ink.accent } else { ink.fg.alpha(0.6) });
            }
            y += r.h + 2.0;
        }
        y
    }

    // [VUE-21]
    fn draw_deeds(&mut self, ink: &Ink) {
        let w = self.frame.w as f32 / self.k;
        let t = &self.tabs[self.tab];
        let (home, pc) = (t.flat(), t.path.as_os_str().is_empty());
        let n = if home { 0 } else { t.picked.len() };
        let here = !home && t.search.is_none();
        let mut list: Vec<(Deed, &str, &'static str, bool)> = vec![
            (Deed::New, "Nouveau", icons::PLUS, here),
            (Deed::Cut, "Couper", icons::CUT, n > 0),
            (Deed::Copy, "Copier", icons::COPY, n > 0),
            (Deed::Paste, "Coller", icons::PASTE, here && ops::can_paste()),
            (Deed::Rename, "Renommer", icons::PENCIL, n == 1),
            (Deed::Trash, "Supprimer", icons::TRASH, n > 0),
            (Deed::Sort, "Trier", icons::ROWS, !pc),
            (Deed::View, "Affichage", icons::EYE, t.search.is_none()),
            (Deed::More, "Plus", icons::MORE, true),
        ];
        let mut lines = [1, 6];
        if t.zip.is_some() {
            let on = !t.picked.is_empty();
            list.splice(..6, [(Deed::Extract, "Extraire", icons::ARCHIVE, true), (Deed::Copy, "Copier", icons::COPY, on)]);
            lines = [2, 2];
        }
        if self.bin() {
            let n = t.picked.len();
            let own = [
                (Deed::Restore, "Restaurer", icons::UNDO, n > 0),
                (Deed::Trash, "Supprimer", icons::TRASH, n > 0),
                (Deed::Empty, "Vider la corbeille", icons::CLOSE, !t.all.is_empty()),
            ];
            list.splice(..6, own);
            lines = [2, 3];
        }
        let size = 13.0;
        let wide: Vec<f32> = list.iter().map(|d| self.brush.width(d.1, size, false) + 41.0).collect();
        let full = wide.iter().sum::<f32>() + 60.0 < w;
        let mut x = 8.0;
        for (i, (deed, name, d, on)) in list.into_iter().enumerate() {
            if lines.contains(&i) {
                self.fill(Box2::new(x + 4.0, TABS + TOOLS + 10.0, 1.0, 18.0), ink.fg.alpha(0.14));
                x += 9.0;
            }
            let r = Box2::new(x, TABS + TOOLS + 3.0, if full { wide[i] } else { 36.0 }, 32.0);
            if self.zone(r, Hit::Deed(deed)) && on {
                self.round(r, 8.0, ink.hover);
            }
            let c = if on { ink.fg } else { ink.faint };
            self.icon(d, r.x + 10.0, r.y + 8.0, 16.0, c, false);
            if full {
                self.text(r.x + 32.0, r.y + 20.5, size, name, Align::Left, false, c);
            }
            x += r.w + 2.0;
        }
    }

    // [VUE-15]
    pub fn plan(&self) -> Plan {
        let t = &self.tabs[self.tab];
        let v = if t.search.is_some() { View::Details } else { t.show.unwrap_or_else(|| self.cfg.view_of(&t.path)) };
        Plan::new(v, self.list_box().w - 18.0, t.view.len(), self.cfg.hauteur_ligne, self.cfg.taille_icones, self.cfg.texte)
    }

    // [VUE-10]
    pub fn columns(&self, w: f32) -> [f32; 3] {
        let k = (self.cfg.texte / 14.0).max(1.0);
        [(420.0, 146.0), (640.0, 150.0), (300.0, 92.0)].map(|(room, c)| if w > room * k { c * k } else { 0.0 })
    }

    // [VUE-11]
    fn draw_list(&mut self, ink: &Ink, l: Box2) {
        let cols = self.columns(l.w);
        let first = l.w - cols.iter().sum::<f32>() - 14.0;
        let mut x = l.x;
        let home = self.tabs[self.tab].path.as_os_str().is_empty();
        if home {
            self.text(l.x + 14.0, l.y - 10.0, 13.0, "Disques et lecteurs", Align::Left, true, ink.fg);
            if self.plan().view == View::Details && cols[2] > 0.0 {
                if cols[0] > 0.0 {
                    self.text(l.x + first + 14.0, l.y - 10.0, 13.0, "Espace utilisé", Align::Left, false, ink.soft);
                }
                self.text(l.x + l.w - 24.0, l.y - 10.0, 13.0, "Libre", Align::Right, false, ink.soft);
            }
        } else {
            let (by, down) = self.sorting();
            let head = [
                ("Nom", Sort::Nom, first),
                (if self.bin() { "Supprimé le" } else { "Modifié" }, Sort::Date, cols[0]),
                (if self.bin() { "Origine" } else { "Type" }, Sort::Type, cols[1]),
                ("Taille", Sort::Taille, cols[2]),
            ];
            for (n, s, w) in head.into_iter().filter(|c| c.2 > 0.0) {
                let r = Box2::new(x, l.y - HEAD, w, HEAD);
                let hot = self.zone(r, Hit::Column(s));
                let on = by == s;
                let c = if on || hot { ink.fg } else { ink.soft };
                let t = if on { format!("{n} {}", if down { "↓" } else { "↑" }) } else { n.into() };
                let (tx, a) = if s == Sort::Taille { (x + w - 10.0, Align::Right) } else { (x + 14.0, Align::Left) };
                self.text(tx, l.y - 10.0, 13.0, &t, a, on, c);
                x += w;
            }
        }
        self.fill(Box2::new(l.x, l.y - 1.0, l.w, 1.0), ink.fg.alpha(0.1));
        self.zone(l, Hit::Blank);
        let p = self.plan();
        let total = p.n;
        let scroll = self.tabs[self.tab].scroll;
        self.clip(Some(l));
        for i in p.shown(scroll, l.h) {
            let c = p.cell(i);
            let r = Box2::new(l.x + 4.0 + c.x, l.y + c.y - scroll, c.w, c.h);
            let hot = self.zone(r.meet(l), Hit::Row(i)) && l.has(self.mouse.0, self.mouse.1) && self.band.is_none();
            let Some(e) = self.tabs[self.tab].at(i).cloned() else { continue };
            if p.view == View::Details {
                self.draw_row(ink, l, r, i, &e, hot, first, cols);
            } else if let Some(d) = self.drive(&e) {
                self.draw_drive(ink, r, i, &e, &d, hot, p.view);
            } else {
                self.draw_cell(ink, l, r, i, &e, hot, p.view);
            }
        }
        if let Some(b) = self.band_box() {
            let b = Box2::new(l.x + 4.0 + b.x, l.y + b.y - scroll, b.w, b.h);
            self.fill(b, ink.accent.alpha(0.16));
            let e = 1.0 / self.k;
            for r in [Box2::new(b.x, b.y, b.w, e), Box2::new(b.x, b.y + b.h - e, b.w, e), Box2::new(b.x, b.y, e, b.h), Box2::new(b.x + b.w - e, b.y, e, b.h)] {
                self.fill(r, ink.accent.alpha(0.8));
            }
        }
        self.clip(None);
        self.notice(ink, l, total);
        let full = p.height();
        if full > l.h {
            let h = (l.h * l.h / full).max(34.0);
            let y = l.y + (l.h - h) * (scroll / (full - l.h)).clamp(0.0, 1.0);
            let zone = Box2::new(l.x + l.w - 12.0, l.y, 12.0, l.h);
            let hot = self.zone(zone, Hit::Bar) || self.bar.is_some();
            self.round(Box2::new(l.x + l.w - 10.0, y + 2.0, 6.0, h - 4.0), 3.0, ink.fg.alpha(if hot { 0.5 } else { 0.24 }));
        }
    }

    // [VUE-16]
    fn draw_row(&mut self, ink: &Ink, l: Box2, r: Box2, i: usize, e: &Entry, hot: bool, first: f32, cols: [f32; 3]) {
        let (rh, size) = (r.h, self.cfg.texte);
        let home = self.tabs[self.tab].path.as_os_str().is_empty();
        let t = &self.tabs[self.tab];
        let on = t.picked.contains(&e.name);
        let aim = t.focus == i && self.focus == Focus::List && self.active;
        if on || hot {
            let c = if on { ink.accent.alpha(if hot { 0.36 } else { 0.28 }) } else { ink.hover };
            self.round(Box2::new(r.x, r.y + 1.0, r.w, rh - 2.0), 7.0, c);
        }
        if aim && !on {
            self.fill(Box2::new(r.x + 3.0, r.y + 8.0, 2.0, rh - 16.0), ink.accent);
        }
        let dim = if e.hidden || self.cut_paths.contains(&self.tabs[self.tab].path.join(&*e.name)) { 0.5 } else { 1.0 };
        let base = r.y + rh / 2.0 + size * 0.35;
        let s = (rh * 0.56).clamp(14.0, 26.0);
        let vol = self.drive(e);
        let (d, col) = vol.as_ref().map(|v| (v.sort().1, None)).unwrap_or_else(|| self.face(e));
        let col = col.map(|[r, g, b]| Color { r, g, b, a: 1.0 }).unwrap_or(ink.accent);
        let col = if self.dark_text { Color { r: col.r / 2, g: col.g / 2, b: col.b / 2, a: 1.0 } } else { col };
        if !self.own_icon(e, r.x + 10.0, r.y + (rh - s) / 2.0, s) {
            self.icon(d, r.x + 10.0, r.y + (rh - s) / 2.0, s, col.alpha(dim), true);
        }
        let nx = r.x + 20.0 + s;
        let room = l.x + first - nx - 10.0;
        if self.focus == Focus::Rename && self.tabs[self.tab].focus == i {
            let f = Box2::new(nx - 6.0, r.y + 2.0, room + 10.0, rh - 4.0);
            self.round(f, 6.0, if self.dark_text { Color::WHITE } else { Color::INK });
            self.zone(f, Hit::Field);
            let ed = self.name_edit.clone();
            self.field(Box2::new(nx, f.y, room, f.h), &ed, size, "Nom", true, ink);
            self.clip(Some(l));
        } else {
            let n = vol.as_ref().map(|v| v.title()).unwrap_or_else(|| e.name.to_string());
            let (n, bold) = (n, false);
            match n.rfind('\\').filter(|_| !home) {
                Some(k) => {
                    let (dir, name) = n.split_at(k + 1);
                    let w = self.brush.width(name, size, bold).min(room * 0.75);
                    self.cut(nx, base, size, name, w + 1.0, bold, ink.fg.alpha(dim));
                    self.cut(nx + w + 12.0, base, size - 1.0, dir.trim_end_matches('\\'), room - w - 14.0, bold, ink.faint);
                }
                None => self.cut(nx, base, size, &n, room, bold, ink.fg.alpha(dim)),
            }
        }
        let mut x = l.x + first;
        let small = size - 0.8;
        let c = ink.soft.alpha(dim);
        if let Some(v) = vol {
            let bar = Box2::new(x + 14.0, r.y + rh / 2.0 - 3.0, (cols[0] + cols[1] - 34.0).max(0.0), 6.0);
            if bar.w > 20.0 && v.total > 0 {
                self.round(bar, 3.0, ink.fg.alpha(0.14));
                self.round(Box2::new(bar.x, bar.y, (bar.w * v.used()).max(6.0), 6.0), 3.0, if v.used() > 0.9 { ink.accent } else { ink.fg.alpha(0.6) });
            }
            if cols[2] > 0.0 && v.total > 0 {
                self.text(l.x + l.w - 24.0, base, small, &weight(v.free), Align::Right, false, c);
            }
            return;
        }
        if cols[0] > 0.0 {
            self.text(x + 14.0, base, small, &date(e.time), Align::Left, false, c);
            x += cols[0];
        }
        if cols[1] > 0.0 {
            self.cut(x + 14.0, base, small, &self.kind_label(e), cols[1] - 18.0, false, c);
        }
        if cols[2] > 0.0 && !e.dir {
            self.text(l.x + l.w - 24.0, base, small, &weight(e.size), Align::Right, false, c);
        }
    }

    // [VUE-17]
    fn own_icon(&mut self, e: &Entry, x: f32, y: f32, s: f32) -> bool {
        let t = &self.tabs[self.tab];
        let Some(kind) = kind_of(e, false, false).filter(|_| !t.flat()) else { return false };
        let Some(p) = self.thumbs.get(&t.path, e, (s * self.k).round() as u32, kind) else { return false };
        self.frame.image(p, x * self.k, y * self.k);
        true
    }

    // [VUE-18]
    fn draw_cell(&mut self, ink: &Ink, l: Box2, r: Box2, i: usize, e: &Entry, hot: bool, v: View) {
        let t = &self.tabs[self.tab];
        let on = t.picked.contains(&e.name);
        let aim = t.focus == i && self.focus == Focus::List && self.active;
        let edit = t.focus == i && self.focus == Focus::Rename;
        let dim = if e.hidden || self.cut_paths.contains(&t.path.join(&*e.name)) { 0.5 } else { 1.0 };
        let z = r.inset(2.0);
        let back = if on { ink.accent.alpha(if hot { 0.36 } else { 0.28 }) } else { ink.hover };
        if on || hot {
            self.round(z, 9.0, back);
        } else if aim {
            self.round(z, 9.0, ink.fg.alpha(0.05));
        }
        let (d, col) = self.face(e);
        let col = col.map(|[r, g, b]| Color { r, g, b, a: 1.0 }).unwrap_or(ink.accent);
        let col = if self.dark_text { Color { r: col.r / 2, g: col.g / 2, b: col.b / 2, a: 1.0 } } else { col };
        let (ix, iy, s) = match v {
            View::Liste => ((r.x + 10.0), r.y + (r.h - (r.h * 0.56).clamp(14.0, 26.0)) / 2.0, (r.h * 0.56).clamp(14.0, 26.0)),
            View::Tuiles => (r.x + 12.0, r.y + 10.0, 48.0),
            View::Galerie => (z.x + 2.0, z.y + 2.0, z.w - 4.0),
            _ => (r.x + (r.w - self.cfg.taille_icones) / 2.0, r.y + 8.0, self.cfg.taille_icones),
        };
        let px = (s * self.k).round() as u32;
        let kind = kind_of(e, v != View::Liste, v == View::Galerie).filter(|_| !self.tabs[self.tab].flat());
        let px = if kind == Some(Kind::Icon) && v == View::Galerie { px / 2 } else { px };
        let mut framed = false;
        let pic = kind.and_then(|m| self.thumbs.get(&self.tabs[self.tab].path, e, px, m));
        if let Some(p) = pic {
            let (w, h) = (p.width() as f32, p.height() as f32);
            self.frame.image(p, ix * self.k + (s * self.k - w) / 2.0, iy * self.k + (s * self.k - h) / 2.0);
            framed = v == View::Galerie && kind == Some(Kind::Cover);
        } else {
            let q = if v == View::Liste || v == View::Tuiles { s } else { (s * 0.72).min(128.0) };
            let up = if v == View::Galerie { 10.0 } else { 0.0 };
            self.icon(d, ix + (s - q) / 2.0, iy + (s - q) / 2.0 - up, q, col.alpha(dim), true);
        }
        if framed && (on || hot) {
            let e = if on { 3.0 } else { 1.5 };
            let c = if on { ink.accent } else { ink.fg.alpha(0.5) };
            for r in [Box2::new(ix, iy, s, e), Box2::new(ix, iy + s - e, s, e), Box2::new(ix, iy, e, s), Box2::new(ix + s - e, iy, e, s)] {
                self.fill(r, c);
            }
        }
        let (size, fg) = (self.cfg.texte, ink.fg.alpha(dim));
        if edit {
            let f = match v {
                View::Liste => Box2::new(ix + s + 4.0, r.y + 2.0, r.w - s - 20.0, r.h - 4.0),
                View::Tuiles => Box2::new(ix + s + 4.0, r.y + 10.0, r.w - s - 24.0, 28.0),
                View::Galerie => Box2::new(z.x + 4.0, z.y + z.h - 32.0, z.w - 8.0, 28.0),
                _ => Box2::new(r.x + 4.0, r.y + r.h - 44.0, r.w - 8.0, 28.0),
            };
            self.round(f, 6.0, if self.dark_text { Color::WHITE } else { Color::INK });
            self.zone(f, Hit::Field);
            let ed = self.name_edit.clone();
            self.field(Box2::new(f.x + 6.0, f.y, f.w - 12.0, f.h), &ed, size, "Nom", true, ink);
            return self.clip(Some(l));
        }
        match v {
            View::Liste => self.cut(ix + s + 10.0, r.y + r.h / 2.0 + size * 0.35, size, &e.name, r.w - s - 28.0, false, fg),
            View::Tuiles => {
                let (x, room) = (ix + s + 12.0, r.w - s - 36.0);
                self.cut(x, r.y + 24.0, size, &e.name, room, false, fg);
                self.cut(x, r.y + 41.0, 12.0, &self.kind_label(e), room, false, ink.soft.alpha(dim * 0.7));
                if !e.dir {
                    self.cut(x, r.y + 56.0, 12.0, &weight(e.size), room, false, ink.soft.alpha(dim * 0.7));
                }
            }
            View::Galerie if framed => {}
            _ => {
                let (a, b) = self.brush.wrap(&e.name, size - 0.5, r.w - 14.0);
                let y = if v == View::Galerie { z.y + z.h - if b.is_empty() { 12.0 } else { 12.0 + line(size) } } else { r.y + 8.0 + s + line(size) + 1.0 };
                self.text(r.x + r.w / 2.0, y, size - 0.5, &a, Align::Center, false, fg);
                self.text(r.x + r.w / 2.0, y + line(size), size - 0.5, &b, Align::Center, false, fg);
            }
        }
    }

    // [VUE-26]
    fn face(&self, e: &Entry) -> (&'static str, Option<[u8; 3]>) {
        match net::spot(&self.tabs[self.tab].path.to_string_lossy()) {
            Spot::Net => (icons::SERVER, None),
            _ => face(e),
        }
    }

    fn kind_label(&self, e: &Entry) -> String {
        match net::spot(&self.tabs[self.tab].path.to_string_lossy()) {
            Spot::Net => "Ordinateur".into(),
            Spot::Bin => self.gone.iter().find(|i| *i.name == *e.name).and_then(|i| net::parent(&i.gone.from)).unwrap_or_default(),
            Spot::Host => "Dossier partagé".into(),
            _ => type_name(e),
        }
    }

    // [VUE-22]
    fn drive(&self, e: &Entry) -> Option<Volume> {
        let home = self.tabs[self.tab].path.as_os_str().is_empty();
        self.volumes.iter().find(|v| home && *v.root == *e.name).cloned()
    }

    // [VUE-23]
    fn gauge(&mut self, ink: &Ink, r: Box2, used: f32) {
        self.round(r, r.h / 2.0, ink.fg.alpha(0.14));
        self.round(Box2::new(r.x, r.y, (r.w * used).max(r.h), r.h), r.h / 2.0, if used > 0.9 { ink.accent } else { ink.fg.alpha(0.6) });
    }

    fn wheel_of(&mut self, ink: &Ink, x: f32, y: f32, r: f32, d: &Volume) {
        let (k, w) = (self.k, (r * 0.13).clamp(4.0, 12.0));
        if d.total > 0 {
            self.frame.ring(x * k, y * k, r * k, w * k, 1.0, ink.fg.alpha(0.14));
            self.frame.ring(x * k, y * k, r * k, w * k, d.used(), ink.accent);
        }
        self.icon(d.sort().1, x - r * 0.4, y - r * 0.4, r * 0.8, ink.fg, true);
    }

    // [VUE-24]
    #[allow(clippy::too_many_arguments)]
    fn draw_drive(&mut self, ink: &Ink, r: Box2, i: usize, e: &Entry, d: &Volume, hot: bool, v: View) {
        let t = &self.tabs[self.tab];
        let on = t.picked.contains(&e.name);
        let aim = t.focus == i && self.focus == Focus::List && self.active;
        let z = r.inset(2.0);
        if on || hot {
            self.round(z, 9.0, if on { ink.accent.alpha(if hot { 0.36 } else { 0.28 }) } else { ink.hover });
        } else if aim {
            self.round(z, 9.0, ink.fg.alpha(0.05));
        }
        let (size, face, mid) = (self.cfg.texte, d.sort().1, r.x + r.w / 2.0);
        let col = if self.dark_text { Color { r: ink.accent.r / 2, g: ink.accent.g / 2, b: ink.accent.b / 2, a: 1.0 } } else { ink.accent };
        let known = d.total > 0;
        match v {
            View::Liste => {
                let s = (r.h * 0.56).clamp(14.0, 26.0);
                let base = r.y + r.h / 2.0 + size * 0.35;
                self.icon(face, r.x + 10.0, r.y + (r.h - s) / 2.0, s, col, true);
                let side = if known { 54.0 } else { 0.0 };
                self.cut(r.x + s + 20.0, base, size, &d.title(), r.w - s - 34.0 - side, false, ink.fg);
                if known {
                    self.text(r.x + r.w - 14.0, base, size - 1.0, &format!("{:.0} %", d.used() * 100.0), Align::Right, false, ink.soft);
                }
            }
            View::Tuiles => {
                self.icon(face, r.x + 14.0, r.y + 14.0, 40.0, col, true);
                let (x, room) = (r.x + 68.0, r.w - 84.0);
                if known {
                    self.cut(x, r.y + 23.0, size, &d.title(), room, false, ink.fg);
                    self.gauge(ink, Box2::new(x, r.y + 32.0, room, 6.0), d.used());
                    self.cut(x, r.y + 56.0, 12.0, &format!("{} libres sur {}", weight(d.free), weight(d.total)), room, false, ink.soft);
                } else {
                    self.cut(x, r.y + 31.0, size, &d.title(), room, false, ink.fg);
                    self.cut(x, r.y + 48.0, 12.0, d.sort().0, room, false, ink.soft);
                }
            }
            View::Galerie => {
                let foot = line(size) + 24.0;
                let q = ((r.h - foot) / 2.0 - 10.0).max(16.0);
                self.wheel_of(ink, mid, r.y + 10.0 + q, q * 0.92, d);
                let y = r.y + r.h - foot + size + 1.0;
                self.middle(mid, y, size, &d.title(), r.w - 16.0, ink.fg);
                let m = if known { format!("{} libres", weight(d.free)) } else { d.sort().0.into() };
                self.middle(mid, y + line(size), 12.0, &m, r.w - 16.0, ink.soft);
            }
            _ => {
                let s = self.cfg.taille_icones;
                let q = (s * 0.72).min(128.0);
                self.icon(face, mid - q / 2.0, r.y + 8.0 + (s - q) / 2.0, q, col, true);
                let y = r.y + 8.0 + s + line(size) + 1.0;
                self.middle(mid, y, size - 0.5, &d.title(), r.w - 14.0, ink.fg);
                if known {
                    let w = (r.w - 32.0).min(150.0);
                    self.gauge(ink, Box2::new(mid - w / 2.0, y + 9.0, w, 6.0), d.used());
                }
            }
        }
    }

    fn middle(&mut self, x: f32, y: f32, s: f32, t: &str, room: f32, c: Color) {
        let t = self.brush.elide(t, s, false, room);
        self.text(x, y, s, &t, Align::Center, false, c);
    }

    // [VUE-25]
    fn drive_panel(&mut self, ink: &Ink, r: Box2, d: &Volume) {
        self.wheel_of(ink, r.x + r.w / 2.0, r.y + 86.0, 58.0, d);
        let (x, w) = (r.x + 18.0, r.w - 36.0);
        self.cut(x, r.y + 184.0, 15.0, &d.title(), w, true, ink.fg);
        let mut facts = vec![("Type", d.sort().0.to_string())];
        if d.total > 0 {
            facts.push(("Utilisé", format!("{}  ·  {:.0} %", weight(d.total.saturating_sub(d.free)), d.used() * 100.0)));
            facts.push(("Libre", weight(d.free)));
            facts.push(("Capacité", weight(d.total)));
        }
        for (i, (a, b)) in facts.into_iter().enumerate() {
            let y = r.y + 210.0 + i as f32 * 22.0;
            self.text(x, y, 13.0, a, Align::Left, false, ink.faint);
            self.cut(x + 78.0, y, 13.0, &b, w - 78.0, false, ink.soft);
        }
    }

    // [VUE-27]
    fn bin_panel(&mut self, ink: &Ink, r: Box2, e: &Entry) {
        let (d, col) = face(e);
        let c = col.map_or(if self.dark_text { ink.fg } else { ink.accent }, |c| Color { r: c[0], g: c[1], b: c[2], a: 1.0 });
        self.icon(d, r.x + r.w / 2.0 - 36.0, r.y + 40.0, 72.0, c, true);
        let (x, w) = (r.x + 18.0, r.w - 36.0);
        self.cut(x, r.y + 150.0, 15.0, &e.name, w, true, ink.fg);
        let mut y = r.y + 178.0;
        for (a, b) in [("Type", type_name(e)), ("Supprimé", date(e.time)), ("Taille", weight(e.size))] {
            self.text(x, y, 13.0, a, Align::Left, false, ink.faint);
            self.cut(x + 78.0, y, 13.0, &b, w - 78.0, false, ink.soft);
            y += 22.0;
        }
        self.text(x, y + 6.0, 13.0, "Emplacement d’origine", Align::Left, false, ink.faint);
        let from = self.kind_label(e);
        let lines = self.brush.flow(&from, 13.0, w);
        for (i, l) in lines.iter().take(5).enumerate() {
            self.text(x, y + 26.0 + i as f32 * 18.0, 13.0, l, Align::Left, false, ink.soft);
        }
    }

    // [VUE-12]
    fn notice(&mut self, ink: &Ink, l: Box2, total: usize) {
        let t = &self.tabs[self.tab];
        let spot = net::spot(&t.path.to_string_lossy());
        let login = matches!(&t.state, State::Failed(_, true)) || spot == Spot::Host && t.state == State::Ready && t.all.is_empty();
        let m = match &t.state {
            State::Failed(e, _) => e.clone(),
            _ if total > 0 => return,
            State::Loading if t.search.is_some() => "Recherche en cours…".into(),
            State::Loading if spot == Spot::Net => "Recherche des machines du réseau…".into(),
            State::Loading if spot == Spot::Host => "Connexion…".into(),
            State::Loading if t.zip.is_some() => "Lecture de l’archive…".into(),
            State::Loading => return,
            State::Ready if t.search.is_some() => "Aucun résultat dans ce dossier et ses sous-dossiers.".into(),
            State::Ready if !t.filter.is_empty() => "Aucun élément ici. Entrée pour chercher dans les sous-dossiers.".into(),
            State::Ready if spot == Spot::Bin => "La corbeille est vide.".into(),
            State::Ready if spot == Spot::Net => "Aucune machine trouvée. Tapez son adresse dans la barre : \\\\nom ou \\\\192.168.1.10".into(),
            State::Ready if spot == Spot::Host => "Aucun dossier partagé visible avec ce compte.".into(),
            State::Ready if t.zip.as_ref().is_some_and(|z| z.1.is_empty()) => "Cette archive est vide.".into(),
            State::Ready => "Ce dossier est vide.".into(),
        };
        let y = l.y + (l.h * 0.4).min(180.0);
        let (a, b) = self.brush.wrap(&m, 15.0, l.w - 40.0);
        self.text(l.x + l.w / 2.0, y, 15.0, &a, Align::Center, false, ink.soft);
        self.text(l.x + l.w / 2.0, y + 21.0, 15.0, &b, Align::Center, false, ink.soft);
        if login {
            let r = Box2::new(l.x + l.w / 2.0 - 75.0, y + 40.0, 150.0, 36.0);
            let hot = self.zone(r, Hit::Login);
            self.round(r, 10.0, ink.accent.alpha(if hot { 0.75 } else { 0.55 }));
            self.text(r.x + r.w / 2.0, r.y + 23.0, 14.0, "Se connecter…", Align::Center, true, ink.fg);
        }
    }

    // [VUE-13]
    fn draw_panel(&mut self, ink: &Ink, r: Box2) {
        self.clip(Some(r));
        let t = &self.tabs[self.tab];
        let (n, size) = t.weigh();
        let cur = t.current().cloned().filter(|e| n == 1 && t.picked.contains(&e.name));
        let (x, w) = (r.x + 18.0, r.w - 36.0);
        let Some(e) = cur else {
            let m = if n > 1 { count(n, "élément sélectionné", "éléments sélectionnés") } else { "Aperçu".into() };
            self.text(r.x + r.w / 2.0, r.y + 60.0, 15.0, &m, Align::Center, n > 1, if n > 1 { ink.fg } else { ink.faint });
            if n > 1 && size > 0 {
                self.text(r.x + r.w / 2.0, r.y + 82.0, 14.0, &weight(size), Align::Center, false, ink.soft);
            }
            return self.clip(None);
        };
        let full = t.full(&e);
        if let Some(d) = self.drive(&e) {
            self.drive_panel(ink, r, &d);
            return self.clip(None);
        }
        if self.bin() {
            self.bin_panel(ink, r, &e);
            return self.clip(None);
        }
        let mut y = r.y + 14.0;
        let ok = self.preview.path == full;
        if let Some(i) = self.preview.image.take().filter(|_| ok) {
            let (iw, ih) = (i.width() as f32 / self.k, i.height() as f32 / self.k);
            self.frame.image(&i, (r.x + (r.w - iw) / 2.0) * self.k, y * self.k);
            self.preview.image = Some(i);
            y += ih + 12.0;
        } else {
            let (d, col) = self.face(&e);
            let col = col.map(|[r, g, b]| Color { r, g, b, a: 1.0 }).unwrap_or(ink.accent);
            self.icon(d, r.x + r.w / 2.0 - 32.0, y + 12.0, 64.0, col, true);
            y += 96.0;
        }
        let name = e.name.rsplit('\\').next().unwrap_or(&e.name).to_string();
        self.cut(x, y + 14.0, 15.0, &name, w, true, ink.fg);
        y += 26.0;
        let mut facts = vec![("Type", self.kind_label(&e)), ("Modifié", date(e.time))];
        if !e.dir {
            facts.push(("Taille", weight(e.size)));
        }
        if ok {
            facts.extend(self.preview.facts.iter().cloned());
        }
        for (a, b) in facts.into_iter().filter(|f| !f.1.is_empty()) {
            self.text(x, y + 14.0, 13.0, a, Align::Left, false, ink.faint);
            self.cut(x + 78.0, y + 14.0, 13.0, &b, w - 78.0, false, ink.soft);
            y += 22.0;
        }
        if ok && !self.preview.text.is_empty() {
            y += 8.0;
            let b = Box2::new(r.x + 10.0, y, r.w - 20.0, r.y + r.h - y - 10.0);
            if b.h > 30.0 {
                self.round(b, 9.0, ink.fg.alpha(0.06));
                self.clip(Some(b.inset(8.0)));
                let text = std::mem::take(&mut self.preview.text);
                for (i, s) in text.iter().enumerate().take(((b.h - 16.0) / 17.0) as usize) {
                    self.cut(b.x + 10.0, b.y + 22.0 + i as f32 * 17.0, 12.5, s, b.w - 20.0, false, ink.soft);
                }
                self.preview.text = text;
            }
        }
        self.clip(None);
    }

    // [VUE-14]
    fn draw_foot(&mut self, ink: &Ink) {
        let (w, h) = (self.frame.w as f32 / self.k, self.frame.h as f32 / self.k);
        let left = self.ground().x + 14.0;
        if let Some((label, part)) = self.work.as_ref().map(|(l, m)| (l.clone(), m.part())) {
            let t = part.map(|p| format!("{label}  ·  {:.0} %", p * 100.0)).unwrap_or(format!("{label}…"));
            let t = self.brush.elide(&t, 13.0, false, (w - left - 230.0).max(60.0));
            self.text(left, h - 9.0, 13.0, &t, Align::Left, false, ink.fg);
            let x = left + self.brush.width(&t, 13.0, false) + 14.0;
            self.round(Box2::new(x, h - 16.0, 140.0, 5.0), 2.5, ink.fg.alpha(0.16));
            if let Some(p) = part.filter(|p| *p > 0.0) {
                self.round(Box2::new(x, h - 16.0, (140.0 * p).max(5.0), 5.0), 2.5, ink.accent);
            }
            self.button(Box2::new(x + 146.0, h - 25.0, 22.0, 22.0), icons::CLOSE, Hit::Stop, true, ink);
            return;
        }
        if let Some(t) = self.said.clone() {
            let t = self.brush.elide(&t, 13.0, false, (w - left - 20.0).max(60.0));
            return self.text(left, h - 9.0, 13.0, &t, Align::Left, false, ink.fg);
        }
        let t = &self.tabs[self.tab];
        let (n, size) = t.weigh();
        let mut s = count(t.view.len(), if t.search.is_some() { "résultat" } else { "élément" }, if t.search.is_some() { "résultats" } else { "éléments" });
        if n > 0 {
            s += &format!("  ·  {}", count(n, "sélectionné", "sélectionnés"));
            if size > 0 {
                s += &format!(", {}", weight(size));
            }
        }
        if t.zip.is_some() {
            s += "  ·  archive, lecture seule";
        }
        if t.state == State::Loading {
            s += "  ·  lecture…";
        }
        let root = t.path.to_string_lossy().chars().take(3).collect::<String>();
        let free = self.volumes.iter().find(|v| v.root.eq_ignore_ascii_case(&root) && v.total > 0).map(|v| format!("{} libres", weight(v.free)));
        self.text(left, h - 9.0, 13.0, &s, Align::Left, false, ink.soft);
        if let Some(f) = free {
            self.text(w - 14.0, h - 9.0, 13.0, &f, Align::Right, false, ink.soft);
        }
    }
}
