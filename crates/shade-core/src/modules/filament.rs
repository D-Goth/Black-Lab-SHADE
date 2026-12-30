use super::*;

pub const PAD: f32 = 14.0;
const LINE: f32 = 0.3;

impl Pen<'_, '_> {
    // [FIL-01]
    fn ink(&mut self, x: f32, y: f32, s: f32, t: &str, a: Align, b: bool, c: Color) {
        self.c.font.thin = s >= 26.0;
        self.c.text(x, y, s, t, a, b, c);
        self.c.font.thin = false;
    }

    // [FIL-02]
    fn thread(&mut self, x: f32, y: f32, w: f32, v: f32, bead: bool, col: Color) {
        let v = v.clamp(0.0, 1.0);
        self.c.rrect(x, y - 1.0, w, 2.0, 1.0, self.l.fg.alpha(LINE));
        self.c.rrect(x, y - 2.5, w * v, 5.0, 2.5, col);
        if bead {
            self.c.disc(x + w * v, y, 6.5, col);
        }
    }

    // [FIL-03]
    fn wave(&mut self, x: f32, y: f32, w: f32, h: f32, lv: Levels, played: f32) {
        let n = (w / 6.0) as usize;
        for i in 0..n {
            let t = 4.0 + (h - 4.0) * mirror(lv, i, n) * (0.45 + 0.55 * (i as f32 * 1.9).sin().abs());
            let on = (i as f32) < played * n as f32;
            self.c.rrect(x + i as f32 * 6.0, y - t / 2.0, 3.0, t, 1.5, if on { self.l.accent } else { self.l.fg.alpha(0.65) });
        }
    }

    fn idle(&mut self, x: f32, a: Align, name: &str, s: &Remote<()>) {
        let (t, sub) = waiting(s);
        self.ink(x, 28.0, 24.0, name, a, false, self.l.fg);
        self.ink(x, 56.0, 17.0, &format!("{t} {sub}"), a, false, self.l.fg.alpha(0.8));
    }

    // [FIL-04]
    pub(super) fn filament(&mut self, k: Kind) {
        use Align::{Center, Left, Right};
        if k == Kind::Buddy {
            return self.tile(k);
        }
        let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
        let soft = fg.alpha(0.8);
        let w = size(k, Style::Filament, d.drives.len()).0 - 2.0 * PAD;
        let keep = self.c.t;
        self.c.t = keep.pre_translate(PAD, PAD);
        match k {
            Kind::Clock => {
                let n = &d.now;
                self.ink(0.0, 118.0, 152.0, &format!("{:02}:{:02}", n.hour, n.minute), Left, false, fg);
                self.c.rrect(6.0, 151.0, 62.0, 4.0, 2.0, ac);
                self.ink(84.0, 161.0, 22.0, &format!("{} {} {} {}", title(day(n)), n.day, month(n), n.year), Left, false, fg);
            }
            Kind::System => {
                for (i, (n, v, s)) in machine(d).into_iter().enumerate() {
                    let x = i as f32 * 192.0;
                    self.ink(x, 46.0, 56.0, &v.map_or("—".into(), pct), Left, false, fg);
                    self.thread(x, 66.0, 168.0, v.unwrap_or(0.0) / 100.0, false, ac);
                    self.ink(x, 95.0, 18.0, n, Left, true, fg);
                    self.ink(x + 168.0, 95.0, 14.0, &clip(s, 13), Right, false, soft);
                }
            }
            Kind::Disk => {
                for (i, v) in d.drives.iter().take(6).enumerate() {
                    let y = 26.0 + i as f32 * 44.0;
                    let col = if v.used > 80.0 { ac } else { fg };
                    self.ink(0.0, y, 22.0, &v.name, Left, true, fg);
                    self.ink(44.0, y, 18.0, &v.free, Left, false, soft);
                    self.thread(146.0, y - 7.0, 326.0, v.used / 100.0, true, col);
                    self.ink(w, y, 24.0, &pct(v.used), Right, false, col);
                }
            }
            Kind::Weather => match &d.weather {
                Remote::Ready(f) => {
                    self.ink(w, 88.0, 98.0, &format!("{:.0}°", f.now), Right, false, fg);
                    self.c.icon(sky_icon(f.sky), 146.0, 54.0, 62.0, ac, false);
                    self.ink(w, 124.0, 20.0, f.sky.label(), Right, false, fg);
                    for (i, (n, hi, lo, s)) in f.days.iter().take(4).enumerate() {
                        let x = 42.0 + i as f32 * 96.0;
                        self.ink(x, 166.0, 17.0, n, Center, false, soft);
                        self.c.icon(sky_icon(*s), x, 190.0, 28.0, fg, false);
                        self.ink(x, 230.0, 18.0, &format!("{hi:.0}° {lo:.0}°"), Center, false, fg);
                    }
                }
                s => self.idle(w, Right, "Météo", &s.kind()),
            },
            Kind::Media => {
                let t = d.track.clone().unwrap_or_default();
                let name = if t.title.is_empty() { "Aucune lecture".into() } else { clip(&t.title, 22) };
                self.ink(w, 28.0, 28.0, &name, Right, false, fg);
                self.ink(w, 55.0, 18.0, &clip(&t.artist, 32), Right, false, soft);
                self.wave(3.0, 100.0, w, 58.0, d.media, t.progress.clamp(0.0, 1.0));
            }
            Kind::Mic => {
                self.c.icon(if d.mic_muted { icons::MIC_OFF } else { icons::MIC }, 18.0, 32.0, 30.0, if d.mic_muted { ac } else { fg }, false);
                if d.mic_muted {
                    self.ink(w, 39.0, 20.0, "Micro coupé", Right, false, fg);
                } else {
                    self.wave(52.0, 32.0, w - 50.0, 58.0, d.mic, 1.0);
                }
            }
            Kind::Volume => {
                let v = if d.muted { 0.0 } else { d.volume };
                self.c.icon(if d.muted { icons::VOLUME_OFF } else { icons::VOLUME }, 18.0, 25.0, 30.0, fg, false);
                self.thread(52.0, 25.0, 226.0, v, true, ac);
                self.ink(w, 34.0, 28.0, &pct(v * 100.0), Right, false, fg);
            }
            Kind::Network => {
                self.ink(0.0, 22.0, 20.0, &format!("↓ {}", rate(d.net_in)), Left, true, fg);
                self.ink(w, 22.0, 20.0, &format!("↑ {}", rate(d.net_out)), Right, true, ac);
                let (a, b): (Vec<f32>, Vec<f32>) = d.net_hist.iter().copied().unzip();
                self.flow(0.0, 40.0, w, 56.0, &a, fg);
                self.flow(0.0, 110.0, w, 34.0, &b, ac);
            }
            Kind::Ip => {
                for (i, (n, v)) in address(d).into_iter().enumerate() {
                    let y = 22.0 + i as f32 * 38.0;
                    self.ink(0.0, y, 17.0, n, Left, false, soft);
                    self.ink(w, y, 20.0, &clip(&v, 22), Right, false, fg);
                    if i < 3 {
                        self.c.rect(0.0, y + 12.0, w, 1.5, fg.alpha(LINE));
                    }
                }
            }
            Kind::Date => {
                let n = &d.now;
                self.ink(w, 82.0, 108.0, &n.day.to_string(), Right, false, fg);
                self.ink(214.0, 48.0, 28.0, &title(month(n)), Right, false, fg);
                self.ink(214.0, 78.0, 20.0, &n.year.to_string(), Right, false, soft);
                self.week(180.0, 30.0, 126.0, 20.0);
            }
            Kind::Rss => match &d.news {
                Remote::Ready(v) if !v.is_empty() => {
                    for i in 0..4.min(v.len()) {
                        let h = &v[(d.news_at + i) % v.len()];
                        let y = 18.0 + i as f32 * 54.0;
                        self.ink(w, y, 15.0, &clip(&h.source, 36), Right, true, ac);
                        self.ink(w, y + 23.0, 17.0, &clip(&h.title, 37), Right, false, fg);
                    }
                }
                s => self.idle(w, Right, "Flux RSS", &s.kind()),
            },
            Kind::Stocks => match &d.quotes {
                Remote::Ready(v) if !v.is_empty() => {
                    for i in 0..4.min(v.len()) {
                        let q = &v[(d.news_at + i) % v.len()];
                        let (y, col) = (20.0 + i as f32 * 52.0, if q.change >= 0.0 { fg } else { ac });
                        self.ink(0.0, y, 18.0, &clip(&q.symbol, 10), Left, true, fg);
                        self.ink(0.0, y + 21.0, 15.0, &format!("{} {}", price(q.price), q.currency), Left, false, soft);
                        self.spark(152.0, y - 9.0, 108.0, 28.0, &q.trend, 2.4, col, lowest(&q.trend));
                        self.ink(w, y + 9.0, 22.0, &change(q.change), Right, false, col);
                    }
                }
                s => self.idle(w, Right, "Bourse", &s.kind()),
            },
            Kind::Usage => match &d.usage {
                Remote::Ready(u) => {
                    for (i, (n, g)) in [("5 heures", u.cinq_heures), ("7 jours", u.sept_jours)].into_iter().enumerate() {
                        let x = i as f32 * 288.0;
                        let (t, v, col) = self.gauge(g);
                        self.ink(x, 46.0, 56.0, &t, Left, false, fg);
                        self.thread(x, 66.0, 264.0, v, false, col);
                        self.ink(x, 95.0, 18.0, n, Left, true, fg);
                        self.ink(x + 264.0, 95.0, 15.0, &rest(g, d.clock).replace("Remise à zéro dans ", "Encore "), Right, false, soft);
                    }
                    let (t, col) = working(u, d.clock, fg, ac);
                    self.c.disc(6.0, 122.0, 5.5, col);
                    self.ink(20.0, 128.0, 18.0, t, Left, false, fg);
                }
                s => self.idle(0.0, Left, "Usage IA", &s.kind()),
            },
            Kind::Sites => match &d.sites {
                Remote::Ready(v) if !v.is_empty() => {
                    for i in 0..4.min(v.len()) {
                        let s = &v[(if v.len() > 4 { d.news_at + i } else { i }) % v.len()];
                        let (y, col) = (20.0 + i as f32 * 50.0, self.health(s.health));
                        self.c.disc(6.0, y - 6.5, 5.5, col);
                        self.ink(20.0, y, 19.0, &clip(&s.name, 26), Left, true, fg);
                        self.ink(w, y, 18.0, &clip(&s.note, 14), Right, s.health != Health::Up, if s.health == Health::Up { soft } else { col });
                        for n in 0..KEPT {
                            let c = past(s, n).map_or(fg.alpha(0.2), |h| self.health(h));
                            self.c.rrect(n as f32 * (w - 4.0) / (KEPT - 1) as f32, y + 10.0, 4.0, 13.0, 2.0, c);
                        }
                    }
                }
                s => self.idle(0.0, Left, "Services web", &s.kind()),
            },
            Kind::Buddy => {}
        }
        self.c.t = keep;
    }
}
