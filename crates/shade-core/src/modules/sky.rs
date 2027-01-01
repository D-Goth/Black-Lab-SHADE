use super::*;
use crate::moon::{Heaven, hour, portrait};

fn pair(t: [Option<u32>; 2]) -> String {
    format!("↑ {}  ↓ {}", hour(t[0]), hour(t[1]))
}

fn share(h: &Heaven) -> String {
    format!("{:.0} % éclairée", h.face.lit * 100.0)
}

impl Pen<'_, '_> {
    // [CIE-04]
    fn snug(&mut self, x: f32, y: f32, (s, max): (f32, f32), t: &str, a: Align, bold: bool, c: Color) {
        self.c.font.thin = s >= 26.0;
        let wide = self.c.font.fit(t, s, bold).1.max(1.0);
        self.c.text(x, y, s * (max / wide).min(1.0), t, a, bold, c);
        self.c.font.thin = false;
    }

    // [CIE-01]
    pub(super) fn globe(&mut self, x: f32, y: f32, r: f32, h: &Heaven) {
        let size = (2.0 * r * self.c.t.sx).round().clamp(8.0, 2048.0) as u32;
        if let Some(p) = portrait(size, h.face, self.l.fg) {
            self.c.image(&p, x, y, 2.0 * r);
        }
    }

    // [CIE-02]
    fn course(&mut self, x: f32, y: f32, w: f32, tall: f32, h: &Heaven) {
        let (fg, ac) = (self.l.fg, self.l.accent);
        let at = |t: f32| (x + w * t, y - (t * std::f32::consts::PI).sin() * tall);
        let line = |to: f32| (0..=32).map(|i| at(i as f32 / 32.0 * to)).collect::<Vec<_>>();
        self.c.rect(x - 8.0, y, w + 16.0, 1.0, fg.alpha(0.3));
        self.c.polyline(&line(1.0), 2.0, fg.alpha(0.22));
        if let Some(t) = h.day {
            self.c.polyline(&line(t.max(0.01)), 2.6, ac);
            let (a, b) = at(t);
            self.c.disc(a, b, 9.0, ac.alpha(0.25));
            self.c.disc(a, b, 5.0, ac);
        }
    }

    // [CIE-03]
    pub(super) fn sky(&mut self, s: Style, i: usize) {
        use Align::{Center, Left, Right};
        let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
        let soft = fg.alpha(0.75);
        let h = match &d.heaven {
            Remote::Ready(h) => h,
            o => return self.blank(s, i, &o.kind()),
        };
        match s {
            Style::Monolith | Style::Pellicule => {
                let (film, w) = (s == Style::Pellicule, size(Kind::Moon, s, 1).0);
                let (x, top) = if film { (90.0, 114.0) } else { (92.0, 124.0) };
                if !film {
                    self.title(w / 2.0, 30.0, "Lune et ciel");
                }
                self.globe(x, top, 52.0, h);
                self.snug(x, top + 78.0, (14.0, 136.0), h.name, Center, true, fg);
                self.mid(x, top + 96.0, 13.0, &share(h), false, soft);
                let (l, r) = (w - 142.0, w - 24.0);
                let m = (l + r) / 2.0;
                self.course(l + 10.0, top + 4.0, r - l - 20.0, 50.0, h);
                self.c.text(l - 4.0, top + 24.0, 15.0, &hour(h.sun[0]), Left, true, fg);
                self.c.text(r + 4.0, top + 24.0, 15.0, &hour(h.sun[1]), Right, true, fg);
                self.c.icon(icons::MOON, m, top + 50.0, 18.0, if h.moon_up { ac } else { soft }, false);
                self.snug(m, top + 78.0, (14.0, 124.0), &pair(h.moon), Center, true, fg);
                self.snug(m, top + 96.0, (13.0, 124.0), &clip(&h.city, 20), Center, false, soft);
            }
            Style::Orbit if i == 0 => {
                self.globe(80.0, 60.0, 38.0, h);
                self.snug(80.0, 116.0, (12.0, 122.0), h.name, Center, true, fg);
                self.snug(80.0, 133.0, (12.0, 98.0), &pair(h.moon), Center, false, soft);
            }
            Style::Orbit => {
                self.course(42.0, 82.0, 76.0, 44.0, h);
                self.c.text(74.0, 103.0, 15.0, &hour(h.sun[0]), Right, true, fg);
                self.c.text(86.0, 103.0, 15.0, &hour(h.sun[1]), Left, true, fg);
                self.snug(80.0, 126.0, (12.0, 104.0), &clip(&h.city, 18), Center, false, soft);
            }
            Style::Filament => {
                let w = size(Kind::Moon, s, 1).0 - 2.0 * filament::PAD;
                self.globe(58.0, 75.0, 56.0, h);
                self.snug(w, 26.0, (26.0, 232.0), h.name, Right, false, fg);
                self.snug(w, 50.0, (17.0, 226.0), &format!("{} · {}", share(h), clip(&h.city, 16)), Right, false, soft);
                self.c.icon(icons::SUN, 152.0, 84.0, 22.0, if h.sun_up { ac } else { fg }, false);
                self.ink(174.0, 91.0, 19.0, &hour(h.sun[0]), Left, false, fg);
                self.thread(238.0, 84.0, 54.0, h.day.unwrap_or(0.0), h.day.is_some(), ac);
                self.ink(w, 91.0, 19.0, &hour(h.sun[1]), Right, false, fg);
                self.c.icon(icons::MOON, 152.0, 122.0, 22.0, if h.moon_up { ac } else { fg }, false);
                self.ink(174.0, 129.0, 19.0, &format!("↑ {}", hour(h.moon[0])), Left, false, fg);
                self.ink(w, 129.0, 19.0, &format!("↓ {}", hour(h.moon[1])), Right, false, fg);
            }
            Style::Capsule => {
                self.globe(30.0, 30.0, 22.0, h);
                self.snug(62.0, 27.0, (15.0, 138.0), h.name, Left, true, fg);
                self.c.text(62.0, 44.0, 12.0, &pair(h.moon), Left, false, soft);
                self.c.text(250.0, 37.0, 17.0, &pct(h.face.lit * 100.0), Right, true, fg);
                self.knob(0.0, capsule::STEP, icons::SUN, h.day, ac);
                self.pair(62.0, capsule::STEP, &clip(&h.city, 22), &pair(h.sun));
            }
        }
    }

    fn blank(&mut self, s: Style, i: usize, o: &Remote<()>) {
        let w = size(Kind::Moon, s, 1).0;
        match s {
            Style::Filament => self.idle(w - 2.0 * filament::PAD, Align::Right, "Lune et ciel", o),
            Style::Capsule => {
                self.unset(icons::MOON, "Lune et ciel", o);
                self.knob(0.0, capsule::STEP, icons::SUN, None, self.l.accent);
                self.pair(62.0, capsule::STEP, "Soleil", "—");
            }
            Style::Orbit => {
                self.title(80.0, 40.0, ["Lune", "Soleil"][i]);
                self.state(80.0, 78.0, "Clic droit, Services", o);
            }
            _ => {
                if s == Style::Monolith {
                    self.title(w / 2.0, 30.0, "Lune et ciel");
                }
                self.state(w / 2.0, 130.0, "Clic droit, Services", o);
            }
        }
    }
}
