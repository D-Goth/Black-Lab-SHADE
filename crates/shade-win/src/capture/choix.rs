use std::cell::RefCell;

use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::snip::{Area, Grip, Mark, Shot, Spot, Tool, bar_spot, grip, handles, pull};
use shade_core::ui::{Box2, Brush, Frame};
use shade_win::screen::Monitor;
use shade_win::{look, police};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::{Scene, nudge};

const CLASS: PCWSTR = w!("ShadeCapture");
const SCRIM: Color = Color { r: 14, g: 16, b: 20, a: 0.9 };
const HELP: &str = "Cliquez sur une fenêtre ou tracez une zone   ·   Espace : cet écran   ·   A : tout   ·   Échap : annuler";
const NOTHING: Area = Area::new(0, 0, 0, 0);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Tool(Tool),
    Undo,
    Close,
    Done,
}

const BAR: [(&str, Hit); 7] = [
    (icons::PENCIL, Hit::Tool(Tool::Pen)),
    (icons::ARROW, Hit::Tool(Tool::Arrow)),
    (icons::SQUARE, Hit::Tool(Tool::Frame)),
    (icons::HIDE, Hit::Tool(Tool::Hide)),
    (icons::UNDO, Hit::Undo),
    (icons::CLOSE, Hit::Close),
    (icons::CHECK, Hit::Done),
];

// [CAZ-01]
enum Step {
    Seek(Option<Area>),
    Press(Spot, Option<Area>),
    Trace(Spot),
    Keep,
    Pull(Spot, Area, Grip),
    Draw,
}

struct Pick {
    hwnd: HWND,
    scene: Scene,
    dark: Vec<u32>,
    frame: Frame,
    brush: Brush,
    accent: Color,
    step: Step,
    area: Option<Area>,
    marks: Vec<Mark>,
    tool: Option<Tool>,
    hot: Option<Hit>,
    mouse: Spot,
    fix: bool,
    done: Option<bool>,
}

thread_local! {
    static IT: RefCell<Option<Pick>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Pick) -> R) -> Option<R> {
    IT.with(|p| p.try_borrow_mut().ok().and_then(|mut p| p.as_mut().map(f)))
}

// [CAZ-02]
pub fn pick(scene: Scene) -> Option<(Shot, Monitor)> {
    let c = look::config();
    let (x, y) = scene.origin;
    let (w, h) = (scene.shot.w, scene.shot.h);
    let mut at = POINT::default();
    let hwnd = unsafe {
        let class = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None).ok()?.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);
        let _ = GetCursorPos(&mut at);
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        CreateWindowExW(ex, CLASS, w!("Capture d’écran"), WS_POPUP, x, y, w, h, None, None, Some(class.hInstance), None).ok()?
    };
    let last = unsafe { GetForegroundWindow() };
    let mouse = (at.x - x, at.y - y);
    let mut p = Pick {
        hwnd,
        dark: scene.shot.dimmed(),
        frame: Frame::new(w, h),
        brush: police::brush()?,
        accent: Color::hex(&c.verre.accent).unwrap_or(Color::RED),
        step: Step::Seek(None),
        area: None,
        marks: Vec::new(),
        tool: None,
        hot: None,
        mouse,
        fix: c.captures.retouche,
        done: None,
        scene,
    };
    p.step = Step::Seek(p.aim());
    IT.with(|i| *i.borrow_mut() = Some(p));
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);
        if !SetForegroundWindow(hwnd).as_bool() {
            nudge();
            let _ = SetForegroundWindow(hwnd);
        }
        let _ = SetFocus(Some(hwnd));
        let mut m = MSG::default();
        while with(|p| p.done.is_none()).unwrap_or(false) && GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    }
    let p = IT.with(|i| i.borrow_mut().take());
    unsafe {
        if GetForegroundWindow() == hwnd && IsWindow(Some(last)).as_bool() {
            let _ = SetForegroundWindow(last);
        }
        let _ = DestroyWindow(hwnd);
    }
    let mut p = p.filter(|p| p.done == Some(true))?;
    let a = p.area?;
    let m = p.scene.monitor((a.x + a.w / 2, a.y + a.h / 2)).clone();
    p.scene.shot.cut(a, &mut p.marks).map(|s| (s, m))
}

// [CAZ-03]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as i32, (l.0 >> 16) as i16 as i32);
    match m {
        WM_PAINT => {
            if with(Pick::paint).is_none() {
                let _ = unsafe { ValidateRect(Some(h), None) };
            }
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_DPICHANGED => {}
        WM_SETCURSOR if l.0 as u32 & 0xFFFF == HTCLIENT => {
            with(|p| p.point());
            return LRESULT(1);
        }
        WM_MOUSEMOVE => {
            with(|p| p.change(|p| p.motion(at)));
        }
        WM_LBUTTONDOWN => {
            unsafe { SetCapture(h) };
            with(|p| p.change(|p| p.down(at)));
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
            with(|p| p.change(|p| p.up(at)));
        }
        WM_LBUTTONDBLCLK => {
            with(|p| {
                if p.under(at).is_none() && p.tool.is_none() && p.area.is_some_and(|a| a.has(at)) {
                    p.done = Some(true);
                }
            });
        }
        WM_RBUTTONUP => {
            with(|p| p.change(Pick::back));
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            with(|p| p.change(|p| p.key(VIRTUAL_KEY(w.0 as u16))));
        }
        WM_CLOSE | WM_DISPLAYCHANGE => {
            with(|p| p.done = Some(false));
        }
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    if m != WM_PAINT {
        let _ = unsafe { UpdateWindow(h) };
    }
    LRESULT(0)
}

fn held(k: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(k.0 as i32) < 0 }
}

impl Pick {
    fn k(&self) -> f32 {
        let p = self.area.map_or(self.mouse, |a| (a.right() - 1, a.bottom() - 1));
        self.scene.monitor(p).dpi
    }

    // [CAZ-04]
    fn aim(&self) -> Option<Area> {
        self.scene.windows.iter().find(|a| a.has(self.mouse)).copied().or_else(|| self.screen())
    }

    fn screen(&self) -> Option<Area> {
        self.scene.area(&self.scene.monitor(self.mouse).rect).meet(self.scene.shot.room())
    }

    fn lit(&self) -> Option<Area> {
        match self.step {
            Step::Seek(a) | Step::Press(_, a) => a,
            _ => self.area,
        }
    }

    // [CAZ-05]
    fn bar(&self) -> Option<Area> {
        let a = self.area.filter(|_| matches!(self.step, Step::Keep))?;
        let k = self.k();
        let m = self.scene.area(&self.scene.monitor((a.right() - 1, a.bottom() - 1)).work);
        Some(bar_spot(a, m, ((BAR.len() as f32 * 38.0 + 12.0) * k) as i32, (46.0 * k) as i32, (10.0 * k) as i32))
    }

    fn buttons(&self) -> Vec<(Box2, &'static str, Hit)> {
        let Some(b) = self.bar() else { return Vec::new() };
        let k = self.k();
        let at = |n: usize| Box2::new(b.x as f32 + (6.0 + n as f32 * 38.0) * k, b.y as f32 + 5.0 * k, 38.0 * k, 36.0 * k);
        BAR.iter().enumerate().map(|(n, (i, h))| (at(n), *i, *h)).collect()
    }

    fn under(&self, p: Spot) -> Option<Hit> {
        self.buttons().iter().find(|b| b.0.has(p.0 as f32, p.1 as f32)).map(|b| b.2)
    }

    fn help(&mut self) -> Option<Area> {
        if !matches!(self.step, Step::Seek(_)) {
            return None;
        }
        let m = self.scene.monitor(self.mouse);
        let (k, r) = (m.dpi, self.scene.area(&m.rect));
        let w = ((self.brush.width(HELP, 13.0 * k, false) + 36.0 * k) as i32).min(r.w);
        Some(Area::new(r.x + (r.w - w) / 2, r.y + (28.0 * k) as i32, w, (40.0 * k) as i32))
    }

    fn label(&self) -> Option<(Area, String)> {
        let a = self.lit()?;
        let k = self.k();
        let (w, h) = ((104.0 * k) as i32, (26.0 * k) as i32);
        let gap = (8.0 * k) as i32;
        let y = if a.y >= h + gap { a.y - h - gap } else { a.y + gap };
        let x = if a.y >= h + gap { a.x } else { a.x + gap };
        Some((Area::new(x, y, w, h).within(self.scene.shot.room()), format!("{} × {}", a.w, a.h)))
    }

    // [CAZ-06]
    fn change(&mut self, f: impl FnOnce(&mut Self)) {
        let old = self.trace();
        let was = self.stamp();
        f(self);
        if self.stamp() == was {
            return;
        }
        let a = old.join(self.trace()).grow(2);
        let r = RECT { left: a.x, top: a.y, right: a.right(), bottom: a.bottom() };
        let _ = unsafe { InvalidateRect(Some(self.hwnd), Some(&r), false) };
    }

    fn stamp(&self) -> (Option<Area>, u8, Option<Tool>, Option<Hit>, usize, usize) {
        let s = match self.step {
            Step::Seek(_) => 0,
            Step::Press(..) => 1,
            Step::Trace(_) | Step::Pull(..) => 2,
            Step::Keep => 3,
            Step::Draw => 4,
        };
        let last = self.marks.last().map_or(0, |m| m.pts.iter().map(|p| (p.0 * 31 + p.1) as usize).fold(m.pts.len(), |a, b| a.wrapping_mul(33) ^ b));
        (self.lit(), s, self.tool, self.hot, self.marks.len(), last)
    }

    fn trace(&mut self) -> Area {
        let reach = (8.0 * self.k()) as i32;
        let v = [self.lit().map(|a| a.grow(reach)), self.bar(), self.help(), self.label().map(|l| l.0)];
        v.into_iter().flatten().reduce(|a, b| a.join(b)).unwrap_or(NOTHING)
    }

    // [CAZ-07]
    fn motion(&mut self, p: Spot) {
        self.mouse = p;
        let room = self.scene.shot.room();
        let slack = (4.0 * self.k()) as i32;
        match self.step {
            Step::Seek(_) => self.step = Step::Seek(self.aim()),
            Step::Press(from, _) if (p.0 - from.0).abs().max((p.1 - from.1).abs()) > slack => self.step = Step::Trace(from),
            Step::Draw => {
                let p = self.area.map_or(p, |a| a.clamp(p));
                if let Some(m) = self.marks.last_mut() {
                    m.extend(p);
                }
            }
            Step::Pull(from, a, g) => self.area = Some(pull(a, g, (p.0 - from.0, p.1 - from.1), room)),
            Step::Keep => self.hot = self.under(p),
            _ => {}
        }
        if let Step::Trace(from) = self.step {
            self.area = Area::between(from, p).meet(room);
        }
    }

    // [CAZ-08]
    fn down(&mut self, p: Spot) {
        self.mouse = p;
        match self.step {
            Step::Seek(_) => self.step = Step::Press(p, self.aim()),
            Step::Keep if self.under(p).is_some() => {}
            Step::Keep => {
                let Some(a) = self.area else { return };
                let k = self.k();
                if let Some(t) = self.tool.filter(|_| a.has(p)) {
                    self.marks.push(Mark::new(t, p, (3.5 * k).round(), self.accent));
                    self.step = Step::Draw;
                } else if let Some(g) = grip(a, p, (8.0 * k) as i32) {
                    self.step = Step::Pull(p, a, g);
                } else if self.marks.is_empty() {
                    self.area = None;
                    self.step = Step::Press(p, None);
                }
            }
            _ => {}
        }
    }

    fn up(&mut self, p: Spot) {
        match self.step {
            Step::Press(_, a) => match a {
                Some(a) => self.keep(a),
                None => self.step = Step::Seek(self.aim()),
            },
            Step::Trace(_) => match self.area.filter(|a| a.w > 2 && a.h > 2) {
                Some(a) => self.keep(a),
                None => self.back(),
            },
            Step::Draw => {
                if self.marks.last().is_some_and(Mark::empty) {
                    self.marks.pop();
                }
                self.step = Step::Keep;
            }
            Step::Pull(..) => self.step = Step::Keep,
            Step::Keep => match self.under(p) {
                Some(Hit::Tool(t)) => self.tool = (self.tool != Some(t)).then_some(t),
                Some(Hit::Undo) => {
                    self.marks.pop();
                }
                Some(Hit::Close) => self.done = Some(false),
                Some(Hit::Done) => self.done = Some(true),
                None => {}
            },
            Step::Seek(_) => {}
        }
    }

    fn keep(&mut self, a: Area) {
        self.area = Some(a);
        self.step = Step::Keep;
        if !self.fix {
            self.done = Some(true);
        }
    }

    fn back(&mut self) {
        if self.area.is_none() && matches!(self.step, Step::Seek(_)) {
            self.done = Some(false);
        }
        self.marks.clear();
        (self.area, self.tool, self.hot) = (None, None, None);
        self.step = Step::Seek(self.aim());
    }

    // [CAZ-09]
    fn key(&mut self, k: VIRTUAL_KEY) {
        let (ctrl, shift) = (held(VK_CONTROL), held(VK_SHIFT));
        let seek = matches!(self.step, Step::Seek(_));
        match k {
            VK_ESCAPE => self.done = Some(false),
            VK_SPACE if seek => {
                if let Some(a) = self.screen() {
                    self.keep(a);
                }
            }
            VK_A if seek => self.keep(self.scene.shot.room()),
            _ if !matches!(self.step, Step::Keep) => {}
            VK_RETURN => self.done = Some(true),
            VK_C | VK_S if ctrl => self.done = Some(true),
            VK_Z if ctrl => {
                self.marks.pop();
            }
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                let n: i32 = if ctrl { 10 } else { 1 };
                let d = match k {
                    VK_LEFT => (-n, 0),
                    VK_RIGHT => (n, 0),
                    VK_UP => (0, -n),
                    _ => (0, n),
                };
                let g = if shift { Grip { x: d.0.signum().abs(), y: d.1.signum().abs() } } else { Grip { x: 0, y: 0 } };
                let room = self.scene.shot.room();
                self.area = self.area.map(|a| pull(a, g, d, room));
            }
            _ => {}
        }
    }

    // [CAZ-10]
    fn point(&self) {
        let shape = match (self.area, &self.step) {
            (Some(_), Step::Keep) if self.under(self.mouse).is_some() => IDC_HAND,
            (Some(a), Step::Keep) if self.tool.is_some() && a.has(self.mouse) => IDC_CROSS,
            (Some(a), Step::Keep) => match grip(a, self.mouse, (8.0 * self.k()) as i32) {
                Some(Grip { x: 0, y: 0 }) => IDC_SIZEALL,
                Some(Grip { x: _, y: 0 }) => IDC_SIZEWE,
                Some(Grip { x: 0, y: _ }) => IDC_SIZENS,
                Some(Grip { x, y }) if x == y => IDC_SIZENWSE,
                Some(_) => IDC_SIZENESW,
                None => IDC_CROSS,
            },
            _ => IDC_CROSS,
        };
        unsafe { SetCursor(LoadCursorW(None, shape).ok()) };
    }

    // [CAZ-11]
    fn paint(&mut self) {
        let mut ps = PAINTSTRUCT::default();
        unsafe {
            let dc = BeginPaint(self.hwnd, &mut ps);
            let r = ps.rcPaint;
            if let Some(a) = Area::new(r.left, r.top, r.right - r.left, r.bottom - r.top).meet(self.scene.shot.room()) {
                self.draw(a);
                let i = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: self.frame.w,
                        biHeight: -a.h,
                        biPlanes: 1,
                        biBitCount: 32,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let from = self.frame.px[(a.y * self.frame.w) as usize..].as_ptr().cast();
                SetDIBitsToDevice(dc, a.x, a.y, a.w as u32, a.h as u32, a.x, 0, 0, a.h as u32, from, &i, DIB_RGB_COLORS);
            }
            let _ = EndPaint(self.hwnd, &ps);
        }
    }

    // [CAZ-12]
    fn draw(&mut self, a: Area) {
        let lit = self.lit();
        let copy = |f: &mut Frame, from: &[u32], a: Area| {
            for y in a.y..a.bottom() {
                let o = (y * f.w + a.x) as usize;
                f.px[o..o + a.w as usize].copy_from_slice(&from[o..o + a.w as usize]);
            }
        };
        copy(&mut self.frame, &self.dark, a);
        let k = self.k();
        if let Some(l) = lit {
            if let Some(both) = l.meet(a) {
                copy(&mut self.frame, &self.scene.shot.px, both);
                self.frame.clip(Some(both.sheet()));
                self.marks.iter_mut().for_each(|m| m.draw(&mut self.frame, (0, 0), &self.scene.shot));
            }
            self.frame.clip(Some(a.sheet()));
            let line = (1.5 * k).round().max(1.0) as i32;
            let o = l.grow(line);
            for b in
                [Area::new(o.x, o.y, o.w, line), Area::new(o.x, l.bottom(), o.w, line), Area::new(o.x, l.y, line, l.h), Area::new(l.right(), l.y, line, l.h)]
            {
                self.frame.fill(b.sheet(), self.accent);
            }
        }
        self.frame.clip(Some(a.sheet()));
        let (bar, buttons, help, label) = (self.bar(), self.buttons(), self.help(), self.label());
        let (f, b) = (&mut self.frame, &mut self.brush);
        let paper = Color::WHITE;
        if matches!(self.step, Step::Keep)
            && let Some(l) = self.area
        {
            for ((x, y), _) in handles(l) {
                let (big, small) = (5.0 * k, 3.5 * k);
                f.round(b, Box2::new(x as f32 - big, y as f32 - big, big * 2.0, big * 2.0), big, paper);
                f.round(b, Box2::new(x as f32 - small, y as f32 - small, small * 2.0, small * 2.0), small, self.accent);
            }
        }
        if let Some((r, t)) = label {
            f.round(b, r.sheet(), 8.0 * k, SCRIM);
            f.text(b, r.x as f32 + r.w as f32 / 2.0, r.y as f32 + 17.5 * k, 12.5 * k, &t, Align::Center, false, paper);
        }
        if let Some(r) = help {
            let k = self.scene.monitor(self.mouse).dpi;
            f.round(b, r.sheet(), 14.0 * k, SCRIM);
            let t = b.elide(HELP, 13.0 * k, false, r.w as f32 - 24.0 * k);
            f.text(b, r.x as f32 + r.w as f32 / 2.0, r.y as f32 + 25.0 * k, 13.0 * k, &t, Align::Center, false, paper);
        }
        if let Some(r) = bar {
            f.round(b, r.sheet(), 14.0 * k, SCRIM);
            for (r, icon, h) in buttons {
                let on = matches!(h, Hit::Tool(t) if self.tool == Some(t));
                let c = Box2::new(r.x + 2.0 * k, r.y, r.w - 4.0 * k, r.h);
                if h == Hit::Done || on {
                    f.round(b, c, 10.0 * k, self.accent.alpha(if self.hot == Some(h) { 1.0 } else { 0.82 }));
                } else if self.hot == Some(h) {
                    f.round(b, c, 10.0 * k, paper.alpha(0.16));
                }
                let faint = h == Hit::Undo && self.marks.is_empty();
                f.icon(b, icon, r.x + 10.0 * k, r.y + 9.0 * k, 18.0 * k, paper.alpha(if faint { 0.35 } else { 0.95 }), false);
            }
        }
        f.clip(None);
    }
}
