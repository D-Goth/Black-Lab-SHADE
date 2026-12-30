use super::*;
use crate::config::Glass;
use crate::glass::{Backdrop, render};
use crate::paint::rounded;
use tiny_skia::{BlendMode, FillRule, Paint, Transform};

pub const FILM: f32 = 284.0;
pub const PITCH: f32 = 30.0;
const TOP: f32 = 48.0;
const FRAME: f32 = 182.0;

// [PEL-01]
pub fn film(pix: &mut Pixmap, back: Option<&Backdrop>, origin: (f32, f32), w: f32, g: &Glass, scale: f32) {
    let g = Glass { arrondi: 0.0, durete: (g.durete + 14.0).min(100.0), ..g.clone() };
    render(pix, back, origin, &[Shape::Tile { x: -4.0, y: 0.0, w: w * scale + 8.0, h: (FILM - 4.0) * scale }], &g, scale);
    let mut hole = Paint { blend_mode: BlendMode::Source, ..Default::default() };
    hole.set_color_rgba8(0, 0, 0, 1);
    for i in 0..(w / PITCH) as usize {
        for y in [10.0, FILM - 30.0] {
            if let Some(p) = rounded(i as f32 * PITCH + 6.5, y, 17.0, 15.0, 4.0) {
                pix.fill_path(&p, &hole, FillRule::Winding, Transform::from_scale(scale, scale), None);
            }
        }
    }
}

impl Pen<'_, '_> {
    // [PEL-02]
    fn blocks(&mut self, x: f32, y: f32, w: f32, v: f32, col: Color) {
        let n = (w / 10.0) as usize;
        for i in 0..n {
            let on = (i as f32 + 0.5) < v.clamp(0.0, 1.0) * n as f32;
            self.c.rect(x + i as f32 * 10.0, y, 7.0, 8.0, if on { col } else { self.l.fg.alpha(0.14) });
        }
    }

    // [PEL-03]
    fn towers(&mut self, x: f32, base: f32, n: usize, lv: Levels) {
        for i in 0..n {
            for q in 0..(blend(lv, i, n) * 11.0) as i32 {
                let col = self.l.accent.alpha((0.35 + q as f32 * 0.07).min(1.0));
                self.c.rect(x + i as f32 * 11.0, base - q as f32 * 8.0, 8.0, 5.0, col);
            }
        }
    }

    // [PEL-04]
    pub(super) fn pellicule(&mut self, k: Kind) {
        use Align::{Left, Right};
        let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
        let soft = fg.alpha(0.8);
        let (w, _) = size(k, Style::Pellicule, d.drives.len());
        let (m, l, r) = (w / 2.0, 18.0, w - 18.0);
        let at = Kind::ALL.iter().position(|o| *o == k).unwrap_or(0) + 1;
        self.c.rrect(4.0, TOP, w - 8.0, FRAME, 6.0, fg.alpha(0.06));
        self.c.text(10.0, 42.0, 12.0, &format!("{at}A"), Left, true, ac);
        self.c.text(w - 10.0, 42.0, 12.0, &k.label().to_uppercase(), Right, true, ac);
        self.mid(m, 244.0, 10.0, if at % 2 == 1 { "BLACK-LAB 400" } else { "SHADE" }, true, ac.alpha(0.75));
        match k {
            Kind::Clock => {
                let n = &d.now;
                self.mid(m, 142.0, 74.0, &format!("{:02}:{:02}", n.hour, n.minute), true, fg);
                self.c.rect(m - 60.0, 162.0, 120.0, 2.0, fg.alpha(0.14));
                self.c.rect(m - 60.0, 162.0, 2.0 * n.second as f32, 2.0, ac);
                self.mid(m, 194.0, 16.0, &format!("{} {} {}", clip3(day(n)), n.day, month(n)), false, soft);
            }
            Kind::System => {
                for (i, (n, v, s)) in machine(d).into_iter().enumerate() {
                    let y = 90.0 + i as f32 * 54.0;
                    self.c.text(l, y, 18.0, n, Left, true, ac);
                    self.c.text(l + 48.0, y, 13.0, &clip(s, 18), Left, false, soft);
                    self.c.text(r, y, 23.0, &v.map_or("—".into(), pct), Right, true, fg);
                    self.blocks(l, y + 9.0, w - 33.0, v.unwrap_or(0.0) / 100.0, ac);
                }
            }
            Kind::Disk => {
                let n = d.drives.len().clamp(1, 6);
                let step = (w - 16.0) / n as f32;
                for (i, v) in d.drives.iter().take(6).enumerate() {
                    let (x, col) = (8.0 + step * (i as f32 + 0.5), if v.used > 80.0 { ac } else { fg });
                    for q in 0..14 {
                        let on = (q as f32 + 0.5) < v.used * 0.14;
                        self.c.rect(x - 15.0, 160.0 - q as f32 * 7.4, 30.0, 5.0, if on { col } else { fg.alpha(0.14) });
                    }
                    self.mid(x, 185.0, 16.0, &v.name, true, ac);
                    self.mid(x, 203.0, 14.0, &pct(v.used), true, fg);
                    self.mid(x, 220.0, 11.0, &v.free, false, soft);
                }
            }
            Kind::Weather => match &d.weather {
                Remote::Ready(f) => {
                    self.c.icon(sky_icon(f.sky), 62.0, 94.0, 48.0, ac, false);
                    self.c.text(106.0, 104.0, 38.0, &format!("{:.0}°C", f.now), Left, true, fg);
                    self.c.text(106.0, 126.0, 14.0, f.sky.label(), Left, false, soft);
                    for (i, (n, hi, lo, s)) in f.days.iter().take(4).enumerate() {
                        let x = 42.0 + i as f32 * 62.0;
                        self.mid(x, 160.0, 14.0, n, false, fg);
                        self.c.icon(sky_icon(*s), x, 176.0, 20.0, ac, false);
                        self.mid(x, 206.0, 14.0, &format!("{hi:.0}°"), true, fg);
                        self.mid(x, 222.0, 12.0, &format!("{lo:.0}°"), false, soft);
                    }
                }
                s => self.state(m, 136.0, "Clic droit, Services", &s.kind()),
            },
            Kind::Media => {
                let t = d.track.clone().unwrap_or_default();
                self.towers(l, 142.0, 19, d.media);
                self.mid(m, 176.0, 15.0, &if t.title.is_empty() { "Aucune lecture".into() } else { clip(&t.title, 22) }, true, fg);
                self.mid(m, 196.0, 13.0, &clip(&t.artist, 24), false, soft);
                self.c.rect(l, 212.0, r - l, 3.0, fg.alpha(0.14));
                self.c.rect(l, 212.0, (r - l) * t.progress.clamp(0.0, 1.0), 3.0, ac);
            }
            Kind::Mic if d.mic_muted => {
                self.c.icon(icons::MIC_OFF, m, 130.0, 50.0, fg, false);
                self.mid(m, 196.0, 14.0, "Coupé", true, ac);
            }
            Kind::Mic => {
                self.towers(l, 176.0, 16, d.mic);
                self.c.icon(icons::MIC, m, 206.0, 22.0, fg, false);
            }
            Kind::Volume => {
                let v = if d.muted { 0.0 } else { d.volume };
                self.c.icon(if d.muted { icons::VOLUME_OFF } else { icons::VOLUME }, m, 94.0, 42.0, fg, false);
                self.mid(m, 162.0, 38.0, &pct(v * 100.0), true, fg);
                self.blocks(l + 3.0, 190.0, w - 36.0, v, ac);
            }
            Kind::Network => {
                for (i, (n, v, col)) in [("Reçu", d.net_in, fg), ("Émis", d.net_out, ac)].into_iter().enumerate() {
                    let y = 82.0 + i as f32 * 86.0;
                    self.c.text(l, y, 14.0, n, Left, false, soft);
                    self.c.text(r, y, 18.0, &rate(v), Right, true, col);
                    let h: Vec<f32> = d.net_hist.iter().map(|p| if i == 0 { p.0 } else { p.1 }).collect();
                    self.flow(l, y + 12.0, r - l, 38.0, &h, col);
                }
            }
            Kind::Ip => {
                for (i, (n, v)) in address(d).into_iter().enumerate() {
                    let y = 84.0 + i as f32 * 42.0;
                    self.c.text(l, y, 13.0, n, Left, false, soft);
                    self.c.text(r, y, 15.0, &clip(&v, 15), Right, true, fg);
                    if i < 3 {
                        self.c.rect(l, y + 15.0, r - l, 1.0, fg.alpha(0.14));
                    }
                }
            }
            Kind::Date => {
                let n = &d.now;
                self.mid(m, 78.0, 16.0, &month(n).to_uppercase(), false, fg);
                self.mid(m, 158.0, 78.0, &n.day.to_string(), true, fg);
                self.week(m - 78.0, 26.0, 192.0, 16.0);
                self.mid(m, 218.0, 15.0, &n.year.to_string(), false, soft);
            }
            Kind::Rss => match &d.news {
                Remote::Ready(v) if !v.is_empty() => {
                    for i in 0..4.min(v.len()) {
                        let h = &v[(d.news_at + i) % v.len()];
                        let y = 76.0 + i as f32 * 42.0;
                        self.c.text(l, y, 13.0, &clip(&h.source, 40), Left, true, ac);
                        self.c.text(l, y + 18.0, 14.0, &clip(&h.title, 41), Left, false, fg);
                    }
                }
                s => self.state(m, 136.0, "Clic droit, Services", &s.kind()),
            },
            Kind::Stocks => match &d.quotes {
                Remote::Ready(v) if !v.is_empty() => {
                    for i in 0..4.min(v.len()) {
                        let q = &v[(d.news_at + i) % v.len()];
                        let (y, col) = (76.0 + i as f32 * 42.0, if q.change >= 0.0 { Color::GREEN } else { ac });
                        self.c.text(l, y, 14.0, &clip(&q.symbol, 9), Left, true, fg);
                        self.c.text(l, y + 17.0, 12.0, &format!("{} {}", price(q.price), q.currency), Left, false, soft);
                        self.spark(128.0, y - 8.0, 60.0, 22.0, &q.trend, 1.6, col, lowest(&q.trend));
                        self.c.text(r, y + 8.0, 14.0, &change(q.change), Right, true, col);
                    }
                }
                s => self.state(m, 136.0, "Clic droit, Services", &s.kind()),
            },
            Kind::Usage => match &d.usage {
                Remote::Ready(u) => {
                    for (i, (n, g)) in [("5 heures", u.cinq_heures), ("7 jours", u.sept_jours)].into_iter().enumerate() {
                        let y = 86.0 + i as f32 * 62.0;
                        let (t, v, col) = self.gauge(g);
                        self.c.text(l, y, 15.0, n, Left, true, ac);
                        self.c.text(r, y, 23.0, &t, Right, true, fg);
                        self.blocks(l, y + 9.0, r - l + 3.0, v, col);
                        self.c.text(l, y + 32.0, 11.0, &rest(g, d.clock), Left, false, soft);
                    }
                    let (t, col) = working(u, d.clock, fg, ac);
                    self.c.disc(l + 4.0, 208.0, 4.0, col);
                    self.c.text(l + 15.0, 213.0, 14.0, t, Left, false, fg);
                }
                s => self.state(m, 136.0, "Clic droit, Services", &s.kind()),
            },
            Kind::Sites => match &d.sites {
                Remote::Ready(v) if !v.is_empty() => {
                    for i in 0..4.min(v.len()) {
                        let s = &v[(if v.len() > 4 { d.news_at + i } else { i }) % v.len()];
                        let (y, col) = (74.0 + i as f32 * 42.0, self.health(s.health));
                        self.c.disc(l + 4.0, y - 4.5, 4.0, col);
                        self.c.text(l + 15.0, y, 14.0, &clip(&s.name, 21), Left, true, fg);
                        self.c.text(r, y, 13.0, &clip(&s.note, 12), Right, false, if s.health == Health::Up { soft } else { col });
                        for n in 0..KEPT {
                            let c = past(s, n).map_or(fg.alpha(0.12), |h| self.health(h).alpha(0.85));
                            self.c.rect(l + n as f32 * (r - l - 7.0) / (KEPT - 1) as f32, y + 8.0, 7.0, 9.0, c);
                        }
                    }
                }
                s => self.state(m, 136.0, "Clic droit, Services", &s.kind()),
            },
            Kind::Buddy => {
                let (_, what, place) = buddy::mood(d);
                self.buddy(m, 122.0);
                self.mid(m, 203.0, 14.0, what, true, fg);
                self.mid(m, 220.0, 12.0, &clip(&place, 28), false, soft);
            }
        }
    }
}
