use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};

use shade_core::config::Glass;
use shade_core::dock::Task;
use shade_core::glass::{Backdrop, text_is_dark};
use shade_core::icons;
use shade_core::overview::{Way, layout, toward};
use shade_core::paint::{Align, Color};
use shade_core::ui::{Box2, Brush, Edit};
use shade_win::panel::{Panel, Skin};
use shade_win::screen::{self, Monitor};
use shade_win::{bus, look, police};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use crate::dock::app::{HERE, WAKE, reveal};
use crate::dock::apps::{self, painter};
use crate::dock::bar::Icons;
use crate::dock::tasks::Tasks;
use crate::focus::Focus;

const CLASS: PCWSTR = w!("ShadeVue");
const HEAD: f32 = 40.0;

static WINDOW: AtomicIsize = AtomicIsize::new(0);

// [VUF-01]
struct Pane {
    panel: Panel,
    monitor: Monitor,
    back: Option<Arc<Backdrop>>,
    ink: Color,
    cards: Vec<(Box2, usize)>,
    live: Vec<isize>,
}

struct View {
    panes: Vec<Pane>,
    brush: Brush,
    glass: Glass,
    accent: Color,
    icons: Icons,
    tasks: Tasks,
    all: Vec<Task>,
    at: usize,
    query: Edit,
    focus: Option<Focus>,
    mouse: (isize, f32, f32),
    turn: u32,
}

impl Drop for Pane {
    fn drop(&mut self) {
        self.clear();
        let _ = unsafe { DestroyWindow(self.panel.hwnd) };
    }
}

impl Pane {
    fn clear(&mut self) {
        self.live.drain(..).for_each(|t| {
            let _ = unsafe { DwmUnregisterThumbnail(t) };
        });
    }
}

thread_local! {
    static IT: RefCell<Option<View>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut View) -> R) -> Option<R> {
    IT.with(|p| p.try_borrow_mut().ok().and_then(|mut p| p.as_mut().map(f)))
}

// [VUF-02]
pub fn open() {
    match WINDOW.compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => {
            std::thread::spawn(|| {
                run();
                WINDOW.store(0, Ordering::SeqCst);
            });
        }
        Err(h) => {
            bus::post(h, WM_CLOSE, 0, 0);
        }
    }
}

pub fn shown() -> bool {
    WINDOW.load(Ordering::SeqCst) != 0
}

pub fn close() {
    bus::post(WINDOW.load(Ordering::SeqCst), WM_CLOSE, 0, 0);
}

fn run() -> Option<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None).ok()?.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);
    }
    let mut v = View::new()?;
    let front = unsafe { GetForegroundWindow() }.0 as isize;
    v.reload(true);
    v.at = usize::from(v.all.len() > 1 && v.all[0].hwnd == front);
    v.arrange();
    v.draw();
    let h = v.panes.first()?.panel.hwnd;
    v.panes.iter().for_each(|p| p.panel.show(true));
    v.focus = Some(Focus::take(h));
    IT.with(|i| *i.borrow_mut() = Some(v));
    WINDOW.store(h.0 as isize, Ordering::SeqCst);
    unsafe {
        SetTimer(Some(h), 1, 100, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    IT.with(|i| i.borrow_mut().take());
    Some(())
}

fn leave(to: Option<isize>) {
    if let Some(h) = to {
        reveal(h);
    }
    unsafe { PostQuitMessage(0) };
}

// [VUF-03]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let id = h.0 as isize;
    match m {
        WM_TIMER => {
            let gone = with(|v| {
                let mine: Vec<HWND> = v.panes.iter().map(|p| p.panel.hwnd).collect();
                v.turn += 1;
                if v.turn.is_multiple_of(5) && v.reload(false) {
                    v.arrange();
                    v.draw();
                }
                v.focus.as_mut().is_some_and(|f| f.lost(&mine))
            });
            if gone == Some(true) {
                leave(None);
            }
        }
        WAKE => {
            with(|v| {
                if v.icons.receive() {
                    v.draw();
                }
            });
        }
        WM_MOUSEMOVE => {
            with(|v| v.motion((id, at.0, at.1)));
        }
        WM_LBUTTONUP => match with(|v| v.under(id, at)).flatten() {
            Some((i, true)) => {
                with(|v| v.shut(i));
            }
            Some((i, false)) => leave(with(|v| v.all.get(i).map(|t| t.hwnd)).flatten()),
            None => leave(None),
        },
        WM_MBUTTONUP => {
            if let Some((i, _)) = with(|v| v.under(id, at)).flatten() {
                with(|v| v.shut(i));
            }
        }
        WM_KEYDOWN => match VIRTUAL_KEY(w.0 as u16) {
            VK_ESCAPE if with(|v| v.query.is_empty()) == Some(false) => {
                with(|v| v.filter(Edit::default()));
            }
            VK_ESCAPE => leave(None),
            VK_RETURN => {
                if let Some(h) = with(|v| v.all.get(v.at).map(|t| t.hwnd)).flatten() {
                    leave(Some(h));
                }
            }
            k => {
                with(|v| v.key(k));
            }
        },
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32).filter(|c| !c.is_control()) {
                with(|v| {
                    let mut q = v.query.clone();
                    q.insert(&c.to_string());
                    v.filter(q);
                });
            }
        }
        bus::SHUT | WM_CLOSE => leave(None),
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}

impl View {
    fn new() -> Option<Self> {
        let glass = look::config().verre;
        let all = screen::monitors();
        let mut panes = Vec::new();
        for m in &all {
            let back = screen::shared(m, &all, glass.flou.max(18.0)).map(|b| b.0);
            let ink = if text_is_dark(&glass, back.as_deref()) { Color::INK } else { Color::WHITE };
            let panel = Panel::new(CLASS, "Fenêtres ouvertes", WINDOW_EX_STYLE(0)).ok()?;
            panes.push(Pane { panel, monitor: m.clone(), back, ink, cards: Vec::new(), live: Vec::new() });
        }
        let first = panes.first()?.panel.hwnd;
        Some(Self {
            brush: police::brush()?,
            accent: Color::hex(&glass.accent).unwrap_or(Color::WHITE),
            glass,
            icons: Icons::new(painter(first)),
            tasks: Tasks::default(),
            panes,
            all: Vec::new(),
            at: 0,
            query: Edit::default(),
            focus: None,
            mouse: (0, -1.0, -1.0),
            turn: 0,
        })
    }

    // [VUF-04]
    fn reload(&mut self, force: bool) -> bool {
        let q = self.query.text().trim().to_lowercase();
        let mut v = self.tasks.list();
        v.retain(|t| q.is_empty() || t.title.to_lowercase().contains(&q) || t.exe.rsplit('\\').next().is_some_and(|e| e.to_lowercase().contains(&q)));
        if !force {
            let was: Vec<isize> = self.all.iter().map(|t| t.hwnd).collect();
            v.sort_by_key(|t| was.iter().position(|h| *h == t.hwnd).unwrap_or(usize::MAX));
        }
        let same = v.len() == self.all.len() && v.iter().zip(&self.all).all(|(a, b)| a.hwnd == b.hwnd && a.title == b.title);
        if same && !force {
            return false;
        }
        let now = self.all.get(self.at).map(|t| t.hwnd);
        self.all = v;
        self.at = self.all.iter().position(|t| Some(t.hwnd) == now).unwrap_or(self.at.min(self.all.len().saturating_sub(1)));
        true
    }

    fn filter(&mut self, q: Edit) {
        self.query = q;
        self.reload(true);
        self.arrange();
        self.draw();
    }

    // [VUF-05]
    fn arrange(&mut self) {
        let place = |t: &Task| {
            let h = HWND(t.hwnd as *mut _);
            let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            let mut r = RECT::default();
            unsafe {
                if IsIconic(h).as_bool() && GetWindowPlacement(h, &mut p).is_ok() {
                    r = p.rcNormalPosition;
                } else {
                    let _ = GetWindowRect(h, &mut r);
                }
            }
            r
        };
        let at: Vec<RECT> = self.all.iter().map(place).collect();
        let home = |r: &RECT| {
            let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
            self.panes.iter().position(|p| p.monitor.contains(x, y)).unwrap_or(0)
        };
        let homes: Vec<usize> = at.iter().map(home).collect();
        for (n, p) in self.panes.iter_mut().enumerate() {
            let k = p.monitor.dpi;
            let (w, h) = p.monitor.size();
            let mine: Vec<usize> = (0..at.len()).filter(|i| homes[*i] == n).collect();
            let sizes: Vec<(f32, f32)> = mine.iter().map(|i| ((at[*i].right - at[*i].left) as f32, (at[*i].bottom - at[*i].top) as f32)).collect();
            let room = Box2::new(60.0 * k, 100.0 * k, w as f32 - 120.0 * k, h as f32 - 160.0 * k);
            p.cards = layout(&sizes, room, 28.0 * k, HEAD * k).into_iter().zip(mine).collect();
            p.clear();
            for (b, i) in &p.cards {
                let h = HWND(self.all[*i].hwnd as *mut _);
                if unsafe { IsIconic(h) }.as_bool() {
                    continue;
                }
                unsafe {
                    let Ok(t) = DwmRegisterThumbnail(p.panel.hwnd, h) else { continue };
                    p.live.push(t);
                    let s = DwmQueryThumbnailSourceSize(t).unwrap_or_default();
                    let (rw, rh) = (b.w, b.h - HEAD * k);
                    let z = (rw / s.cx.max(1) as f32).min(rh / s.cy.max(1) as f32).min(1.0);
                    let (w, h) = (s.cx as f32 * z, s.cy as f32 * z);
                    let (x, y) = (b.x + (rw - w) / 2.0, b.y + HEAD * k + (rh - h) / 2.0);
                    let q = DWM_THUMBNAIL_PROPERTIES {
                        dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE,
                        rcDestination: RECT { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
                        fVisible: true.into(),
                        ..Default::default()
                    };
                    let _ = DwmUpdateThumbnailProperties(t, &q);
                }
            }
        }
    }

    fn under(&self, h: isize, p: (f32, f32)) -> Option<(usize, bool)> {
        let v = self.panes.iter().find(|x| x.panel.hwnd.0 as isize == h)?;
        let k = v.monitor.dpi;
        let (b, i) = v.cards.iter().find(|c| c.0.inset(-8.0 * k).has(p.0, p.1))?;
        Some((*i, closer(b, k).has(p.0, p.1)))
    }

    fn motion(&mut self, p: (isize, f32, f32)) {
        if p == self.mouse {
            return;
        }
        let first = self.mouse.0 == 0;
        self.mouse = p;
        if let Some((i, _)) = self.under(p.0, (p.1, p.2)).filter(|x| !first && x.0 != self.at) {
            self.at = i;
            self.draw();
        }
    }

    fn shut(&mut self, i: usize) {
        if let Some(t) = self.all.get(i) {
            bus::post(t.hwnd, WM_CLOSE, 0, 0);
        }
    }

    // [VUF-06]
    fn key(&mut self, k: VIRTUAL_KEY) {
        let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
        let n = self.all.len();
        if k == VK_BACK {
            let mut q = self.query.clone();
            q.erase(true, false);
            return self.filter(q);
        }
        if n == 0 {
            return;
        }
        let way = match k {
            VK_TAB => {
                self.at = if shift { (self.at + n - 1) % n } else { (self.at + 1) % n };
                return self.draw();
            }
            VK_DELETE => return self.shut(self.at),
            VK_LEFT => Way::Left,
            VK_RIGHT => Way::Right,
            VK_UP => Way::Up,
            VK_DOWN => Way::Down,
            _ => return,
        };
        let mut v = vec![Box2::default(); n];
        for p in &self.panes {
            for (b, i) in &p.cards {
                v[*i] = Box2::new(b.x + p.monitor.rect.left as f32, b.y + p.monitor.rect.top as f32, b.w, b.h);
            }
        }
        self.at = toward(&v, self.at, way);
        self.draw();
    }

    // [VUF-07]
    fn draw(&mut self) {
        let (accent, b) = (self.accent, &mut self.brush);
        let glass = Glass { actif: true, durete: 45.0, ..self.glass.clone() };
        for p in &mut self.panes {
            let k = p.monitor.dpi;
            let (w, h) = p.monitor.size();
            let ink = p.ink;
            let skin = Skin { back: p.back.as_deref(), monitor: &p.monitor, glass: &glass, k, turn: 1 };
            p.panel.begin([p.monitor.rect.left, p.monitor.rect.top, w, h], 0.0, &skin);
            let f = &mut p.panel.frame;
            let t = self.query.text();
            let t = if t.is_empty() { "Écrivez pour chercher une fenêtre".to_string() } else { t };
            let wide = (b.width(&t, 14.0 * k, false) + 64.0 * k).max(300.0 * k);
            let r = Box2::new((w as f32 - wide) / 2.0, 34.0 * k, wide, 42.0 * k);
            f.round(b, r, 14.0 * k, ink.alpha(0.12));
            f.icon(b, icons::SEARCH, r.x + 14.0 * k, r.y + 13.0 * k, 16.0 * k, ink.alpha(0.6), false);
            f.text(b, r.x + 42.0 * k, r.y + 26.0 * k, 14.0 * k, &t, Align::Left, false, ink.alpha(if self.query.is_empty() { 0.55 } else { 1.0 }));
            if p.cards.is_empty() {
                let t = if self.query.is_empty() { "Aucune fenêtre sur cet écran" } else { "Rien ne correspond sur cet écran" };
                f.text(b, w as f32 / 2.0, h as f32 / 2.0, 16.0 * k, t, Align::Center, false, ink.alpha(0.6));
            }
            for (c, i) in &p.cards {
                let Some(t) = self.all.get(*i) else { continue };
                let on = *i == self.at;
                let o = c.inset(-8.0 * k);
                f.round(b, o, 16.0 * k, if on { accent.alpha(0.42) } else { ink.alpha(0.08) });
                let s = (20.0 * k).round() as u32;
                let path = if t.exe.is_empty() { apps::path_of(&t.appid) } else { t.exe.clone() };
                match (!t.exe.is_empty() || t.appid != HERE).then(|| self.icons.get(&path, s, || path.clone())).flatten() {
                    Some(q) => f.image(q, c.x + 6.0 * k, c.y + 9.0 * k),
                    None if t.appid == HERE => f.icon(b, icons::FOLDER, c.x + 6.0 * k, c.y + 9.0 * k, 20.0 * k, accent, false),
                    None => f.icon(b, icons::APP, c.x + 6.0 * k, c.y + 9.0 * k, 20.0 * k, ink.alpha(0.7), false),
                }
                let n = b.elide(&t.title, 13.5 * k, on, c.w - 76.0 * k);
                f.text(b, c.x + 34.0 * k, c.y + 24.0 * k, 13.5 * k, &n, Align::Left, on, ink);
                if on {
                    let x = closer(c, k);
                    f.icon(b, icons::CLOSE, x.x + 6.0 * k, x.y + 6.0 * k, 16.0 * k, ink, false);
                }
                let body = Box2::new(c.x, c.y + HEAD * k, c.w, c.h - HEAD * k);
                if unsafe { IsIconic(HWND(t.hwnd as *mut _)) }.as_bool() {
                    f.round(b, body, 10.0 * k, ink.alpha(0.07));
                    let s = (56.0 * k).round() as u32;
                    let mid = (body.x + (body.w - s as f32) / 2.0, body.y + (body.h - s as f32) / 2.0 - 8.0 * k);
                    if t.appid == HERE {
                        f.icon(b, icons::FOLDER, mid.0, mid.1, 56.0 * k, accent, false);
                    } else if let Some(q) = self.icons.get(&path, s, || path.clone()) {
                        f.image(q, mid.0, mid.1);
                    }
                    f.text(b, body.x + body.w / 2.0, body.y + body.h - 16.0 * k, 12.0 * k, "Réduite", Align::Center, false, ink.alpha(0.6));
                }
            }
            p.panel.present();
        }
    }
}

fn closer(b: &Box2, k: f32) -> Box2 {
    Box2::new(b.x + b.w - 30.0 * k, b.y + 5.0 * k, 28.0 * k, 28.0 * k)
}
