use std::cell::RefCell;
use std::sync::Arc;

use shade_core::config::Glass;
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::paint::{Align, Color, Font};
use shade_core::ui::{Box2, Brush, Edit};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::menu::{self, Place, Row};
use crate::panel::{Panel, Skin};
use crate::screen::{self, Monitor};
use crate::{clip, look, shell};

const CLASS: PCWSTR = w!("ShadeSaisie");
const WIDE: f32 = 470.0;
const EDGE: f32 = 22.0;
const TEXT: f32 = 14.0;
const ROW: f32 = 20.0;
const ROWS: f32 = 8.0;

// [PRM-01]
pub enum Field {
    Text { label: String, hint: String, hide: bool, edit: Edit },
    Choice { label: String, list: Vec<String>, at: usize },
    Check { label: String, on: bool },
}

impl Field {
    pub fn text(label: &str, value: &str, hint: &str) -> Self {
        Field::Text { label: label.into(), hint: hint.into(), hide: false, edit: Edit::new(value) }
    }

    pub fn choice(label: &str, list: Vec<String>, at: usize) -> Self {
        Field::Choice { label: label.into(), list, at }
    }

    pub fn check(label: &str, on: bool) -> Self {
        Field::Check { label: label.into(), on }
    }

    pub fn value(&self) -> String {
        match self {
            Field::Text { edit, .. } => edit.text(),
            Field::Choice { list, at, .. } => list.get(*at).cloned().unwrap_or_default(),
            Field::Check { on, .. } => on.to_string(),
        }
    }

    pub fn on(&self) -> bool {
        matches!(self, Field::Check { on: true, .. })
    }

    fn label(&self) -> &str {
        match self {
            Field::Text { label, .. } | Field::Choice { label, .. } => label,
            Field::Check { .. } => "",
        }
    }

    fn tall(&self) -> f32 {
        match self {
            Field::Text { edit, .. } if edit.many() => ROWS * ROW + 16.0,
            Field::Check { .. } => 26.0,
            _ => 36.0,
        }
    }
}

// [PRM-02]
pub struct Form<'a> {
    pub title: &'a str,
    pub help: &'a str,
    pub icon: &'static str,
    pub fields: Vec<Field>,
    pub yes: &'a str,
    pub no: Option<&'a str>,
    pub careful: bool,
}

pub enum Answer {
    Yes(Vec<Field>),
    No,
    Failed,
}

// [PRM-03]
pub fn ask(title: &str, help: &str, value: &str, lines: bool) -> Option<String> {
    let edit = if lines { Edit::lines(value) } else { Edit::new(value) };
    single(title, help, icons::PENCIL, Field::Text { label: String::new(), hint: String::new(), hide: false, edit })
}

pub fn secret(title: &str, help: &str) -> Option<String> {
    single(title, help, icons::LOCK, Field::Text { label: String::new(), hint: String::new(), hide: true, edit: Edit::new("") })
}

fn single(title: &str, help: &str, icon: &'static str, field: Field) -> Option<String> {
    match form(Form { title, help, icon, fields: vec![field], yes: "Enregistrer", no: Some("Annuler"), careful: false }) {
        Answer::Yes(v) => v.first().map(Field::value),
        _ => None,
    }
}

// [PRM-04]
pub fn tell(text: &str) -> bool {
    !matches!(form(Form { title: "SHADE", help: text, icon: icons::INFO, fields: Vec::new(), yes: "Fermer", no: None, careful: false }), Answer::Failed)
}

pub fn confirm(title: &str, text: &str, yes: &str) -> Option<bool> {
    match form(Form { title, help: text, icon: icons::INFO, fields: Vec::new(), yes, no: Some("Annuler"), careful: true }) {
        Answer::Yes(_) => Some(true),
        Answer::No => Some(false),
        Answer::Failed => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Hit {
    Field(usize),
    Yes,
    No,
}

enum Out {
    Stay,
    Choose(usize),
    Tools(usize),
}

#[derive(Clone, Copy)]
enum Tool {
    Cut,
    Copy,
    Paste,
    All,
}

struct Card {
    panel: Panel,
    brush: Brush,
    glass: Glass,
    back: Option<Arc<Backdrop>>,
    monitor: Monitor,
    k: f32,
    ink: Color,
    accent: Color,
    title: String,
    help: Vec<String>,
    icon: &'static str,
    fields: Vec<Field>,
    yes: String,
    no: Option<String>,
    focus: usize,
    boxes: Vec<(Box2, Hit)>,
    scroll: Vec<(f32, f32)>,
    past: Vec<(usize, Edit)>,
    hot: Option<Hit>,
    grab: Option<(POINT, [i32; 4])>,
    pick: bool,
    active: bool,
    blink: bool,
    done: Option<bool>,
}

thread_local! {
    static CARDS: RefCell<Vec<(HWND, Card)>> = const { RefCell::new(Vec::new()) };
}

fn with<R>(h: HWND, f: impl FnOnce(&mut Card) -> R) -> Option<R> {
    CARDS.with(|c| c.try_borrow_mut().ok().and_then(|mut c| c.iter_mut().find(|x| x.0 == h).map(|x| f(&mut x.1))))
}

// [PRM-05]
pub fn form(f: Form) -> Answer {
    let Some(mut c) = Card::new(f) else { return Answer::Failed };
    let h = c.panel.hwnd;
    c.settle();
    c.draw();
    CARDS.with(|v| v.borrow_mut().push((h, c)));
    let mut m = MSG::default();
    unsafe {
        let _ = ShowWindow(h, SW_SHOW);
        let _ = SetForegroundWindow(h);
        let _ = SetFocus(Some(h));
        SetTimer(Some(h), 1, 530, None);
        while with(h, |c| c.done.is_none()).unwrap_or(false) {
            if !GetMessageW(&mut m, None, 0, 0).as_bool() {
                PostQuitMessage(0);
                break;
            }
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    let c = CARDS.with(|v| {
        let mut v = v.borrow_mut();
        v.iter().position(|x| x.0 == h).map(|i| v.remove(i).1)
    });
    let _ = unsafe { DestroyWindow(h) };
    match c {
        Some(c) if c.done == Some(true) => Answer::Yes(c.fields),
        _ => Answer::No,
    }
}

// [PRM-06]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = || (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let out = match m {
        WM_KEYDOWN => with(h, |c| c.key(h, VIRTUAL_KEY(w.0 as u16))),
        WM_CHAR => with(h, |c| c.letter(w.0 as u32)),
        WM_LBUTTONDOWN => with(h, |c| c.down(h, at(), false)),
        WM_LBUTTONDBLCLK => with(h, |c| c.down(h, at(), true)),
        WM_LBUTTONUP => with(h, |c| c.up(at())),
        WM_RBUTTONUP => with(h, |c| c.tools(at())),
        WM_MOUSEMOVE => with(h, |c| c.motion(at())),
        WM_MOUSEWHEEL => with(h, |c| c.wheel((w.0 >> 16) as i16 as f32 / 120.0)),
        WM_ACTIVATE => with(h, |c| {
            c.active = w.0 & 0xFFFF != 0;
            Out::Stay
        }),
        WM_TIMER => with(h, |c| {
            c.blink = !c.blink;
            Out::Stay
        }),
        WM_CLOSE => with(h, |c| {
            c.done = Some(false);
            Out::Stay
        }),
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    };
    match out {
        Some(Out::Choose(i)) => choose(h, i),
        Some(Out::Tools(i)) => tools(h, i),
        _ => {}
    }
    with(h, Card::draw);
    LRESULT(0)
}

fn choose(h: HWND, i: usize) {
    let Some((v, at, place)) = with(h, |c| match &c.fields[i] {
        Field::Choice { list, at, .. } => {
            let b = c.boxes.iter().find(|b| b.1 == Hit::Field(i)).map(|b| b.0).unwrap_or_default();
            Some((list.clone(), *at, Place::Below(c.panel.at[0] + b.x as i32, c.panel.at[1] + (b.y + b.h) as i32)))
        }
        _ => None,
    })
    .flatten() else {
        return;
    };
    let rows = v.iter().enumerate().map(|(n, t)| Row::new(t, n).check(n == at)).collect();
    if let Some(n) = menu::show(rows, place) {
        with(h, |c| {
            if let Field::Choice { at, .. } = &mut c.fields[i] {
                *at = n;
            }
        });
    }
}

fn tools(h: HWND, i: usize) {
    let Some((some, hide)) = with(h, |c| match &c.fields[i] {
        Field::Text { edit, hide, .. } => Some((!edit.selected().is_empty(), *hide)),
        _ => None,
    })
    .flatten() else {
        return;
    };
    let rows = vec![
        Row::new("Couper\tCtrl+X", Tool::Cut).icon(icons::CUT).when(some && !hide),
        Row::new("Copier\tCtrl+C", Tool::Copy).icon(icons::COPY).when(some && !hide),
        Row::new("Coller\tCtrl+V", Tool::Paste).icon(icons::PASTE),
        Row::Line,
        Row::new("Tout sélectionner\tCtrl+A", Tool::All),
    ];
    if let Some(t) = menu::show(rows, Place::Cursor) {
        with(h, |c| c.tool(h, t));
    }
}

fn cursor() -> POINT {
    let mut p = POINT::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    p
}

fn held(k: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(k.0 as i32) < 0 }
}

fn veil(t: &str, hide: bool) -> String {
    if hide { "•".repeat(t.chars().count()) } else { t.to_string() }
}

impl Card {
    fn new(f: Form) -> Option<Self> {
        unsafe {
            let class = WNDCLASSW {
                style: CS_DBLCLKS,
                lpfnWndProc: Some(proc),
                hInstance: GetModuleHandleW(None).ok()?.into(),
                lpszClassName: CLASS,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                ..Default::default()
            };
            RegisterClassW(&class);
        }
        let all = screen::monitors();
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(GetForegroundWindow(), &mut r) };
        let p = cursor();
        let monitor = all
            .iter()
            .find(|m| r.right - r.left > 40 && m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2))
            .or(all.iter().find(|m| m.contains(p.x, p.y)))
            .or(all.iter().find(|m| m.primary))
            .or(all.first())?
            .clone();
        let glass = look::config().verre;
        let back = glass.actif.then(|| screen::shared(&monitor, &all, glass.flou)).flatten().map(|b| b.0);
        let mut brush = Brush::new(Font::sans().ok()?.with_fallback(shell::fallback));
        let mut help = if f.help.is_empty() { Vec::new() } else { brush.flow(f.help, 13.0, WIDE - EDGE * 2.0) };
        help.truncate(24);
        let n = f.fields.len();
        Some(Self {
            panel: Panel::new(CLASS, f.title, WINDOW_EX_STYLE(0)).ok()?,
            ink: if text_is_dark(&glass, back.as_deref()) { Color::INK } else { Color::WHITE },
            accent: Color::hex(&glass.accent).unwrap_or(Color::WHITE),
            k: monitor.dpi,
            brush,
            glass,
            back,
            monitor,
            title: f.title.into(),
            help,
            icon: f.icon,
            focus: if f.careful && n == 0 { 1 } else { f.fields.iter().position(|f| matches!(f, Field::Text { .. })).unwrap_or(0) },
            scroll: vec![(0.0, 0.0); n],
            fields: f.fields,
            yes: f.yes.into(),
            no: f.no.map(String::from),
            boxes: Vec::new(),
            past: Vec::new(),
            hot: None,
            grab: None,
            pick: false,
            active: true,
            blink: true,
            done: None,
        })
    }

    fn settle(&mut self) {
        let fields: f32 = self.fields.iter().map(|f| f.tall() + if f.label().is_empty() { 10.0 } else { 32.0 }).sum();
        let help = if self.help.is_empty() { 0.0 } else { self.help.len() as f32 * 18.0 + 12.0 };
        let (w, h) = ((WIDE * self.k) as i32, ((48.0 + help + fields + 62.0) * self.k) as i32);
        let m = self.monitor.work;
        self.panel.at = [(m.left + m.right - w) / 2, ((m.top + m.bottom - h) / 2).max(m.top + 8), w, h];
    }

    fn stops(&self) -> usize {
        self.fields.len() + 1 + self.no.is_some() as usize
    }

    fn edit(&mut self) -> Option<(&mut Edit, bool)> {
        match self.fields.get_mut(self.focus) {
            Some(Field::Text { edit, hide, .. }) => Some((edit, *hide)),
            _ => None,
        }
    }

    fn change(&mut self, f: impl FnOnce(&mut Edit)) {
        let at = self.focus;
        let Some((e, _)) = self.edit() else { return };
        let old = e.clone();
        f(e);
        if e.text() != old.text() {
            self.past.push((at, old));
            if self.past.len() > 200 {
                self.past.remove(0);
            }
        }
    }

    // [PRM-07]
    fn key(&mut self, h: HWND, k: VIRTUAL_KEY) -> Out {
        let (ctrl, shift) = (held(VK_CONTROL) && !held(VK_MENU), held(VK_SHIFT));
        self.blink = true;
        let n = self.stops();
        let many = self.edit().is_some_and(|e| e.0.many());
        match k {
            VK_ESCAPE => self.done = Some(false),
            VK_TAB => {
                self.focus = (self.focus + if shift { n - 1 } else { 1 }) % n;
                if let Some((e, _)) = self.edit().filter(|e| !e.0.many()) {
                    e.all();
                }
            }
            VK_RETURN if many && !ctrl => self.change(|e| e.insert("\n")),
            VK_RETURN => self.done = Some(self.focus != self.fields.len() + 1),
            VK_SPACE if self.focus >= self.fields.len() => self.done = Some(self.focus == self.fields.len()),
            VK_SPACE | VK_DOWN | VK_UP if !matches!(self.fields.get(self.focus), Some(Field::Text { .. })) => match self.fields.get_mut(self.focus) {
                Some(Field::Check { on, .. }) if k == VK_SPACE => *on = !*on,
                Some(Field::Choice { .. }) if k == VK_SPACE => return Out::Choose(self.focus),
                Some(Field::Choice { list, at, .. }) => *at = if k == VK_UP { at.saturating_sub(1) } else { (*at + 1).min(list.len().max(1) - 1) },
                _ => {}
            },
            VK_LEFT | VK_RIGHT if self.focus >= self.fields.len() && n > self.fields.len() + 1 => {
                self.focus = if self.focus == self.fields.len() { self.focus + 1 } else { self.focus - 1 };
            }
            VK_A if ctrl => self.tool(h, Tool::All),
            VK_C if ctrl => self.tool(h, Tool::Copy),
            VK_X if ctrl => self.tool(h, Tool::Cut),
            VK_V if ctrl => self.tool(h, Tool::Paste),
            VK_INSERT if shift => self.tool(h, Tool::Paste),
            VK_Z if ctrl => {
                if let Some((i, old)) = self.past.pop()
                    && let Some(Field::Text { edit, .. }) = self.fields.get_mut(i)
                {
                    *edit = old;
                    self.focus = i;
                }
            }
            VK_BACK => self.change(|e| e.erase(true, ctrl)),
            VK_DELETE => self.change(|e| e.erase(false, ctrl)),
            _ => {
                if let Some((e, _)) = self.edit() {
                    match k {
                        VK_LEFT => e.step(true, ctrl, shift),
                        VK_RIGHT => e.step(false, ctrl, shift),
                        VK_UP if many => e.vertical(true, shift),
                        VK_DOWN if many => e.vertical(false, shift),
                        VK_HOME if ctrl => e.jump(0, shift),
                        VK_END if ctrl => e.jump(usize::MAX, shift),
                        VK_HOME => e.edge(true, shift),
                        VK_END => e.edge(false, shift),
                        _ => {}
                    }
                }
            }
        }
        Out::Stay
    }

    fn letter(&mut self, c: u32) -> Out {
        if let Some(c) = char::from_u32(c).filter(|c| !c.is_control()) {
            self.change(|e| e.insert(&c.to_string()));
        }
        Out::Stay
    }

    fn tool(&mut self, h: HWND, t: Tool) {
        let Some((e, hide)) = self.edit() else { return };
        let picked = e.selected();
        match t {
            Tool::All => e.all(),
            Tool::Paste => {
                if let Some(t) = clip::read_text(h) {
                    self.change(|e| e.insert(&t));
                }
            }
            _ if hide || picked.is_empty() => {}
            Tool::Copy => {
                let _ = clip::copy_text(h, &picked);
            }
            Tool::Cut => {
                if clip::copy_text(h, &picked).is_ok() {
                    self.change(|e| e.insert(""));
                }
            }
        }
    }

    fn under(&self, p: (f32, f32)) -> Option<Hit> {
        self.boxes.iter().find(|b| b.0.has(p.0, p.1)).map(|b| b.1)
    }

    // [PRM-08]
    fn point(&mut self, i: usize, p: (f32, f32), keep: bool) {
        let (k, (sx, sy)) = (self.k, self.scroll[i]);
        let Some(b) = self.boxes.iter().find(|b| b.1 == Hit::Field(i)).map(|b| b.0) else { return };
        let Some(Field::Text { edit, hide, .. }) = self.fields.get_mut(i) else { return };
        let row = if edit.many() { ((p.1 - b.y - 8.0 * k + sy) / (ROW * k)).max(0.0) as usize } else { 0 };
        let text = edit.text();
        let row = row.min(text.split('\n').count() - 1);
        let line = veil(text.split('\n').nth(row).unwrap_or_default(), *hide);
        let x = p.0 - b.x - 12.0 * k + sx;
        let (mut used, mut col) = (0.0, 0);
        for c in line.chars() {
            let w = self.brush.width(c.encode_utf8(&mut [0; 4]), TEXT * k, false);
            if used + w / 2.0 > x {
                break;
            }
            used += w;
            col += 1;
        }
        edit.jump(edit.index(row, col), keep);
    }

    fn down(&mut self, h: HWND, p: (f32, f32), twice: bool) -> Out {
        self.blink = true;
        match self.under(p) {
            None => {
                self.grab = Some((cursor(), self.panel.at));
                unsafe { SetCapture(h) };
            }
            Some(Hit::Field(i)) => {
                self.focus = i;
                if matches!(self.fields[i], Field::Text { .. }) {
                    self.point(i, p, held(VK_SHIFT));
                    if let Some((e, hide)) = self.edit().filter(|_| twice) {
                        if hide || !e.many() {
                            e.all();
                        } else {
                            e.edge(true, false);
                            e.edge(false, true);
                        }
                    } else {
                        self.pick = true;
                        unsafe { SetCapture(h) };
                    }
                }
            }
            Some(b) => self.focus = self.fields.len() + (b == Hit::No) as usize,
        }
        Out::Stay
    }

    fn up(&mut self, p: (f32, f32)) -> Out {
        if self.grab.take().is_some() | std::mem::take(&mut self.pick) {
            let _ = unsafe { ReleaseCapture() };
            return Out::Stay;
        }
        match self.under(p) {
            Some(Hit::Field(i)) => match &mut self.fields[i] {
                Field::Check { on, .. } => *on = !*on,
                Field::Choice { .. } => return Out::Choose(i),
                Field::Text { .. } => {}
            },
            Some(b) => self.done = Some(b == Hit::Yes),
            None => {}
        }
        Out::Stay
    }

    fn tools(&mut self, p: (f32, f32)) -> Out {
        match self.under(p) {
            Some(Hit::Field(i)) if matches!(self.fields[i], Field::Text { .. }) => {
                self.focus = i;
                Out::Tools(i)
            }
            _ => Out::Stay,
        }
    }

    fn motion(&mut self, p: (f32, f32)) -> Out {
        if let Some((from, at)) = self.grab {
            let c = cursor();
            self.panel.at = [at[0] + c.x - from.x, at[1] + c.y - from.y, at[2], at[3]];
        } else if self.pick {
            self.point(self.focus, p, true);
        }
        self.hot = self.under(p);
        let shape = match self.hot {
            Some(Hit::Field(i)) if matches!(self.fields[i], Field::Text { .. }) => IDC_IBEAM,
            _ => IDC_ARROW,
        };
        unsafe { SetCursor(LoadCursorW(None, shape).ok()) };
        Out::Stay
    }

    fn wheel(&mut self, by: f32) -> Out {
        if let Some(e) = self.edit().filter(|e| e.0.many()).map(|e| e.0) {
            for _ in 0..(by.abs() * 3.0).round() as usize {
                e.vertical(by > 0.0, false);
            }
        }
        Out::Stay
    }

    // [PRM-09]
    fn draw(&mut self) {
        let k = self.k;
        let at = self.panel.at;
        let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: 0 };
        self.panel.begin(at, (self.glass.arrondi * k).min(28.0 * k), &skin);
        let (ink, accent) = (self.ink, self.accent);
        let (f, b) = (&mut self.panel.frame, &mut self.brush);
        let (wide, tall) = (at[2] as f32, at[3] as f32);
        let shade = Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 1.0 };
        f.fill(Box2::new(0.0, 0.0, wide, tall), shade.alpha(0.34));
        let (left, room) = (EDGE * k, wide - EDGE * 2.0 * k);
        f.icon(b, self.icon, left, 17.0 * k, 18.0 * k, accent, false);
        let title = b.elide(&self.title, 15.0 * k, true, room - 28.0 * k);
        f.text(b, left + 28.0 * k, 32.0 * k, 15.0 * k, &title, Align::Left, true, ink);
        let mut y = 48.0 * k;
        for l in &self.help {
            f.text(b, left, y + 13.0 * k, 13.0 * k, l, Align::Left, false, ink.alpha(0.75));
            y += 18.0 * k;
        }
        if !self.help.is_empty() {
            y += 12.0 * k;
        }
        self.boxes.clear();
        for (i, field) in self.fields.iter().enumerate() {
            if !field.label().is_empty() {
                f.text(b, left, y + 13.0 * k, 12.5 * k, field.label(), Align::Left, false, ink.alpha(0.65));
                y += 22.0 * k;
            }
            let r = Box2::new(left, y, room, field.tall() * k);
            let (on, hot) = (self.focus == i, self.hot == Some(Hit::Field(i)));
            self.boxes.push((r, Hit::Field(i)));
            y += r.h + 10.0 * k;
            if let Field::Check { label, on: tick } = field {
                let q = Box2::new(r.x, r.y + 3.0 * k, 20.0 * k, 20.0 * k);
                if on && self.active {
                    f.round(b, Box2::new(q.x - 2.0 * k, q.y - 2.0 * k, q.w + 4.0 * k, q.h + 4.0 * k), 8.0 * k, accent.alpha(0.45));
                }
                f.round(b, q, 6.0 * k, if *tick { accent } else { ink.alpha(if hot { 0.26 } else { 0.16 }) });
                if *tick {
                    f.icon(b, icons::CHECK, q.x + 3.0 * k, q.y + 3.0 * k, 14.0 * k, ink, false);
                }
                f.text(b, r.x + 30.0 * k, r.y + 18.0 * k, 13.5 * k, label, Align::Left, false, ink);
                continue;
            }
            f.round(b, r, 10.0 * k, if on { accent.alpha(0.8) } else { ink.alpha(if hot { 0.24 } else { 0.15 }) });
            let e = 1.5 * k;
            f.round(b, Box2::new(r.x + e, r.y + e, r.w - e * 2.0, r.h - e * 2.0), 10.0 * k - e, shade.alpha(if on { 0.86 } else { 0.55 }));
            let inside = Box2::new(r.x + 12.0 * k, r.y + 3.0 * k, r.w - 24.0 * k, r.h - 6.0 * k);
            let size = TEXT * k;
            match field {
                Field::Choice { list, at, .. } => {
                    let t = b.elide(list.get(*at).map_or("", String::as_str), size, false, inside.w - 26.0 * k);
                    f.text(b, inside.x, r.y + 23.0 * k, size, &t, Align::Left, false, ink);
                    f.icon(b, "M 6 9 L 12 15 L 18 9", r.x + r.w - 28.0 * k, r.y + 10.0 * k, 16.0 * k, ink.alpha(0.7), false);
                }
                Field::Text { edit, hide, hint, .. } => {
                    let text = edit.text();
                    let (row, col) = edit.spot(edit.caret);
                    let head: String = text.split('\n').nth(row).unwrap_or_default().chars().take(col).collect();
                    let cx = b.width(&veil(&head, *hide), size, false);
                    let (sx, sy) = &mut self.scroll[i];
                    *sx = sx.clamp((cx - inside.w + 4.0 * k).max(0.0), cx.max(0.0));
                    let (step, top) = (ROW * k, if edit.many() { 5.0 * k } else { 5.5 * k });
                    if edit.many() {
                        let cy = row as f32 * step;
                        *sy = sy.clamp((cy - (ROWS - 1.0) * step).max(0.0), cy);
                    }
                    f.clip(Some(Box2::new(inside.x - 1.0, inside.y, inside.w + 2.0, inside.h)));
                    if text.is_empty() && !hint.is_empty() {
                        f.text(b, inside.x, inside.y + top + 14.5 * k, size, hint, Align::Left, false, ink.alpha(0.4));
                    }
                    let (a, z) = edit.span();
                    let mut from = 0;
                    for (n, l) in text.split('\n').enumerate() {
                        let len = l.chars().count();
                        let y = inside.y + top + n as f32 * step - *sy;
                        if y > inside.y - step && y < inside.y + inside.h {
                            let l = veil(l, *hide);
                            if a < z && a <= from + len && z > from {
                                let cut = |b: &mut Brush, n: usize| b.width(&l.chars().take(n).collect::<String>(), size, false);
                                let x0 = cut(b, a.saturating_sub(from));
                                let x1 = cut(b, (z - from).min(len)) + if z > from + len { 6.0 * k } else { 0.0 };
                                f.fill(Box2::new(inside.x + x0 - *sx, y, x1 - x0, step), accent.alpha(0.45));
                            }
                            f.text(b, inside.x - *sx, y + 14.5 * k, size, &l, Align::Left, false, ink);
                        }
                        from += len + 1;
                    }
                    if on && self.blink && self.active {
                        f.fill(Box2::new(inside.x + cx - *sx, inside.y + top + row as f32 * step - *sy + 1.0 * k, (1.5 * k).max(1.0), step - 2.0 * k), ink);
                    }
                    f.clip(None);
                }
                Field::Check { .. } => {}
            }
        }
        let n = self.fields.len();
        let mut x = wide - left;
        let buttons = [self.no.as_ref().map(|t| (t, Hit::No, n + 1)), Some((&self.yes, Hit::Yes, n))];
        for (t, hit, stop) in buttons.into_iter().flatten() {
            let main = hit == Hit::Yes;
            let w = (b.width(t, 13.5 * k, main) + 34.0 * k).max(96.0 * k);
            x -= w;
            let r = Box2::new(x, tall - 50.0 * k, w, 32.0 * k);
            let over = self.hot == Some(hit);
            if self.focus == stop && self.active {
                f.round(b, Box2::new(r.x - 2.0 * k, r.y - 2.0 * k, r.w + 4.0 * k, r.h + 4.0 * k), 12.0 * k, ink.alpha(0.55));
                f.round(b, r, 10.0 * k, shade);
            }
            f.round(b, r, 10.0 * k, if main { accent.alpha(if over { 0.9 } else { 0.7 }) } else { ink.alpha(if over { 0.24 } else { 0.13 }) });
            f.text(b, r.x + w / 2.0, r.y + 21.0 * k, 13.5 * k, t, Align::Center, main, ink);
            self.boxes.push((r, hit));
            x -= 9.0 * k;
        }
        self.panel.present();
    }
}
