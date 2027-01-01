use tiny_skia::Pixmap;

use crate::assist::{Gesture, Session, State};
use crate::config::Style;
use crate::modules::{Remote, Snapshot};
use crate::paint::Canvas;

const CELL: u32 = 248;
pub const RATE: f32 = 8.0;
pub const GAZE: &str = "Regarde la lune";

// [CPG-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Salut,
    Lit,
    Code,
    Idee,
    Cherche,
    Note,
    Dort,
    Fete,
    Alerte,
    Nuage,
    Recoit,
    Musique,
    Cafe,
    Zen,
    Bravo,
    Fonce,
}

macro_rules! sheet {
    ($n:literal) => {
        include_bytes!(concat!("../../../assets/img/compagnon/", $n, ".png"))
    };
}

impl Pose {
    pub const ALL: [Pose; 16] = [
        Pose::Salut,
        Pose::Lit,
        Pose::Code,
        Pose::Idee,
        Pose::Cherche,
        Pose::Note,
        Pose::Dort,
        Pose::Fete,
        Pose::Alerte,
        Pose::Nuage,
        Pose::Recoit,
        Pose::Musique,
        Pose::Cafe,
        Pose::Zen,
        Pose::Bravo,
        Pose::Fonce,
    ];

    fn sheet(self) -> &'static [u8] {
        match self {
            Pose::Salut => sheet!("salut"),
            Pose::Lit => sheet!("lit"),
            Pose::Code => sheet!("code"),
            Pose::Idee => sheet!("idee"),
            Pose::Cherche => sheet!("cherche"),
            Pose::Note => sheet!("note"),
            Pose::Dort => sheet!("dort"),
            Pose::Fete => sheet!("fete"),
            Pose::Alerte => sheet!("alerte"),
            Pose::Nuage => sheet!("nuage"),
            Pose::Recoit => sheet!("recoit"),
            Pose::Musique => sheet!("musique"),
            Pose::Cafe => sheet!("cafe"),
            Pose::Zen => sheet!("zen"),
            Pose::Bravo => sheet!("bravo"),
            Pose::Fonce => sheet!("fonce"),
        }
    }
}

// [CPG-02]
pub fn mood(d: &Snapshot) -> (Pose, &'static str, String) {
    if let Remote::Ready(u) = &d.usage
        && let Some(s) = u.top(d.clock)
    {
        let (p, t) = work(s, d.clock);
        return (p, t, s.nom.clone());
    }
    let (p, t) = rest(d);
    (p, t, String::new())
}

fn work(s: &Session, now: u64) -> (Pose, &'static str) {
    let age = now.saturating_sub(s.vu);
    match s.etat {
        State::Attend => (Pose::Salut, "Attend votre réponse"),
        State::Erreur => (Pose::Alerte, "Arrêt sur erreur"),
        State::Fini | State::Libre if age < 45 => (Pose::Fete, "Terminé !"),
        State::Fini | State::Libre => (Pose::Cafe, "Terminé"),
        State::Travaille => match s.geste.filter(|_| !s.apres || age < 5) {
            None => (Pose::Idee, "Réfléchit"),
            Some(Gesture::Lire) => (Pose::Lit, "Lit un fichier"),
            Some(Gesture::Chercher) => (Pose::Cherche, "Cherche"),
            Some(Gesture::Ecrire) => (Pose::Code, "Écrit"),
            Some(Gesture::Noter) => (Pose::Note, "Prend des notes"),
            Some(Gesture::Commande) => (Pose::Fonce, "Lance une commande"),
            Some(Gesture::Web) => (Pose::Recoit, "Consulte le web"),
            Some(Gesture::Agents) => (Pose::Bravo, "Encourage ses agents"),
            Some(Gesture::Outil) => (Pose::Nuage, "Utilise un outil"),
        },
    }
}

fn rest(d: &Snapshot) -> (Pose, &'static str) {
    if d.copying {
        return (Pose::Recoit, "Copie en cours");
    }
    if let Some(t) = d.track.as_ref().filter(|t| t.playing) {
        return if t.video { (Pose::Cafe, "Devant une vidéo") } else { (Pose::Musique, "En musique") };
    }
    if let Remote::Ready(h) = &d.heaven
        && h.moon_up
        && !h.sun_up
        && h.face.lit > 0.04
        && (d.now.minute / 5).is_multiple_of(2)
    {
        return (Pose::Cherche, GAZE);
    }
    if !(7..23).contains(&d.now.hour) {
        return (Pose::Dort, "Bonne nuit");
    }
    match d.now.minute / 5 % 4 {
        0 => (Pose::Cafe, "Pause café"),
        1 => (Pose::Zen, "Au calme"),
        2 => (Pose::Lit, "Bouquine"),
        _ => (Pose::Dort, "Petite sieste"),
    }
}

// [CPG-03]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sway {
    pub body: (i8, i8),
    pub plus: (i8, i8),
    pub glow: u8,
    pub blink: bool,
    pub hands: u8,
}

pub fn sway(p: Pose, step: u32) -> Sway {
    let at = |v: &[i8]| v[step as usize % v.len()];
    let typing = |v: &[u8]| v[step as usize % v.len()];
    let slow = |v: &[i8]| v[(step / 4) as usize % v.len()];
    let calm = slow(&[0, -1, -2, -3, -3, -2, -1, 0]);
    let jump = at(&[0, -6, -11, -13, -11, -6, 0, 0]);
    let base = Sway { body: (0, calm), plus: (0, 0), glow: 255, blink: step % 37 == 36, hands: 0 };
    match p {
        Pose::Fete => Sway { body: (0, jump), plus: (0, at(&[-6, -3, 0, 3, 6, 9, 6, 2])), ..base },
        Pose::Bravo => Sway { body: (at(&[-3, -3, -3, 0, 3, 3, 3, 0]), jump / 2), glow: if (step / 3).is_multiple_of(2) { 255 } else { 110 }, ..base },
        Pose::Alerte => Sway { body: (at(&[-3, 3, -3, 3, 0, 0, 0, 0, 0, 0, 0, 0]), 0), glow: if (step / 4).is_multiple_of(2) { 255 } else { 90 }, ..base },
        Pose::Musique => Sway { body: (at(&[-3, -2, 0, 2, 3, 2, 0, -2]), at(&[0, -3, 0, 0])), plus: (0, at(&[0, -3, -6, -8, -8, -6, -3, 0])), ..base },
        Pose::Dort => {
            let n = step % 32;
            Sway { body: (0, (step / 5 % 8).abs_diff(4) as i8 - 2), plus: ((n / 6) as i8, -((n / 3) as i8)), glow: 255 - (n * 6) as u8, ..base }
        }
        Pose::Zen => {
            let v = slow(&[-6, -8, -9, -8, -6, -3, -1, -3]);
            Sway { body: (0, v), plus: (0, v), glow: 175 + slow(&[0, 20, 40, 60, 80, 60, 40, 20]) as u8, ..base }
        }
        Pose::Code => Sway { hands: typing(&[1, 0, 2, 0, 1, 0, 1, 2, 0, 1, 0, 2, 1, 0, 0, 0, 0, 0]), ..base },
        Pose::Fonce => {
            Sway { body: (0, 0), plus: (at(&[0, 2, -2, 1]), at(&[0, -2, 1, -3])), hands: typing(&[1, 2, 1, 2, 0, 2, 1, 2, 1, 0, 1, 2, 3, 0]), ..base }
        }
        Pose::Idee => Sway { glow: if step / 5 % 3 == 2 { 120 } else { 255 }, ..base },
        Pose::Nuage => Sway { plus: (0, slow(&[0, -3, -5, -3])), ..base },
        Pose::Recoit => Sway { blink: false, plus: (0, at(&[-6, -4, -2, 0, 2, 4, 6, 6])), ..base },
        Pose::Cherche => Sway { body: (slow(&[-3, -3, 0, 3, 3, 0]), calm), ..base },
        Pose::Salut => Sway { body: (at(&[-2, 0, 2, 0, -2, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0]), calm), ..base },
        Pose::Lit | Pose::Note | Pose::Cafe => base,
    }
}

pub fn tall(s: Style, variant: usize) -> f32 {
    match (s, variant) {
        (Style::Orbit, _) => 130.0,
        (Style::Capsule, _) => 56.0,
        (Style::Pellicule, _) => 140.0,
        (_, 1) => 236.0,
        _ => 200.0,
    }
}

// [CPG-04]
pub struct Sprites {
    pub pose: Pose,
    pub size: u32,
    pub layers: [Option<Pixmap>; 6],
}

impl Sprites {
    pub fn load(pose: Pose, size: u32) -> Option<Self> {
        let sheet = Pixmap::decode_png(pose.sheet()).ok()?;
        Some(Self { pose, size, layers: std::array::from_fn(|i| shrink(&sheet, i as u32 * CELL, size)) })
    }

    // [CPG-06]
    pub fn draw(&self, c: &mut Canvas, x: f32, y: f32, w: Sway) {
        let of = CELL as f32;
        for (p, off, glow) in [(&self.layers[0], (0, 0), 255), (&self.layers[1], w.body, 255), (&self.layers[2], w.plus, w.glow)] {
            if let Some(p) = p {
                c.sprite(p, x, y, off, of, glow);
            }
        }
        for (i, p) in self.layers[4..].iter().enumerate() {
            if let Some(p) = p.as_ref().filter(|_| w.hands >> i & 1 == 1) {
                c.sprite(p, x, y, w.body, of, 255);
            }
        }
        if let (true, Some(p)) = (w.blink, &self.layers[3]) {
            c.sprite(p, x, y, w.body, of, 255);
        }
    }

    pub fn fresh(slot: &mut Option<Self>, pose: Pose, size: u32) {
        let size = size.clamp(16, 1024);
        if !slot.as_ref().is_some_and(|s| s.pose == pose && s.size == size) {
            *slot = Self::load(pose, size);
        }
    }
}

// [CPG-05]
fn shrink(sheet: &Pixmap, left: u32, size: u32) -> Option<Pixmap> {
    let mut out = Pixmap::new(size, size)?;
    let (src, wide) = (sheet.data(), sheet.width() as usize);
    if left + CELL > sheet.width() {
        return None;
    }
    let k = CELL as f32 / size as f32;
    let span = |i: u32| {
        let (a, b) = (i as f32 * k, ((i + 1) as f32 * k).min(CELL as f32));
        (a as u32..(b.ceil() as u32).min(CELL)).map(move |p| (p, (b.min(p as f32 + 1.0) - a.max(p as f32)).max(0.0)))
    };
    let mut any = false;
    for y in 0..size {
        for x in 0..size {
            let (mut sum, mut all) = ([0.0f32; 4], 0.0);
            for (sy, wy) in span(y) {
                for (sx, wx) in span(x) {
                    let i = (sy as usize * wide + (left + sx) as usize) * 4;
                    let w = wx * wy;
                    all += w;
                    (0..4).for_each(|c| sum[c] += src[i + c] as f32 * w);
                }
            }
            if sum[3] > 0.0 && all > 0.0 {
                any = true;
                let i = ((y * size + x) * 4) as usize;
                let v = sum.map(|v| (v / all).round() as u8);
                out.data_mut()[i..i + 4].copy_from_slice(&[v[0].min(v[3]), v[1].min(v[3]), v[2].min(v[3]), v[3]]);
            }
        }
    }
    any.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assist::Usage;
    use crate::modules::{Moment, Track};
    use crate::moon::{Face, Heaven};
    use serde_json::json;

    const T: u64 = 1_800_000_000;

    #[test]
    fn toutes_les_poses_se_dessinent() {
        for p in Pose::ALL {
            for n in [40, 172, 260] {
                let s = Sprites::load(p, n).unwrap();
                assert!(s.layers[1].is_some(), "{p:?}");
            }
            assert!((0..400).all(|i| sway(p, i).body.1 <= 3));
            let s = Sprites::load(p, 100).unwrap();
            assert!((0..400).all(|i| (0..2).all(|h| sway(p, i).hands >> h & 1 == 0 || s.layers[4 + h].is_some())), "{p:?}");
        }
    }

    #[test]
    fn humeur_selon_le_travail() {
        let mut u = Usage::default();
        let see = |u: &Usage, t: u64| {
            mood(&Snapshot { usage: Remote::Ready(u.clone()), clock: t, now: Moment { hour: 12, ..Default::default() }, ..Default::default() }).0
        };
        assert_eq!(see(&u, T), Pose::Cafe);
        let mut go = |e: &str, tool: &str, t: u64| {
            u.absorb(&json!({"session_id":"a","hook_event_name":e,"tool_name":tool,"cwd":"/x/shade"}), t);
            u.clone()
        };
        assert_eq!(see(&go("UserPromptSubmit", "", T), T), Pose::Idee);
        for (tool, pose) in [
            ("Read", Pose::Lit),
            ("Grep", Pose::Cherche),
            ("Edit", Pose::Code),
            ("Bash", Pose::Fonce),
            ("WebFetch", Pose::Recoit),
            ("TodoWrite", Pose::Note),
            ("Agent", Pose::Bravo),
            ("mcp__x__y", Pose::Nuage),
        ] {
            assert_eq!(see(&go("PreToolUse", tool, T), T + 60), pose, "{tool}");
        }
        let v = go("PostToolUse", "Edit", T);
        assert_eq!((see(&v, T + 2), see(&v, T + 9)), (Pose::Code, Pose::Idee));
        assert_eq!(see(&go("PermissionRequest", "Bash", T), T), Pose::Salut);
        let v = go("Stop", "", T);
        assert_eq!((see(&v, T + 5), see(&v, T + 100)), (Pose::Fete, Pose::Cafe));
        assert_eq!(see(&go("StopFailure", "", T), T), Pose::Alerte);
    }

    #[test]
    fn humeur_au_repos() {
        let at = |hour, playing, copying| {
            let track = Some(Track { playing, ..Default::default() });
            mood(&Snapshot { now: Moment { hour, minute: 6, ..Default::default() }, track, copying, ..Default::default() }).0
        };
        assert_eq!([at(12, false, false), at(2, false, false), at(2, true, false), at(12, true, true)], [Pose::Zen, Pose::Dort, Pose::Musique, Pose::Recoit]);
        let track = Some(Track { playing: true, video: true, ..Default::default() });
        assert_eq!(mood(&Snapshot { track, ..Default::default() }).1, "Devant une vidéo");
        let night = |moon_up, sun_up, minute| {
            let heaven = Remote::Ready(Heaven { moon_up, sun_up, face: Face { lit: 0.5, ..Default::default() }, ..Default::default() });
            mood(&Snapshot { now: Moment { hour: 1, minute, ..Default::default() }, heaven, ..Default::default() }).1
        };
        assert_eq!(
            [night(true, false, 2), night(true, false, 7), night(false, false, 2), night(true, true, 2)],
            [GAZE, "Bonne nuit", "Bonne nuit", "Bonne nuit"]
        );
    }
}
