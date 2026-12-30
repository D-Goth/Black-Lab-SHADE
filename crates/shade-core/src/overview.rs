use crate::ui::Box2;

// [ENS-01]
fn rows(v: &[(f32, f32)], n: usize) -> Vec<std::ops::Range<usize>> {
    let wide: Vec<f32> = v.iter().map(|(w, h)| w / h.max(1.0)).collect();
    let goal = wide.iter().sum::<f32>() / n as f32;
    let (mut out, mut from, mut sum) = (Vec::new(), 0, 0.0);
    for (i, w) in wide.iter().enumerate() {
        let left = n - out.len();
        if i > from && left > 1 && (sum + w / 2.0 > goal || v.len() - i < left) {
            out.push(from..i);
            (from, sum) = (i, 0.0);
        }
        sum += w;
    }
    out.push(from..v.len());
    out
}

// [ENS-02]
pub fn layout(v: &[(f32, f32)], room: Box2, gap: f32, head: f32) -> Vec<Box2> {
    if v.is_empty() {
        return Vec::new();
    }
    let v: Vec<(f32, f32)> = v.iter().map(|(w, h)| (w.max(1.0), h.max(1.0))).map(|(w, h)| (w.clamp(h * 0.45, h * 3.2), h)).collect();
    let mut best: (f32, Vec<Box2>) = (0.0, Vec::new());
    for n in 1..=v.len().min(8) {
        let all = rows(&v, n);
        let lines = all.len() as f32;
        let most = (room.h - gap * (lines - 1.0)) / lines - head;
        if most <= 1.0 {
            continue;
        }
        let tall: Vec<f32> = all
            .iter()
            .map(|r| {
                let part: f32 = v[r.clone()].iter().map(|(w, h)| w / h).sum();
                let real = v[r.clone()].iter().map(|x| x.1).fold(0.0, f32::max);
                most.min((room.w - gap * (r.len() as f32 - 1.0)) / part).min(real)
            })
            .collect();
        let full = tall.iter().sum::<f32>() + lines * head + gap * (lines - 1.0);
        let mut y = room.y + (room.h - full) / 2.0;
        let mut out = Vec::with_capacity(v.len());
        for (r, h) in all.iter().zip(&tall) {
            let wide: f32 = v[r.clone()].iter().map(|x| x.0 / x.1 * h).sum::<f32>() + gap * (r.len() as f32 - 1.0);
            let mut x = room.x + (room.w - wide) / 2.0;
            for (a, b) in &v[r.clone()] {
                out.push(Box2::new(x, y, a / b * h, h + head));
                x += a / b * h + gap;
            }
            y += h + head + gap;
        }
        let area: f32 = out.iter().map(|b| b.w * (b.h - head)).sum();
        if area > best.0 * 1.01 {
            best = (area, out);
        }
    }
    best.1
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Way {
    Left,
    Right,
    Up,
    Down,
}

// [ENS-03]
pub fn toward(v: &[Box2], from: usize, way: Way) -> usize {
    let mid = |b: &Box2| (b.x + b.w / 2.0, b.y + b.h / 2.0);
    let Some(a) = v.get(from).map(mid) else { return 0 };
    let far = |b: &Box2| {
        let c = mid(b);
        let (dx, dy) = (c.0 - a.0, c.1 - a.1);
        let (ahead, side) = match way {
            Way::Left => (-dx, dy),
            Way::Right => (dx, dy),
            Way::Up => (-dy, dx),
            Way::Down => (dy, dx),
        };
        (ahead > 1.0).then_some(ahead + side.abs() * 2.5)
    };
    let next = v.iter().enumerate().filter_map(|(i, b)| far(b).map(|d| (d, i))).min_by(|a, b| a.0.total_cmp(&b.0));
    next.map_or(from, |n| n.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Box2 = Box2::new(100.0, 50.0, 1800.0, 900.0);

    fn check(v: &[(f32, f32)]) -> Vec<Box2> {
        let r = layout(v, ROOM, 24.0, 40.0);
        assert_eq!(r.len(), v.len());
        for (i, a) in r.iter().enumerate() {
            assert!(a.x >= ROOM.x - 0.5 && a.y >= ROOM.y - 0.5 && a.x + a.w <= ROOM.x + ROOM.w + 0.5 && a.y + a.h <= ROOM.y + ROOM.h + 0.5, "{a:?}");
            assert!(a.w > 20.0 && a.h > 60.0);
            for b in &r[i + 1..] {
                assert!(a.x + a.w <= b.x + 0.5 || b.x + b.w <= a.x + 0.5 || a.y + a.h <= b.y + 0.5 || b.y + b.h <= a.y + 0.5, "{a:?} {b:?}");
            }
        }
        r
    }

    #[test]
    fn placement_sans_chevauchement() {
        assert!(layout(&[], ROOM, 24.0, 40.0).is_empty());
        for n in 1..40 {
            check(&vec![(1600.0, 900.0); n]);
            check(&(0..n).map(|i| (300.0 + (i * 397 % 1700) as f32, 200.0 + (i * 211 % 1100) as f32)).collect::<Vec<_>>());
        }
        check(&[(0.0, 0.0), (5000.0, 10.0), (10.0, 5000.0)]);
    }

    #[test]
    fn petites_fenetres_non_agrandies() {
        let r = check(&[(400.0, 300.0)]);
        assert_eq!((r[0].w, r[0].h), (400.0, 340.0));
        assert_eq!(r[0].x + 200.0, ROOM.x + 900.0);
    }

    #[test]
    fn deplacement_aux_fleches() {
        let v = check(&[(1600.0, 900.0); 6]);
        let i = toward(&v, 0, Way::Right);
        assert!(v[i].x > v[0].x && v[i].y == v[0].y);
        let d = toward(&v, 0, Way::Down);
        assert!(v[d].y > v[0].y);
        assert_eq!((toward(&v, 0, Way::Left), toward(&v, 0, Way::Up), toward(&[], 3, Way::Up)), (0, 0, 0));
        assert_eq!(toward(&v, d, Way::Up), 0);
    }
}
