use shade_core::calc;
use shade_core::dock::{ACROSS, Along, App, Pin, cell_at, rank, reorder};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::ui::{Box2, Brush, Edit, Frame};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_A, VK_BACK, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LBUTTON, VK_LEFT, VK_NEXT, VK_PRIOR, VK_RETURN, VK_RIGHT,
    VK_TAB, VK_UP,
};

use super::app::{Dock, SUMS, Then};
use super::apps::path_of;
use super::bar::{Icons, down};

const CELL: f32 = 80.0;
const ROW: f32 = 44.0;
const W: f32 = 460.0;
const TOP: f32 = 66.0;
const FOOT: f32 = 50.0;

// [LAN-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spot {
    App(usize),
    Run,
    Sum,
    Power,
    Settings,
    Fav(usize),
}

// [LAN-02]
#[derive(Default)]
pub struct Launcher {
    pub apps: Vec<App>,
    pub query: Edit,
    pub found: Vec<usize>,
    pub at: usize,
    pub top: usize,
    pub hits: Vec<(Box2, Spot)>,
    pub over: Option<Spot>,
    pub rows: usize,
    pub sum: Option<String>,
    pub grab: Option<Grab>,
}

// [LAN-08]
#[derive(Debug, Clone, Copy)]
pub struct Grab {
    pub item: usize,
    pub from: (f32, f32),
    pub at: (f32, f32),
    pub to: usize,
    pub moved: bool,
    pub off: bool,
}

impl Launcher {
    pub fn command(&self) -> Option<String> {
        let t = self.query.text().trim().to_string();
        (!t.is_empty() && self.found.is_empty()).then_some(t)
    }

    pub fn hit(&self, x: f32, y: f32) -> Option<Spot> {
        self.hits.iter().rev().find(|h| h.0.has(x, y)).map(|h| h.1)
    }
}

// [LAN-09]
fn favourite(f: &mut Frame, b: &mut Brush, pics: &mut Icons, p: &Pin, c: Box2, k: f32, ink: Color) {
    let s = 34.0 * k;
    let (x, y) = (c.x + (c.w - s) / 2.0, c.y + 11.0 * k);
    let pic = if p.cible == SUMS { None } else { pics.get(&p.cible, s as u32, || path_of(&p.cible)) };
    match pic {
        Some(p) => f.image(p, x, y),
        None => f.icon(b, if p.cible == SUMS { icons::CALC } else { icons::APP }, x + 3.0 * k, y + 3.0 * k, 28.0 * k, ink.alpha(0.6), false),
    }
    let t = b.elide(&p.nom, 11.5 * k, false, c.w - 8.0 * k);
    f.text(b, c.x + c.w / 2.0, c.y + 65.0 * k, 11.5 * k, &t, Align::Center, false, ink.alpha(0.85));
}

impl Dock {
    // [LAN-03]
    pub fn search(&mut self) {
        let l = &mut self.launcher;
        l.found = rank(&l.apps, &l.query.text(), &self.cfg.utilises);
        l.sum = calc::quick(&l.query.text()).filter(|_| l.found.is_empty());
        (l.at, l.top) = (0, 0);
        self.paint_launcher();
    }

    // [LAN-04]
    pub fn paint_launcher(&mut self) {
        let k = self.k;
        let m = self.monitor.clone();
        let favs = if self.launcher.query.is_empty() { self.cfg.favoris.as_slice() } else { &[] };
        let lines = favs.len().div_ceil(ACROSS);
        let taken = if self.cfg.cote.flat() { self.bar.at[3] as f32 / k + 26.0 } else { 16.0 };
        let room = ((m.rect.bottom - m.rect.top) as f32 / k - taken - TOP - FOOT) / ROW;
        let rows = self.cfg.menu.rows(self.cfg.favoris.len().div_ceil(ACROSS), room.max(1.0) as usize);
        let (w, h) = ((W * k) as i32, ((TOP + rows as f32 * ROW + FOOT) * k) as i32);
        let (x, y) = self.beside((w, h), Along::Start, (10.0 * k) as i32);
        let r = self.radius();
        let (ink, accent) = (self.ink(), self.accent());
        let skin = shade_win::panel::Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
        self.start.begin([x, y, w, h], r, &skin);
        let (f, b, l) = (&mut self.start.frame, &mut self.brush, &mut self.launcher);
        l.hits.clear();
        l.rows = rows - lines * 2;
        let top = TOP + lines as f32 * 2.0 * ROW;
        let wf = w as f32;
        let field = Box2::new(12.0 * k, 12.0 * k, wf - 24.0 * k, 42.0 * k);
        f.round(b, field, (r * 0.6).min(21.0 * k), ink.alpha(0.09));
        f.icon(b, icons::SEARCH, field.x + 13.0 * k, field.y + 12.0 * k, 18.0 * k, ink.alpha(0.6), false);
        let (tx, base) = (field.x + 42.0 * k, field.y + 27.0 * k);
        let size = 15.0 * k;
        f.clip(Some(field.inset(4.0 * k)));
        if l.query.is_empty() {
            f.text(b, tx, base, size, "Rechercher une application", Align::Left, false, ink.alpha(0.45));
        }
        let (s0, s1) = l.query.span();
        let (x0, x1) = (b.width(&l.query.head(s0), size, false), b.width(&l.query.head(s1), size, false));
        if s1 > s0 {
            f.fill(Box2::new(tx + x0, field.y + 11.0 * k, x1 - x0, 20.0 * k), accent.alpha(0.5));
        }
        f.text(b, tx, base, size, &l.query.text(), Align::Left, false, ink);
        let c = b.width(&l.query.head(l.query.caret), size, false);
        f.fill(Box2::new(tx + c, field.y + 11.0 * k, k.max(1.0), 20.0 * k), ink);
        f.clip(None);
        if l.at < l.top {
            l.top = l.at;
        } else if l.at >= l.top + l.rows {
            l.top = l.at + 1 - l.rows;
        }
        let side = (wf - 24.0 * k) / ACROSS as f32;
        let held = l.grab.filter(|g| g.moved && !g.off && g.item < favs.len());
        let mut order: Vec<usize> = (0..favs.len()).collect();
        if let Some(g) = held {
            reorder(&mut order, g.item, g.to);
        }
        for (n, i) in order.into_iter().enumerate() {
            let c = Box2::new(12.0 * k + (n % ACROSS) as f32 * side, (TOP + (n / ACROSS) as f32 * 2.0 * ROW) * k, side, CELL * k);
            if held.is_some_and(|g| g.item == i) {
                f.round(b, c.inset(2.0 * k), r * 0.5, accent.alpha(0.2));
                continue;
            }
            if held.is_none() && l.over == Some(Spot::Fav(i)) {
                f.round(b, c.inset(2.0 * k), r * 0.5, ink.alpha(0.09));
            }
            favourite(f, b, &mut self.icons, &favs[i], c, k, ink);
            l.hits.push((c, Spot::Fav(i)));
        }
        if lines > 0 {
            f.fill(Box2::new(22.0 * k, (top - 5.0) * k, wf - 44.0 * k, k.max(1.0)), ink.alpha(0.1));
        }
        let px = (26.0 * k) as u32;
        for (n, i) in l.found.iter().skip(l.top).take(l.rows).enumerate() {
            let a = &l.apps[*i];
            let row = Box2::new(12.0 * k, (top + n as f32 * ROW) * k, wf - 24.0 * k, (ROW - 2.0) * k);
            let i = l.top + n;
            if i == l.at {
                f.round(b, row, r * 0.5, accent.alpha(0.32));
            } else if l.over == Some(Spot::App(i)) {
                f.round(b, row, r * 0.5, ink.alpha(0.07));
            }
            let pic = if a.id == SUMS { None } else { self.icons.get(&a.id, px, || path_of(&a.id)) };
            match pic {
                Some(p) => f.image(p, row.x + 10.0 * k, row.y + 8.0 * k),
                None if a.id == SUMS => f.icon(b, icons::CALC, row.x + 12.0 * k, row.y + 10.0 * k, 22.0 * k, accent, false),
                None => f.icon(b, icons::APP, row.x + 12.0 * k, row.y + 10.0 * k, 22.0 * k, ink.alpha(0.5), false),
            }
            let t = b.elide(&a.name, 14.0 * k, false, row.w - 64.0 * k);
            f.text(b, row.x + 50.0 * k, row.y + 26.0 * k, 14.0 * k, &t, Align::Left, false, ink);
            l.hits.push((row, Spot::App(i)));
        }
        if let Some(t) = l.command() {
            let row = Box2::new(12.0 * k, TOP * k, wf - 24.0 * k, (ROW - 2.0) * k);
            f.round(b, row, r * 0.5, accent.alpha(0.32));
            f.icon(b, if l.sum.is_some() { icons::CALC } else { icons::RUN }, row.x + 12.0 * k, row.y + 10.0 * k, 22.0 * k, ink, false);
            let t = match &l.sum {
                Some(r) => format!("= {r}"),
                None => format!("Exécuter « {t} »"),
            };
            let t = b.elide(&t, 14.0 * k, l.sum.is_some(), row.w - 64.0 * k);
            f.text(b, row.x + 50.0 * k, row.y + 26.0 * k, 14.0 * k, &t, Align::Left, l.sum.is_some(), ink);
            l.hits.push((row, if l.sum.is_some() { Spot::Sum } else { Spot::Run }));
        }
        if l.found.len() > l.rows {
            let (all, y0) = ((l.rows as f32 * ROW - 2.0) * k, top * k);
            let len = (all * l.rows as f32 / l.found.len() as f32).max(24.0 * k);
            let pos = (all - len) * l.top as f32 / (l.found.len() - l.rows) as f32;
            f.round(b, Box2::new(wf - 8.0 * k, y0 + pos, 4.0 * k, len), 2.0 * k, ink.alpha(0.25));
        }
        let fy = h as f32 - FOOT * k;
        f.fill(Box2::new(0.0, fy, wf, k.max(1.0)), ink.alpha(0.1));
        let user = std::env::var("USERNAME").unwrap_or_default();
        f.text(b, 22.0 * k, fy + 31.0 * k, 13.0 * k, &user, Align::Left, true, ink.alpha(0.75));
        for (n, (d, s)) in [(icons::POWER, Spot::Power), (icons::SETTINGS, Spot::Settings)].into_iter().enumerate() {
            let z = Box2::new(wf - (48.0 + 42.0 * n as f32) * k, fy + 7.0 * k, 36.0 * k, 36.0 * k);
            if l.over == Some(s) {
                f.round(b, z, r * 0.5, ink.alpha(0.1));
            }
            f.icon(b, d, z.x + 9.0 * k, z.y + 9.0 * k, 18.0 * k, ink.alpha(0.85), false);
            l.hits.push((z, s));
        }
        if let Some(g) = held {
            let c = Box2::new(g.at.0 - side / 2.0, g.at.1 - CELL * k / 2.0, side, CELL * k);
            f.round(b, c.inset(2.0 * k), r * 0.5, ink.alpha(0.16));
            favourite(f, b, &mut self.icons, &favs[g.item], c, k, ink);
        }
        self.start.present();
    }

    // [LAN-10]
    pub fn grab(&mut self, x: f32, y: f32) -> Option<HWND> {
        let Some(Spot::Fav(i)) = self.launcher.hit(x, y) else { return None };
        self.launcher.grab = Some(Grab { item: i, from: (x, y), at: (x, y), to: i, moved: false, off: false });
        Some(self.start.hwnd)
    }

    pub fn carry(&mut self, x: f32, y: f32) -> bool {
        let k = self.k;
        let n = self.cfg.favoris.len();
        let Some(g) = &mut self.launcher.grab else { return false };
        g.at = (x, y);
        g.moved |= (x - g.from.0).hypot(y - g.from.1) > 6.0 * k;
        if g.moved && !g.off {
            g.to = cell_at((x - 12.0 * k, y - TOP * k), ((W - 24.0) * k / ACROSS as f32, 2.0 * ROW * k), ACROSS, n);
            self.paint_launcher();
        }
        true
    }

    pub fn drop_favourite(&mut self) -> bool {
        let Some(g) = self.launcher.grab.take().filter(|g| g.moved) else { return false };
        unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) };
        if !g.off && g.to != g.item {
            reorder(&mut self.cfg.favoris, g.item, g.to);
            self.save();
        }
        self.launcher.over = None;
        self.paint_launcher();
        true
    }

    pub fn let_go(&mut self) {
        if self.launcher.grab.take().is_some_and(|g| g.moved) {
            self.paint_launcher();
        }
    }

    // [LAN-05]
    pub fn launcher_key(&mut self, k: VIRTUAL_KEY) -> Then {
        let (ctrl, shift) = (down(0x11), down(0x10));
        let l = &mut self.launcher;
        if let Some(g) = l.grab.as_mut().filter(|g| g.moved && !g.off && k == VK_ESCAPE) {
            g.off = true;
            self.paint_launcher();
            return Then::Nothing;
        }
        let last = l.found.len().saturating_sub(1);
        let mut moved = true;
        match k {
            VK_ESCAPE if l.query.is_empty() => return Then::CloseStart,
            VK_ESCAPE => {
                l.query = Edit::default();
                self.search();
                return Then::Nothing;
            }
            VK_RETURN => return self.launcher_open(),
            VK_DOWN => l.at = (l.at + 1).min(last),
            VK_TAB if !shift => l.at = (l.at + 1).min(last),
            VK_UP | VK_TAB => l.at = l.at.saturating_sub(1),
            VK_NEXT => l.at = (l.at + l.rows).min(last),
            VK_PRIOR => l.at = l.at.saturating_sub(l.rows),
            _ => moved = false,
        }
        if !moved {
            match k {
                VK_LEFT => l.query.step(true, ctrl, shift),
                VK_RIGHT => l.query.step(false, ctrl, shift),
                VK_HOME => l.query.jump(0, shift),
                VK_END => l.query.jump(usize::MAX, shift),
                VK_A if ctrl => l.query.all(),
                VK_BACK | VK_DELETE => {
                    l.query.erase(k == VK_BACK, ctrl);
                    self.search();
                    return Then::Nothing;
                }
                _ => return Then::Nothing,
            }
        }
        self.paint_launcher();
        Then::Nothing
    }

    // [LAN-06]
    pub fn launcher_open(&mut self) -> Then {
        if self.launcher.sum.is_some() {
            return Then::Sum(self.launcher.query.text());
        }
        if let Some(c) = self.launcher.command() {
            return Then::Command(c);
        }
        let Some(a) = self.launcher.found.get(self.launcher.at).map(|i| self.launcher.apps[*i].clone()) else { return Then::Nothing };
        self.cfg.used(&a.id);
        self.save();
        Then::Launch(path_of(&a.id))
    }

    // [LAN-07]
    pub fn favourite_open(&mut self, i: usize) -> Then {
        let Some(id) = self.cfg.favoris.get(i).map(|p| p.cible.clone()) else { return Then::Nothing };
        self.cfg.used(&id);
        self.save();
        Then::Launch(path_of(&id))
    }

    pub fn accent(&self) -> Color {
        Color::hex(&self.glass.accent).unwrap_or(Color::WHITE)
    }
}
