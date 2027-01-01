use shade_core::dock::{Along, Side};
use shade_core::icons;
use shade_core::paint::Align;
use shade_core::ui::Box2;
use shade_win::menu;
use shade_win::panel::Skin;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_RECTDESTINATION, DWM_TNP_VISIBLE, DwmQueryThumbnailSourceSize, DwmRegisterThumbnail, DwmUnregisterThumbnail,
    DwmUpdateThumbnailProperties,
};
use windows::Win32::UI::WindowsAndMessaging::IsIconic;

use super::app::Dock;

// [APV-01]
#[derive(Default)]
pub struct Previews {
    pub item: Option<usize>,
    pub cards: Vec<(Box2, Box2, isize)>,
    pub over: Option<usize>,
    pub away: u32,
    live: Vec<isize>,
    shown: Vec<(isize, String)>,
}

impl Previews {
    fn clear(&mut self) {
        self.live.drain(..).for_each(|t| {
            let _ = unsafe { DwmUnregisterThumbnail(t) };
        });
    }
}

impl Drop for Previews {
    fn drop(&mut self) {
        self.clear();
    }
}

impl Dock {
    // [APV-02]
    pub fn paint_previews(&mut self, i: usize) {
        let Some((windows, key)) = self.items.get(i).map(|t| (t.windows.clone(), t.key.clone())).filter(|t| !t.0.is_empty()) else {
            return self.close_previews();
        };
        let k = self.k;
        let m = self.monitor.clone();
        let (cw, ch, pad) = (212.0 * k, 158.0 * k, 8.0 * k);
        let n = windows.len().min((((m.rect.right - m.rect.left) as f32 - 4.0 * pad) / (cw + pad)) as usize).max(1);
        let (w, h) = ((n as f32 * (cw + pad) + pad) as i32, (ch + 2.0 * pad) as i32);
        let z = self.hits.iter().find(|h| h.1 == super::bar::Spot::App(i)).map(|h| self.middle(h.0)).unwrap_or(0);
        let edge = (8.0 * k) as i32;
        let (x, mut y) = self.beside((w, h), Along::Mid(z), edge);
        if let Some(top) = menu::roof() {
            y = top - h - edge;
        }
        if y < m.rect.top || menu::roof().is_some() && self.cfg.cote != Side::Bas {
            return self.close_previews();
        }
        let (ink, accent, r) = (self.ink(), self.accent(), self.radius().min(18.0 * k));
        let skin = Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
        let fresh = self.previews.item != Some(i) || self.previews.shown != windows;
        self.view.begin([x, y, w, h], r, &skin);
        let (f, b, p) = (&mut self.view.frame, &mut self.brush, &mut self.previews);
        p.cards.clear();
        for (j, (hwnd, t)) in windows.iter().take(n).enumerate() {
            let c = Box2::new(pad + j as f32 * (cw + pad), pad, cw, ch);
            let close = Box2::new(c.x + c.w - 28.0 * k, c.y + 4.0 * k, 24.0 * k, 24.0 * k);
            let on = p.over == Some(j);
            if on || *hwnd == self.front {
                f.round(b, c, r * 0.6, ink.alpha(if on { 0.14 } else { 0.07 }));
            }
            let t = b.elide(t, 12.5 * k, false, c.w - if on { 42.0 } else { 20.0 } * k);
            f.text(b, c.x + 10.0 * k, c.y + 20.0 * k, 12.5 * k, &t, Align::Left, false, ink);
            if on {
                f.icon(b, icons::CLOSE, close.x + 5.0 * k, close.y + 5.0 * k, 14.0 * k, accent, false);
            }
            if unsafe { IsIconic(HWND(*hwnd as *mut _)) }.as_bool() {
                let s = (40.0 * k) as u32;
                let path = self.items[i].pin.cible.clone();
                if let Some(q) = self.icons.get(&key, s, || path) {
                    f.image(q, c.x + (c.w - s as f32) / 2.0, c.y + 30.0 * k + (c.h - 38.0 * k - s as f32) / 2.0);
                }
            }
            p.cards.push((c, close, *hwnd));
        }
        self.view.present();
        self.view.show(true);
        self.tip.show(false);
        if fresh {
            self.live_pictures();
        }
        self.previews.item = Some(i);
        self.previews.shown = windows;
    }

    // [APV-03]
    fn live_pictures(&mut self) {
        self.previews.clear();
        let k = self.k;
        for (c, _, hwnd) in self.previews.cards.clone() {
            let h = HWND(hwnd as *mut _);
            if unsafe { IsIconic(h) }.as_bool() {
                continue;
            }
            let room = Box2::new(c.x + 8.0 * k, c.y + 30.0 * k, c.w - 16.0 * k, c.h - 38.0 * k);
            unsafe {
                let Ok(t) = DwmRegisterThumbnail(self.view.hwnd, h) else { continue };
                self.previews.live.push(t);
                let s = DwmQueryThumbnailSourceSize(t).unwrap_or_default();
                let z = (room.w / s.cx.max(1) as f32).min(room.h / s.cy.max(1) as f32).min(1.0);
                let (w, h) = (s.cx as f32 * z, s.cy as f32 * z);
                let (x, y) = (room.x + (room.w - w) / 2.0, room.y + (room.h - h) / 2.0);
                let p = DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE,
                    rcDestination: RECT { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
                    fVisible: true.into(),
                    ..Default::default()
                };
                let _ = DwmUpdateThumbnailProperties(t, &p);
            }
        }
    }

    pub fn close_previews(&mut self) {
        if self.previews.item.take().is_some() {
            self.previews.clear();
            self.previews.shown.clear();
            self.previews.over = None;
            self.view.show(false);
        }
    }
}
