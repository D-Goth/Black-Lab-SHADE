use super::*;

const LINE: f32 = 0.3;

impl Pen<'_, '_> {
    // [FIL-01]
    fn ink(&mut self, x: f32, y: f32, s: f32, t: &str, a: Align, b: bool, c: Color) {
        if self.l.fg.luminance() > 0.5 {
            self.c.text(x + 0.5, y + 1.0, s, t, a, b, Color::INK.alpha(0.45 * c.a));
            if (c.r, c.g, c.b) == (self.l.fg.r, self.l.fg.g, self.l.fg.b) {
                self.c.text(x + 1.0, y + 2.0, s, t, a, b, Color::INK.alpha(0.25 * c.a));
            }
        }
        self.c.text(x, y, s, t, a, b, c);
    }

    // [FIL-02]
    fn thread(&mut self, x: f32, y: f32, w: f32, v: f32, bead: bool, col: Color) {
        let v = v.clamp(0.0, 1.0);
        if self.l.fg.luminance() > 0.5 {
            self.c.rect(x, y + 1.0, w, 1.0, Color::INK.alpha(0.3));
        }
        self.c.rect(x, y, w, 1.0, self.l.fg.alpha(LINE));
        self.c.rect(x, y - 1.0, w * v, 3.0, col);
        if bead {
            self.c.disc(x + w * v, y + 0.5, 4.5, col);
        }
    }

    // [FIL-03]
    fn wave(&mut self, x: f32, y: f32, w: f32, h: f32, lv: Levels, played: f32) {
        let n = (w / 5.0) as usize;
        for i in 0..n {
            let t = 4.0 + (h - 4.0) * mirror(lv, i, n) * (0.45 + 0.55 * (i as f32 * 1.9).sin().abs());
            let on = (i as f32) < played * n as f32;
            self.c.rect(x + i as f32 * 5.0, y - t / 2.0, 2.0, t, if on { self.l.accent } else { self.l.fg.alpha(0.65) });
        }
    }

    fn idle(&mut self, x: f32, a: Align, name: &str, s: &Remote<()>) {
        let (t, sub) = waiting(s);
        self.ink(x, 26.0, 20.0, name, a, false, self.l.fg);
        self.ink(x, 50.0, 14.0, &format!("{t} {sub}"), a, false, self.l.fg.alpha(0.78));
    }

    // [FIL-04]
    pub(super) fn filament(&mut self, k: Kind) {
        use Align::{Center, Left, Right};
        let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
        let soft = fg.alpha(0.78);
        let (w, _) = size(k, Style::Filament, d.drives.len());
        match k {
            Kind::Clock => {
                let n = &d.now;
                self.ink(0.0, 124.0, 150.0, &format!("{:02}:{:02}", n.hour, n.minute), Left, false, fg);
                self.c.rect(6.0, 156.0, 62.0, 3.0, ac);
                self.ink(84.0, 164.0, 20.0, &format!("{} {} {} {}", title(day(n)), n.day, month(n), n.year), Left, false, fg);
            }
            Kind::System => {
                for (i, (n, v, s)) in machine(d).into_iter().enumerate() {
                    let x = 4.0 + i as f32 * 160.0;
                    self.ink(x, 42.0, 42.0, &v.map_or("—".into(), pct), Left, false, fg);
                    self.thread(x, 58.0, 138.0, v.unwrap_or(0.0) / 100.0, false, ac);
                    self.ink(x, 82.0, 14.0, n, Left, true, fg);
                    self.ink(x + 138.0, 82.0, 12.0, &clip(s, 13), Right, false, soft);
                }
            }
            Kind::Disk => {
                for (i, v) in d.drives.iter().take(6).enumerate() {
                    let y = 24.0 + i as f32 * 36.0;
                    let col = if v.used > 80.0 { ac } else { fg };
                    self.ink(4.0, y, 17.0, &v.name, Left, true, fg);
                    self.ink(38.0, y, 14.0, &v.free, Left, false, soft);
                    self.thread(122.0, y - 6.0, 276.0, v.used / 100.0, true, col);
                    self.ink(w - 4.0, y, 16.0, &pct(v.used), Right, false, col);
                }
            }
            Kind::Weather => match &d.weather {
                Remote::Ready(f) => {
                    self.ink(w, 82.0, 88.0, &format!("{:.0}°", f.now), Right, false, fg);
                    self.c.icon(sky_icon(f.sky), 128.0, 50.0, 54.0, ac, false);
                    self.ink(w, 114.0, 17.0, f.sky.label(), Right, false, fg);
                    for (i, (n, hi, lo, s)) in f.days.iter().take(4).enumerate() {
                        let x = 38.0 + i as f32 * 82.0;
                        self.ink(x, 152.0, 14.0, n, Center, false, soft);
                        self.c.icon(sky_icon(*s), x, 172.0, 24.0, fg, false);
                        self.ink(x, 206.0, 14.0, &format!("{hi:.0}° {lo:.0}°"), Center, false, fg);
                    }
                }
                s => self.idle(w, Right, "Météo", &s.kind()),
            },
            Kind::Media => {
                let t = d.track.clone().unwrap_or_default();
                let name = if t.title.is_empty() { "Aucune lecture".into() } else { clip(&t.title, 24) };
                self.ink(w, 28.0, 24.0, &name, Right, false, fg);
                self.ink(w, 52.0, 15.0, &clip(&t.artist, 34), Right, false, soft);
                self.wave(2.0, 92.0, w - 2.0, 48.0, d.media, t.progress.clamp(0.0, 1.0));
            }
            Kind::Mic => {
                self.c.icon(if d.mic_muted { icons::MIC_OFF } else { icons::MIC }, 18.0, 36.0, 26.0, if d.mic_muted { ac } else { fg }, false);
                if d.mic_muted {
                    self.ink(w, 42.0, 17.0, "Micro coupé", Right, false, fg);
                } else {
                    self.wave(46.0, 36.0, w - 46.0, 48.0, d.mic, 1.0);
                }
            }
            Kind::Volume => {
                let v = if d.muted { 0.0 } else { d.volume };
                self.c.icon(if d.muted { icons::VOLUME_OFF } else { icons::VOLUME }, 18.0, 28.0, 26.0, fg, false);
                self.thread(46.0, 28.0, 206.0, v, true, ac);
                self.ink(w, 34.0, 17.0, &pct(v * 100.0), Right, false, fg);
            }
            Kind::Network => {
                self.ink(2.0, 20.0, 16.0, &format!("Reçu {}", rate(d.net_in)), Left, false, fg);
                self.ink(w, 20.0, 16.0, &format!("Émis {}", rate(d.net_out)), Right, false, ac);
                let (a, b): (Vec<f32>, Vec<f32>) = d.net_hist.iter().copied().unzip();
                self.flow(2.0, 36.0, w - 2.0, 40.0, &a, fg);
                self.flow(2.0, 86.0, w - 2.0, 24.0, &b, ac);
            }
            Kind::Ip => {
                for (i, (n, v)) in address(d).into_iter().enumerate() {
                    let y = 20.0 + i as f32 * 32.0;
                    self.ink(2.0, y, 14.0, n, Left, false, soft);
                    self.ink(w, y, 16.0, &clip(&v, 24), Right, false, fg);
                    if i < 3 {
                        self.c.rect(2.0, y + 11.0, w - 2.0, 1.0, fg.alpha(LINE));
                    }
                }
            }
            Kind::Date => {
                let n = &d.now;
                self.ink(w, 78.0, 96.0, &n.day.to_string(), Right, false, fg);
                self.ink(190.0, 46.0, 24.0, &title(month(n)), Right, false, fg);
                self.ink(190.0, 72.0, 17.0, &n.year.to_string(), Right, false, soft);
                self.c.rect(140.0, 88.0, 50.0, 3.0, ac);
                self.week(150.0, 25.0, 118.0, 16.0);
            }
            Kind::Rss => match &d.news {
                Remote::Ready(v) if !v.is_empty() => {
                    for i in 0..4.min(v.len()) {
                        let h = &v[(d.news_at + i) % v.len()];
                        let y = 18.0 + i as f32 * 48.0;
                        self.ink(w, y, 13.0, &clip(&h.source, 40), Right, true, ac);
                        self.ink(w, y + 20.0, 15.0, &clip(&h.title, 44), Right, false, fg);
                    }
                }
                s => self.idle(w, Right, "Flux RSS", &s.kind()),
            },
            Kind::Stocks => match &d.quotes {
                Remote::Ready(v) if !v.is_empty() => {
                    for i in 0..4.min(v.len()) {
                        let q = &v[(d.news_at + i) % v.len()];
                        let (y, col) = (18.0 + i as f32 * 46.0, if q.change >= 0.0 { fg } else { ac });
                        self.ink(2.0, y, 15.0, &clip(&q.symbol, 10), Left, true, fg);
                        self.ink(2.0, y + 18.0, 13.0, &format!("{} {}", price(q.price), q.currency), Left, false, soft);
                        self.spark(136.0, y - 8.0, 90.0, 24.0, &q.trend, 1.6, col, lowest(&q.trend));
                        self.ink(w, y + 6.0, 16.0, &change(q.change), Right, false, col);
                    }
                }
                s => self.idle(w, Right, "Bourse", &s.kind()),
            },
            Kind::Usage => match &d.usage {
                Remote::Ready(u) => {
                    for (i, (n, g)) in [("5 heures", u.cinq_heures), ("7 jours", u.sept_jours)].into_iter().enumerate() {
                        let x = 4.0 + i as f32 * 240.0;
                        let (t, v, col) = self.gauge(g);
                        self.ink(x, 42.0, 42.0, &t, Left, false, fg);
                        self.thread(x, 58.0, 218.0, v, false, col);
                        self.ink(x, 82.0, 14.0, n, Left, true, fg);
                        self.ink(x + 218.0, 82.0, 12.0, &rest(g, d.clock).replace("Remise à zéro dans ", "Encore "), Right, false, soft);
                    }
                    let (t, col) = working(u, d.clock, fg, ac);
                    self.c.disc(9.0, 108.0, 4.5, col);
                    self.ink(22.0, 113.0, 15.0, t, Left, false, fg);
                }
                s => self.idle(4.0, Left, "Usage IA", &s.kind()),
            },
            Kind::Sites => match &d.sites {
                Remote::Ready(v) if !v.is_empty() => {
                    for i in 0..4.min(v.len()) {
                        let s = &v[(if v.len() > 4 { d.news_at + i } else { i }) % v.len()];
                        let (y, col) = (20.0 + i as f32 * 44.0, self.health(s.health));
                        self.c.disc(9.0, y - 5.0, 4.5, col);
                        self.ink(22.0, y, 15.0, &clip(&s.name, 26), Left, true, fg);
                        self.ink(w - 4.0, y, 14.0, &clip(&s.note, 14), Right, false, if s.health == Health::Up { soft } else { col });
                        for n in 0..KEPT {
                            let c = past(s, n).map_or(fg.alpha(0.2), |h| self.health(h));
                            self.c.rect(4.0 + n as f32 * (w - 10.0) / (KEPT - 1) as f32, y + 9.0, 2.0, 11.0, c);
                        }
                    }
                }
                s => self.idle(4.0, Left, "Services web", &s.kind()),
            },
            Kind::Buddy => self.tile(k),
        }
    }
}
