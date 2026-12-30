use crate::files::count;
use crate::snip::Shot;

pub const MOST: usize = 50;
pub const ROOM: usize = 96 << 20;
pub const LARGE: usize = 48 << 20;
const SEEN: usize = 4000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum What {
    Text,
    Image(i32, i32),
    Files(usize),
}

// [CLP-01]
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub id: u64,
    pub what: What,
    pub text: String,
    pub data: Vec<(u32, Vec<u8>)>,
    pub at: u64,
    pub pinned: bool,
}

impl Clip {
    fn weight(&self) -> usize {
        self.data.iter().map(|d| d.1.len()).sum()
    }

    fn same(&self, o: &Clip) -> bool {
        std::mem::discriminant(&self.what) == std::mem::discriminant(&o.what) && self.data.first() == o.data.first()
    }

    // [CLP-02]
    pub fn label(&self) -> String {
        match self.what {
            What::Text => count(self.text.chars().count(), "caractère", "caractères"),
            What::Image(w, h) => format!("Image  ·  {w} × {h}"),
            What::Files(n) => count(n, "fichier", "fichiers"),
        }
    }
}

// [CLP-03]
#[derive(Debug, Default)]
pub struct Clips {
    list: Vec<Clip>,
    next: u64,
}

impl Clips {
    pub fn list(&self) -> &[Clip] {
        &self.list
    }

    pub fn get(&self, id: u64) -> Option<&Clip> {
        self.list.iter().find(|c| c.id == id)
    }

    // [CLP-04]
    pub fn add(&mut self, what: What, text: &str, data: Vec<(u32, Vec<u8>)>, at: u64) -> bool {
        let text: String = text.chars().take(SEEN).collect();
        let mut c = Clip { id: self.next, what, text, data, at, pinned: false };
        if c.weight() == 0 || c.weight() > LARGE || what == What::Text && c.text.trim().is_empty() {
            return false;
        }
        self.next += 1;
        if let Some(i) = self.list.iter().position(|o| o.same(&c)) {
            let old = self.list.remove(i);
            (c.id, c.pinned) = (old.id, old.pinned);
        }
        self.list.insert(0, c);
        self.trim();
        true
    }

    fn trim(&mut self) {
        let heavy = |v: &[Clip]| v.iter().map(Clip::weight).sum::<usize>() > ROOM;
        while self.list.iter().filter(|c| !c.pinned).count() > MOST || heavy(&self.list) {
            let Some(i) = self.list.iter().skip(1).rposition(|c| !c.pinned) else { return };
            self.list.remove(i + 1);
        }
    }

    pub fn remove(&mut self, id: u64) {
        self.list.retain(|c| c.id != id);
    }

    pub fn pin(&mut self, id: u64) {
        self.list.iter_mut().filter(|c| c.id == id).for_each(|c| c.pinned = !c.pinned);
    }

    pub fn clear(&mut self, all: bool) {
        self.list.retain(|c| c.pinned && !all);
    }

    // [CLP-05]
    pub fn find(&self, q: &str) -> Vec<u64> {
        let q = q.trim().to_lowercase();
        let hit = |c: &&Clip| q.is_empty() || c.text.to_lowercase().contains(&q) || c.label().to_lowercase().contains(&q);
        let part = |on: bool| self.list.iter().filter(move |c| c.pinned == on).filter(hit).map(|c| c.id);
        part(true).chain(part(false)).collect()
    }
}

// [CLP-06]
pub fn picture(b: &[u8]) -> Option<Shot> {
    let word = |i: usize| b.get(i..i + 4).and_then(|x| x.try_into().ok()).map(i32::from_le_bytes);
    let half = |i: usize| b.get(i..i + 2).and_then(|x| x.try_into().ok()).map(u16::from_le_bytes);
    let (head, w, h) = (word(0)? as usize, word(4)?, word(8)?);
    let (bits, packing) = (half(14)?, word(16)?);
    let tall = h.checked_abs()?;
    if !(40..=200).contains(&head) || !(1..=20_000).contains(&w) || !(1..=20_000).contains(&tall) || !matches!((bits, packing), (24, 0) | (32, 0 | 3)) {
        return None;
    }
    let start = head + if packing == 3 && head == 40 { 12 } else { 0 };
    let step = bits as usize / 8;
    let line = (w as usize * step).div_ceil(4) * 4;
    let rows = b.get(start..start + line * tall as usize)?;
    let mut px = Vec::with_capacity(w as usize * tall as usize);
    for y in 0..tall as usize {
        let r = &rows[if h > 0 { tall as usize - 1 - y } else { y } * line..][..w as usize * step];
        px.extend(r.chunks_exact(step).map(|p| 0xFF00_0000 | (p[2] as u32) << 16 | (p[1] as u32) << 8 | p[0] as u32));
    }
    Some(Shot { w, h: tall, px })
}

// [CLP-07]
pub fn ago(secs: u64) -> String {
    match secs {
        0..60 => "À l’instant".into(),
        60..3600 => format!("Il y a {} min", secs / 60),
        3600..86_400 => format!("Il y a {} h", secs / 3600),
        _ => format!("Il y a {} j", secs / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(c: &mut Clips, t: &str) -> bool {
        c.add(What::Text, t, vec![(13, t.as_bytes().to_vec())], 0)
    }

    #[test]
    fn ajout_et_doublons() {
        let mut c = Clips::default();
        assert!(text(&mut c, "un") && text(&mut c, "deux") && !text(&mut c, "  \n") && !text(&mut c, ""));
        let id = c.list()[1].id;
        c.pin(id);
        assert!(text(&mut c, "un"));
        assert_eq!((c.list().len(), c.list()[0].id, c.list()[0].pinned), (2, id, true));
        text(&mut c, "trois");
        assert_eq!(c.find("")[0], id);
        assert_eq!(c.find("TRO").len(), 1);
        c.clear(false);
        assert_eq!(c.list().len(), 1);
        c.clear(true);
        assert!(c.list().is_empty());
    }

    #[test]
    fn limites() {
        let mut c = Clips::default();
        text(&mut c, "gardé");
        let id = c.list()[0].id;
        c.pin(id);
        (0..80).for_each(|i| {
            text(&mut c, &format!("texte {i}"));
        });
        assert_eq!(c.list().len(), MOST + 1);
        assert!(c.get(id).is_some());
        for i in 0..6u8 {
            assert!(c.add(What::Files(1), "x", vec![(15, vec![i; 30 << 20])], 0));
        }
        assert!(c.list().iter().map(Clip::weight).sum::<usize>() <= ROOM && c.get(id).is_some());
        assert!(!c.add(What::Files(1), "x", vec![(15, vec![0; LARGE + 1])], 0));
    }

    #[test]
    fn image_relue() {
        let s = Shot { w: 3, h: 2, px: (0..6).map(|i| 0xFF10_2030 + i).collect() };
        let back = picture(&s.dib()).unwrap();
        assert_eq!((back.w, back.h, back.px), (3, 2, s.px.clone()));
        let mut b = s.dib();
        b[14] = 24;
        b.truncate(40 + 24);
        assert_eq!(picture(&b).unwrap().px.len(), 6);
        for cut in 0..s.dib().len() {
            assert!(picture(&s.dib()[..cut]).is_none());
        }
        b[4..8].copy_from_slice(&(-3i32).to_le_bytes());
        assert!(picture(&b).is_none());
    }

    #[test]
    fn libelles() {
        assert_eq!([ago(5), ago(120), ago(7200), ago(200_000)], ["À l’instant", "Il y a 2 min", "Il y a 2 h", "Il y a 2 j"]);
        let c = Clip { id: 0, what: What::Image(4, 5), text: String::new(), data: Vec::new(), at: 0, pinned: false };
        assert_eq!(c.label(), "Image  ·  4 × 5");
    }
}
