use std::f64::consts::{PI, TAU};

use tiny_skia::{ColorU8, Pixmap};

use crate::paint::Color;

const ZONES: &str = include_str!("../../../assets/fuseaux.txt");
const DAY: i64 = 86_400;
const STEP: i64 = 600;

// [LUN-01]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spot {
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
}

// [LUN-02]
fn rows() -> impl Iterator<Item = (&'static str, [&'static str; 5])> {
    let mut zone = "";
    ZONES.lines().filter_map(move |l| {
        if let Some(z) = l.strip_prefix('=') {
            zone = z;
            return None;
        }
        let mut p = l.split('|');
        Some((zone, [p.next()?, p.next()?, p.next()?, p.next()?, p.next()?]))
    })
}

pub fn spot(zone: &str, land: &str) -> Option<Spot> {
    let all: Vec<_> = rows().filter(|(z, _)| *z == zone).map(|(_, r)| r).collect();
    let [_, _, lat, lon, city] = all.iter().find(|r| r[0].eq_ignore_ascii_case(land)).or(all.first())?;
    Some(Spot { city: city.to_string(), latitude: lat.parse().ok()?, longitude: lon.parse().ok()? })
}

// [LUN-03]
pub fn shares(iana: &str, zone: &str) -> bool {
    rows().find(|(_, r)| r[1] == iana).is_none_or(|(z, _)| z == zone)
}

// [LUN-04]
const LONG: [[f64; 6]; 27] = [
    [0., 0., 1., 0., 6288774., -20905355.],
    [2., 0., -1., 0., 1274027., -3699111.],
    [2., 0., 0., 0., 658314., -2955968.],
    [0., 0., 2., 0., 213618., -569925.],
    [0., 1., 0., 0., -185116., 48888.],
    [0., 0., 0., 2., -114332., -3149.],
    [2., 0., -2., 0., 58793., 246158.],
    [2., -1., -1., 0., 57066., -152138.],
    [2., 0., 1., 0., 53322., -170733.],
    [2., -1., 0., 0., 45758., -204586.],
    [0., 1., -1., 0., -40923., -129620.],
    [1., 0., 0., 0., -34720., 108743.],
    [0., 1., 1., 0., -30383., 104755.],
    [2., 0., 0., -2., 15327., 10321.],
    [0., 0., 1., 2., -12528., 0.],
    [0., 0., 1., -2., 10980., 79661.],
    [4., 0., -1., 0., 10675., -34782.],
    [0., 0., 3., 0., 10034., -23210.],
    [4., 0., -2., 0., 8548., -21636.],
    [2., 1., -1., 0., -7888., 24208.],
    [2., 1., 0., 0., -6766., 30824.],
    [1., 0., -1., 0., -5163., -8379.],
    [1., 1., 0., 0., 4987., -16675.],
    [2., -1., 1., 0., 4036., -12831.],
    [2., 0., 2., 0., 3994., -10445.],
    [4., 0., 0., 0., 3861., -11650.],
    [2., 0., -3., 0., 3665., 14403.],
];
const WIDE: [[f64; 5]; 13] = [
    [0., 0., 0., 1., 5128122.],
    [0., 0., 1., 1., 280602.],
    [0., 0., 1., -1., 277693.],
    [2., 0., 0., -1., 173237.],
    [2., 0., -1., 1., 55413.],
    [2., 0., -1., -1., 46271.],
    [2., 0., 0., 1., 32573.],
    [0., 0., 2., 1., 17198.],
    [2., 0., 1., -1., 9266.],
    [0., 0., 2., -1., 8822.],
    [2., -1., 0., -1., 8216.],
    [2., 0., -2., -1., 4324.],
    [2., 0., 1., 1., 4200.],
];

#[derive(Clone, Copy)]
struct Body {
    lon: f64,
    ra: f64,
    dec: f64,
    far: f64,
}

fn century(t: i64) -> f64 {
    (t as f64 + 69.0 - 946_728_000.0) / 86_400.0 / 36_525.0
}

fn equator(lon: f64, lat: f64, far: f64, c: f64) -> Body {
    let e = (23.439_291 - 0.013_004_2 * c).to_radians();
    let (l, b) = (lon.to_radians(), lat.to_radians());
    Body { lon, ra: (l.sin() * e.cos() - b.tan() * e.sin()).atan2(l.cos()), dec: (b.sin() * e.cos() + b.cos() * e.sin() * l.sin()).asin(), far }
}

// [LUN-05]
fn sun(t: i64) -> Body {
    let c = century(t);
    let m = (357.529_11 + 35_999.050_29 * c).to_radians();
    let eq = (1.914_602 - 0.004_817 * c) * m.sin() + (0.019_993 - 0.000_101 * c) * (2.0 * m).sin() + 0.000_289 * (3.0 * m).sin();
    equator(280.466_46 + 36_000.769_83 * c + eq - 0.005_69, 0.0, 149_597_870.0 * (1.000_140 - 0.016_708 * m.cos()), c)
}

// [LUN-06]
fn moon(t: i64) -> Body {
    let c = century(t);
    let l = 218.316_447_7 + 481_267.881_234_21 * c - 0.001_578_6 * c * c;
    let args = [
        297.850_192_1 + 445_267.111_403_4 * c - 0.001_881_9 * c * c,
        357.529_109_2 + 35_999.050_290_9 * c,
        134.963_396_4 + 477_198.867_505_5 * c + 0.008_741_4 * c * c,
        93.272_095_0 + 483_202.017_523_3 * c - 0.003_653_9 * c * c,
    ];
    let angle = |k: &[f64]| k.iter().zip(args).map(|(k, a)| k * a).sum::<f64>().to_radians();
    let (mut lon, mut far) = (0.0, 385_000.56);
    for k in &LONG {
        let a = angle(&k[..4]);
        (lon, far) = (lon + k[4] * 1e-6 * a.sin(), far + k[5] * 1e-3 * a.cos());
    }
    let lat = WIDE.iter().map(|k| k[4] * 1e-6 * angle(&k[..4]).sin()).sum();
    equator(l + lon, lat, far, c)
}

fn hour_angle(t: i64, b: Body, s: &Spot) -> f64 {
    let d = (t as f64 - 946_728_000.0) / 86_400.0;
    let sidereal = (280.460_618_37 + 360.985_647_366_29 * d + s.longitude).to_radians();
    (sidereal - b.ra + PI).rem_euclid(TAU) - PI
}

// [LUN-07]
fn height(t: i64, lunar: bool, s: &Spot) -> f64 {
    let b = if lunar { moon(t) } else { sun(t) };
    let (phi, h) = (s.latitude.to_radians(), hour_angle(t, b, s));
    let up = (phi.sin() * b.dec.sin() + phi.cos() * b.dec.cos() * h.cos()).asin().to_degrees();
    up - if lunar { 0.7275 * (6_378.14 / b.far).asin().to_degrees() - 0.5667 } else { -0.8333 }
}

// [LUN-08]
fn crossings(from: i64, to: i64, lunar: bool, s: &Spot) -> (Option<i64>, Option<i64>) {
    let (mut rise, mut set) = (None, None);
    let (mut t, mut low) = (from, height(from, lunar, s));
    while t < to {
        let next = (t + STEP).min(to);
        let high = height(next, lunar, s);
        if (low < 0.0) != (high < 0.0) {
            let (mut a, mut b) = (t, next);
            while b - a > 1 {
                let m = (a + b) / 2;
                if (height(m, lunar, s) < 0.0) == (low < 0.0) { a = m } else { b = m }
            }
            let slot = if low < 0.0 { &mut rise } else { &mut set };
            *slot = slot.or(Some(b).filter(|b| *b < to));
        }
        (t, low) = (next, high);
    }
    (rise, set)
}

fn elongation(t: i64) -> f64 {
    (moon(t).lon - sun(t).lon).rem_euclid(360.0)
}

// [LUN-09]
fn name(from: i64, to: i64, now: i64) -> &'static str {
    let (a, b) = (elongation(from), elongation(to));
    let passes = |q: f64| (q - a).rem_euclid(360.0) < (b - a).rem_euclid(360.0);
    for (q, n) in [(0.0, "Nouvelle lune"), (90.0, "Premier quartier"), (180.0, "Pleine lune"), (270.0, "Dernier quartier")] {
        if passes(q) {
            return n;
        }
    }
    ["Premier croissant", "Gibbeuse croissante", "Gibbeuse décroissante", "Dernier croissant"][(elongation(now) / 90.0) as usize % 4]
}

// [LUN-10]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Face {
    pub lit: f32,
    pub glow: f32,
    pub north: f32,
}

fn face(t: i64, s: &Spot) -> Face {
    let (m, o) = (moon(t), sun(t));
    let d = o.ra - m.ra;
    let apart = (o.dec.sin() * m.dec.sin() + o.dec.cos() * m.dec.cos() * d.cos()).clamp(-1.0, 1.0).acos();
    let turn = (o.far * apart.sin()).atan2(m.far - o.far * apart.cos());
    let limb = (o.dec.cos() * d.sin()).atan2(o.dec.sin() * m.dec.cos() - o.dec.cos() * m.dec.sin() * d.cos());
    let phi = s.latitude.to_radians();
    let edge = (-phi.tan() * m.dec.tan()).clamp(-1.0, 1.0).acos();
    let h = hour_angle(t, m, s).clamp(-edge, edge);
    let tilt = h.sin().atan2(phi.tan() * m.dec.cos() - m.dec.sin() * h.cos());
    Face { lit: ((1.0 + turn.cos()) / 2.0) as f32, glow: (limb - tilt) as f32, north: -tilt as f32 }
}

// [LUN-11]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Heaven {
    pub city: String,
    pub name: &'static str,
    pub face: Face,
    pub sun: [Option<u32>; 2],
    pub moon: [Option<u32>; 2],
    pub day: Option<f32>,
    pub sun_up: bool,
    pub moon_up: bool,
}

// [LUN-12]
pub fn heaven(now: i64, s: &Spot, offset: impl Fn(i64) -> i64) -> Heaven {
    let midnight = |t: i64| {
        let local = t + offset(t);
        let guess = t - local.rem_euclid(DAY);
        guess + offset(t) - offset(guess)
    };
    let from = midnight(now);
    let to = midnight(from + DAY + DAY / 8);
    let (o, m) = (crossings(from, to, false, s), crossings(from, to, true, s));
    let clock = |t: Option<i64>| t.map(|t| ((t + offset(t) + 30).rem_euclid(DAY) / 60) as u32);
    Heaven {
        city: s.city.clone(),
        name: name(from, to, now),
        face: face(now, s),
        sun: [clock(o.0), clock(o.1)],
        moon: [clock(m.0), clock(m.1)],
        day: o.0.zip(o.1).filter(|(a, b)| (*a..*b).contains(&now)).map(|(a, b)| (now - a) as f32 / (b - a) as f32),
        sun_up: height(now, false, s) >= 0.0,
        moon_up: height(now, true, s) >= 0.0,
    }
}

pub fn hour(t: Option<u32>) -> String {
    t.map_or("—".into(), |t| format!("{:02}:{:02}", t / 60, t % 60))
}

const SEAS: [(f32, f32, f32, f32); 11] = [
    (-0.30, -0.48, 0.30, 0.9),
    (0.27, -0.42, 0.20, 0.9),
    (0.44, -0.12, 0.22, 1.0),
    (0.66, -0.28, 0.11, 0.9),
    (0.70, 0.10, 0.15, 0.8),
    (0.50, 0.28, 0.12, 0.7),
    (-0.58, 0.02, 0.30, 0.8),
    (-0.24, 0.42, 0.18, 0.7),
    (-0.56, 0.44, 0.10, 0.9),
    (-0.14, -0.10, 0.15, 0.5),
    (0.02, -0.84, 0.14, 0.4),
];

// [LUN-13]
pub fn portrait(size: u32, f: Face, fg: Color) -> Option<Pixmap> {
    let mut out = Pixmap::new(size, size)?;
    let r = size as f32 / 2.0;
    let turn = (2.0 * f.lit - 1.0).clamp(-1.0, 1.0);
    let side = (1.0 - turn * turn).sqrt();
    let light = (-f.glow.sin() * side, -f.glow.cos() * side, turn);
    let (sin, cos) = f.north.sin_cos();
    let dark = fg.luminance() < 0.5;
    for (i, p) in out.pixels_mut().iter_mut().enumerate() {
        let (x, y) = ((i as u32 % size) as f32 + 0.5 - r, (i as u32 / size) as f32 + 0.5 - r);
        let far = (x * x + y * y).sqrt();
        let cover = (r - far).clamp(0.0, 1.0);
        if cover <= 0.0 {
            continue;
        }
        let (x, y) = (x / r, y / r);
        let z = (1.0 - x * x - y * y).max(0.0).sqrt();
        let (u, v) = (x * cos - y * sin, x * sin + y * cos);
        let sea = SEAS.iter().map(|(a, b, w, k)| k * (-((u - a).powi(2) + (v - b).powi(2)) / (w * w)).exp()).sum::<f32>().min(1.0);
        let lit = ((x * light.0 + y * light.1 + z * light.2) / 0.16 + 0.35).clamp(0.0, 1.0);
        let white = (246.0 - 92.0 * sea) * (0.86 + 0.14 * z);
        let (shade, veil) = if dark { (30.0, 0.72) } else { (150.0 - 50.0 * sea, 0.24 - 0.08 * z) };
        let tone = (shade + (white - shade) * lit).clamp(0.0, 255.0);
        let a = (veil + (1.0 - veil) * lit) * cover;
        *p = ColorU8::from_rgba(tone as u8, tone as u8, (tone * 1.01).min(255.0) as u8, (a * 255.0) as u8).premultiply();
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARIS: &str = "Romance Standard Time";

    #[test]
    fn levers_et_couchers_dans_le_monde() {
        let rows = [
            ("Romance Standard Time", "FR", 1798758000, 86400, [31449, 61454, 9867, 45341], 33.4),
            ("Romance Standard Time", "FR", 1806188400, 82800, [23848, 69303, 6450, 33081], 65.4),
            ("Romance Standard Time", "FR", 1813528800, 86400, [20817, 79075, 85884, 27718], 94.9),
            ("Romance Standard Time", "FR", 1820440800, 86400, [26295, 73018, 62878, 726], 65.9),
            ("Romance Standard Time", "FR", 1859410800, 86400, [30346, 60917, 64885, 35750], 97.9),
            ("Central European Standard Time", "PL", 1798758000, 86400, [27923, 56017, 5714, 40176], 33.4),
            ("Central European Standard Time", "PL", 1806188400, 82800, [19250, 64950, 3172, 27050], 65.4),
            ("Central European Standard Time", "PL", 1813528800, 86400, [15258, 75672, 82210, 21967], 94.9),
            ("Central European Standard Time", "PL", 1820440800, 86400, [21594, 68752, 59551, 84862], 65.9),
            ("Central European Standard Time", "PL", 1859410800, 86400, [26765, 55532, 59044, 32282], 97.9),
            ("China Standard Time", "CN", 1798732800, 86400, [27349, 61176, 5282, 43990], 36.2),
            ("China Standard Time", "CN", 1806163200, 86400, [21959, 66830, 498, 32650], 67.7),
            ("China Standard Time", "CN", 1813507200, 86400, [17155, 71171, 77749, 22845], 95.9),
            ("China Standard Time", "CN", 1820419200, 86400, [20946, 66839, 53794, 86304], 63.6),
            ("China Standard Time", "CN", 1859385600, 86400, [26322, 60571, 63791, 30261], 98.7),
            ("AUS Eastern Standard Time", "AU", 1798722000, 86400, [20835, 72558, 2894, 51802], 37.4),
            ("AUS Eastern Standard Time", "AU", 1806152400, 86400, [25429, 68183, 80891, 46161], 68.8),
            ("AUS Eastern Standard Time", "AU", 1813500000, 86400, [25193, 60821, 67468, 31045], 96.2),
            ("AUS Eastern Standard Time", "AU", 1820412000, 86400, [21820, 63730, 41257, 6351], 62.8),
            ("AUS Eastern Standard Time", "AU", 1859374800, 86400, [20221, 71589, 76118, 22037], 99.0),
            ("SA Pacific Standard Time", "EC", 1798779600, 86400, [22525, 66617, 4272, 49096], 31.1),
            ("SA Pacific Standard Time", "EC", 1806210000, 86400, [22894, 66428, 85545, 41293], 62.7),
            ("SA Pacific Standard Time", "EC", 1813554000, 86400, [22874, 66061, 74492, 30282], 93.6),
            ("SA Pacific Standard Time", "EC", 1820466000, 86400, [22453, 65947, 49332, 5088], 68.5),
            ("SA Pacific Standard Time", "EC", 1859432400, 86400, [21729, 65800, 71849, 26401], 97.1),
            ("Pacific Standard Time", "US", 1798790400, 86400, [25111, 60881, 5868, 44501], 29.9),
            ("Pacific Standard Time", "US", 1806217200, 86400, [24348, 69041, 3763, 38226], 61.9),
            ("Pacific Standard Time", "US", 1813561200, 86400, [20521, 72453, 80414, 28521], 93.2),
            ("Pacific Standard Time", "US", 1820473200, 86400, [23522, 68876, 56619, 2252], 69.2),
            ("Pacific Standard Time", "US", 1859443200, 86400, [24155, 60204, 66049, 29911], 96.6),
            ("W. Europe Standard Time", "NO", 1798758000, 86400, [33514, 55350, 10048, 40725], 33.4),
            ("W. Europe Standard Time", "NO", 1806188400, 82800, [21330, 67812, 11074, 24228], 65.4),
            ("W. Europe Standard Time", "NO", 1813528800, 86400, [14022, 81829, 595, 20988], 94.9),
            ("W. Europe Standard Time", "NO", 1820440800, 86400, [23408, 71831, 66629, 82944], 65.9),
            ("W. Europe Standard Time", "NO", 1859410800, 86400, [32160, 55054, 57630, 38855], 97.9),
        ];
        for (zone, land, from, long, want, lit) in rows {
            let s = spot(zone, land).unwrap();
            let (o, m) = (crossings(from, from + long, false, &s), crossings(from, from + long, true, &s));
            for (got, want) in [o.0, o.1, m.0, m.1].into_iter().zip(want) {
                let got = got.map_or(-1, |t| t - from);
                assert!((got - want).abs() < 75, "{} {from} : {got} au lieu de {want}", s.city);
            }
            let noon = (face(from + 43_200, &s).lit * 100.0 - lit as f32).abs();
            assert!(noon < 2.0, "{} {from} : {noon}", s.city);
        }
    }

    #[test]
    fn villes_selon_le_fuseau() {
        let city = |z, l| spot(z, l).map(|s| s.city).unwrap_or_default();
        assert_eq!([city(PARIS, "FR"), city(PARIS, "BE"), city(PARIS, "XX")], ["Paris", "Bruxelles", "Paris"]);
        assert_eq!([city("Central European Standard Time", "pl"), city("China Standard Time", "FR"), city("UTC", "FR")], ["Varsovie", "Pékin", ""]);
        assert!(shares("Europe/Paris", PARIS) && !shares("Asia/Tokyo", PARIS) && shares("", PARIS));
        for (z, r) in rows() {
            let s = spot(z, r[0]).unwrap();
            assert!(s.latitude.abs() < 80.0 && s.longitude.abs() <= 180.0 && !s.city.is_empty(), "{z} {r:?}");
        }
    }

    #[test]
    fn journee_et_noms() {
        let s = spot(PARIS, "FR").unwrap();
        let h = heaven(1_798_801_200, &s, |_| 3600);
        assert_eq!((hour(h.sun[0]), hour(h.sun[1]), h.name), ("08:44".into(), "17:04".into(), "Dernier croissant"));
        assert!(h.sun_up && h.day.is_some_and(|d| (0.3..0.5).contains(&d)));
        let named = |d: i64| heaven(1_798_801_200 + d * DAY, &s, |_| 3600).name;
        assert_eq!(
            [6, 7, 14, 17, 21, 24, 28].map(named),
            ["Nouvelle lune", "Premier croissant", "Premier quartier", "Gibbeuse croissante", "Pleine lune", "Gibbeuse décroissante", "Dernier quartier",]
        );
        let change = |t| if t < 1_806_195_600 { 3600 } else { 7200 };
        let spring = heaven(1_806_228_000, &s, change);
        assert_eq!((hour(spring.sun[0]), hour(spring.sun[1])), ("07:37".into(), "20:15".into()));
        let pole = Spot { city: "Nord".into(), latitude: 78.2, longitude: 15.6 };
        let night = heaven(1_798_801_200, &pole, |_| 3600);
        assert_eq!((night.sun, night.sun_up, hour(None)), ([None, None], false, "—".into()));
    }

    #[test]
    fn lune_orientee_selon_l_hemisphere() {
        let bright = |lat: f64, t: i64| {
            let p = portrait(61, face(t, &Spot { city: String::new(), latitude: lat, longitude: 0.0 }), Color::WHITE).unwrap();
            let sum =
                |f: fn(usize, usize) -> bool| -> u32 { p.pixels().iter().enumerate().filter(|(i, _)| f(i % 61, i / 61)).map(|(_, c)| c.red() as u32).sum() };
            (sum(|x, _| x > 30) > sum(|x, _| x < 30), sum(|_, y| y > 30) as f32 / sum(|_, y| y < 30).max(1) as f32)
        };
        let evening = 1_800_039_600;
        assert!(bright(48.0, evening).0 && !bright(-34.0, evening).0);
        assert!(bright(0.0, evening + 4 * 3600).1 > 1.5);
    }
}
