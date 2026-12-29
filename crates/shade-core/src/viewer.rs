use crate::ui::{Box2, Frame};

pub const ZOOMS: (f32, f32) = (0.02, 32.0);

// [VIS-01]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Picture {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u32>,
}

impl Picture {
    pub fn new(w: u32, h: u32, px: Vec<u32>) -> Option<Self> {
        (w > 0 && h > 0 && px.len() == w as usize * h as usize).then_some(Self { w, h, px })
    }

    // [VIS-02]
    pub fn half(&self) -> Self {
        let (w, h) = ((self.w / 2).max(1), (self.h / 2).max(1));
        let mut px = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            let (a, b) = ((y * 2).min(self.h - 1), (y * 2 + 1).min(self.h - 1));
            for x in 0..w {
                let (l, r) = ((x * 2).min(self.w - 1), (x * 2 + 1).min(self.w - 1));
                let p = [(l, a), (r, a), (l, b), (r, b)].map(|(x, y)| self.px[(y * self.w + x) as usize]);
                let two = |s: u32| (p.iter().map(|p| p >> s & 0xFF).sum::<u32>() + 2) / 4;
                px.push(two(24) << 24 | two(16) << 16 | two(8) << 8 | two(0));
            }
        }
        Self { w, h, px }
    }
}

// [VIS-03]
#[derive(Debug, Clone, Default)]
pub struct Shown {
    levels: Vec<Picture>,
}

impl Shown {
    pub fn new(p: Picture) -> Self {
        Self { levels: vec![p] }
    }

    pub fn size(&self) -> (u32, u32) {
        self.levels.first().map_or((0, 0), |p| (p.w, p.h))
    }

    fn level(&mut self, scale: f32) -> Option<&Picture> {
        let n = if scale >= 0.5 { 0 } else { (1.0 / scale).log2().floor() as usize };
        while self.levels.len() <= n && self.levels.last().is_some_and(|p| p.w > 1 && p.h > 1) {
            let next = self.levels.last()?.half();
            self.levels.push(next);
        }
        self.levels.get(n).or(self.levels.last())
    }

    // [VIS-04]
    pub fn draw(&mut self, f: &mut Frame, area: Box2, dest: Box2, turn: u8) {
        let (w, h) = self.size();
        let side = if turn.is_multiple_of(2) { w } else { h };
        if side == 0 || dest.w < 0.5 || dest.h < 0.5 {
            return;
        }
        let Some(p) = self.level(dest.w / side as f32) else { return };
        let hit = area.meet(dest).meet(Box2::new(0.0, 0.0, f.w as f32, f.h as f32));
        let (x0, x1) = (hit.x.round() as i32, (hit.x + hit.w).round() as i32);
        let (y0, y1) = (hit.y.round() as i32, (hit.y + hit.h).round() as i32);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let wide = f.w as usize;
        let rows = &mut f.px[y0 as usize * wide..y1.min(f.h) as usize * wide];
        let sharp = dest.w / side as f32 >= 4.0;
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
        let many = if (x1 - x0) as i64 * (y1 - y0) as i64 > 300_000 { cores } else { 1 };
        let each = ((y1 - y0) as usize).div_ceil(many);
        let run = |n: usize, part: &mut [u32]| {
            for (i, row) in part.chunks_mut(wide).enumerate() {
                let v = (y0 as f32 + (n * each + i) as f32 + 0.5 - dest.y) / dest.h;
                for (x, out) in (x0..x1).zip(&mut row[x0 as usize..x1 as usize]) {
                    let u = (x as f32 + 0.5 - dest.x) / dest.w;
                    let (a, b) = match turn % 4 {
                        0 => (u, v),
                        1 => (v, 1.0 - u),
                        2 => (1.0 - u, 1.0 - v),
                        _ => (1.0 - v, u),
                    };
                    let c = if sharp { near(p, a, b) } else { smooth(p, a, b) };
                    *out = over(*out, c);
                }
            }
        };
        if many == 1 {
            return run(0, rows);
        }
        std::thread::scope(|s| {
            for (n, part) in rows.chunks_mut(each * wide).enumerate() {
                let run = &run;
                s.spawn(move || run(n, part));
            }
        });
    }
}

fn near(p: &Picture, u: f32, v: f32) -> u32 {
    let x = ((u * p.w as f32) as i32).clamp(0, p.w as i32 - 1) as u32;
    let y = ((v * p.h as f32) as i32).clamp(0, p.h as i32 - 1) as u32;
    p.px[(y * p.w + x) as usize]
}

// [VIS-05]
fn smooth(p: &Picture, u: f32, v: f32) -> u32 {
    let (x, y) = ((u * p.w as f32 - 0.5).clamp(0.0, p.w as f32 - 1.0), (v * p.h as f32 - 0.5).clamp(0.0, p.h as f32 - 1.0));
    let (l, t) = (x as u32, y as u32);
    let (fx, fy) = (((x - l as f32) * 256.0) as u32, ((y - t as f32) * 256.0) as u32);
    let (r, b) = ((l + 1).min(p.w - 1), (t + 1).min(p.h - 1));
    let at = |x: u32, y: u32| p.px[(y * p.w + x) as usize];
    if fx | fy == 0 {
        return at(l, t);
    }
    let mix = |a: u32, b: u32, k: u32| {
        let two = |m: u32| ((a & m) * (256 - k) + (b & m) * k) >> 8 & m;
        let hi = (((a >> 8 & 0x00FF_00FF) * (256 - k) + (b >> 8 & 0x00FF_00FF) * k) >> 8 & 0x00FF_00FF) << 8;
        hi | two(0x00FF_00FF)
    };
    mix(mix(at(l, t), at(r, t), fx), mix(at(l, b), at(r, b), fx), fy)
}

fn over(d: u32, s: u32) -> u32 {
    let i = 255 - (s >> 24);
    if i == 0 {
        return s;
    }
    let ch = |k: u32| ((s >> k & 0xFF) + ((d >> k & 0xFF) * i + 127) / 255).min(255) << k;
    0xFF00_0000 | ch(16) | ch(8) | ch(0)
}

// [VIS-06]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub size: (f32, f32),
    pub room: (f32, f32),
    pub turn: u8,
    pub zoom: f32,
    pub at: (f32, f32),
    pub fit: bool,
}

impl Default for View {
    fn default() -> Self {
        Self { size: (1.0, 1.0), room: (1.0, 1.0), turn: 0, zoom: 1.0, at: (0.0, 0.0), fit: true }
    }
}

impl View {
    pub fn turned(&self) -> (f32, f32) {
        if self.turn.is_multiple_of(2) { self.size } else { (self.size.1, self.size.0) }
    }

    pub fn whole(&self) -> f32 {
        let (w, h) = self.turned();
        (self.room.0 / w.max(1.0)).min(self.room.1 / h.max(1.0)).min(1.0).max(ZOOMS.0 / 10.0)
    }

    // [VIS-07]
    pub fn settle(&mut self) {
        if self.fit {
            (self.zoom, self.at) = (self.whole(), (0.0, 0.0));
        }
        let (w, h) = self.turned();
        let slack = |side: f32, room: f32| ((side * self.zoom - room) / 2.0).max(0.0);
        let (x, y) = (slack(w, self.room.0), slack(h, self.room.1));
        self.at = (self.at.0.clamp(-x, x), self.at.1.clamp(-y, y));
    }

    pub fn dest(&self) -> Box2 {
        let (w, h) = self.turned();
        let (w, h) = ((w * self.zoom).max(1.0), (h * self.zoom).max(1.0));
        Box2::new(((self.room.0 - w) / 2.0 + self.at.0).round(), ((self.room.1 - h) / 2.0 + self.at.1).round(), w.round(), h.round())
    }

    // [VIS-08]
    pub fn zoom_to(&mut self, zoom: f32, spot: (f32, f32)) {
        let zoom = zoom.clamp(self.whole().min(ZOOMS.0), ZOOMS.1);
        let k = zoom / self.zoom;
        let from = |s: f32, room: f32, at: f32| (s - room / 2.0) - ((s - room / 2.0) - at) * k;
        self.at = (from(spot.0, self.room.0, self.at.0), from(spot.1, self.room.1, self.at.1));
        (self.zoom, self.fit) = (zoom, false);
        self.settle();
    }

    pub fn step(&mut self, up: bool, spot: (f32, f32)) {
        let k = if up { 1.2 } else { 1.0 / 1.2 };
        let (z, whole) = (self.zoom * k, self.whole());
        let stop = [whole, 1.0].into_iter().find(|s| (self.zoom < s * 0.999 && z > s * 1.001) || (self.zoom > s * 1.001 && z < s * 0.999));
        self.zoom_to(stop.unwrap_or(z), spot);
        self.fit = (self.zoom - whole).abs() < 0.0005 * whole;
        self.settle();
    }

    pub fn rotate(&mut self, right: bool) {
        self.turn = (self.turn + if right { 1 } else { 3 }) % 4;
        self.at = if right { (-self.at.1, self.at.0) } else { (self.at.1, -self.at.0) };
        self.settle();
    }

    pub fn loose(&self) -> bool {
        let (w, h) = self.turned();
        w * self.zoom > self.room.0 + 0.5 || h * self.zoom > self.room.1 + 0.5
    }
}

// [VIS-09]
pub fn viewable(name: &str) -> bool {
    let e = name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    matches!(
        e.as_str(),
        "jpg" | "jpeg" | "jpe" | "jfif" | "png" | "bmp" | "dib" | "gif" | "tif" | "tiff" | "webp" | "heic" | "heif" | "avif" | "ico" | "jxr" | "wdp" | "dds"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn four() -> Picture {
        Picture::new(2, 2, vec![0xFFFF_0000, 0xFF00_FF00, 0xFF00_00FF, 0xFFFF_FFFF]).unwrap()
    }

    #[test]
    fn rotation_des_coins() {
        let mut s = Shown::new(four());
        let corners = |s: &mut Shown, turn| {
            let mut f = Frame::new(20, 20);
            let all = Box2::new(0.0, 0.0, 20.0, 20.0);
            s.draw(&mut f, all, all, turn);
            [f.px[0], f.px[19], f.px[380], f.px[399]].map(|p| p & 0xFF_FFFF)
        };
        assert_eq!(corners(&mut s, 0), [0xFF_0000, 0x00_FF00, 0x00_00FF, 0xFF_FFFF]);
        assert_eq!(corners(&mut s, 1), [0x00_00FF, 0xFF_0000, 0xFF_FFFF, 0x00_FF00]);
        assert_eq!(corners(&mut s, 2), [0xFF_FFFF, 0x00_00FF, 0x00_FF00, 0xFF_0000]);
        assert_eq!(corners(&mut s, 3), [0x00_FF00, 0xFF_FFFF, 0xFF_0000, 0x00_00FF]);
    }

    #[test]
    fn a_l_identique_et_transparence() {
        let px: Vec<u32> = (0..64 * 48).map(|i| 0xFF00_0000 | (i * 5000)).collect();
        let mut s = Shown::new(Picture::new(64, 48, px.clone()).unwrap());
        let mut f = Frame::new(64, 48);
        let all = Box2::new(0.0, 0.0, 64.0, 48.0);
        s.draw(&mut f, all, all, 0);
        assert_eq!(f.px, px);
        let mut clear = Shown::new(Picture::new(1, 1, vec![0]).unwrap());
        clear.draw(&mut f, all, all, 0);
        assert_eq!(f.px, px);
        s.draw(&mut f, Box2::new(10.0, 10.0, 5.0, 5.0), Box2::new(-500.0, -500.0, 9000.0, 7000.0), 3);
        assert_eq!(f.px[0], px[0]);
        s.draw(&mut f, all, Box2::new(3.0, 3.0, 2.0, 1.0), 1);
    }

    #[test]
    fn grand_dessin_sur_plusieurs_fils() {
        let mut s = Shown::new(Picture::new(3000, 2000, vec![0xFF12_3456; 6_000_000]).unwrap());
        let mut f = Frame::new(1200, 900);
        s.draw(&mut f, Box2::new(0.0, 0.0, 1200.0, 900.0), Box2::new(0.0, 50.0, 1200.0, 800.0), 0);
        assert_eq!(f.px.iter().filter(|p| **p == 0xFF12_3456).count(), 1200 * 800);
        assert_eq!(s.levels.len(), 2);
    }

    #[test]
    fn zoom_sous_la_souris() {
        let mut v = View { size: (4000.0, 3000.0), room: (1000.0, 800.0), ..Default::default() };
        v.settle();
        assert_eq!((v.zoom, v.loose()), (0.25, false));
        let under = |v: &View, s: (f32, f32)| {
            let d = v.dest();
            ((s.0 - d.x) / v.zoom, (s.1 - d.y) / v.zoom)
        };
        let spot = (700.0, 420.0);
        let a = under(&v, spot);
        v.zoom_to(1.0, spot);
        let b = under(&v, spot);
        assert!((a.0 - b.0).abs() < 3.0 && (a.1 - b.1).abs() < 3.0, "{a:?} {b:?}");
        assert!(v.loose() && !v.fit);
        (0..40).for_each(|_| v.step(false, spot));
        assert!(v.zoom <= 0.25);
        let mut v = View { size: (4000.0, 3000.0), room: (1000.0, 800.0), ..Default::default() };
        v.settle();
        let mut seen = Vec::new();
        for _ in 0..12 {
            v.step(true, spot);
            seen.push(v.zoom);
        }
        assert!(seen.contains(&1.0), "{seen:?}");
        while v.zoom > 0.26 {
            v.step(false, spot);
        }
        assert!(v.fit && v.at == (0.0, 0.0));
        v.rotate(true);
        assert!((v.zoom - 0.2).abs() < 0.001);
    }

    #[test]
    fn petites_images_a_leur_taille() {
        let mut v = View { size: (100.0, 50.0), room: (1000.0, 800.0), ..Default::default() };
        v.settle();
        assert_eq!((v.zoom, v.dest()), (1.0, Box2::new(450.0, 375.0, 100.0, 50.0)));
        assert!(viewable("Été.JPG") && !viewable("notes.md") && !viewable("jpg"));
    }
}
