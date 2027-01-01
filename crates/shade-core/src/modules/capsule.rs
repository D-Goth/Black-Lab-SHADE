use super::*;
use tiny_skia::PathBuilder;

pub const PILL: f32 = 60.0;
pub const STEP: f32 = 70.0;
const TIGHT: f32 = 210.0;

// [CPS-01]
pub fn pills(k: Kind, drives: usize) -> Vec<(f32, f32, f32)> {
    match k {
        Kind::System => (0..3).map(|i| (i as f32 * TIGHT, 0.0, TIGHT - 10.0)).collect(),
        Kind::Disk => (0..drives.clamp(1, 6)).map(|i| (0.0, i as f32 * STEP, 270.0)).collect(),
        Kind::Stocks => (0..drives.clamp(1, 20)).map(|i| ((i / 10) as f32 * 280.0, (i % 10) as f32 * STEP, 270.0)).collect(),
        Kind::Usage | Kind::Moon => (0..2).map(|i| (0.0, i as f32 * STEP, 270.0)).collect(),
        Kind::Clock => vec![(0.0, 0.0, 246.0)],
        Kind::Weather => vec![(0.0, 0.0, 210.0)],
        _ => vec![(0.0, 0.0, 270.0)],
    }
}

impl Pen<'_, '_> {
    // [CPS-02]
    pub(super) fn knob(&mut self, x: f32, y: f32, d: &str, v: Option<f32>, col: Color) {
        let fg = self.l.fg;
        match v {
            Some(v) => self.ring(x + 30.0, y + 30.0, 21.0, v, 4.0, col),
            None => self.c.disc(x + 30.0, y + 30.0, 21.0, fg.alpha(0.12)),
        }
        self.c.icon(d, x + 30.0, y + 30.0, 19.0, fg, false);
    }

    pub(super) fn pair(&mut self, x: f32, y: f32, a: &str, b: &str) {
        let fg = self.l.fg;
        self.c.text(x, y + 27.0, 15.0, a, Align::Left, true, fg);
        self.c.text(x, y + 44.0, 12.0, b, Align::Left, false, fg.alpha(0.75));
    }

    // [CPS-03]
    fn brim(&mut self, x: f32, y: f32, w: f32, h: f32, v: f32, col: Color) {
        let (r, end) = (h / 2.0, w * v.clamp(0.0, 1.0));
        let half = |t: f32| {
            let e = (r - t).max(t - (w - r)).max(0.0);
            (r * r - e * e).max(0.0).sqrt()
        };
        let mut at: Vec<f32> = (0..=12).map(|i| r * (1.0 - (i as f32 * std::f32::consts::FRAC_PI_2 / 12.0).cos())).collect();
        at.extend(at.clone().iter().rev().map(|t| w - t));
        at.retain(|t| *t < end);
        at.push(end);
        let mut b = PathBuilder::new();
        b.move_to(x, y + r);
        at.iter().for_each(|t| b.line_to(x + t, y + r - half(*t)));
        at.iter().rev().for_each(|t| b.line_to(x + t, y + r + half(*t)));
        b.close();
        if let Some(p) = b.finish().filter(|_| end > 0.5) {
            self.c.fill(&p, col);
        }
    }

    // [CPS-04]
    fn beats(&mut self, x: f32, n: usize, lv: Levels) {
        for i in 0..n {
            let h = 4.0 + 28.0 * mirror(lv, i, n);
            self.c.rrect(x + i as f32 * 7.0, 30.0 - h / 2.0, 4.0, h, 2.0, self.l.accent);
        }
    }

    pub(super) fn unset(&mut self, icon: &str, name: &str, s: &Remote<()>) {
        self.knob(0.0, 0.0, icon, None, self.l.accent);
        let (t, sub) = waiting(s);
        self.pair(62.0, 0.0, name, if sub.is_empty() { t } else { sub });
    }

    // [CPS-05]
    pub(super) fn capsule(&mut self, k: Kind) {
        use Align::{Left, Right};
        let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
        let soft = fg.alpha(0.75);
        let spots = pills(k, count(k, d));
        let w = spots[0].2;
        match k {
            Kind::Moon => self.sky(Style::Capsule, 0),
            Kind::Clock => {
                let n = &d.now;
                self.ring(30.0, 30.0, 21.0, n.second as f32 / 60.0, 4.0, ac);
                self.mid(30.0, 35.0, 14.0, &format!("{:02}", n.second), true, fg);
                self.c.text(62.0, 40.0, 28.0, &format!("{:02}:{:02}", n.hour, n.minute), Left, true, fg);
                self.c.text(w - 20.0, 27.0, 12.0, &title(day(n)), Right, false, soft);
                self.c.text(w - 20.0, 44.0, 12.0, &format!("{} {}", n.day, clip3(month(n))), Right, true, fg);
            }
            Kind::System => {
                for ((n, v, s), ((x, y, _), i)) in machine(d).into_iter().zip(spots.into_iter().zip([icons::GRID, icons::ROWS, icons::MONITOR])) {
                    self.knob(x, y, i, Some(v.unwrap_or(0.0) / 100.0), ac);
                    self.pair(x + 62.0, y, &format!("{n} {}", v.map_or("—".into(), pct)), &clip(s, 14));
                }
            }
            Kind::Disk => {
                for (v, (x, y, w)) in d.drives.iter().zip(spots) {
                    let full = v.used > 80.0;
                    self.brim(x + 4.0, y + 4.0, w - 8.0, PILL - 8.0, v.used / 100.0, if full { ac.alpha(0.5) } else { fg.alpha(0.16) });
                    self.c.icon(icons::DRIVE, x + 32.0, y + 30.0, 20.0, fg, false);
                    self.pair(x + 58.0, y, &v.name, &format!("{} libres", v.free));
                    self.c.text(x + w - 22.0, y + 37.0, 18.0, &pct(v.used), Right, true, fg);
                }
            }
            Kind::Media => {
                let t = d.track.clone().unwrap_or_default();
                self.knob(0.0, 0.0, if t.playing { icons::PAUSE } else { icons::PLAY }, Some(t.progress), ac);
                if t.title.is_empty() {
                    self.pair(62.0, 0.0, "Média", "Aucune lecture");
                } else {
                    self.pair(62.0, 0.0, &clip(&t.title, 14), &clip(&t.artist, 17));
                }
                self.beats(194.0, 8, d.media);
            }
            Kind::Mic => {
                self.knob(0.0, 0.0, if d.mic_muted { icons::MIC_OFF } else { icons::MIC }, None, ac);
                if d.mic_muted {
                    self.pair(62.0, 0.0, "Micro", "Coupé");
                } else {
                    self.beats(66.0, 26, d.mic);
                }
            }
            Kind::Volume => {
                let v = if d.muted { 0.0 } else { d.volume };
                self.knob(0.0, 0.0, if d.muted { icons::VOLUME_OFF } else { icons::VOLUME }, None, ac);
                self.c.rrect(64.0, 27.0, 128.0, 7.0, 3.5, fg.alpha(0.13));
                if v > 0.0 {
                    self.c.rrect(64.0, 27.0, (128.0 * v).max(7.0), 7.0, 3.5, ac);
                }
                self.c.text(w - 22.0, 36.0, 15.0, &pct(v * 100.0), Right, true, fg);
            }
            Kind::Weather => match &d.weather {
                Remote::Ready(f) => {
                    self.knob(0.0, 0.0, sky_icon(f.sky), None, ac);
                    let next = f.days.first().map(|(n, hi, lo, _)| format!("{n} {hi:.0}° / {lo:.0}°")).unwrap_or_default();
                    self.pair(62.0, 0.0, &format!("{:.0}° {}", f.now, f.sky.label()), &next);
                }
                s => self.unset(icons::CLOUD, "Météo", &s.kind()),
            },
            Kind::Network => {
                self.knob(0.0, 0.0, icons::NET, None, ac);
                self.pair(62.0, 0.0, &format!("↓ {}", rate(d.net_in)), &format!("↑ {}", rate(d.net_out)));
                let v: Vec<f32> = d.net_hist.iter().map(|p| p.0).collect();
                self.flow(178.0, 16.0, 70.0, 28.0, &v, ac);
            }
            Kind::Ip => {
                self.knob(0.0, 0.0, icons::MONITOR, None, ac);
                let ext = if let Remote::Ready(s) = &d.ip_public { format!("{}  ·  {s}", d.ip_local) } else { d.ip_local.clone() };
                self.pair(62.0, 0.0, &clip(&d.host, 14), &clip(&ext, 32));
                self.c.text(w - 20.0, 27.0, 12.0, &d.uptime, Right, false, soft);
            }
            Kind::Date => {
                let n = &d.now;
                self.knob(0.0, 0.0, icons::CALENDAR, None, ac);
                self.c.text(62.0, 40.0, 28.0, &n.day.to_string(), Left, true, fg);
                self.c.text(108.0, 27.0, 13.0, &format!("{} {}", title(month(n)), n.year), Left, false, fg);
                self.week(113.0, 20.0, 45.0, 12.0);
            }
            Kind::Rss => match &d.news {
                Remote::Ready(v) if !v.is_empty() => {
                    let h = &v[d.news_at % v.len()];
                    self.knob(0.0, 0.0, icons::RSS, None, ac);
                    self.c.text(62.0, 26.0, 12.0, &clip(&h.source, 26), Left, true, ac);
                    self.c.text(62.0, 44.0, 12.0, &clip(&h.title, 27), Left, false, fg);
                }
                s => self.unset(icons::RSS, "Flux RSS", &s.kind()),
            },
            Kind::Stocks => match &d.quotes {
                Remote::Ready(v) if !v.is_empty() => {
                    self.board(v, 10, (280.0, STEP), |p, q, up| {
                        let col = if up { Color::GREEN } else { ac };
                        p.knob(0.0, 0.0, icons::TREND, None, ac);
                        p.pair(62.0, 0.0, &clip(&q.symbol, 10), &price(q));
                        p.spark(152.0, 18.0, 42.0, 24.0, &q.trend, 1.8, col, lowest(&q.trend));
                        p.c.text(w - 20.0, 36.0, 14.0, &change(q), Right, true, col);
                    });
                }
                s => self.unset(icons::TREND, "Bourse", &s.kind()),
            },
            Kind::Usage => match &d.usage {
                Remote::Ready(u) => {
                    for ((n, g), (x, y, w)) in [("5 heures", u.cinq_heures), ("7 jours", u.sept_jours)].into_iter().zip(spots) {
                        let (t, v, col) = self.gauge(g);
                        self.knob(x, y, icons::SPARK, Some(v), col);
                        self.pair(x + 62.0, y, n, &rest(g, d.clock).replace("Remise à zéro dans ", "Encore "));
                        self.c.text(x + w - 22.0, y + 37.0, 18.0, &t, Right, true, fg);
                    }
                }
                s => {
                    let (t, sub) = waiting(&s.kind());
                    for ((x, y, _), (n, b)) in spots.into_iter().zip([("Usage IA", t), ("Services", sub)]) {
                        self.knob(x, y, icons::SPARK, None, ac);
                        self.pair(x + 62.0, y, n, b);
                    }
                }
            },
            Kind::Sites => match &d.sites {
                Remote::Ready(v) if !v.is_empty() => {
                    let (up, down) = summary(v);
                    let col = if down > 0 { Color::RED } else { Color::GREEN };
                    self.knob(0.0, 0.0, icons::SERVER, Some(up as f32 / v.len() as f32), col);
                    let t = v.iter().find(|s| s.health == Health::Down).map_or("Tout répond".into(), |s| format!("{} en panne", clip(&s.name, 14)));
                    self.pair(62.0, 0.0, "Services web", &t);
                    self.c.text(w - 22.0, 37.0, 18.0, &format!("{up}/{}", v.len()), Right, true, fg);
                }
                s => self.unset(icons::SERVER, "Services web", &s.kind()),
            },
            Kind::Buddy => {
                let (_, what, place) = buddy::mood(d);
                self.buddy(40.0, 30.0);
                self.pair(80.0, 0.0, what, &clip(&place, 22));
            }
        }
    }
}
