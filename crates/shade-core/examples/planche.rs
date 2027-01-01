use std::error::Error;

use shade_core::assist::{Gauge, Gesture, Session, State, Usage};
use shade_core::buddy::{self, Pose, Sprites};
use shade_core::config::{Config, Kind, Style};
use shade_core::feeds::{Forecast, Headline, Quote, Sky};
use shade_core::glass::Backdrop;
use shade_core::layout::{Area, Item, arrange};
use shade_core::modules::{Drive, Look, Moment, Remote, Snapshot, Track, base, count, draw, ink, size};
use shade_core::paint::{Canvas, Color, Font};
use shade_core::spectrum::Levels;
use shade_core::watch::{Health, Site};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

fn sample() -> Snapshot {
    let drive = |n: &str, used, free: &str| Drive { name: n.into(), used, free: free.into() };
    let news = |s: &str, t: &str| Headline { source: s.into(), title: t.into(), link: None };
    let quote = |s: &str, price, change, trend: &[f32]| Quote { symbol: s.into(), price, change, currency: "EUR".into(), trend: trend.to_vec() };
    Snapshot {
        now: Moment { year: 2027, month: 1, day: 15, weekday: 5, hour: 10, minute: 42, second: 18 },
        phase: 3.3,
        cpu: 12.0,
        cpu_name: "8 cœurs".into(),
        ram: 46.0,
        ram_text: "14,7 / 32 Go".into(),
        gpu: Some(9.0),
        gpu_name: "Carte vidéo".into(),
        drives: vec![
            drive("C:", 68.0, "150 Go"),
            drive("D:", 52.0, "2 To"),
            drive("E:", 85.0, "575 Go"),
            drive("F:", 3.0, "4 To"),
            drive("G:", 28.0, "324 Go"),
        ],
        net_in: 1_240_000.0,
        net_out: 86_000.0,
        net_hist: (0..32).map(|i| (30.0 + 22.0 * (i as f32 / 2.3).sin(), 30.0 + 14.0 * (i as f32 * 1.7).sin())).collect(),
        host: "MON-PC".into(),
        ip_local: "192.168.1.10".into(),
        ip_public: Remote::Ready("203.0.113.7".into()),
        uptime: "9 j 23 h".into(),
        track: Some(Track { title: "Titre en cours".into(), artist: "Artiste".into(), progress: 0.4, playing: true, video: false }),
        volume: 0.64,
        weather: Remote::Ready(Forecast {
            now: 10.0,
            sky: Sky::Cloud,
            days: vec![
                ("Sam.".into(), 13.0, 3.0, Sky::Partly),
                ("Dim.".into(), 12.0, 6.0, Sky::Rain),
                ("Lun.".into(), 9.0, 5.0, Sky::Clear),
                ("Mar.".into(), 11.0, 6.0, Sky::Storm),
            ],
        }),
        heaven: shade_core::moon::spot("Romance Standard Time", "FR")
            .map_or(Remote::Unset, |s| Remote::Ready(shade_core::moon::heaven(1_800_048_600 - 4 * 3600, &s, |_| 3600))),
        news: Remote::Ready(vec![
            news("Black-Lab", "Un tableau de bord léger pour Raspberry Pi"),
            news("Exemple Linux", "Le noyau améliore la gestion de l’énergie des portables"),
            news("Exemple Sécurité", "Une mise à jour corrige trois failles"),
            news("Exemple Rust", "La nouvelle version stable est disponible"),
        ]),
        quotes: Remote::Ready(vec![
            quote("^FCHI", 8123.4, 0.8, &[1.0, 2.0, 1.5, 3.0, 2.8, 4.0]),
            quote("BTC-EUR", 90412.0, -1.6, &[4.0, 3.6, 3.8, 2.0, 2.4, 1.0]),
            quote("AIR.PA", 201.3, 1.2, &[1.0, 1.4, 1.2, 2.0, 2.4, 2.2]),
            quote("EUR/USD", 1.0611, -0.2, &[2.0, 2.2, 1.9, 1.7, 1.8, 1.6]),
            quote("GC=F", 2410.0, 0.4, &[1.0, 1.2, 1.1, 1.5, 1.6, 1.8]),
            quote("EUR/PLN", 4.2518, 0.1, &[2.0, 1.9, 2.1, 2.0, 2.2, 2.1]),
        ]),
        clock: 1_800_000_000,
        usage: Remote::Ready(Usage {
            cinq_heures: Some(Gauge { pct: 38.0, fin: 1_800_007_800 }),
            sept_jours: Some(Gauge { pct: 81.0, fin: 1_800_266_400 }),
            releve: 1_799_999_760,
            courbe: [4.0, 9.0, 22.0, 41.0, 63.0, 2.0, 11.0, 24.0, 38.0].iter().enumerate().map(|(i, p)| (1_799_990_000 + i as u64 * 900, *p)).collect(),
            sessions: [(
                "a".to_string(),
                Session { nom: "projet".into(), etat: State::Travaille, vu: 1_799_999_990, geste: Some(Gesture::Ecrire), apres: false },
            )]
            .into(),
        }),
        tickers: 6,
        sites: Remote::Ready(
            [
                ("Black-Lab", Health::Up, "42 ms"),
                ("Boîte à outils", Health::Up, "61 ms"),
                ("Base du NAS", Health::Down, "Hors ligne"),
                ("API", Health::Warn, "404"),
            ]
            .map(|(n, h, t)| {
                let mut s = Site { name: n.into(), ..Default::default() };
                (0..26).for_each(|i| s.push(if i == 11 { Health::Warn } else { Health::Up }, String::new()));
                s.push(h, t.into());
                s
            })
            .into(),
        ),
        media: Levels([0.92, 0.7, 0.55, 0.6, 0.4, 0.25, 0.1]),
        mic: Levels([0.5, 0.8, 0.35, 0.3, 0.2, 0.15, 0.0]),
        ..Default::default()
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(wall), Some(out)) = (args.next(), args.next()) else {
        return Err("usage : planche <fond.png> <sortie.png> [monolith|orbit|filament|capsule|pellicule] [variante] [police] [pose] [nu|fond]".into());
    };
    let style = args.next().and_then(|n| Style::ALL.into_iter().find(|s| s.label().eq_ignore_ascii_case(&n))).unwrap_or(Style::Monolith);
    let variant: usize = args.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut font = match args.next().as_deref() {
        Some("sans") => Font::sans()?,
        Some("source") => Font::source()?,
        _ => Font::doto()?,
    };
    let (cfg, snap) = (Config::default(), sample());
    let mut page = Pixmap::load_png(&wall)?;
    let k = Backdrop::factor_for(cfg.verre.flou);
    let mut small = Pixmap::new(page.width() / k, page.height() / k).ok_or("fond vide")?;
    let q = PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
    small.draw_pixmap(0, 0, page.as_ref(), &q, Transform::from_scale(1.0 / k as f32, 1.0 / k as f32), None);
    let back = Backdrop::new(small, k, cfg.verre.flou);
    let pose = args.next().and_then(|n| n.parse::<usize>().ok()).and_then(|n| Pose::ALL.get(n).copied());
    let bare = match args.next().as_deref() {
        Some("nu") => true,
        Some("fond") => false,
        _ => style == Style::Filament,
    };
    let mut look = Look { accent: Color::hex(&cfg.verre.accent).ok_or("accent")?, ..Look::new(include_bytes!("../../../assets/img/fiole.png")) };
    let scale = if style == Style::Orbit { page.height() as f32 / 1200.0 } else { page.width() as f32 / 1920.0 };
    let items: Vec<Item> = Kind::ALL
        .iter()
        .map(|k| {
            let (w, h) = size(*k, style, count(*k, &snap));
            Item { kind: *k, style, w: w * scale, h: h * scale }
        })
        .collect();
    let spots = arrange(Area { w: page.width() as f32, h: page.height() as f32 }, &items);
    for (it, (x, y)) in items.iter().zip(spots) {
        let mut p = Pixmap::new(it.w.ceil() as u32, it.h.ceil() as u32).ok_or("taille")?;
        let v = variant.min(it.kind.variants().len().max(1) - 1);
        base(&mut p, Some(&back), (x, y), it.kind, style, count(it.kind, &snap), bare, &cfg.verre, scale);
        (look.bare, look.fg) = (bare, ink(bare, Some(&back), (x, y, it.w, it.h), &cfg.verre));
        if it.kind == Kind::Buddy {
            Sprites::fresh(&mut look.buddy, pose.unwrap_or(buddy::mood(&snap).0), (buddy::tall(style, v) * scale).round() as u32);
        }
        draw(&mut Canvas { pix: &mut p, font: &mut font, t: Transform::from_scale(scale, scale) }, it.kind, style, v, &snap, &look);
        page.draw_pixmap(x.round() as i32, y.round() as i32, p.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    page.save_png(out)?;
    Ok(())
}
