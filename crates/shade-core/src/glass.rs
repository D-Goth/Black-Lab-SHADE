use tiny_skia::{FillRule, FilterQuality, LineCap, Mask, Paint, Path, PathBuilder, Pattern, Pixmap, Rect, SpreadMode, Stroke, Transform};

use crate::config::Glass;
use crate::paint::{Color, rounded};
use crate::ui::Frame;

// [GLS-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Tile { x: f32, y: f32, w: f32, h: f32 },
    Disc { x: f32, y: f32, r: f32 },
}

impl Shape {
    pub fn path(self, radius: f32) -> Option<Path> {
        match self {
            Shape::Tile { x, y, w, h } => rounded(x + 0.5, y + 0.5, w - 1.0, h - 1.0, radius),
            Shape::Disc { x, y, r } => PathBuilder::from_circle(x, y, r - 0.5),
        }
    }
}

// [GLS-02]
pub struct Backdrop {
    pix: Pixmap,
    factor: f32,
}

impl Backdrop {
    // [GLS-03]
    pub fn factor_for(blur: f32) -> u32 {
        if blur >= 8.0 { 4 } else { 1 }
    }

    pub fn new(mut pix: Pixmap, factor: u32, blur: f32) -> Self {
        blur_rgba(&mut pix, (blur / factor as f32 * 0.6).round() as usize);
        Self { pix, factor: factor as f32 }
    }

    // [GLS-08]
    pub fn cover(&self, f: &mut Frame, origin: (i32, i32), tint: Color, hard: f32) {
        let k = self.factor as i32;
        let (w, h) = (self.pix.width() as i32, self.pix.height() as i32);
        let src: &[[u8; 4]] = self.pix.data().as_chunks::<4>().0;
        let a = (hard.clamp(0.0, 1.0) * 256.0) as u32;
        let add = [tint.r as u32 * a, tint.g as u32 * a, tint.b as u32 * a];
        let keep = 256 - a;
        let at = |v: i32, n: i32| {
            let q = (v * 256 + 128) / k - 128;
            let i = q.div_euclid(256);
            (i.clamp(0, n - 1), (i + 1).clamp(0, n - 1), q.rem_euclid(256) as u32)
        };
        let xs: Vec<_> = (0..f.w).map(|x| at(x + origin.0, w)).collect();
        let mut line = vec![[0u32; 3]; w as usize];
        for y in 0..f.h {
            let (y0, y1, fy) = at(y + origin.1, h);
            let (r0, r1) = (&src[(y0 * w) as usize..][..w as usize], &src[(y1 * w) as usize..][..w as usize]);
            for ((l, a), b) in line.iter_mut().zip(r0).zip(r1) {
                for c in 0..3 {
                    l[c] = ((a[c] as u32 * (256 - fy) + b[c] as u32 * fy) * keep) >> 8;
                }
            }
            for (p, (x0, x1, fx)) in f.px[(y * f.w) as usize..][..f.w as usize].iter_mut().zip(&xs) {
                let (m, n) = (&line[*x0 as usize], &line[*x1 as usize]);
                let c = |i: usize| (((m[i] * (256 - fx) + n[i] * fx) >> 8) + add[i]) >> 8;
                *p = 0xFF00_0000 | c(0).min(255) << 16 | c(1).min(255) << 8 | c(2).min(255);
            }
        }
    }

    pub fn average(&self) -> Color {
        self.mean(0, 0, self.pix.width(), self.pix.height())
    }

    // [GLS-09]
    pub fn under(&self, (x, y, w, h): (f32, f32, f32, f32)) -> Color {
        let at = |v: f32, n: u32| ((v / self.factor).max(0.0) as u32).min(n);
        let (pw, ph) = (self.pix.width(), self.pix.height());
        let (x0, y0) = (at(x, pw - 1), at(y, ph - 1));
        self.mean(x0, y0, at(x + w, pw).max(x0 + 1), at(y + h, ph).max(y0 + 1))
    }

    fn mean(&self, x0: u32, y0: u32, x1: u32, y1: u32) -> Color {
        let (all, w) = (self.pix.pixels(), self.pix.width());
        let (mut s, n) = ([0u64; 3], ((x1 - x0) as u64 * (y1 - y0) as u64).max(1));
        for p in (y0..y1).flat_map(|y| &all[(y * w + x0) as usize..(y * w + x1) as usize]) {
            s[0] += p.red() as u64;
            s[1] += p.green() as u64;
            s[2] += p.blue() as u64;
        }
        Color { r: (s[0] / n) as u8, g: (s[1] / n) as u8, b: (s[2] / n) as u8, a: 1.0 }
    }
}

// [GLS-10]
pub fn halo(pix: &mut Pixmap, ink: Color, scale: f32) {
    let (w, h) = (pix.width() as usize, pix.height() as usize);
    let (r, down) = ((1.6 * scale).round().max(1.0) as usize, scale.round().max(1.0) as usize);
    let light = ink.luminance() > 0.5;
    let (tone, force) = if light { (0.0, 1.5) } else { (255.0, 0.35) };
    let mut a: Vec<u8> = pix.pixels().iter().map(|p| p.alpha().saturating_sub(1)).collect();
    let mut tmp = vec![0u8; a.len()];
    for _ in 0..2 {
        thin_pass(&a, &mut tmp, w, h, 1, w, r);
        thin_pass(&tmp, &mut a, h, w, w, 1, r);
    }
    for (i, p) in pix.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let s = i.checked_sub(down * w).map_or(0, |j| a[j]);
        if s > 0 && p[3] < 255 {
            let under = (s as f32 * force).min(230.0) * (255 - p[3]) as f32 / 255.0;
            let add = (under * tone / 255.0) as u8;
            for c in &mut p[..3] {
                *c = c.saturating_add(add);
            }
            p[3] = p[3].saturating_add(under as u8);
            for c in 0..3 {
                p[c] = p[c].min(p[3]);
            }
        }
    }
}

fn thin_pass(src: &[u8], dst: &mut [u8], len: usize, lines: usize, step: usize, stride: usize, r: usize) {
    let (r, n) = (r.min(len.saturating_sub(1)), (2 * r + 1) as u32);
    for l in 0..lines {
        let at = |i: usize| src[l * stride + i * step] as u32;
        let mut sum = (0..=r).map(at).sum::<u32>();
        for i in 0..len {
            dst[l * stride + i * step] = (sum / n) as u8;
            sum += if i + r + 1 < len { at(i + r + 1) } else { 0 };
            sum -= if i >= r { at(i - r) } else { 0 };
        }
    }
}

// [GLS-04]
fn blur_rgba(pix: &mut Pixmap, r: usize) {
    if r == 0 {
        return;
    }
    let (w, h) = (pix.width() as usize, pix.height() as usize);
    let mut tmp = vec![0u8; w * h * 4];
    for _ in 0..3 {
        box_pass(pix.data(), &mut tmp, w, h, 4, w * 4, r);
        box_pass(&tmp, pix.data_mut(), h, w, w * 4, 4, r);
    }
}

// [GLS-05]
fn box_pass(src: &[u8], dst: &mut [u8], len: usize, lines: usize, step: usize, stride: usize, r: usize) {
    let r = r.min(len.saturating_sub(1));
    let n = (2 * r + 1) as u32;
    for l in 0..lines {
        let base = l * stride;
        for c in 0..4 {
            let at = |i: usize| src[base + i * step + c] as u32;
            let mut sum = at(0) * (r as u32 + 1) + (1..=r).map(at).sum::<u32>();
            for i in 0..len {
                dst[base + i * step + c] = ((sum + n / 2) / n) as u8;
                sum = sum + at((i + r + 1).min(len - 1)) - at(i.saturating_sub(r));
            }
        }
    }
}

// [GLS-06]
pub fn render(pix: &mut Pixmap, back: Option<&Backdrop>, origin: (f32, f32), shapes: &[Shape], g: &Glass, scale: f32) {
    let tint = Color::hex(&g.teinte).unwrap_or(Color::INK);
    let hard = if g.actif && back.is_some() { g.durete / 100.0 } else { 1.0 };
    let edge = if text_is_dark(g, back) { Color::INK } else { Color::WHITE };
    let (w, h) = (pix.width(), pix.height());
    let Some(area) = Rect::from_xywh(0.0, 0.0, w as f32, h as f32) else { return };
    let Some(mut mask) = Mask::new(w, h) else { return };
    let paths: Vec<Path> = shapes.iter().filter_map(|s| s.path(g.arrondi * scale)).collect();
    for p in &paths {
        mask.fill_path(p, FillRule::Winding, true, Transform::identity());
    }
    if let (true, Some(b)) = (g.actif, back) {
        let t = Transform::from_scale(b.factor, b.factor).post_translate(-origin.0, -origin.1);
        let paint = Paint { shader: Pattern::new(b.pix.as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, 1.0, t), ..Default::default() };
        pix.fill_rect(area, &paint, Transform::identity(), Some(&mask));
    }
    let mut paint = Paint::default();
    paint.set_color_rgba8(tint.r, tint.g, tint.b, (hard * 255.0) as u8);
    pix.fill_rect(area, &paint, Transform::identity(), Some(&mask));
    let mut line = Paint::default();
    line.set_color_rgba8(edge.r, edge.g, edge.b, 34);
    let stroke = Stroke { width: scale.max(1.0), line_cap: LineCap::Butt, ..Default::default() };
    for p in &paths {
        pix.stroke_path(p, &line, &stroke, Transform::identity(), None);
    }
}

// [GLS-07]
pub fn text_is_dark(g: &Glass, back: Option<&Backdrop>) -> bool {
    let tint = Color::hex(&g.teinte).unwrap_or(Color::INK);
    let (Some(b), true) = (back, g.actif) else { return tint.luminance() > 0.3 };
    let (m, k) = (b.average(), g.durete / 100.0);
    let mix = |a: u8, c: u8| (a as f32 * k + c as f32 * (1.0 - k)) as u8;
    Color { r: mix(tint.r, m.r), g: mix(tint.g, m.g), b: mix(tint.b, m.b), a: 1.0 }.luminance() > 0.3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flou_conserve_une_couleur_unie() {
        let mut p = Pixmap::new(40, 30).unwrap();
        p.fill(tiny_skia::Color::from_rgba8(90, 60, 30, 255));
        blur_rgba(&mut p, 9);
        assert!(p.pixels().iter().all(|c| c.red() == 90 && c.green() == 60 && c.blue() == 30 && c.alpha() == 255));
    }

    #[test]
    fn fond_couvre_la_fenetre() {
        let mut p = Pixmap::new(20, 10).unwrap();
        p.fill(tiny_skia::Color::from_rgba8(200, 100, 50, 255));
        let b = Backdrop { pix: p, factor: 4.0 };
        let mut f = Frame::new(70, 50);
        b.cover(&mut f, (-30, 20), Color::hex("#000000").unwrap(), 0.5);
        assert!(f.px.iter().all(|c| (*c >> 16 & 255).abs_diff(100) <= 2 && (*c >> 8 & 255).abs_diff(50) <= 2), "{:x}", f.px[0]);
    }

    #[test]
    fn coins_transparents() {
        let mut p = Pixmap::new(60, 60).unwrap();
        render(&mut p, None, (0.0, 0.0), &[Shape::Tile { x: 0.0, y: 0.0, w: 60.0, h: 60.0 }], &Glass::default(), 1.0);
        assert_eq!(p.pixel(0, 0).unwrap().alpha(), 0);
        assert_eq!(p.pixel(30, 30).unwrap().alpha(), 255);
    }

    #[test]
    fn texte_sombre_sur_verre_clair() {
        let g = Glass { teinte: "#eef1f5".into(), durete: 100.0, ..Glass::default() };
        assert!(text_is_dark(&g, None) && !text_is_dark(&Glass::default(), None));
    }
}
