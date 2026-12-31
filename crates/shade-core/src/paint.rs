use std::collections::HashMap;

use thiserror::Error;
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform};
use ttf_parser::{Face, GlyphId, OutlineBuilder, Tag};

// [PNT-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl Color {
    pub const WHITE: Color = Color { r: 255, g: 255, b: 255, a: 1.0 };
    pub const INK: Color = Color { r: 20, g: 20, b: 22, a: 1.0 };
    pub const GREEN: Color = Color { r: 70, g: 209, b: 138, a: 1.0 };
    pub const AMBER: Color = Color { r: 255, g: 159, b: 46, a: 1.0 };
    pub const RED: Color = Color { r: 255, g: 69, b: 69, a: 1.0 };

    pub fn hex(s: &str) -> Option<Self> {
        let h = s.strip_prefix('#')?;
        if h.len() != 6 || !h.is_ascii() {
            return None;
        }
        let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
        Some(Self { r: p(0)?, g: p(2)?, b: p(4)?, a: 1.0 })
    }

    pub fn alpha(self, a: f32) -> Self {
        Self { a: self.a * a, ..self }
    }

    pub fn luminance(self) -> f32 {
        let f = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(self.r) + 0.7152 * f(self.g) + 0.0722 * f(self.b)
    }

    pub(crate) fn paint(self) -> Paint<'static> {
        let mut p = Paint::default();
        p.set_color_rgba8(self.r, self.g, self.b, (self.a.clamp(0.0, 1.0) * 255.0) as u8);
        p
    }
}

// [PNT-02]
#[derive(Debug, Error)]
pub enum FontError {
    #[error("police illisible : {0}")]
    Parse(#[from] ttf_parser::FaceParsingError),
}

// [PNT-03]
struct Glyph {
    path: Option<Path>,
    advance: f32,
}

pub type Finder = fn(char) -> Option<Vec<u8>>;

// [PNT-04]
pub struct Font {
    pub name: String,
    data: Vec<u8>,
    strong: Option<Vec<u8>>,
    more: Vec<Vec<u8>>,
    find: Option<Finder>,
    dots: bool,
    weights: [f32; 2],
    scale: f32,
    pub thin: bool,
    cache: HashMap<(char, bool, bool), Glyph>,
}

const DOTO: &[u8] = include_bytes!("../../../assets/fonts/Doto.ttf");
const SANS: &[u8] = include_bytes!("../../../assets/fonts/DMSans.ttf");
const SOURCE: &[u8] = include_bytes!("../../../assets/fonts/SourceSans3.ttf");
const ADVANCE: f32 = 0.6;

struct Outline {
    b: PathBuilder,
    k: f32,
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.b.move_to(x * self.k, -y * self.k);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.b.line_to(x * self.k, -y * self.k);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.b.quad_to(x1 * self.k, -y1 * self.k, x * self.k, -y * self.k);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.b.cubic_to(x1 * self.k, -y1 * self.k, x2 * self.k, -y2 * self.k, x * self.k, -y * self.k);
    }
    fn close(&mut self) {
        self.b.close();
    }
}

impl Font {
    // [PNT-05]
    pub fn from_bytes(data: Vec<u8>, weights: [f32; 2]) -> Result<Self, FontError> {
        Face::parse(&data, 0)?;
        let mut f = Self {
            name: String::new(),
            data,
            strong: None,
            more: Vec::new(),
            find: None,
            dots: false,
            weights,
            scale: 1.0,
            thin: false,
            cache: HashMap::new(),
        };
        let sample = "0123456789% GoRAM";
        let w = f.raw_width(sample, true);
        if w > 0.0 {
            f.scale = (sample.chars().count() as f32 * ADVANCE / w).clamp(0.5, 1.35);
        }
        Ok(f)
    }

    // [PNT-16]
    pub fn family(plain: Vec<u8>, strong: Option<Vec<u8>>) -> Result<Self, FontError> {
        let mut f = Self::from_bytes(plain, [400.0, 700.0])?;
        f.strong = strong.filter(|d| Face::parse(d, 0).is_ok());
        f.cache.clear();
        Ok(f)
    }

    pub fn doto() -> Result<Self, FontError> {
        let mut f = Self::from_bytes(DOTO.to_vec(), [800.0, 900.0])?;
        f.dots = true;
        f.cache.clear();
        Ok(f)
    }

    pub fn sans() -> Result<Self, FontError> {
        Self::from_bytes(SANS.to_vec(), [500.0, 700.0])
    }

    // [PNT-18]
    pub fn source() -> Result<Self, FontError> {
        Self::from_bytes(SOURCE.to_vec(), [400.0, 700.0])
    }

    fn load(data: &[u8], c: char, weight: f32) -> Option<Glyph> {
        let mut face = Face::parse(data, 0).ok()?;
        let _ = face.set_variation(Tag::from_bytes(b"wght"), weight);
        let id: GlyphId = face.glyph_index(c)?;
        let k = 1.0 / face.units_per_em() as f32;
        let mut o = Outline { b: PathBuilder::new(), k };
        face.outline_glyph(id, &mut o);
        Some(Glyph { path: o.b.finish(), advance: face.glyph_hor_advance(id).unwrap_or(0) as f32 * k })
    }

    // [PNT-14]
    pub fn with_fallback(mut self, find: Finder) -> Self {
        self.find = Some(find);
        self
    }

    // [PNT-15]
    fn dot(c: char) -> Option<Glyph> {
        let mut b = PathBuilder::new();
        for y in if c == ':' { &[-0.07f32, -0.42][..] } else { &[-0.07][..] } {
            b.push_circle(0.3, *y, 0.075);
        }
        Some(Glyph { path: b.finish(), advance: ADVANCE })
    }

    fn glyph(&mut self, c: char, bold: bool) -> &Glyph {
        let key = (c, bold, self.thin && !bold && !self.dots);
        if !self.cache.contains_key(&key) {
            let w = if bold { 700.0 } else { 500.0 };
            let g = (self.dots && matches!(c, ':' | '.'))
                .then(|| Self::dot(c))
                .flatten()
                .or_else(|| self.strong.as_ref().filter(|_| bold).and_then(|d| Self::load(d, c, 700.0)))
                .or_else(|| Self::load(&self.data, c, if key.2 { self.weights[0].min(300.0) } else { self.weights[bold as usize] }))
                .or_else(|| Self::load(SANS, c, w))
                .or_else(|| self.more.iter().find_map(|d| Self::load(d, c, w)))
                .or_else(|| {
                    let d = self.find.and_then(|f| f(c))?;
                    let g = Self::load(&d, c, w);
                    self.more.push(d);
                    g
                })
                .or_else(|| Self::load(SANS, '·', 500.0))
                .unwrap_or(Glyph { path: None, advance: ADVANCE });
            self.cache.insert(key, g);
        }
        &self.cache[&key]
    }

    pub fn advance(&mut self, c: char, bold: bool) -> f32 {
        self.glyph(c, bold).advance
    }

    pub fn outline(&mut self, c: char, bold: bool) -> Option<Path> {
        self.glyph(c, bold).path.clone()
    }

    fn raw_width(&mut self, t: &str, bold: bool) -> f32 {
        t.chars().map(|c| self.glyph(c, bold).advance).sum()
    }

    // [PNT-06]
    pub fn fit(&mut self, t: &str, size: f32, bold: bool) -> (f32, f32) {
        let w = self.raw_width(t, bold);
        let room = t.chars().count().max(2) as f32 * ADVANCE * size * 1.04;
        let s = size * self.scale;
        let s = if w * s > room && w > 0.0 { room / w } else { s };
        (s, w * s)
    }
}

// [PNT-07]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

// [PNT-08]
pub struct Canvas<'a> {
    pub pix: &'a mut Pixmap,
    pub font: &'a mut Font,
    pub t: Transform,
}

impl Canvas<'_> {
    pub fn fill(&mut self, p: &Path, c: Color) {
        self.pix.fill_path(p, &c.paint(), FillRule::Winding, self.t, None);
    }

    pub fn stroke(&mut self, p: &Path, w: f32, c: Color, cap: LineCap) {
        let s = Stroke { width: w, line_cap: cap, line_join: LineJoin::Round, ..Default::default() };
        self.pix.stroke_path(p, &c.paint(), &s, self.t, None);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        if let Some(r) = Rect::from_xywh(x, y, w, h) {
            self.pix.fill_rect(r, &c.paint(), self.t, None);
        }
    }

    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        if let Some(p) = rounded(x, y, w, h, r) {
            self.fill(&p, c);
        }
    }

    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: Color) {
        if let Some(p) = PathBuilder::from_circle(x, y, r) {
            self.fill(&p, c);
        }
    }

    // [PNT-09]
    pub fn arc(&mut self, x: f32, y: f32, r: f32, start: f32, sweep: f32, w: f32, c: Color) {
        if sweep.abs() < 0.5 {
            return;
        }
        if sweep.abs() >= 359.9 {
            if let Some(p) = PathBuilder::from_circle(x, y, r) {
                self.stroke(&p, w, c, LineCap::Butt);
            }
            return;
        }
        let n = (sweep.abs() / 45.0).ceil().max(1.0) as usize;
        let d = (sweep / n as f32).to_radians();
        let k = 4.0 / 3.0 * (d / 4.0).tan() * r;
        let mut a = start.to_radians();
        let mut b = PathBuilder::new();
        b.move_to(x + r * a.cos(), y + r * a.sin());
        for _ in 0..n {
            let e = a + d;
            let (p0, p3) = ((x + r * a.cos(), y + r * a.sin()), (x + r * e.cos(), y + r * e.sin()));
            b.cubic_to(p0.0 - k * a.sin(), p0.1 + k * a.cos(), p3.0 + k * e.sin(), p3.1 - k * e.cos(), p3.0, p3.1);
            a = e;
        }
        if let Some(p) = b.finish() {
            self.stroke(&p, w, c, LineCap::Butt);
        }
    }

    pub fn polyline(&mut self, pts: &[(f32, f32)], w: f32, c: Color) {
        let mut b = PathBuilder::new();
        for (i, (x, y)) in pts.iter().enumerate() {
            if i == 0 { b.move_to(*x, *y) } else { b.line_to(*x, *y) }
        }
        if let Some(p) = b.finish() {
            self.stroke(&p, w, c, LineCap::Round);
        }
    }

    // [PNT-10]
    pub fn text(&mut self, x: f32, y: f32, size: f32, t: &str, align: Align, bold: bool, c: Color) {
        let (s, w) = self.font.fit(t, size, bold);
        let mut px = match align {
            Align::Left => x,
            Align::Center => x - w / 2.0,
            Align::Right => x - w,
        };
        let paint = c.paint();
        for ch in t.chars() {
            let g = self.font.glyph(ch, bold);
            if let Some(p) = &g.path {
                self.pix.fill_path(p, &paint, FillRule::Winding, self.t.pre_translate(px, y).pre_scale(s, s), None);
            }
            px += g.advance * s;
        }
    }

    // [PNT-11]
    pub fn icon(&mut self, d: &str, x: f32, y: f32, size: f32, c: Color, filled: bool) {
        if let Some(p) = parse_icon(d) {
            let keep = self.t;
            self.t = keep.pre_translate(x - size / 2.0, y - size / 2.0).pre_scale(size / 24.0, size / 24.0);
            if filled {
                self.fill(&p, c);
            }
            self.stroke(&p, 1.8, c, LineCap::Round);
            self.t = keep;
        }
    }

    pub fn image(&mut self, img: &Pixmap, x: f32, y: f32, size: f32) {
        let k = size / img.height() as f32;
        let pp = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
        let t = self.t.pre_translate(x - img.width() as f32 * k / 2.0, y - size / 2.0).pre_scale(k, k);
        self.pix.draw_pixmap(0, 0, img.as_ref(), &pp, t, None);
    }
}

// [PNT-17]
impl Canvas<'_> {
    pub fn sprite(&mut self, img: &Pixmap, x: f32, y: f32, off: (i8, i8), of: f32, glow: u8) {
        let (k, half, u) = (self.t.sx, img.height() as f32 / 2.0, img.height() as f32 / of);
        let at = |v: f32, o: i8| (v * k - half + o as f32 * u).round() as i32;
        let p = PixmapPaint { opacity: glow as f32 / 255.0, ..Default::default() };
        self.pix.draw_pixmap(at(x, off.0), at(y, off.1), img.as_ref(), &p, Transform::identity(), None);
    }
}

// [PNT-12]
pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = r * 0.447_715;
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.cubic_to(x + w - k, y, x + w, y + k, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.cubic_to(x + w, y + h - k, x + w - k, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.cubic_to(x + k, y + h, x, y + h - k, x, y + h - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + k, x + k, y, x + r, y);
    b.close();
    b.finish()
}

// [PNT-13]
pub(crate) fn parse_icon(d: &str) -> Option<Path> {
    let mut it = d.split_ascii_whitespace();
    let mut b = PathBuilder::new();
    while let Some(op) = it.next() {
        let mut n = || it.next().and_then(|v| v.parse::<f32>().ok());
        match op {
            "M" => b.move_to(n()?, n()?),
            "L" => b.line_to(n()?, n()?),
            "C" => b.cubic_to(n()?, n()?, n()?, n()?, n()?, n()?),
            "Z" => b.close(),
            _ => return None,
        }
    }
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texte_dans_son_emplacement() {
        for mut f in [Font::doto().unwrap(), Font::sans().unwrap(), Font::source().unwrap()] {
            for t in ["192.168.100.200", "WWWWW", "05:26", "15 / 32 Go"] {
                let (_, w) = f.fit(t, 20.0, true);
                assert!(w <= t.chars().count() as f32 * 12.0 * 1.05, "{t} {w}");
            }
        }
    }

    #[test]
    fn couleurs() {
        assert_eq!(Color::hex("#ff1654"), Some(Color { r: 255, g: 22, b: 84, a: 1.0 }));
        assert!(Color::hex("ff1654").is_none() && Color::hex("#zzzzzz").is_none() && Color::hex("#éééaa").is_none());
        assert!(Color::WHITE.luminance() > 0.99);
    }

    #[test]
    fn icones_valides() {
        for d in include_str!("icons.rs").split('"').skip(1).step_by(2) {
            assert!(parse_icon(d).is_some(), "{d}");
        }
    }

    #[test]
    fn police_invalide_refusee() {
        assert!(Font::from_bytes(vec![1, 2, 3], [400.0, 400.0]).is_err());
    }
}
