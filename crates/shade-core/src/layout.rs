use crate::config::{Kind, Style};
use crate::modules::size;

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
    let of = |s: Style| (0..items.len()).filter(|i| items[*i].style == s).collect::<Vec<usize>>();
    monolith(area, items, &of(Style::Monolith), &mut out);
    orbit(area, items, &of(Style::Orbit), &mut out);
    monolith(area, items, &of(Style::Pellicule), &mut out);
    let left = |i: &usize| matches!(items[*i].kind, Kind::Clock | Kind::System | Kind::Disk | Kind::Usage | Kind::Sites);
    let (a, b): (Vec<usize>, Vec<usize>) = of(Style::Filament).into_iter().partition(left);
    let icons = 102.0 * a.first().map_or(1.0, |i| (items[*i].w / size(items[*i].kind, Style::Filament, 1).0).max(1.0));
    columns(area, items, &a, (icons, 10.0, 4.0), false, &mut out);
    columns(area, items, &b, (26.0, 10.0, 4.0), true, &mut out);
    capsule(area, items, &of(Style::Capsule), &mut out);
    out
}

// [LAY-04]
fn monolith(area: Area, items: &[Item], ids: &[usize], out: &mut [(f32, f32)]) {
    let film = ids.first().is_some_and(|i| items[*i].style == Style::Pellicule);
    let side = |k: Kind| !film && matches!(k, Kind::Mic | Kind::Volume);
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
    let disc = ids.iter().map(|i| items[*i].w.min(items[*i].h)).fold(f32::MAX, f32::min);
    let disks = ids.iter().map(|i| items[*i]).find(|t| t.kind == Kind::Disk);
    let floor = |x: f32| disks.filter(|t| x < (area.w + t.w) / 2.0 + gap).map_or(area.h, |t| area.h - t.h - 2.0 * gap);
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
                let (x, y) = down.map(|(x, y): (f32, f32)| (x.min(area.w - it.w - gap), y)).unwrap_or((area.w - it.w - gap, 2.0 * gap + disc));
                let (x, y) = if y + it.h > floor(x) { (x - it.w - gap, 2.0 * gap + disc) } else { (x, y) };
                out[i] = (x.max(left), y);
                down = Some((x, y + it.h + gap));
            }
        }
    }
}

// [LAY-07]
fn columns(area: Area, items: &[Item], ids: &[usize], (margin, top, gap): (f32, f32, f32), right: bool, out: &mut [(f32, f32)]) {
    let (mut edge, mut y, mut wide) = (margin, top, 0.0f32);
    for &i in ids {
        let it = items[i];
        if y > top && y + it.h > area.h - 8.0 {
            (edge, y, wide) = (edge + wide + gap, top, 0.0);
        }
        out[i] = (if right { area.w - edge - it.w } else { edge }.clamp(0.0, (area.w - it.w).max(0.0)), y);
        (y, wide) = (y + it.h + gap, wide.max(it.w));
    }
}

// [LAY-08]
fn capsule(area: Area, items: &[Item], ids: &[usize], out: &mut [(f32, f32)]) {
    let gap = 10.0;
    let (head, rest): (Vec<usize>, Vec<usize>) = ids.iter().partition(|i| matches!(items[**i].kind, Kind::Clock | Kind::System | Kind::Media | Kind::Weather));
    let mut rows: Vec<(f32, Vec<usize>)> = Vec::new();
    for i in head {
        match rows.last_mut() {
            Some((w, r)) if *w + gap + items[i].w <= area.w - 2.0 * gap => {
                *w += gap + items[i].w;
                r.push(i);
            }
            _ => rows.push((items[i].w, vec![i])),
        }
    }
    let mut y = gap;
    for (w, r) in rows {
        let mut x = ((area.w - w) / 2.0).max(0.0);
        for i in &r {
            out[*i] = (x, y);
            x += items[*i].w + gap;
        }
        y += r.iter().map(|i| items[*i].h).fold(0.0, f32::max) + gap;
    }
    columns(area, items, &rest, (gap, y + gap, gap), true, out);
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

    #[test]
    fn rien_ne_se_chevauche() {
        for style in Style::ALL {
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
