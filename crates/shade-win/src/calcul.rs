use std::cell::RefCell;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use shade_core::calc::{Calc, Press, clean, pretty};
use shade_core::config::Glass;
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::paint::{Align, Color};
use shade_core::ui::{Box2, Brush, Edit, Frame};
use shade_win::screen::{self, Monitor};
use shade_win::{bus, clip, look, police, sys};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::{fichiers, host};

const CLASS: PCWSTR = w!("ShadeCalcul");
pub const OPEN: &str = "--calculatrice";
const ALONE: isize = 1;
const SHOW: u32 = WM_APP + 1;
const W: f32 = 328.0;
const H: f32 = 540.0;
const TOP: f32 = 44.0;
const PAD: f32 = 14.0;
const KEYS: f32 = 186.0;
const CELL: f32 = 57.0;
const LINE: f32 = 50.0;

static WINDOW: AtomicIsize = AtomicIsize::new(0);
static PINNED: AtomicBool = AtomicBool::new(false);
static KEPT: Mutex<Option<Calc>> = Mutex::new(None);

#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Plain,
    Soft,
    Strong,
}

// [CLW-01]
const PAD_KEYS: [(&str, Press, Tone); 24] = [
    ("C", Press::Clear, Tone::Soft),
    ("", Press::Back, Tone::Soft),
    ("%", Press::Put('%'), Tone::Soft),
    ("÷", Press::Put('÷'), Tone::Soft),
    ("√", Press::Put('√'), Tone::Soft),
    ("(", Press::Put('('), Tone::Soft),
    (")", Press::Put(')'), Tone::Soft),
    ("×", Press::Put('×'), Tone::Soft),
    ("7", Press::Put('7'), Tone::Plain),
    ("8", Press::Put('8'), Tone::Plain),
    ("9", Press::Put('9'), Tone::Plain),
    ("−", Press::Put('−'), Tone::Soft),
    ("4", Press::Put('4'), Tone::Plain),
    ("5", Press::Put('5'), Tone::Plain),
    ("6", Press::Put('6'), Tone::Plain),
    ("+", Press::Put('+'), Tone::Soft),
    ("1", Press::Put('1'), Tone::Plain),
    ("2", Press::Put('2'), Tone::Plain),
    ("3", Press::Put('3'), Tone::Plain),
    ("^", Press::Put('^'), Tone::Soft),
    ("±", Press::Sign, Tone::Plain),
    ("0", Press::Put('0'), Tone::Plain),
    (",", Press::Put(','), Tone::Plain),
    ("=", Press::Equals, Tone::Strong),
];

// [CLW-02]
pub fn open(t: Option<String>) {
    match WINDOW.compare_exchange(0, ALONE, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => {
            std::thread::spawn(move || {
                if let Err(e) = run(t) {
                    sys::alert(&format!("La calculatrice n’a pas pu s’ouvrir.\n\n{e}"));
                }
                WINDOW.store(0, Ordering::SeqCst);
                host::ended();
            });
        }
        Err(h) if h != ALONE => {
            let b = Box::into_raw(Box::new(t));
            if !bus::post(h, SHOW, 0, b as isize) {
                drop(unsafe { Box::from_raw(b) });
            }
        }
        Err(_) => {}
    }
}

pub fn shown() -> bool {
    WINDOW.load(Ordering::SeqCst) != 0
}

pub fn close() {
    let h = WINDOW.load(Ordering::SeqCst);
    if h > ALONE {
        bus::post(h, WM_CLOSE, 0, 0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Key(usize),
    Past(usize),
    Wipe,
    List,
    Pin,
    Copy,
    Shrink,
    Close,
}

struct App {
    hwnd: HWND,
    frame: Frame,
    brush: Brush,
    glass: Glass,
    ink: Color,
    accent: Color,
    k: f32,
    back: Option<(Arc<Backdrop>, Monitor)>,
    calc: Calc,
    hits: Vec<(Box2, Hit)>,
    hot: Option<Hit>,
    down: Option<Hit>,
    list: bool,
    top: usize,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

// [CLW-03]
fn run(t: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            hIcon: sys::icon(true),
            hIconSm: sys::icon(false),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&class);
        let mut c = POINT::default();
        let _ = GetCursorPos(&mut c);
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains(c.x, c.y)).or(all.first()).ok_or("aucun écran")?;
        let (w, h) = ((W * m.dpi) as i32, (H * m.dpi) as i32);
        let (x, y) = (m.work.left + (m.work.right - m.work.left - w) / 2, m.work.top + (m.work.bottom - m.work.top - h) / 2);
        let ex = if PINNED.load(Ordering::Relaxed) { WS_EX_TOPMOST } else { WINDOW_EX_STYLE(0) };
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let hwnd = CreateWindowExW(ex, CLASS, w!("Calculatrice"), style, x, y.max(m.work.top), w, h, None, None, Some(inst.into()), None)?;
        fichiers::win::clear(hwnd);
        let app = App::new(hwnd)?;
        APP.with(|a| *a.borrow_mut() = Some(app));
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER);
        with(|a| {
            a.resize();
            a.load(t);
        });
        bus::join(hwnd);
        WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        bus::leave(hwnd);
        if let Some(a) = APP.with(|a| a.borrow_mut().take())
            && let Ok(mut k) = KEPT.lock()
        {
            *k = Some(a.calc);
        }
    }
    Ok(())
}

// [CLW-04]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    match m {
        WM_NCCALCSIZE if w.0 != 0 => {}
        WM_NCHITTEST => {
            let mut p = POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 };
            let _ = unsafe { ScreenToClient(h, &mut p) };
            let (x, y) = (p.x as f32, p.y as f32);
            let bar = with(|a| y < TOP * a.k && a.under((x, y)).is_none()).unwrap_or(false);
            return LRESULT(if bar { HTCAPTION } else { HTCLIENT } as isize);
        }
        WM_NCACTIVATE | WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            if with(App::paint).is_none() {
                let _ = unsafe { ValidateRect(Some(h), None) };
            }
        }
        WM_SIZE => {
            with(App::resize);
        }
        WM_MOVE => {
            with(App::moved);
        }
        WM_DPICHANGED => {
            let r = unsafe { *(l.0 as *const RECT) };
            let k = (w.0 & 0xFFFF) as f32 / 96.0;
            with(|a| a.k = k);
            let _ = unsafe { SetWindowPos(h, None, r.left, r.top, (W * k) as i32, (H * k) as i32, SWP_NOZORDER | SWP_NOACTIVATE) };
        }
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            let _ = unsafe { TrackMouseEvent(&mut t) };
            with(|a| {
                let o = a.under(at);
                if o != a.hot {
                    a.hot = o;
                    a.dirty();
                }
            });
        }
        WM_MOUSELEAVE => {
            with(|a| {
                a.hot = None;
                a.dirty();
            });
        }
        WM_LBUTTONDOWN => {
            unsafe { SetCapture(h) };
            with(|a| {
                a.down = a.under(at);
                a.dirty();
            });
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
            let hit = with(|a| {
                let d = a.down.take();
                a.dirty();
                a.under(at).filter(|x| Some(*x) == d)
            });
            if let Some(x) = hit.flatten() {
                press(h, x);
            }
        }
        WM_MOUSEWHEEL => {
            let up = (w.0 >> 16) as i16 > 0;
            with(|a| {
                let most = a.calc.past.len().saturating_sub(1);
                a.top = if up { a.top.saturating_sub(1) } else { (a.top + 1).min(most) };
                a.dirty();
            });
        }
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32).filter(|c| !c.is_control()) {
                with(|a| a.type_in(if c == '=' { Press::Equals } else { Press::Put(c) }));
            }
        }
        WM_KEYDOWN => {
            if with(|a| a.key(VIRTUAL_KEY(w.0 as u16))) == Some(true) {
                let _ = unsafe { DestroyWindow(h) };
            }
        }
        SHOW => {
            let t = unsafe { Box::from_raw(l.0 as *mut Option<String>) };
            with(|a| a.load(*t));
            unsafe {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindow(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
            }
        }
        bus::WALL => {
            with(App::reglass);
        }
        bus::LOOK => {
            with(|a| {
                police::refresh(&mut a.brush);
                a.reglass();
            });
        }
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

// [CLW-05]
fn press(h: HWND, x: Hit) {
    match x {
        Hit::Close => {
            let _ = unsafe { DestroyWindow(h) };
        }
        Hit::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Hit::Pin => {
            let on = !PINNED.fetch_xor(true, Ordering::Relaxed);
            let _ = unsafe { SetWindowPos(h, Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) };
            with(|a| a.dirty());
        }
        x => {
            with(|a| a.go(x));
        }
    }
}

impl App {
    fn new(hwnd: HWND) -> Result<Self, Box<dyn std::error::Error>> {
        let mut a = Self {
            hwnd,
            frame: Frame::new(1, 1),
            brush: police::brush().ok_or("police introuvable")?,
            glass: look::config().verre,
            ink: Color::WHITE,
            accent: Color::WHITE,
            k: unsafe { GetDpiForWindow(hwnd) }.max(48) as f32 / 96.0,
            back: None,
            calc: KEPT.lock().ok().and_then(|mut k| k.take()).unwrap_or_default(),
            hits: Vec::new(),
            hot: None,
            down: None,
            list: false,
            top: 0,
        };
        a.reglass();
        Ok(a)
    }

    fn dirty(&self) {
        let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
    }

    fn load(&mut self, t: Option<String>) {
        if let Some(t) = t {
            self.calc.set(&t);
            self.calc.press(Press::Equals);
            self.list = false;
            self.dirty();
        }
    }

    fn reglass(&mut self) {
        self.glass = look::config().verre;
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)).or(all.first()).cloned();
        self.back = m.filter(|_| self.glass.actif).and_then(|m| screen::shared(&m, &all, self.glass.flou).map(|b| (b.0, m)));
        self.ink = if text_is_dark(&self.glass, self.back.as_ref().map(|b| &*b.0)) { Color::INK } else { Color::WHITE };
        self.accent = Color::hex(&self.glass.accent).unwrap_or(Color::WHITE);
        self.dirty();
    }

    fn moved(&mut self) {
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        if self.back.as_ref().is_some_and(|b| !b.1.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)) {
            self.reglass();
        }
        self.dirty();
    }

    fn resize(&mut self) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        if r.right > 0 && r.bottom > 0 && (r.right, r.bottom) != (self.frame.w, self.frame.h) {
            self.frame = Frame::new(r.right, r.bottom);
        }
        self.dirty();
    }

    fn under(&self, p: (f32, f32)) -> Option<Hit> {
        self.hits.iter().find(|x| x.0.has(p.0, p.1)).map(|x| x.1)
    }

    fn type_in(&mut self, p: Press) {
        self.calc.press(p);
        self.list = false;
        self.dirty();
    }

    fn copy(&self) {
        if let Some(r) = self.calc.result()
            && let Err(e) = clip::copy_text(self.hwnd, &r.replace('−', "-"))
        {
            sys::alert(&e.message());
        }
    }

    // [CLW-06]
    fn key(&mut self, v: VIRTUAL_KEY) -> bool {
        let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
        match v {
            VK_ESCAPE if self.list => self.list = false,
            VK_ESCAPE if self.calc.edit.is_empty() => return true,
            VK_ESCAPE => self.calc.press(Press::Clear),
            VK_RETURN => self.calc.press(Press::Equals),
            VK_BACK if ctrl => self.calc.press(Press::Clear),
            VK_BACK => self.calc.press(Press::Back),
            VK_DELETE if self.calc.done.is_some() => self.calc.press(Press::Clear),
            VK_DELETE => self.calc.edit.erase(false, false),
            VK_F9 => self.calc.press(Press::Sign),
            VK_LEFT | VK_RIGHT => {
                self.calc.done = None;
                self.calc.edit.step(v == VK_LEFT, false, shift);
            }
            VK_HOME | VK_END => {
                self.calc.done = None;
                self.calc.edit.jump(if v == VK_HOME { 0 } else { usize::MAX }, shift);
            }
            VK_A if ctrl => {
                self.calc.done = None;
                self.calc.edit.all();
            }
            VK_C if ctrl => self.copy(),
            VK_H if ctrl => self.list = !self.list,
            VK_V if ctrl => {
                if let Some(t) = clip::read_text(self.hwnd) {
                    if self.calc.done.take().is_some() {
                        self.calc.edit = Edit::default();
                    }
                    self.calc.error = None;
                    self.calc.edit.insert(&clean(&t));
                }
            }
            _ => return false,
        }
        self.dirty();
        false
    }

    fn go(&mut self, x: Hit) {
        match x {
            Hit::Key(i) => self.calc.press(PAD_KEYS[i].1),
            Hit::Copy => self.copy(),
            Hit::List => (self.list, self.top) = (!self.list, 0),
            Hit::Wipe => self.calc.past.clear(),
            Hit::Past(i) => {
                if let Some((t, r)) = self.calc.past.get(i).cloned() {
                    self.calc.set(&r);
                    self.calc.done = Some(t);
                    self.list = false;
                }
            }
            _ => {}
        }
        self.dirty();
    }

    fn paint(&mut self) {
        let mut ps = PAINTSTRUCT::default();
        unsafe {
            let dc = BeginPaint(self.hwnd, &mut ps);
            self.draw();
            let i = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: self.frame.w,
                    biHeight: -self.frame.h,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let (w, h) = (self.frame.w as u32, self.frame.h as u32);
            SetDIBitsToDevice(dc, 0, 0, w, h, 0, 0, 0, h, self.frame.px.as_ptr().cast(), &i, DIB_RGB_COLORS);
            let _ = EndPaint(self.hwnd, &ps);
        }
    }

    // [CLW-07]
    fn draw(&mut self) {
        let k = self.k;
        let (wide, tall) = (self.frame.w as f32, self.frame.h as f32);
        let tint = Color::hex(&self.glass.teinte).unwrap_or(Color::INK);
        self.frame.clip(None);
        match &self.back {
            Some((b, m)) => {
                let mut p = POINT::default();
                let _ = unsafe { ClientToScreen(self.hwnd, &mut p) };
                b.cover(&mut self.frame, (p.x - m.rect.left, p.y - m.rect.top), tint, self.glass.durete / 100.0);
            }
            None => self.frame.fill(Box2::new(0.0, 0.0, wide, tall), tint),
        }
        let (ink, accent) = (self.ink, self.accent);
        let shade = Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 1.0 };
        self.frame.fill(Box2::new(0.0, 0.0, wide, tall), shade.alpha(0.2));
        self.hits.clear();
        let (f, b) = (&mut self.frame, &mut self.brush);
        let hot = self.hot;
        f.text(b, 18.0 * k, 28.0 * k, 14.0 * k, "Calculatrice", Align::Left, true, ink);
        let tools = [(icons::CLOSE, Hit::Close), (icons::MINUS, Hit::Shrink), (icons::PIN, Hit::Pin), (icons::CLOCK, Hit::List)];
        for (n, (icon, x)) in tools.into_iter().enumerate() {
            let r = Box2::new(wide - (40.0 + n as f32 * 34.0) * k, 7.0 * k, 30.0 * k, 30.0 * k);
            if hot == Some(x) {
                f.round(b, r, 9.0 * k, if n == 0 { accent.alpha(0.6) } else { ink.alpha(0.14) });
            }
            let on = x == Hit::Pin && PINNED.load(Ordering::Relaxed) || x == Hit::List && self.list;
            f.icon(b, icon, r.x + 7.0 * k, r.y + 7.0 * k, 16.0 * k, if on { accent } else { ink.alpha(0.85) }, false);
            self.hits.push((r, x));
        }
        let c = &self.calc;
        let view = Box2::new(PAD * k, TOP * k, wide - 2.0 * PAD * k, (KEYS - TOP - 10.0) * k);
        f.round(b, view, 14.0 * k, ink.alpha(0.06));
        let right = view.x + view.w - 14.0 * k;
        let room = view.w - 28.0 * k;
        if let Some(t) = &c.done {
            let t = b.elide(&format!("{} =", pretty(t)), 14.0 * k, false, room);
            f.text(b, right, view.y + 30.0 * k, 14.0 * k, &t, Align::Right, false, ink.alpha(0.6));
        }
        let text = c.edit.text();
        let typed = c.done.is_none() && !text.is_empty();
        let big = match (c.done.is_some(), text.is_empty()) {
            (true, _) => pretty(&text),
            (_, true) => "0".into(),
            _ => text.clone(),
        };
        let wish = b.width(&big, 1.0, true).max(0.01);
        let size = (room / wish).clamp(20.0 * k, 38.0 * k);
        let over = (wish * size - room).max(0.0);
        let caret = b.width(&c.edit.head(c.edit.caret), size, true);
        let slide = if typed { (wish * size - caret - room + 4.0 * k).clamp(0.0, over) } else { 0.0 };
        let base = view.y + 78.0 * k;
        let start = right - wish * size + slide;
        f.clip(Some(Box2::new(view.x + 12.0 * k, view.y, room + 4.0 * k, view.h)));
        if typed {
            let (s0, s1) = c.edit.span();
            if s1 > s0 {
                let (x0, x1) = (b.width(&c.edit.head(s0), size, true), b.width(&c.edit.head(s1), size, true));
                f.fill(Box2::new(start + x0, base - size * 0.85, x1 - x0, size * 1.1), accent.alpha(0.45));
            }
        }
        f.text(b, start, base, size, &big, Align::Left, true, if text.is_empty() { ink.alpha(0.5) } else { ink });
        if typed {
            f.fill(Box2::new(start + caret, base - size * 0.8, (1.5 * k).max(1.0), size), accent);
        }
        f.clip(None);
        let low = view.y + view.h - 16.0 * k;
        match (&c.error, c.live().filter(|_| typed)) {
            (Some(e), _) => {
                f.text(b, right, low, 14.0 * k, &e.to_string(), Align::Right, false, accent);
            }
            (_, Some(r)) => {
                let t = b.elide(&format!("= {r}"), 16.0 * k, true, room - 30.0 * k);
                f.text(b, right, low, 16.0 * k, &t, Align::Right, true, accent);
            }
            _ => {}
        }
        let r = Box2::new(view.x + 6.0 * k, view.y + view.h - 36.0 * k, 30.0 * k, 30.0 * k);
        if hot == Some(Hit::Copy) {
            f.round(b, r, 9.0 * k, ink.alpha(0.14));
        }
        f.icon(b, icons::COPY, r.x + 7.0 * k, r.y + 7.0 * k, 16.0 * k, ink.alpha(0.6), false);
        self.hits.push((r, Hit::Copy));
        if self.list {
            self.past();
        } else {
            self.pad();
        }
        let r = self.glass.arrondi.min(32.0) * k;
        self.frame.outline(r, 1.0, self.ink.alpha(0.2));
    }

    // [CLW-08]
    fn pad(&mut self) {
        let k = self.k;
        let (ink, accent) = (self.ink, self.accent);
        let (f, b) = (&mut self.frame, &mut self.brush);
        let gap = 7.0 * k;
        let cw = (f.w as f32 - 2.0 * PAD * k - 3.0 * gap) / 4.0;
        for (i, (t, _, tone)) in PAD_KEYS.iter().enumerate() {
            let r = Box2::new(PAD * k + (i % 4) as f32 * (cw + gap), (KEYS + (i / 4) as f32 * CELL) * k, cw, (CELL - 7.0) * k);
            let x = Hit::Key(i);
            let on = if self.down == Some(x) {
                0.14
            } else if self.hot == Some(x) {
                0.07
            } else {
                0.0
            };
            let back = match tone {
                Tone::Plain => ink.alpha(0.1 + on),
                Tone::Soft => ink.alpha(0.05 + on),
                Tone::Strong => accent.alpha(0.8 + on),
            };
            f.round(b, r, 13.0 * k, back);
            let c = if *tone == Tone::Strong { Color::WHITE } else { ink };
            let (mx, my) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            if t.is_empty() {
                f.icon(b, icons::ERASE, mx - 10.0 * k, my - 10.0 * k, 20.0 * k, c.alpha(0.9), false);
            } else {
                f.text(b, mx, my + 7.0 * k, 20.0 * k, t, Align::Center, *tone != Tone::Soft, c.alpha(0.95));
            }
            self.hits.push((r, x));
        }
    }

    // [CLW-09]
    fn past(&mut self) {
        let k = self.k;
        let (ink, accent) = (self.ink, self.accent);
        let (f, b) = (&mut self.frame, &mut self.brush);
        let wide = f.w as f32;
        let n = self.calc.past.len();
        let rows = 6;
        self.top = self.top.min(n.saturating_sub(rows));
        if n == 0 {
            f.text(b, wide / 2.0, (KEYS + 150.0) * k, 14.0 * k, "Aucun calcul pour l’instant", Align::Center, false, ink.alpha(0.6));
            return;
        }
        for (j, (i, (t, r))) in self.calc.past.iter().enumerate().skip(self.top).take(rows).enumerate() {
            let z = Box2::new(PAD * k, (KEYS + j as f32 * LINE) * k, wide - 2.0 * PAD * k, (LINE - 4.0) * k);
            let x = Hit::Past(i);
            f.round(b, z, 11.0 * k, ink.alpha(if self.hot == Some(x) { 0.14 } else { 0.05 }));
            let t = b.elide(&pretty(t), 12.0 * k, false, z.w - 24.0 * k);
            f.text(b, z.x + 12.0 * k, z.y + 17.0 * k, 12.0 * k, &t, Align::Left, false, ink.alpha(0.65));
            let r = b.elide(&format!("= {}", pretty(r)), 16.0 * k, true, z.w - 24.0 * k);
            f.text(b, z.x + 12.0 * k, z.y + 37.0 * k, 16.0 * k, &r, Align::Left, true, ink);
            self.hits.push((z, x));
        }
        let z = Box2::new(PAD * k, f.h as f32 - 46.0 * k, wide - 2.0 * PAD * k, 34.0 * k);
        f.round(b, z, 11.0 * k, if self.hot == Some(Hit::Wipe) { accent.alpha(0.4) } else { ink.alpha(0.08) });
        f.text(b, wide / 2.0, z.y + 22.0 * k, 13.0 * k, "Effacer l’historique", Align::Center, false, ink);
        self.hits.push((z, Hit::Wipe));
    }
}
