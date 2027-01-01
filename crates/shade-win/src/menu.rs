use std::cell::RefCell;
use std::sync::Arc;
use std::time::{Duration, Instant};

use shade_core::config::Glass;
use shade_core::files::fold;
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::ui::{Box2, Brush};
use tiny_skia::Pixmap;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::panel::{Panel, Skin};
use crate::screen::{self, Monitor};
use crate::{look, police, sys};

pub const CLASS: PCWSTR = w!("ShadeMenu");
const ROW: f32 = 32.0;
const LINE: f32 = 9.0;
const PAD: f32 = 6.0;

// [MEN-01]
#[derive(Clone, Default)]
pub struct Item {
    pub text: String,
    pub hint: String,
    pub icon: Option<&'static str>,
    pub image: Option<Pixmap>,
    pub dot: Option<&'static str>,
    pub off: bool,
    pub check: bool,
}

pub enum Row<A> {
    Item(Item, A),
    Line,
    Sub(Item, Vec<Row<A>>),
}

impl<A> Row<A> {
    pub fn new(t: &str, a: A) -> Self {
        let (text, hint) = t.split_once('\t').unwrap_or((t, ""));
        Row::Item(Item { text: text.into(), hint: hint.into(), ..Default::default() }, a)
    }

    pub fn sub(t: &str, v: Vec<Row<A>>) -> Self {
        Row::Sub(Item { text: t.into(), ..Default::default() }, v)
    }

    fn with(mut self, f: impl FnOnce(&mut Item)) -> Self {
        if let Row::Item(i, _) | Row::Sub(i, _) = &mut self {
            f(i);
        }
        self
    }

    pub fn icon(self, d: &'static str) -> Self {
        self.with(|i| i.icon = Some(d))
    }

    pub fn image(self, p: Option<Pixmap>) -> Self {
        self.with(|i| i.image = p)
    }

    pub fn dot(self, c: &'static str) -> Self {
        self.with(|i| i.dot = Some(c))
    }

    pub fn check(self, on: bool) -> Self {
        self.with(|i| i.check = on)
    }

    pub fn when(self, on: bool) -> Self {
        self.with(|i| i.off = !on)
    }
}

// [MEN-02]
#[derive(Debug, Clone, Copy)]
pub enum Place {
    Cursor,
    Above(i32, i32),
    Below(i32, i32),
    Under(i32, i32),
    Drop(i32, i32),
    Right(i32, i32),
    Left(i32, i32),
}

#[derive(Clone)]
enum Go {
    Line,
    Pick(usize),
    Open(Vec<Cell>),
}

#[derive(Clone)]
struct Cell {
    item: Item,
    go: Go,
}

fn flatten<A>(rows: Vec<Row<A>>, acts: &mut Vec<A>) -> Vec<Cell> {
    let mut v: Vec<Cell> = Vec::with_capacity(rows.len());
    for r in rows {
        v.push(match r {
            Row::Line if v.last().is_none_or(|c| matches!(c.go, Go::Line)) => continue,
            Row::Line => Cell { item: Item::default(), go: Go::Line },
            Row::Item(item, a) => {
                acts.push(a);
                Cell { item, go: Go::Pick(acts.len() - 1) }
            }
            Row::Sub(item, s) => Cell { item, go: Go::Open(flatten(s, acts)) },
        });
    }
    if v.last().is_some_and(|c| matches!(c.go, Go::Line)) {
        v.pop();
    }
    v
}

// [MEN-03]
struct Level {
    panel: Panel,
    cells: Vec<Cell>,
    zones: Vec<Box2>,
    at: Option<usize>,
    top: f32,
    full: f32,
}

struct Context {
    brush: Brush,
    glass: Glass,
    back: Option<Arc<Backdrop>>,
    monitor: Monitor,
    k: f32,
    ink: Color,
    accent: Color,
    typed: String,
    levels: Vec<Level>,
}

thread_local! {
    static BRUSH: RefCell<Option<Brush>> = const { RefCell::new(None) };
}

// [MEN-11]
fn toward(from: (i32, i32), to: (i32, i32), edge: i32, side: (i32, i32)) -> bool {
    let (dx, dy, left) = ((to.0 - from.0) as f32, (to.1 - from.1) as f32, (edge - to.0) as f32);
    if dx * left <= 0.0 {
        return false;
    }
    let y = to.1 as f32 + dy / dx * left;
    y > side.0 as f32 - 60.0 && y < side.1 as f32 + 60.0
}

// [MEN-15]
struct Grip {
    born: Instant,
    before: HWND,
    near: Instant,
    next: Instant,
    tries: u32,
    held: bool,
}

impl Grip {
    fn new() -> Self {
        unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) };
        let now = Instant::now();
        Self { born: now, before: unsafe { GetForegroundWindow() }, near: now, next: now + Duration::from_millis(60), tries: 0, held: false }
    }

    fn lost(&mut self, root: HWND, front: bool, inside: bool) -> bool {
        if front || self.held {
            self.held = true;
            return !front && self.born.elapsed().as_millis() > 400;
        }
        let now = Instant::now();
        if inside {
            self.near = now;
        }
        if self.tries < 5 && now >= self.next {
            self.tries += 1;
            self.next = now + Duration::from_millis(80);
            sys::tap(&[(0xE8, true), (0xE8, false)]);
            let _ = unsafe { SetForegroundWindow(root) };
        }
        let f = unsafe { GetForegroundWindow() };
        let moved = f != self.before && f != root && !f.is_invalid() && !self.before.is_invalid();
        moved || now - self.near > Duration::from_secs(8) || unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } != 0
    }
}

fn sought(names: &[String], typed: &str, at: Option<usize>) -> Option<usize> {
    let first = typed.chars().next()?;
    let same = typed.chars().all(|c| c == first);
    let from = at.map_or(0, |a| if typed.chars().count() == 1 { a + 1 } else { a });
    let round = |from: usize, ok: &dyn Fn(&str) -> bool| (0..names.len()).map(|i| (from + i) % names.len()).find(|i| ok(&names[*i]));
    round(from, &|t| t.starts_with(typed))
        .or_else(|| same.then(|| round(at.map_or(0, |a| a + 1), &|t| t.starts_with(first))).flatten())
        .or_else(|| round(0, &|t| t.contains(typed)))
}

// [MEN-12]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
}

// [MEN-04]
pub fn show<A>(rows: Vec<Row<A>>, place: Place) -> Option<A> {
    let mut acts = Vec::new();
    let cells = flatten(rows, &mut acts);
    if cells.is_empty() {
        return None;
    }
    let i = run(cells, place)?;
    acts.into_iter().nth(i)
}

thread_local! {
    static ROOF: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
}

// [MEN-14]
pub fn roof() -> Option<i32> {
    ROOF.get()
}

fn run(cells: Vec<Cell>, place: Place) -> Option<usize> {
    unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None).ok()?.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);
    }
    let p = match place {
        Place::Cursor => cursor(),
        Place::Above(x, y) | Place::Below(x, y) | Place::Under(x, y) | Place::Drop(x, y) | Place::Right(x, y) | Place::Left(x, y) => POINT { x, y },
    };
    let all = screen::monitors();
    let monitor = all.iter().find(|m| m.contains(p.x, p.y)).or(all.first())?.clone();
    let glass = look::config().verre;
    let back = glass.actif.then(|| screen::shared(&monitor, &all, glass.flou)).flatten().map(|b| b.0);
    let brush = BRUSH.with_borrow_mut(Option::take).or_else(police::brush)?;
    let mut brush = brush;
    police::refresh(&mut brush);
    let mut c = Context {
        brush,
        ink: if text_is_dark(&glass, back.as_deref()) { Color::INK } else { Color::WHITE },
        accent: Color::hex(&glass.accent).unwrap_or(Color::WHITE),
        k: monitor.dpi,
        glass,
        back,
        monitor,
        typed: String::new(),
        levels: Vec::new(),
    };
    let before = unsafe { GetForegroundWindow() };
    c.push(cells, |w, h, k| match place {
        Place::Cursor => (p.x, p.y, h),
        Place::Above(x, y) => (x - w / 2, y - h - (6.0 * k) as i32, 0),
        Place::Below(x, y) => (x - w, y, 0),
        Place::Under(x, y) => (x, y, 0),
        Place::Drop(x, y) => (x - w / 2, y + (6.0 * k) as i32, 0),
        Place::Right(x, y) => (x + (6.0 * k) as i32, y - h / 2, 0),
        Place::Left(x, y) => (x - w - (6.0 * k) as i32, y - h / 2, 0),
    });
    ROOF.set(c.levels.first().map(|l| l.panel.at[1]));
    let r = c.pump();
    ROOF.set(None);
    let own = c.front();
    for l in c.levels.drain(..) {
        let _ = unsafe { DestroyWindow(l.panel.hwnd) };
    }
    if own {
        let _ = unsafe { SetForegroundWindow(before) };
    }
    BRUSH.set(Some(c.brush));
    r
}

impl Context {
    // [MEN-05]
    fn push(&mut self, cells: Vec<Cell>, place: impl Fn(i32, i32, f32) -> (i32, i32, i32)) {
        let k = self.k;
        let mut w: f32 = 150.0 * k;
        let mut full = 2.0 * PAD * k;
        for c in &cells {
            let i = &c.item;
            let hint = if i.hint.is_empty() { 0.0 } else { self.brush.width(&i.hint, 12.0 * k, false) + 26.0 * k };
            w = w.max(self.brush.width(&i.text, 13.5 * k, false).min(420.0 * k) + hint + 80.0 * k);
            full += if matches!(c.go, Go::Line) { LINE } else { ROW } * k;
        }
        let m = self.monitor.rect;
        let edge = (6.0 * k) as i32;
        let (w, h) = (w.ceil() as i32, (full.ceil() as i32).min(m.bottom - m.top - 2 * edge));
        let (x, y, flip) = place(w, h, k);
        let y = if y + h > m.bottom - edge && flip > 0 { y - flip } else { y };
        let x = x.min(m.right - w - edge).max(m.left + edge);
        let y = y.min(m.bottom - h - edge).max(m.top + edge);
        let Ok(mut panel) = Panel::new(CLASS, "", if self.levels.is_empty() { WINDOW_EX_STYLE(0) } else { WS_EX_NOACTIVATE }) else { return };
        panel.at = [x, y, w, h];
        self.levels.push(Level { panel, cells, zones: Vec::new(), at: None, top: 0.0, full });
        let n = self.levels.len() - 1;
        if full.ceil() as i32 > h
            && let Some(i) = self.levels[n].cells.iter().position(|c| c.item.check)
        {
            self.levels[n].at = Some(i);
            self.reach(n, i, true);
        }
        self.paint(n);
        self.levels[n].panel.show(true);
        if n == 0 {
            let _ = unsafe { SetForegroundWindow(self.levels[0].panel.hwnd) };
        }
    }

    // [MEN-16]
    fn reach(&mut self, n: usize, i: usize, middle: bool) {
        let k = self.k;
        let l = &mut self.levels[n];
        let y = PAD * k + l.cells[..i].iter().map(|c| if matches!(c.go, Go::Line) { LINE } else { ROW } * k).sum::<f32>();
        let (h, row) = (l.panel.at[3] as f32, ROW * k);
        if middle {
            l.top = y - (h - row) / 2.0;
        } else if y < l.top + PAD * k {
            l.top = y - PAD * k;
        } else if y + row > l.top + h - PAD * k {
            l.top = y + row + PAD * k - h;
        }
        l.top = l.top.clamp(0.0, (l.full - h).max(0.0));
    }

    // [MEN-17]
    fn lift(&self, n: usize) -> Option<(Box2, f32)> {
        let (l, k) = (&self.levels[n], self.k);
        let (w, h) = (l.panel.at[2] as f32, l.panel.at[3] as f32);
        if l.full - h < 1.0 {
            return None;
        }
        let room = h - 2.0 * PAD * k;
        let tall = (room * h / l.full).max(36.0 * k);
        let free = room - tall;
        Some((Box2::new(w - 13.0 * k, PAD * k + free * l.top / (l.full - h), 7.0 * k, tall), (l.full - h) / free.max(1.0)))
    }

    // [MEN-06]
    fn paint(&mut self, n: usize) {
        let k = self.k;
        let (ink, accent) = (self.ink, self.accent);
        let deep = n + 1 == self.levels.len();
        let l = &mut self.levels[n];
        let [.., w, h] = l.panel.at;
        l.top = l.top.clamp(0.0, (l.full - h as f32).max(0.0));
        let lift = self.lift(n);
        let l = &mut self.levels[n];
        let side = if lift.is_some() { 12.0 * k } else { 0.0 };
        let r = (self.glass.arrondi * k).min(22.0 * k);
        let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: 0 };
        l.panel.begin(l.panel.at, r, &skin);
        let (f, b) = (&mut l.panel.frame, &mut self.brush);
        f.fill(Box2::new(0.0, 0.0, w as f32, h as f32), Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 0.22 });
        l.zones.clear();
        let mut y = PAD * k - l.top;
        for (i, c) in l.cells.iter().enumerate() {
            if matches!(c.go, Go::Line) {
                f.fill(Box2::new(14.0 * k, y + LINE / 2.0 * k, w as f32 - 28.0 * k, k.max(1.0)), ink.alpha(0.13));
                l.zones.push(Box2::default());
                y += LINE * k;
                continue;
            }
            let z = Box2::new(PAD * k, y, w as f32 - 2.0 * PAD * k - side, ROW * k);
            let it = &c.item;
            if l.at == Some(i) && !it.off {
                f.round(b, z, (r - PAD * k).max(r * 0.45), accent.alpha(0.34));
            }
            let fg = ink.alpha(if it.off { 0.35 } else { 0.95 });
            let (ix, iy, s) = (z.x + 10.0 * k, z.y + 8.0 * k, 16.0 * k);
            if let Some(c) = it.dot.and_then(Color::hex) {
                let (ring, q) = (if it.check { ink } else { ink.alpha(0.25) }, 14.0 * k);
                f.round(b, Box2::new(ix, z.y + 9.0 * k, q, q), 7.0 * k, ring);
                f.round(b, Box2::new(ix + 2.0 * k, z.y + 11.0 * k, 10.0 * k, 10.0 * k), 5.0 * k, c);
            } else if it.check {
                f.icon(b, icons::CHECK, ix, iy, s, accent, false);
            } else if let Some(p) = &it.image {
                f.image(p, ix + (s - p.width() as f32) / 2.0, iy + (s - p.height() as f32) / 2.0);
            } else if let Some(d) = it.icon {
                f.icon(b, d, ix, iy, s, fg.alpha(if it.off { 0.3 } else { 0.8 }), false);
            }
            let base = z.y + 20.5 * k;
            let hint = if it.hint.is_empty() { 0.0 } else { b.width(&it.hint, 12.0 * k, false) + 12.0 * k };
            let t = b.elide(&it.text, 13.5 * k, false, z.w - 62.0 * k - hint);
            f.text(b, z.x + 36.0 * k, base, 13.5 * k, &t, Align::Left, false, fg);
            if matches!(c.go, Go::Open(_)) {
                f.icon(b, icons::CHEVRON, z.x + z.w - 22.0 * k, z.y + 9.0 * k, 14.0 * k, ink.alpha(0.55), false);
            } else if hint > 0.0 {
                f.text(b, z.x + z.w - 12.0 * k, base, 12.0 * k, &it.hint, Align::Right, false, ink.alpha(0.42));
            }
            l.zones.push(z);
            y += ROW * k;
        }
        if let Some((t, _)) = lift {
            f.round(b, Box2::new(t.x, PAD * k, t.w, h as f32 - 2.0 * PAD * k), t.w / 2.0, ink.alpha(0.08));
            f.round(b, t, t.w / 2.0, ink.alpha(0.45));
        }
        if deep && !self.typed.is_empty() {
            let tw = b.width(&self.typed, 14.0 * k, true) + 24.0 * k;
            let z = Box2::new(w as f32 - tw - 24.0 * k, 12.0 * k, tw, 30.0 * k);
            f.round(b, z, 10.0 * k, accent);
            let on = if accent.luminance() > 0.45 { Color::INK } else { Color::WHITE };
            f.text(b, z.x + tw / 2.0, z.y + 20.0 * k, 14.0 * k, &self.typed, Align::Center, true, on);
        }
        l.panel.present();
    }

    // [MEN-07]
    fn aim(&mut self, n: usize, at: Option<usize>, open: bool) {
        if self.levels[n].at == at && (self.levels.len() > n + 1 || !open) {
            return;
        }
        if at.is_none() && self.levels.len() > n + 1 {
            return;
        }
        for l in self.levels.drain(n + 1..) {
            let _ = unsafe { DestroyWindow(l.panel.hwnd) };
        }
        self.levels[n].at = at;
        self.paint(n);
        let Some(i) = at.filter(|_| open) else { return };
        let Go::Open(v) = &self.levels[n].cells[i].go else { return };
        if self.levels[n].cells[i].item.off || v.is_empty() {
            return;
        }
        let v = v.clone();
        let (z, a, k) = (self.levels[n].zones[i], self.levels[n].panel.at, self.k);
        let right = self.monitor.rect.right;
        self.push(v, |w, _, _| {
            let x = a[0] + a[2] - (3.0 * k) as i32;
            (if x + w > right { a[0] - w + (3.0 * k) as i32 } else { x }, a[1] + (z.y - PAD * k) as i32, 0)
        });
    }

    // [MEN-13]
    fn front(&self) -> bool {
        let f = unsafe { GetForegroundWindow() };
        self.levels.iter().any(|l| l.panel.hwnd == f)
    }

    // [MEN-10]
    fn heading(&self, n: usize, from: POINT, to: POINT) -> bool {
        let Some(next) = self.levels.get(n + 1) else { return false };
        let [x, y, w, h] = next.panel.at;
        let edge = if x > self.levels[n].panel.at[0] { x } else { x + w };
        toward((from.x, from.y), (to.x, to.y), edge, (y, y + h))
    }

    // [MEN-08]
    fn step(&mut self, n: usize, d: isize) {
        let l = &self.levels[n];
        let len = l.cells.len() as isize;
        let mut i = l.at.map(|a| a as isize).unwrap_or(if d > 0 { -1 } else { len });
        for _ in 0..len {
            i = (i + d).rem_euclid(len);
            let c = &l.cells[i as usize];
            if !matches!(c.go, Go::Line) && !c.item.off {
                break;
            }
        }
        self.reach(n, i as usize, false);
        self.aim(n, Some(i as usize), false);
    }

    fn pick(&mut self, n: usize) -> Option<usize> {
        let i = self.levels[n].at?;
        let c = &self.levels[n].cells[i];
        match c.go {
            Go::Pick(a) if !c.item.off => Some(a),
            Go::Open(_) => {
                self.aim(n, Some(i), true);
                None
            }
            _ => None,
        }
    }

    fn slide(&mut self, n: usize, y: f32) {
        if let Some((_, per)) = self.lift(n) {
            self.levels[n].top = (y - PAD * self.k) * per;
            self.paint(n);
        }
    }

    // [MEN-18]
    fn seek(&mut self, n: usize) {
        let l = &self.levels[n];
        let names: Vec<String> = l.cells.iter().map(|c| if c.item.off { String::new() } else { fold(&c.item.text) }).collect();
        if let Some(i) = sought(&names, &fold(&self.typed), l.at) {
            self.reach(n, i, true);
            self.aim(n, Some(i), false);
        }
        self.paint(n);
    }

    // [MEN-09]
    fn pump(&mut self) -> Option<usize> {
        let root = self.levels.first()?.panel.hwnd;
        unsafe { SetTimer(Some(root), 1, 15, None) };
        let mut grip = Grip::new();
        let (mut free, mut last) = (false, cursor());
        let mut wait: Option<(usize, Option<usize>, Instant)> = None;
        let mut drag: Option<(usize, f32)> = None;
        let mut key = Instant::now();
        let mut m = MSG::default();
        loop {
            if !unsafe { GetMessageW(&mut m, None, 0, 0) }.as_bool() {
                unsafe { PostQuitMessage(0) };
                return None;
            }
            let n = self.levels.iter().position(|l| l.panel.hwnd == m.hwnd);
            let (x, y) = (m.lParam.0 as i16 as f32, (m.lParam.0 >> 16) as i16 as f32);
            let deep = self.levels.len() - 1;
            match (m.message, n) {
                (WM_TIMER, Some(0)) => {
                    if !self.typed.is_empty() && key.elapsed().as_millis() > 1200 {
                        self.typed.clear();
                        self.paint(deep);
                    }
                    let pressed = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().fold(false, |a, k| a | (unsafe { GetAsyncKeyState(k.0 as i32) } != 0));
                    free |= !pressed;
                    let p = cursor();
                    if let Some((n, i, _)) = wait.take_if(|w| w.2.elapsed().as_millis() > 280) {
                        self.aim(n, i, true);
                    }
                    let inside = self.levels.iter().any(|l| {
                        let [x, y, w, h] = l.panel.at;
                        p.x >= x && p.y >= y && p.x < x + w && p.y < y + h
                    });
                    let lost = grip.lost(root, self.front(), inside);
                    if lost || pressed && free && !inside && drag.is_none() {
                        unsafe {
                            let _ = PeekMessageW(&mut m, None, WM_LBUTTONDOWN, WM_LBUTTONDOWN, PM_REMOVE);
                        }
                        return None;
                    }
                }
                (WM_LBUTTONDOWN, None) => return None,
                (WM_LBUTTONDOWN, Some(n)) if self.lift(n).is_some_and(|t| x >= t.0.x - 5.0 * self.k) => {
                    if let Some((t, _)) = self.lift(n) {
                        drag = Some((n, if t.has(t.x, y) { y - t.y } else { t.h / 2.0 }));
                        unsafe { SetCapture(m.hwnd) };
                        self.slide(n, y - drag.map_or(0.0, |d| d.1));
                    }
                }
                (WM_MOUSEMOVE, Some(n)) if drag.is_some() => {
                    if let Some((_, grip)) = drag.filter(|d| d.0 == n) {
                        self.slide(n, y - grip);
                    }
                }
                (WM_LBUTTONUP, Some(_)) if drag.is_some() => {
                    drag = None;
                    let _ = unsafe { ReleaseCapture() };
                }
                (WM_MOUSEMOVE, Some(n)) => {
                    let p = cursor();
                    if (p.x, p.y) != (last.x, last.y) {
                        let before = std::mem::replace(&mut last, p);
                        let l = &self.levels[n];
                        let i = l.zones.iter().position(|z| z.has(x, y));
                        if n < deep && i != l.at && self.heading(n, before, p) {
                            let since = wait.filter(|w| w.0 == n).map_or_else(Instant::now, |w| w.2);
                            wait = Some((n, i, since));
                        } else {
                            wait = None;
                            self.aim(n, i, true);
                        }
                    }
                }
                (WM_LBUTTONUP | WM_RBUTTONUP, Some(n)) => {
                    wait = None;
                    let l = &mut self.levels[n];
                    l.at = l.zones.iter().position(|z| z.has(x, y)).or(l.at);
                    if l.zones.iter().any(|z| z.has(x, y))
                        && let Some(a) = self.pick(n)
                    {
                        return Some(a);
                    }
                }
                (WM_MOUSEWHEEL, Some(_)) => {
                    let p = cursor();
                    let n = self.levels.iter().rposition(|l| {
                        let [x, y, w, h] = l.panel.at;
                        p.x >= x && p.y >= y && p.x < x + w && p.y < y + h
                    });
                    if let Some(n) = n {
                        self.levels[n].top -= (m.wParam.0 >> 16) as i16 as f32 / 120.0 * 2.0 * ROW * self.k;
                        self.paint(n);
                    }
                }
                (WM_KEYDOWN | WM_SYSKEYDOWN, Some(_)) => match VIRTUAL_KEY(m.wParam.0 as u16) {
                    VK_ESCAPE | VK_LEFT if deep > 0 => {
                        let at = self.levels[deep - 1].at;
                        self.levels[deep - 1].at = None;
                        self.levels.drain(deep..).for_each(|l| {
                            let _ = unsafe { DestroyWindow(l.panel.hwnd) };
                        });
                        self.aim(deep - 1, at, false);
                    }
                    VK_ESCAPE | VK_MENU | VK_F10 => return None,
                    VK_BACK => {
                        self.typed.pop();
                        key = Instant::now();
                        self.seek(deep);
                    }
                    VK_SPACE if !self.typed.is_empty() => {
                        self.typed.push(' ');
                        key = Instant::now();
                        self.seek(deep);
                    }
                    k @ (VK_HOME | VK_END | VK_PRIOR | VK_NEXT) => {
                        let page = self.levels[deep].panel.at[3] as f32 - 2.0 * ROW * self.k;
                        self.levels[deep].top += match k {
                            VK_HOME => f32::MIN / 2.0,
                            VK_END => f32::MAX / 2.0,
                            VK_PRIOR => -page,
                            _ => page,
                        };
                        self.paint(deep);
                    }
                    VK_DOWN => self.step(deep, 1),
                    VK_UP => self.step(deep, -1),
                    k @ (VK_RIGHT | VK_RETURN | VK_SPACE) => {
                        let at = self.levels[deep].at;
                        let sub = at.is_some_and(|i| matches!(self.levels[deep].cells[i].go, Go::Open(_)));
                        if sub {
                            self.aim(deep, at, true);
                            if self.levels.len() > deep + 1 {
                                self.step(deep + 1, 1);
                            }
                        } else if k != VK_RIGHT
                            && let Some(a) = self.pick(deep)
                        {
                            return Some(a);
                        }
                    }
                    _ => {
                        let _ = unsafe { TranslateMessage(&m) };
                    }
                },
                (WM_CHAR, Some(_)) => {
                    if let Some(c) = char::from_u32(m.wParam.0 as u32).filter(|c| !c.is_control() && *c != ' ' && self.typed.len() < 40) {
                        self.typed.push(c);
                        key = Instant::now();
                        self.seek(deep);
                    }
                }
                _ => {
                    let _ = unsafe { TranslateMessage(&m) };
                    unsafe { DispatchMessageW(&m) };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{sought, toward};

    #[test]
    fn recherche_en_tapant() {
        let v = ["arial", "consolas", "courier new", "dm sans", "segoe ui", "segoe print"].map(String::from);
        let at = |t: &str, at| sought(&v, t, at);
        assert_eq!((at("c", None), at("c", Some(1)), at("c", Some(2))), (Some(1), Some(2), Some(1)));
        assert_eq!((at("cc", Some(1)), at("cou", Some(1)), at("segoe p", Some(4))), (Some(2), Some(2), Some(5)));
        assert_eq!((at("sans", None), at("zz", None), at("", None)), (Some(3), None, None));
    }

    #[test]
    fn trajet_vers_le_sous_menu() {
        let side = (50, 270);
        assert!(toward((100, 80), (106, 84), 360, side));
        assert!(!toward((100, 80), (100, 90), 360, side));
        assert!(!toward((100, 80), (94, 82), 360, side));
        assert!(!toward((100, 80), (102, 92), 360, side));
        assert!(toward((500, 80), (490, 86), 360, side));
    }
}
