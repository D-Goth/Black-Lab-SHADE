use std::collections::HashMap;

use tiny_skia::{FillRule, LineCap, LineJoin, Mask, PathBuilder, Pixmap, Stroke, Transform};

use crate::paint::{Align, Color, Font, parse_icon};

// [UIX-01]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Box2 {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Box2 {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }

    pub fn meet(&self, o: Box2) -> Box2 {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        Box2 { x, y, w: ((self.x + self.w).min(o.x + o.w) - x).max(0.0), h: ((self.y + self.h).min(o.y + o.h) - y).max(0.0) }
    }

    pub fn inset(&self, d: f32) -> Box2 {
        Box2 { x: self.x + d, y: self.y + d, w: self.w - 2.0 * d, h: self.h - 2.0 * d }
    }
}

// [UIX-02]
struct Stamp {
    w: i32,
    h: i32,
    left: i32,
    top: i32,
    cover: Vec<u8>,
}

#[derive(PartialEq, Eq, Hash)]
enum Key {
    Glyph(char, bool, u16, u8),
    Icon(usize, u16, bool),
    Corner(u16),
}

// [UIX-03]
pub struct Brush {
    pub font: Font,
    stamps: HashMap<Key, Stamp>,
}

impl Brush {
    pub fn new(font: Font) -> Self {
        Self { font, stamps: HashMap::new() }
    }

    // [UIX-04]
    fn glyph(&mut self, c: char, bold: bool, size: f32, sub: u8) -> &Stamp {
        let key = Key::Glyph(c, bold, (size * 8.0) as u16, sub);
        if self.stamps.len() > 6000 {
            self.stamps.clear();
        }
        let font = &mut self.font;
        self.stamps.entry(key).or_insert_with(|| {
            let t = Transform::from_translate(sub as f32 / 4.0, 0.0).pre_scale(size, size);
            font.outline(c, bold).and_then(|p| p.transform(t)).and_then(|p| stamp(&p, None)).unwrap_or(Stamp { w: 0, h: 0, left: 0, top: 0, cover: Vec::new() })
        })
    }

    pub fn width(&mut self, t: &str, size: f32, bold: bool) -> f32 {
        t.chars().map(|c| self.font.advance(c, bold)).sum::<f32>() * size
    }

    // [UIX-05]
    pub fn elide(&mut self, t: &str, size: f32, bold: bool, room: f32) -> String {
        if self.width(t, size, bold) <= room {
            return t.to_string();
        }
        let dots = self.font.advance('…', bold) * size;
        let mut used = dots;
        let mut out = String::new();
        for c in t.chars() {
            used += self.font.advance(c, bold) * size;
            if used > room {
                break;
            }
            out.push(c);
        }
        out.push('…');
        out
    }
}

impl Brush {
    // [UIX-17]
    pub fn wrap(&mut self, t: &str, size: f32, room: f32) -> (String, String) {
        if self.width(t, size, false) <= room {
            return (t.to_string(), String::new());
        }
        let (mut used, mut cut, mut soft) = (0.0, 0, 0);
        for (i, c) in t.char_indices() {
            used += self.font.advance(c, false) * size;
            if used > room {
                break;
            }
            cut = i + c.len_utf8();
            if matches!(c, ' ' | '-' | '_' | '.') {
                soft = cut;
            }
        }
        let cut = if soft * 2 > cut { soft } else { cut };
        let rest = self.elide(t[cut..].trim_start(), size, false, room);
        (t[..cut].trim_end().to_string(), rest)
    }
}

impl Brush {
    // [UIX-22]
    pub fn flow(&mut self, t: &str, size: f32, room: f32) -> Vec<String> {
        let mut v = Vec::new();
        for p in t.split('\n') {
            let (mut line, mut used) = (String::new(), 0.0);
            for word in p.split_inclusive(' ') {
                let w = self.width(word.trim_end(), size, false);
                if used + w > room && !line.is_empty() {
                    v.push(line.trim_end().to_string());
                    (line, used) = (String::new(), 0.0);
                }
                if w <= room {
                    line += word;
                    used += self.width(word, size, false);
                    continue;
                }
                for c in word.chars() {
                    let one = self.font.advance(c, false) * size;
                    if used + one > room && !line.is_empty() {
                        v.push(std::mem::take(&mut line));
                        used = 0.0;
                    }
                    line.push(c);
                    used += one;
                }
            }
            v.push(line.trim_end().to_string());
        }
        v
    }
}

fn stamp(p: &tiny_skia::Path, stroke: Option<f32>) -> Option<Stamp> {
    let b = p.bounds();
    let pad = stroke.unwrap_or(0.0) + 1.0;
    let (left, top) = ((b.left() - pad).floor(), (b.top() - pad).floor());
    let (w, h) = ((b.right() + pad - left).ceil().max(1.0), (b.bottom() + pad - top).ceil().max(1.0));
    let t = Transform::from_translate(-left, -top);
    let cover = if let Some(width) = stroke {
        let mut pix = Pixmap::new(w as u32, h as u32)?;
        let s = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(255, 255, 255, 255);
        pix.stroke_path(p, &paint, &s, t, None);
        pix.pixels().iter().map(|p| p.alpha()).collect()
    } else {
        let mut m = Mask::new(w as u32, h as u32)?;
        m.fill_path(p, FillRule::Winding, true, t);
        m.data().to_vec()
    };
    Some(Stamp { w: w as i32, h: h as i32, left: left as i32, top: top as i32, cover })
}

// [UIX-06]
pub struct Frame {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    clip: [i32; 4],
}

impl Frame {
    pub fn new(w: i32, h: i32) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        Self { w, h, px: vec![0xFF00_0000; (w * h) as usize], clip: [0, 0, w, h] }
    }

    // [UIX-07]
    pub fn clip(&mut self, b: Option<Box2>) {
        let b = b.unwrap_or(Box2::new(0.0, 0.0, self.w as f32, self.h as f32));
        let x = (b.x.round() as i32).clamp(0, self.w);
        let y = (b.y.round() as i32).clamp(0, self.h);
        self.clip = [x, y, ((b.x + b.w).round() as i32).clamp(x, self.w), ((b.y + b.h).round() as i32).clamp(y, self.h)];
    }

    // [UIX-08]
    fn mix(p: &mut u32, c: Color, a: u32) {
        if a == 0 {
            return;
        }
        let i = 255 - a;
        let ch = |s: u32, v: u8| {
            let t = ((*p >> s) & 255) * i + v as u32 * a + 128;
            ((t + (t >> 8)) >> 8) << s
        };
        *p = 0xFF00_0000 | ch(16, c.r) | ch(8, c.g) | ch(0, c.b);
    }

    pub fn fill(&mut self, b: Box2, c: Color) {
        let [cx, cy, cr, cb] = self.clip;
        let (x0, y0) = ((b.x.round() as i32).max(cx), (b.y.round() as i32).max(cy));
        let (x1, y1) = (((b.x + b.w).round() as i32).min(cr), ((b.y + b.h).round() as i32).min(cb));
        if x1 <= x0 {
            return;
        }
        let a = (c.a.clamp(0.0, 1.0) * 255.0) as u32;
        for y in y0..y1 {
            let o = (y * self.w) as usize;
            let row = &mut self.px[o + x0 as usize..o + x1 as usize];
            if a == 255 {
                row.fill(0xFF00_0000 | (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32);
            } else {
                row.iter_mut().for_each(|p| Self::mix(p, c, a));
            }
        }
    }

    // [UIX-19]
    pub fn ring(&mut self, x: f32, y: f32, r: f32, line: f32, part: f32, c: Color) {
        let [cx, cy, cr, cb] = self.clip;
        let far = r + line;
        for py in ((y - far) as i32).max(cy)..((y + far) as i32 + 1).min(cb) {
            for px in ((x - far) as i32).max(cx)..((x + far) as i32 + 1).min(cr) {
                let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                let edge = (line / 2.0 + 0.5 - (dx.hypot(dy) - r).abs()).clamp(0.0, 1.0);
                let turn = (dx.atan2(-dy) / std::f32::consts::TAU).rem_euclid(1.0);
                let tail = if part >= 1.0 { 1.0 } else { ((part - turn) * std::f32::consts::TAU * r + 0.5).clamp(0.0, 1.0) };
                let a = edge * tail * c.a.clamp(0.0, 1.0);
                if a > 0.0 {
                    Self::mix(&mut self.px[(py * self.w + px) as usize], c, (a * 255.0) as u32);
                }
            }
        }
    }

    // [UIX-18]
    pub fn outline(&mut self, r: f32, line: f32, c: Color) {
        let (w, h) = (self.w, self.h);
        let r = r.min(w as f32 / 2.0).min(h as f32 / 2.0).max(0.0);
        self.px.iter_mut().for_each(|p| *p |= 0xFF00_0000);
        let n = r.max(line).ceil() as i32;
        for y in 0..h {
            let dy = y.min(h - 1 - y) as f32 + 0.5;
            let side = if dy < n as f32 { n } else { line.ceil() as i32 };
            let gap = if dy < line { 0 } else { (w - 2 * side).max(0) };
            let left = if gap > 0 { side } else { w };
            for x in (0..left).chain(left + gap..w) {
                let dx = x.min(w - 1 - x) as f32 + 0.5;
                let deep = if dx < r && dy < r { r - (r - dx).hypot(r - dy) } else { dx.min(dy) };
                let ring = (line + 0.5 - deep).clamp(0.0, 1.0) * c.a.clamp(0.0, 1.0);
                let cover = (deep + 0.5).clamp(0.0, 1.0);
                let p = &mut self.px[(y * w + x) as usize];
                let mix = |s: u32, v: u8| (((*p >> s & 255) as f32 * (1.0 - ring) + v as f32 * ring) * cover) as u32;
                *p = ((255.0 * cover) as u32) << 24 | mix(16, c.r) << 16 | mix(8, c.g) << 8 | mix(0, c.b);
            }
        }
    }

    // [UIX-09]
    pub fn round(&mut self, brush: &mut Brush, b: Box2, r: f32, c: Color) {
        let (x, y) = (b.x.round(), b.y.round());
        let (w, h) = ((b.x + b.w).round() - x, (b.y + b.h).round() - y);
        let r = r.min(w / 2.0).min(h / 2.0).floor();
        if r < 1.0 {
            return self.fill(b, c);
        }
        self.fill(Box2::new(x + r, y, w - 2.0 * r, r), c);
        self.fill(Box2::new(x, y + r, w, h - 2.0 * r), c);
        self.fill(Box2::new(x + r, y + h - r, w - 2.0 * r, r), c);
        let n = r as i32;
        let st = brush.stamps.entry(Key::Corner(n as u16)).or_insert_with(|| {
            let mut m = Mask::new(n as u32, n as u32);
            if let (Some(m), Some(p)) = (m.as_mut(), PathBuilder::from_circle(r, r, r)) {
                m.fill_path(&p, FillRule::Winding, true, Transform::identity());
            }
            Stamp { w: n, h: n, left: 0, top: 0, cover: m.map(|m| m.data().to_vec()).unwrap_or_default() }
        });
        let a = (c.a.clamp(0.0, 1.0) * 255.0) as u32;
        let [cx, cy, cr, cb] = self.clip;
        for j in 0..n {
            for i in 0..n {
                let k = st.cover[(j * n + i) as usize] as u32 * a / 255;
                for (px, py) in [
                    (x as i32 + i, y as i32 + j),
                    (x as i32 + w as i32 - 1 - i, y as i32 + j),
                    (x as i32 + i, y as i32 + h as i32 - 1 - j),
                    (x as i32 + w as i32 - 1 - i, y as i32 + h as i32 - 1 - j),
                ] {
                    if px >= cx && px < cr && py >= cy && py < cb {
                        Self::mix(&mut self.px[(py * self.w + px) as usize], c, k);
                    }
                }
            }
        }
    }

    // [UIX-10]
    fn blit(&mut self, s: &Stamp, x: i32, y: i32, c: Color) {
        let [cx, cy, cr, cb] = self.clip;
        let (x, y) = (x + s.left, y + s.top);
        let a = (c.a.clamp(0.0, 1.0) * 256.0) as u32;
        let (i0, i1) = ((cx - x).max(0), (cr - x).min(s.w));
        if i1 <= i0 {
            return;
        }
        for j in (cy - y).max(0)..(cb - y).min(s.h) {
            let src = &s.cover[(j * s.w + i0) as usize..(j * s.w + i1) as usize];
            let o = ((y + j) * self.w + x + i0) as usize;
            for (p, k) in self.px[o..].iter_mut().zip(src) {
                Self::mix(p, c, (*k as u32 * a) >> 8);
            }
        }
    }

    // [UIX-11]
    pub fn text(&mut self, brush: &mut Brush, x: f32, base: f32, size: f32, t: &str, align: Align, bold: bool, c: Color) -> f32 {
        let w = brush.width(t, size, bold);
        let mut px = match align {
            Align::Left => x,
            Align::Center => x - w / 2.0,
            Align::Right => x - w,
        };
        let y = base.round() as i32;
        for ch in t.chars() {
            let q = (px * 4.0).round() as i32;
            let adv = brush.font.advance(ch, bold) * size;
            if ch != ' ' {
                self.blit(brush.glyph(ch, bold, size, q.rem_euclid(4) as u8), q.div_euclid(4), y, c);
            }
            px += adv;
        }
        w
    }

    // [UIX-12]
    pub fn icon(&mut self, brush: &mut Brush, d: &'static str, x: f32, y: f32, size: f32, c: Color, filled: bool) {
        let mut one = |f: bool, c: Color| {
            let s = brush.stamps.entry(Key::Icon(d.as_ptr() as usize, (size * 4.0) as u16, f)).or_insert_with(|| {
                let k = size / 24.0;
                parse_icon(d)
                    .and_then(|p| p.transform(Transform::from_scale(k, k)))
                    .and_then(|p| stamp(&p, (!f).then_some((1.7 * k).max(1.1))))
                    .unwrap_or(Stamp { w: 0, h: 0, left: 0, top: 0, cover: Vec::new() })
            });
            self.blit(s, x.round() as i32, y.round() as i32, c);
        };
        if filled {
            one(true, c.alpha(0.28));
        }
        one(false, c);
    }

    // [UIX-13]
    pub fn image(&mut self, img: &Pixmap, x: f32, y: f32) {
        let [cx, cy, cr, cb] = self.clip;
        let (x, y, w, h) = (x.round() as i32, y.round() as i32, img.width() as i32, img.height() as i32);
        let (i0, i1) = ((cx - x).max(0), (cr - x).min(w));
        if i1 <= i0 {
            return;
        }
        for j in (cy - y).max(0)..(cb - y).min(h) {
            let src = &img.pixels()[(j * w + i0) as usize..(j * w + i1) as usize];
            let o = ((y + j) * self.w + x + i0) as usize;
            for (d, p) in self.px[o..].iter_mut().zip(src).filter(|(_, p)| p.alpha() != 0) {
                let i = 255 - p.alpha() as u32;
                let ch = |s: u32, v: u8| (((*d >> s) & 255) * i / 255 + v as u32).min(255) << s;
                *d = 0xFF00_0000 | ch(16, p.red()) | ch(8, p.green()) | ch(0, p.blue());
            }
        }
    }
}

// [UIX-14]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Edit {
    text: Vec<char>,
    pub caret: usize,
    pub mark: usize,
    many: bool,
}

impl Edit {
    pub fn new(t: &str) -> Self {
        let text: Vec<char> = t.chars().collect();
        Self { caret: text.len(), mark: 0, text, many: false }
    }

    // [UIX-20]
    pub fn lines(t: &str) -> Self {
        let text: Vec<char> = t.chars().filter(|c| *c == '\n' || !c.is_control()).collect();
        Self { caret: text.len(), mark: text.len(), text, many: true }
    }

    pub fn many(&self) -> bool {
        self.many
    }

    // [UIX-21]
    pub fn spot(&self, i: usize) -> (usize, usize) {
        let head = &self.text[..i.min(self.text.len())];
        let row = head.iter().filter(|c| **c == '\n').count();
        (row, head.iter().rev().take_while(|c| **c != '\n').count())
    }

    pub fn index(&self, row: usize, col: usize) -> usize {
        let mut at = 0;
        for (i, l) in self.text.split(|c| *c == '\n').enumerate() {
            if i == row {
                return at + col.min(l.len());
            }
            at += l.len() + 1;
        }
        self.text.len()
    }

    pub fn vertical(&mut self, up: bool, keep: bool) {
        let (row, col) = self.spot(self.caret);
        let to = match up {
            true if row == 0 => 0,
            true => self.index(row - 1, col),
            false => self.index(row + 1, col),
        };
        self.jump(to, keep);
    }

    pub fn edge(&mut self, start: bool, keep: bool) {
        let (row, _) = self.spot(self.caret);
        self.jump(self.index(row, if start { 0 } else { usize::MAX }), keep);
    }

    pub fn text(&self) -> String {
        self.text.iter().collect()
    }

    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn span(&self) -> (usize, usize) {
        (self.caret.min(self.mark), self.caret.max(self.mark))
    }

    pub fn head(&self, n: usize) -> String {
        self.text[..n.min(self.text.len())].iter().collect()
    }

    pub fn selected(&self) -> String {
        let (a, b) = self.span();
        self.text[a..b].iter().collect()
    }

    // [UIX-15]
    pub fn insert(&mut self, t: &str) {
        let (a, b) = self.span();
        let new: Vec<char> = t.chars().filter(|c| self.many && *c == '\n' || !c.is_control()).collect();
        self.caret = a + new.len();
        self.mark = self.caret;
        self.text.splice(a..b, new);
    }

    fn word(&self, back: bool) -> usize {
        let stop = |c: char| !c.is_alphanumeric();
        let mut i = self.caret;
        if back {
            while i > 0 && stop(self.text[i - 1]) {
                i -= 1;
            }
            while i > 0 && !stop(self.text[i - 1]) {
                i -= 1;
            }
        } else {
            while i < self.text.len() && !stop(self.text[i]) {
                i += 1;
            }
            while i < self.text.len() && stop(self.text[i]) {
                i += 1;
            }
        }
        i
    }

    // [UIX-16]
    pub fn step(&mut self, back: bool, word: bool, keep: bool) {
        let (a, b) = self.span();
        self.caret = match (a != b && !keep, word, back) {
            (true, _, true) => a,
            (true, _, false) => b,
            (_, true, _) => self.word(back),
            (_, _, true) => self.caret.saturating_sub(1),
            _ => (self.caret + 1).min(self.text.len()),
        };
        if !keep {
            self.mark = self.caret;
        }
    }

    pub fn jump(&mut self, to: usize, keep: bool) {
        self.caret = to.min(self.text.len());
        if !keep {
            self.mark = self.caret;
        }
    }

    pub fn erase(&mut self, back: bool, word: bool) {
        if self.caret == self.mark {
            self.step(back, word, true);
        }
        self.insert("");
    }

    pub fn all(&mut self) {
        (self.mark, self.caret) = (0, self.text.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edition() {
        let mut e = Edit::new("mon fichier.txt");
        e.jump(0, false);
        e.step(false, true, true);
        assert_eq!(e.selected(), "mon ");
        e.insert("le\n");
        assert_eq!(e.text(), "lefichier.txt");
        e.jump(99, false);
        e.erase(true, true);
        assert_eq!(e.text(), "lefichier.");
        e.all();
        e.erase(true, false);
        assert!(e.is_empty());
        e.erase(true, false);
        e.erase(false, true);
        assert_eq!(e.caret, 0);
    }

    #[test]
    fn edition_sur_plusieurs_lignes() {
        let mut e = Edit::lines("un\r\ndeux\n\nquatre");
        assert_eq!((e.text().as_str(), e.spot(e.caret)), ("un\ndeux\n\nquatre", (3, 6)));
        e.vertical(true, false);
        assert_eq!(e.spot(e.caret), (2, 0));
        e.vertical(true, false);
        e.edge(false, false);
        assert_eq!((e.spot(e.caret), e.index(1, 99), e.index(9, 0)), ((1, 4), 7, e.len()));
        e.insert("\ntrois");
        e.edge(true, true);
        assert_eq!(e.selected(), "trois");
        e.jump(0, false);
        e.vertical(true, false);
        assert_eq!(e.caret, 0);
    }

    #[test]
    fn texte_coupe_en_lignes() {
        let mut b = Brush::new(Font::sans().unwrap());
        let v = b.flow("Une phrase assez longue pour tenir sur plusieurs lignes.\n\nFin", 14.0, 120.0);
        assert!(v.len() > 4 && v.iter().all(|l| b.width(l, 14.0, false) <= 120.0));
        assert_eq!((v[v.len() - 2].as_str(), v[v.len() - 1].as_str()), ("", "Fin"));
        let long = b.flow(&"x".repeat(80), 14.0, 100.0);
        assert_eq!(long.concat().len(), 80);
        assert_eq!(b.flow("", 14.0, 5.0), [""]);
    }

    #[test]
    fn dessin_hors_cadre_sans_erreur() {
        let mut f = Frame::new(50, 30);
        let mut b = Brush::new(Font::sans().unwrap());
        for (x, y) in [(-40.0, -40.0), (45.0, 25.0), (500.0, 5.0)] {
            f.round(&mut b, Box2::new(x, y, 30.0, 20.0), 8.0, Color::GREEN);
            f.text(&mut b, x, y, 20.0, "Éa漢", Align::Left, true, Color::WHITE);
            f.icon(&mut b, crate::icons::FOLDER, x, y, 20.0, Color::WHITE, true);
        }
        f.clip(Some(Box2::new(10.0, 10.0, 5.0, 5.0)));
        f.fill(Box2::new(0.0, 0.0, 50.0, 30.0), Color::WHITE);
        assert_eq!(f.px[10 * 50 + 10], 0xFFFF_FFFF);
        assert_ne!(f.px[20 * 50 + 20], 0xFFFF_FFFF);
    }

    #[test]
    fn anneau_partiel() {
        let mut f = Frame::new(40, 40);
        f.ring(20.0, 20.0, 15.0, 2.0, 0.25, Color::WHITE);
        let lit = |x: usize, y: usize| f.px[y * 40 + x] & 255 > 100;
        assert!(lit(31, 9) && !lit(9, 9) && !lit(31, 31) && !lit(20, 20));
        f.ring(0.0, 0.0, 15.0, 2.0, 1.0, Color::WHITE);
        f.ring(50.0, 50.0, 15.0, 2.0, 1.0, Color::WHITE);
    }

    #[test]
    fn contour_arrondi() {
        let make = |r: f32, line: f32| {
            let mut f = Frame::new(60, 40);
            f.px.fill(0x0010_2030);
            f.outline(r, line, Color::WHITE);
            f
        };
        let f = make(12.0, 1.0);
        for i in [0, 59, 39 * 60, 40 * 60 - 1] {
            assert_eq!(f.px[i], 0);
        }
        assert_eq!((f.px[30], f.px[20 * 60], f.px[20 * 60 + 59]), (0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF));
        assert_eq!((f.px[20 * 60 + 1], f.px[20 * 60 + 30]), (0xFF10_2030, 0xFF10_2030));
        assert!(make(0.0, 0.0).px.iter().all(|p| *p == 0xFF10_2030));
        assert_eq!(make(0.0, 1.0).px[0], 0xFFFF_FFFF);
        make(500.0, 1.0);
    }

    #[test]
    fn deux_lignes() {
        let mut b = Brush::new(Font::sans().unwrap());
        assert_eq!(b.wrap("court", 14.0, 200.0), ("court".into(), String::new()));
        let (x, y) = b.wrap("Rapport annuel 2026.pdf", 14.0, 110.0);
        assert_eq!((x.as_str(), y.as_str()), ("Rapport annuel", "2026.pdf"));
        let (x, y) = b.wrap("étééééééééééééééééééééééééééééé.txt", 14.0, 80.0);
        assert!(b.width(&x, 14.0, false) <= 80.0 && y.ends_with('…'), "{x} {y}");
    }

    #[test]
    fn texte_coupe() {
        let mut b = Brush::new(Font::sans().unwrap());
        let t = b.elide("un nom de fichier très long.txt", 14.0, false, 90.0);
        assert!(t.ends_with('…') && b.width(&t, 14.0, false) <= 90.5, "{t}");
    }
}
