use shade_core::config::Glass;
use shade_core::dock::cut;
use shade_core::glass::{Backdrop, Shape};
use shade_core::paint::Color;
use shade_core::ui::Frame;

use tiny_skia::{FillRule, Mask, Paint, Pixmap, Stroke, Transform};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, IsWindowVisible, SW_HIDE, SW_SHOWNA, ShowWindow, WINDOW_EX_STYLE, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{HSTRING, PCWSTR, Result};

use crate::screen::Monitor;
use crate::surface::Surface;

// [PAN-01]
pub struct Panel {
    pub hwnd: HWND,
    pub frame: Frame,
    pub at: [i32; 4],
    pub off: (i32, i32),
    pub bounds: Option<[i32; 4]>,
    base: Vec<u32>,
    mask: Vec<u8>,
    key: Option<([i32; 4], u32, u32)>,
    surface: Surface,
}

// [PAN-02]
pub struct Skin<'a> {
    pub back: Option<&'a Backdrop>,
    pub monitor: &'a Monitor,
    pub glass: &'a Glass,
    pub k: f32,
    pub turn: u32,
}

impl Panel {
    pub fn new(class: PCWSTR, title: &str, ex: WINDOW_EX_STYLE) -> Result<Self> {
        let hwnd = unsafe {
            let inst = GetModuleHandleW(None)?;
            let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | ex;
            CreateWindowExW(ex, class, &HSTRING::from(title), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst.into()), None)?
        };
        Ok(Self {
            hwnd,
            frame: Frame::new(1, 1),
            at: [0; 4],
            off: (0, 0),
            bounds: None,
            base: Vec::new(),
            mask: Vec::new(),
            key: None,
            surface: Surface::new(),
        })
    }

    // [PAN-03]
    pub fn begin(&mut self, at: [i32; 4], radius: f32, s: &Skin) {
        self.at = at;
        let key = Some((at, s.turn, radius.to_bits()));
        if self.key == key {
            self.frame.px.copy_from_slice(&self.base);
            return;
        }
        self.key = key;
        let [x, y, w, h] = at;
        self.frame = Frame::new(w, h);
        let g = s.glass;
        let tint = Color::hex(&g.teinte).unwrap_or(Color::INK);
        match s.back.filter(|_| g.actif) {
            Some(b) => b.cover(&mut self.frame, (x - s.monitor.rect.left, y - s.monitor.rect.top), tint, g.durete / 100.0),
            None => self.frame.fill(shade_core::ui::Box2::new(0.0, 0.0, w as f32, h as f32), tint),
        }
        let (w, h) = (w as f32, h as f32);
        self.mask = vec![255; self.frame.px.len()];
        if let Some(p) = (Shape::Tile { x: -0.5, y: -0.5, w: w + 1.0, h: h + 1.0 }).path(radius.min(h / 2.0))
            && let (Some(mut m), Some(mut e)) = (Mask::new(w as u32, h as u32), Pixmap::new(w as u32, h as u32))
        {
            m.fill_path(&p, FillRule::Winding, true, Transform::identity());
            self.mask.copy_from_slice(m.data());
            let mut c = Paint::default();
            c.set_color_rgba8(255, 255, 255, 40);
            e.stroke_path(&p, &c, &Stroke { width: 2.0 * s.k.max(1.0), ..Default::default() }, Transform::identity(), None);
            self.frame.image(&e, 0.0, 0.0);
        }
        self.base = self.frame.px.clone();
    }

    // [PAN-04]
    pub fn present(&mut self) {
        if let Some((to, from)) = cut(self.at, self.off, self.bounds) {
            let _ = self.surface.show_part(self.hwnd, &self.frame, &self.mask, to, from);
        }
    }

    pub fn show(&self, on: bool) {
        if self.visible() != on {
            let _ = unsafe { ShowWindow(self.hwnd, if on { SW_SHOWNA } else { SW_HIDE }) };
        }
    }

    pub fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd) }.as_bool()
    }
}
