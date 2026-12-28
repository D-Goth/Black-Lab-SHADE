use crate::config::{Kind, Style};

// [LAY-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub w: f32,
    pub h: f32,
}

// [LAY-02]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub style: Style,
    pub w: f32,
    pub h: f32,
}

// [LAY-03]
pub fn arrange(area: Area, items: &[Item]) -> Vec<(f32, f32)> {
    let mut out = vec![(0.0, 0.0); items.len()];
    let tiles: Vec<usize> = (0..items.len()).filter(|i| items[*i].style == Style::Monolith).collect();
    let discs: Vec<usize> = (0..items.len()).filter(|i| items[*i].style == Style::Orbit).collect();
    monolith(area, items, &tiles, &mut out);
    orbit(area, items, &discs, &mut out);
    out
}

// [LAY-04]
fn monolith(area: Area, items: &[Item], ids: &[usize], out: &mut [(f32, f32)]) {
    let side = |k: Kind| matches!(k, Kind::Mic | Kind::Volume);
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut used = f32::MAX;
    for &i in ids.iter().filter(|i| !side(items[**i].kind)) {
        if used + items[i].w > area.w + 1.0 {
            rows.push(Vec::new());
            used = 0.0;
        }
        if let Some(r) = rows.last_mut() {
            r.push(i);
        }
        used += items[i].w;
    }
    let mut y = area.h;
    for r in &rows {
        let w: f32 = r.iter().map(|i| items[*i].w).sum();
        y -= r.iter().map(|i| items[*i].h).fold(0.0, f32::max);
        let mut x = (area.w - w) / 2.0;
        for i in r {
            out[*i] = (x, y);
            x += items[*i].w;
        }
    }
    for &i in ids.iter().filter(|i| side(items[**i].kind)) {
        let it = items[i];
        out[i] = (if it.kind == Kind::Mic { 0.0 } else { area.w - it.w }, y - it.h);
    }
}

// [LAY-05]
fn orbit(area: Area, items: &[Item], ids: &[usize], out: &mut [(f32, f32)]) {
    let gap = 6.0;
    let (mut right, mut down, mut left) = (area.w, None, gap);
    for &i in ids {
        let it = items[i];
        match it.kind {
            Kind::Clock => out[i] = (gap, gap),
            Kind::System => {
                left = gap + it.w + gap;
                out[i] = (gap, 2.0 * gap + it.w);
            }
            Kind::Disk => out[i] = ((area.w - it.w) / 2.0, area.h - it.h - gap),
            Kind::Date | Kind::Weather | Kind::Mic | Kind::Volume => {
                right -= it.w + gap;
                out[i] = (right, gap);
            }
            _ => {
                let (x, y) = down.map(|(x, y): (f32, f32)| (x.min(area.w - it.w - gap), y)).unwrap_or((area.w - it.w - gap, 2.0 * gap + it.h));
                let (x, y) = if y + it.h > area.h { (x - it.w - gap, 2.0 * gap + it.h) } else { (x, y) };
                out[i] = (x.max(left), y);
                down = Some((x, y + it.h + gap));
            }
        }
    }
}

// [LAY-06]
pub fn snap(v: f32, size: f32, limit: f32, others: &[(f32, f32)]) -> f32 {
    let mut best = (12.0, v);
    let mut test = |t: f32| {
        let d = (t - v).abs();
        if d < best.0 {
            best = (d, t);
        }
    };
    test(0.0);
    test(limit - size);
    for (a, b) in others {
        for t in [*a, *b, a - size, b - size] {
            test(t);
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::size;

    #[test]
    fn rien_ne_se_chevauche() {
        for style in [Style::Monolith, Style::Orbit] {
            for w in [1920.0, 2560.0] {
                let area = Area { w, h: 1040.0 };
                let items: Vec<Item> = Kind::ALL
                    .iter()
                    .map(|k| {
                        let (w, h) = size(*k, style, 5);
                        Item { kind: *k, style, w, h }
                    })
                    .collect();
                let p = arrange(area, &items);
                for i in 0..items.len() {
                    let (a, x) = (items[i], p[i]);
                    assert!(x.0 >= -1.0 && x.1 >= -1.0 && x.0 + a.w <= w + 1.0 && x.1 + a.h <= 1041.0, "{style:?} {:?} {x:?}", a.kind);
                    for j in 0..i {
                        let (b, y) = (items[j], p[j]);
                        let hit = x.0 + 0.5 < y.0 + b.w && y.0 + 0.5 < x.0 + a.w && x.1 + 0.5 < y.1 + b.h && y.1 + 0.5 < x.1 + a.h;
                        assert!(!hit, "{style:?} {:?} {:?}", a.kind, b.kind);
                    }
                }
            }
        }
    }

    #[test]
    fn aimant() {
        assert_eq!(snap(7.0, 100.0, 1000.0, &[]), 0.0);
        assert_eq!(snap(205.0, 100.0, 1000.0, &[(0.0, 200.0)]), 200.0);
        assert_eq!(snap(400.0, 100.0, 1000.0, &[(0.0, 200.0)]), 400.0);
    }
}
