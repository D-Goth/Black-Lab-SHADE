use tiny_skia::{FillRule, LineCap, LineJoin, PathBuilder, Pixmap, PremultipliedColorU8, Stroke, Transform};

use crate::paint::Color;
use crate::ui::{Box2, Frame};

pub type Spot = (i32, i32);

// [CPT-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn between(a: Spot, b: Spot) -> Self {
        let (x, y) = (a.0.min(b.0), a.1.min(b.1));
        Self { x, y, w: a.0.max(b.0) - x, h: a.1.max(b.1) - y }
    }

    pub fn right(&self) -> i32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }

    pub fn has(&self, p: Spot) -> bool {
        p.0 >= self.x && p.1 >= self.y && p.0 < self.right() && p.1 < self.bottom()
    }

    pub fn meet(&self, o: Area) -> Option<Area> {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let r = Area { x, y, w: self.right().min(o.right()) - x, h: self.bottom().min(o.bottom()) - y };
        (r.w > 0 && r.h > 0).then_some(r)
    }

    pub fn join(&self, o: Area) -> Area {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Area { x, y, w: self.right().max(o.right()) - x, h: self.bottom().max(o.bottom()) - y }
    }

    pub fn grow(&self, d: i32) -> Area {
        Area { x: self.x - d, y: self.y - d, w: self.w + 2 * d, h: self.h + 2 * d }
    }

    pub fn clamp(&self, p: Spot) -> Spot {
        (p.0.clamp(self.x, self.right().max(self.x)), p.1.clamp(self.y, self.bottom().max(self.y)))
    }

    pub fn within(&self, o: Area) -> Area {
        let (w, h) = (self.w.min(o.w), self.h.min(o.h));
        Area { x: self.x.clamp(o.x, o.right() - w), y: self.y.clamp(o.y, o.bottom() - h), w, h }
    }

    pub fn sheet(&self) -> Box2 {
        Box2::new(self.x as f32, self.y as f32, self.w as f32, self.h as f32)
    }
}

// [CPT-02]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grip {
    pub x: i32,
    pub y: i32,
}

pub fn handles(a: Area) -> [(Spot, Grip); 8] {
    [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)].map(|(x, y)| ((a.x + a.w * (x + 1) / 2, a.y + a.h * (y + 1) / 2), Grip { x, y }))
}

pub fn grip(a: Area, p: Spot, reach: i32) -> Option<Grip> {
    if !a.grow(reach).has(p) {
        return None;
    }
    let side = |v: i32, lo: i32, hi: i32| {
        let (l, h) = ((v - lo).abs(), (v - hi).abs());
        if l.min(h) > reach {
            0
        } else if l < h {
            -1
        } else {
            1
        }
    };
    Some(Grip { x: side(p.0, a.x, a.right()), y: side(p.1, a.y, a.bottom()) })
}

// [CPT-03]
pub fn pull(a: Area, g: Grip, d: Spot, room: Area) -> Area {
    if g == (Grip { x: 0, y: 0 }) {
        return Area { x: a.x + d.0, y: a.y + d.1, ..a }.within(room);
    }
    let edge = |s: i32, lo: i32, hi: i32, d: i32| match s {
        -1 => (lo + d, hi),
        1 => (lo, hi + d),
        _ => (lo, hi),
    };
    let ((x0, x1), (y0, y1)) = (edge(g.x, a.x, a.right(), d.0), edge(g.y, a.y, a.bottom(), d.1));
    let mut r = Area::between(room.clamp((x0, y0)), room.clamp((x1, y1)));
    (r.w, r.h) = (r.w.max(1), r.h.max(1));
    r.within(room)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Pen,
    Arrow,
    Frame,
    Hide,
}

// [CPT-04]
pub struct Mark {
    pub tool: Tool,
    pub pts: Vec<Spot>,
    pub size: f32,
    pub color: Color,
    ink: Option<(Pixmap, Spot)>,
}

impl Mark {
    pub fn new(tool: Tool, at: Spot, size: f32, color: Color) -> Self {
        Self { tool, pts: vec![at], size, color, ink: None }
    }

    pub fn extend(&mut self, p: Spot) {
        if self.pts.last() == Some(&p) {
            return;
        }
        if self.tool != Tool::Pen {
            self.pts.truncate(1);
        }
        self.pts.push(p);
        self.ink = None;
    }

    pub fn empty(&self) -> bool {
        self.pts.len() < 2
    }

    fn span(&self) -> Area {
        let a = self.pts.first().copied().unwrap_or_default();
        self.pts.iter().fold(Area::between(a, a), |r, p| r.join(Area::between(*p, *p)))
    }

    pub fn bounds(&self) -> Area {
        self.span().grow((self.size * 4.0).ceil() as i32 + 2)
    }

    // [CPT-05]
    fn trace(&self) -> Option<(Pixmap, Spot)> {
        let b = self.bounds();
        let mut pix = Pixmap::new(b.w as u32, b.h as u32)?;
        let at = |p: Spot| ((p.0 - b.x) as f32, (p.1 - b.y) as f32);
        let mut path = PathBuilder::new();
        let first = at(*self.pts.first()?);
        path.move_to(first.0, first.1);
        let mut head = None;
        if self.tool == Tool::Arrow {
            let end = at(*self.pts.last()?);
            let (dx, dy) = (end.0 - first.0, end.1 - first.1);
            let far = dx.hypot(dy).max(0.001);
            let (ux, uy) = (dx / far, dy / far);
            let long = (self.size * 4.0).min(far);
            let half = long * 0.5;
            let neck = (end.0 - ux * long * 0.8, end.1 - uy * long * 0.8);
            path.line_to(neck.0, neck.1);
            let mut h = PathBuilder::new();
            let base = (end.0 - ux * long, end.1 - uy * long);
            h.move_to(end.0, end.1);
            h.line_to(base.0 - uy * half, base.1 + ux * half);
            h.line_to(base.0 + uy * half, base.1 - ux * half);
            h.close();
            head = h.finish();
        } else {
            let v: Vec<_> = self.pts.iter().map(|p| at(*p)).collect();
            for w in v.windows(2) {
                path.quad_to(w[0].0, w[0].1, (w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0);
            }
            let end = *v.last()?;
            path.line_to(end.0, end.1);
        }
        let paint = self.color.paint();
        let s = Stroke { width: self.size, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        if let Some(p) = path.finish() {
            pix.stroke_path(&p, &paint, &s, Transform::identity(), None);
        }
        if let Some(p) = head {
            pix.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
        }
        Some((pix, (b.x, b.y)))
    }

    // [CPT-06]
    pub fn draw(&mut self, f: &mut Frame, from: Spot, shot: &Shot) {
        if self.empty() {
            return;
        }
        let a = self.span();
        let (x, y, w, h) = ((a.x - from.0) as f32, (a.y - from.1) as f32, a.w as f32, a.h as f32);
        match self.tool {
            Tool::Hide => f.fill(Box2::new(x, y, w, h), shot.average(a)),
            Tool::Frame => {
                let s = self.size.round().min(w / 2.0).min(h / 2.0).max(1.0);
                for b in
                    [Box2::new(x, y, w, s), Box2::new(x, y + h - s, w, s), Box2::new(x, y + s, s, h - 2.0 * s), Box2::new(x + w - s, y + s, s, h - 2.0 * s)]
                {
                    f.fill(b, self.color);
                }
            }
            Tool::Pen | Tool::Arrow => {
                if self.ink.is_none() {
                    self.ink = self.trace();
                }
                if let Some((p, o)) = &self.ink {
                    f.image(p, (o.0 - from.0) as f32, (o.1 - from.1) as f32);
                }
            }
        }
    }
}

// [CPT-07]
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Shot {
    pub fn room(&self) -> Area {
        Area::new(0, 0, self.w, self.h)
    }

    pub fn dimmed(&self) -> Vec<u32> {
        self.px.iter().map(|p| 0xFF00_0000 | ((p >> 2 & 0x003F_3F3F) + (p >> 3 & 0x001F_1F1F))).collect()
    }

    // [CPT-08]
    pub fn average(&self, a: Area) -> Color {
        let Some(a) = a.meet(self.room()) else { return Color::INK };
        let step = ((a.w as f32 * a.h as f32 / 4000.0).sqrt() as usize).max(1);
        let (mut s, mut n) = ([0u64; 3], 0);
        for y in (a.y..a.bottom()).step_by(step) {
            for x in (a.x..a.right()).step_by(step) {
                let p = self.px[(y * self.w + x) as usize];
                s = [s[0] + (p >> 16 & 255) as u64, s[1] + (p >> 8 & 255) as u64, s[2] + (p & 255) as u64];
                n += 1;
            }
        }
        let [r, g, b] = s.map(|v| (v / n.max(1)) as u8);
        Color { r, g, b, a: 1.0 }
    }

    // [CPT-09]
    pub fn cut(&self, a: Area, marks: &mut [Mark]) -> Option<Shot> {
        let a = a.meet(self.room())?;
        let mut f = Frame::new(a.w, a.h);
        for (row, y) in f.px.chunks_exact_mut(a.w as usize).zip(a.y..) {
            let o = (y * self.w + a.x) as usize;
            row.copy_from_slice(&self.px[o..o + a.w as usize]);
        }
        marks.iter_mut().for_each(|m| m.draw(&mut f, (a.x, a.y), self));
        Some(Shot { w: a.w, h: a.h, px: f.px })
    }

    // [CPT-10]
    pub fn small(&self, w: u32, h: u32) -> Option<Pixmap> {
        let k = (w as f32 / self.w as f32).min(h as f32 / self.h as f32).min(1.0);
        let (tw, th) = (((self.w as f32 * k) as i32).max(1), ((self.h as f32 * k) as i32).max(1));
        let mut o = Pixmap::new(tw as u32, th as u32)?;
        for (n, p) in o.pixels_mut().iter_mut().enumerate() {
            let (x, y) = (n as i32 % tw, n as i32 / tw);
            let (x0, y0) = (x * self.w / tw, y * self.h / th);
            let (x1, y1) = (((x + 1) * self.w / tw).max(x0 + 1), ((y + 1) * self.h / th).max(y0 + 1));
            let c = self.average(Area::new(x0, y0, x1 - x0, y1 - y0));
            *p = PremultipliedColorU8::from_rgba(c.r, c.g, c.b, 255)?;
        }
        Some(o)
    }

    // [CPT-11]
    pub fn png(&self) -> Option<Vec<u8>> {
        let mut o = Pixmap::new(self.w as u32, self.h as u32)?;
        for (d, p) in o.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(&self.px) {
            *d = [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255];
        }
        o.encode_png().ok()
    }

    // [CPT-12]
    pub fn dib(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(40 + self.px.len() * 4);
        v.extend(40u32.to_le_bytes());
        v.extend(self.w.to_le_bytes());
        v.extend(self.h.to_le_bytes());
        v.extend(1u16.to_le_bytes());
        v.extend(32u16.to_le_bytes());
        v.extend([0; 24]);
        for row in self.px.chunks_exact(self.w as usize).rev() {
            v.extend(row.iter().flat_map(|p| (p | 0xFF00_0000).to_le_bytes()));
        }
        v
    }
}

// [CPT-13]
pub fn bar_spot(a: Area, room: Area, w: i32, h: i32, gap: i32) -> Area {
    let x = a.right() - w;
    let y = if a.bottom() + gap + h <= room.bottom() - gap {
        a.bottom() + gap
    } else if a.y - gap - h >= room.y + gap {
        a.y - gap - h
    } else {
        a.bottom() - gap - h
    };
    Area { x, y, w, h }.within(room.grow(-gap))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Area = Area::new(0, 0, 100, 80);

    fn shot() -> Shot {
        Shot { w: 100, h: 80, px: (0..8000).map(|n| 0xFF00_0000 | if n % 100 < 50 { 0xFF_0000 } else { 0x00_00FF }).collect() }
    }

    #[test]
    fn zone_dans_tous_les_sens() {
        assert_eq!(Area::between((30, 40), (10, 5)), Area::new(10, 5, 20, 35));
        assert_eq!(Area::new(90, 70, 40, 40).meet(ROOM), Some(Area::new(90, 70, 10, 10)));
        assert_eq!(Area::new(200, 0, 5, 5).meet(ROOM), None);
        assert_eq!(Area::new(-20, 90, 30, 30).within(ROOM), Area::new(0, 50, 30, 30));
    }

    #[test]
    fn poignees() {
        let a = Area::new(20, 20, 40, 30);
        assert_eq!(grip(a, (21, 19), 4), Some(Grip { x: -1, y: -1 }));
        assert_eq!(grip(a, (60, 35), 4), Some(Grip { x: 1, y: 0 }));
        assert_eq!(grip(a, (40, 35), 4), Some(Grip { x: 0, y: 0 }));
        assert_eq!(grip(a, (80, 35), 4), None);
        assert_eq!(pull(a, Grip { x: 0, y: 0 }, (500, -500), ROOM), Area::new(60, 0, 40, 30));
        assert_eq!(pull(a, Grip { x: 1, y: 1 }, (500, 500), ROOM), Area::new(20, 20, 80, 60));
        assert_eq!(pull(a, Grip { x: -1, y: 0 }, (50, 0), ROOM), Area::new(60, 20, 10, 30));
    }

    #[test]
    fn decoupe_et_masque() {
        let s = shot();
        let c = s.cut(Area::new(40, 10, 20, 10), &mut []).unwrap();
        assert_eq!((c.w, c.h, c.px[0], c.px[19]), (20, 10, 0xFFFF_0000, 0xFF00_00FF));
        let mut hide = Mark::new(Tool::Hide, (40, 10), 4.0, Color::WHITE);
        hide.extend((60, 20));
        let c = s.cut(Area::new(40, 10, 20, 10), &mut [hide]).unwrap();
        assert!(c.px.iter().all(|p| *p == c.px[0]), "rien ne doit rester lisible sous le masque");
    }

    #[test]
    fn traits_et_annulation() {
        let s = shot();
        let mut v = [Tool::Pen, Tool::Arrow, Tool::Frame].map(|t| {
            let mut m = Mark::new(t, (10, 10), 4.0, Color { r: 0, g: 255, b: 0, a: 1.0 });
            m.extend((40, 40));
            m
        });
        for m in &mut v {
            let c = s.cut(ROOM, std::slice::from_mut(m)).unwrap();
            assert!(c.px.contains(&0xFF00_FF00) && c != s, "{:?}", m.tool);
            assert!(c.px[0] == s.px[0]);
        }
        assert!(Mark::new(Tool::Pen, (1, 1), 4.0, Color::WHITE).empty());
    }

    #[test]
    fn formats() {
        let s = shot();
        let back = Pixmap::decode_png(&s.png().unwrap()).unwrap();
        assert_eq!((back.width(), back.height(), back.pixels()[0].red(), back.pixels()[99].blue()), (100, 80, 255, 255));
        let d = s.dib();
        assert_eq!((d.len(), &d[40..44]), (40 + 32000, &[0, 0, 255, 255][..]));
        let t = s.small(50, 50).unwrap();
        assert_eq!((t.width(), t.height()), (50, 40));
        assert_eq!(s.dimmed().len(), 8000);
    }

    #[test]
    fn barre_toujours_visible() {
        let room = Area::new(0, 0, 1000, 800);
        for a in [Area::new(300, 300, 200, 100), Area::new(0, 0, 1000, 800), Area::new(5, 700, 40, 90), Area::new(900, 10, 90, 30)] {
            let b = bar_spot(a, room, 300, 46, 10);
            assert_eq!(b.meet(room), Some(b), "{a:?}");
        }
    }
}
