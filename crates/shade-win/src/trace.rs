use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use shade_win::{screen, sys};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::dock::{taskbar, tasks};
use super::session;

const MAX: usize = 3000;

// [TRA-01]
pub struct Trace {
    file: Option<std::fs::File>,
    born: Instant,
    lines: usize,
    front: isize,
    under: isize,
    shell: String,
    small: HashMap<isize, bool>,
    look: Option<Instant>,
}

pub fn path() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("essai-sans-explorateur.txt"))
}

// [TRA-02]
fn card(h: HWND) -> String {
    let mut r = RECT::default();
    let mut hidden = 0u32;
    unsafe {
        let _ = GetWindowRect(h, &mut r);
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut hidden).cast(), 4);
    }
    let program = tasks::program(h);
    let name = program.rsplit('\\').next().unwrap_or_default();
    let more = [(unsafe { IsIconic(h) }.as_bool(), " réduite"), (hidden != 0, " masquée")].into_iter().filter(|m| m.0).map(|m| m.1).collect::<String>();
    format!("{name} [{}] {},{} {}x{}{more}", taskbar::class(h), r.left, r.top, r.right - r.left, r.bottom - r.top)
}

// [TRA-05]
pub fn note(s: &str) {
    if session::alone()
        && let Some(p) = path()
        && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p)
    {
        let _ = writeln!(f, "         {s}");
    }
}

impl Trace {
    pub fn new() -> Self {
        let file = path().and_then(|p| {
            let _ = std::fs::remove_file(&p);
            std::fs::OpenOptions::new().create(true).append(true).open(p).ok()
        });
        let mut t = Self { file, born: Instant::now(), lines: 0, front: 0, under: 0, shell: String::new(), small: HashMap::new(), look: None };
        let v = sys::reg_text(windows::Win32::System::Registry::HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "CurrentBuildNumber");
        t.say(&format!("SHADE {}, Windows {}", env!("CARGO_PKG_VERSION"), v.unwrap_or_default()));
        for m in screen::monitors() {
            t.say(&format!(
                "écran {:?} échelle {:.2}{}",
                [m.rect.left, m.rect.top, m.rect.right, m.rect.bottom],
                m.dpi,
                if m.primary { " principal" } else { "" }
            ));
        }
        t
    }

    fn say(&mut self, s: &str) {
        if self.lines < MAX
            && let Some(f) = &mut self.file
        {
            self.lines += 1;
            let _ = writeln!(f, "{:8.1} {s}", self.born.elapsed().as_secs_f32());
        }
    }

    // [TRA-03]
    pub fn tick(&mut self, windows: &[isize]) {
        let h = |n: isize| HWND(n as *mut _);
        let front = unsafe { GetForegroundWindow() };
        if front.0 as isize != self.front {
            self.front = front.0 as isize;
            self.say(&format!("devant : {}", card(front)));
            self.look = Some(Instant::now());
        }
        let shell = session::holder().map(|s| s.2).unwrap_or_default();
        if shell != self.shell {
            self.say(&format!("bureau de Windows tenu par : {shell}"));
            self.shell = shell;
        }
        let mut p = POINT::default();
        let under = unsafe {
            let _ = GetCursorPos(&mut p);
            GetAncestor(WindowFromPoint(p), GA_ROOT)
        };
        if under.0 as isize != self.under {
            self.under = under.0 as isize;
            self.say(&format!("sous la souris {},{} : {}", p.x, p.y, card(under)));
        }
        self.small.retain(|w, _| windows.contains(w));
        for w in windows {
            let now = unsafe { IsIconic(h(*w)) }.as_bool();
            if self.small.insert(*w, now).is_some_and(|old| old != now) {
                self.say(&format!("{} : {}", if now { "réduite" } else { "rouverte" }, card(h(*w))));
            }
        }
        if self.look.is_some_and(|t| t.elapsed().as_millis() > 400) {
            self.look = None;
            self.pile();
        }
    }

    // [TRA-04]
    fn pile(&mut self) {
        let mut h = unsafe { GetTopWindow(None) }.ok();
        let (mut n, mut seen) = (0, 0);
        while let Some(w) = h.filter(|_| n < 14 && seen < 600) {
            seen += 1;
            let mut r = RECT::default();
            let big = unsafe { IsWindowVisible(w).as_bool() && GetWindowRect(w, &mut r).is_ok() } && r.right - r.left > 100 && r.bottom - r.top > 100;
            if big && taskbar::class(w) != "ShadeModule" {
                n += 1;
                self.say(&format!("    pile {n} : {}", card(w)));
            }
            h = unsafe { GetWindow(w, GW_HWNDNEXT) }.ok();
        }
    }
}
