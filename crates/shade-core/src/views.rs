use serde::{Deserialize, Serialize};

use crate::icons;
use crate::ui::Box2;

// [AFF-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    #[default]
    Details,
    Liste,
    Icones,
    Tuiles,
    Galerie,
}

impl View {
    pub const ALL: [View; 5] = [View::Details, View::Liste, View::Icones, View::Tuiles, View::Galerie];

    pub fn label(self) -> &'static str {
        match self {
            View::Details => "Détails",
            View::Liste => "Liste",
            View::Icones => "Icônes",
            View::Tuiles => "Tuiles",
            View::Galerie => "Galerie",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            View::Details => icons::ROWS,
            View::Liste => icons::COLS,
            View::Icones => icons::GRID,
            View::Tuiles => icons::TILES,
            View::Galerie => icons::IMAGES,
        }
    }
}

// [AFF-02]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    pub view: View,
    pub cols: usize,
    pub cw: f32,
    pub ch: f32,
    pub n: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Left,
    Right,
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
}

// [AFF-07]
pub fn line(text: f32) -> f32 {
    (text * 1.22).max(16.0)
}

impl Plan {
    // [AFF-03]
    pub fn new(view: View, width: f32, n: usize, row: f32, icon: f32, text: f32) -> Self {
        let (want, ch) = match view {
            View::Details => (f32::MAX, row),
            View::Liste => (row * 7.5, row),
            View::Icones => ((icon + 40.0).max(104.0), icon + 26.0 + 2.0 * line(text)),
            View::Tuiles => (260.0, 68.0),
            View::Galerie => ((icon * 1.6).max(110.0), 0.0),
        };
        let cols = ((width / want) as usize).max(1);
        let cw = width / cols as f32;
        Self { view, cols, cw, ch: if view == View::Galerie { cw } else { ch }, n }
    }

    pub fn height(&self) -> f32 {
        self.n.div_ceil(self.cols) as f32 * self.ch
    }

    pub fn cell(&self, i: usize) -> Box2 {
        Box2::new((i % self.cols) as f32 * self.cw, (i / self.cols) as f32 * self.ch, self.cw, self.ch)
    }

    // [AFF-04]
    pub fn shown(&self, scroll: f32, h: f32) -> std::ops::Range<usize> {
        let a = (scroll.max(0.0) / self.ch) as usize * self.cols;
        let b = ((scroll + h).max(0.0) / self.ch).ceil() as usize * self.cols;
        a.min(self.n)..b.min(self.n)
    }

    // [AFF-05]
    pub fn step(&self, at: usize, s: Step, h: f32) -> usize {
        let page = ((h / self.ch) as usize).max(1) * self.cols;
        let last = self.n.saturating_sub(1);
        let to = match s {
            Step::Left => at.saturating_sub(1),
            Step::Right => at + 1,
            Step::Up => at.checked_sub(self.cols).unwrap_or(at),
            Step::Down if at / self.cols == last / self.cols => at,
            Step::Down => at + self.cols,
            Step::PageUp => at.saturating_sub(page),
            Step::PageDown => at + page,
            Step::Home => 0,
            Step::End => last,
        };
        to.min(last)
    }

    // [AFF-06]
    pub fn within(&self, b: Box2) -> Vec<usize> {
        let r = self.shown(b.y, b.h);
        r.filter(|i| {
            let c = self.cell(*i).inset(3.0).meet(b);
            c.w > 0.0 && c.h > 0.0
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grille() {
        let p = Plan::new(View::Icones, 600.0, 11, 32.0, 96.0, 14.0);
        assert_eq!((p.cols, p.cw), (4, 150.0));
        assert_eq!(p.height(), 3.0 * p.ch);
        assert_eq!(p.cell(5), Box2::new(150.0, p.ch, 150.0, p.ch));
        assert_eq!(p.shown(p.ch * 0.5, p.ch), 0..8);
        assert_eq!(p.shown(p.ch * 2.0, 5000.0), 8..11);
        assert_eq!(p.step(6, Step::Down, 300.0), 10);
        assert_eq!(p.step(7, Step::Down, 300.0), 10);
        assert_eq!(p.step(9, Step::Down, 300.0), 9);
        assert_eq!(p.step(2, Step::Up, 300.0), 2);
        assert_eq!(p.within(Box2::new(140.0, 10.0, 30.0, p.ch)), [0, 1, 4, 5]);
    }

    #[test]
    fn dossier_vide_et_fenetre_etroite() {
        for v in View::ALL {
            let p = Plan::new(v, 40.0, 0, 32.0, 96.0, 14.0);
            assert_eq!((p.cols, p.height(), p.shown(0.0, 100.0)), (1, 0.0, 0..0));
            for s in [Step::Left, Step::Right, Step::Up, Step::Down, Step::PageDown, Step::End] {
                assert_eq!(p.step(0, s, 100.0), 0);
            }
        }
        let d = Plan::new(View::Details, 900.0, 50_000, 32.0, 96.0, 14.0);
        assert_eq!((d.cols, d.shown(320.0, 64.0)), (1, 10..12));
    }
}
