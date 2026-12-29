use std::error::Error;

use shade_core::buddy::{Pose, RATE, Sprites, sway};
use shade_core::paint::{Canvas, Font};
use tiny_skia::{Pixmap, Transform};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(out), size) = (args.next(), args.next().and_then(|v| v.parse().ok()).unwrap_or(150u32)) else {
        return Err("usage : compagnon <dossier> [taille]".into());
    };
    std::fs::create_dir_all(&out)?;
    let all: Vec<_> = Pose::ALL.iter().filter_map(|p| Sprites::load(*p, size)).collect();
    let mut font = Font::doto()?;
    for n in 0..(RATE * 8.0) as u32 {
        let mut page = Pixmap::new(size * 4, size * 4).ok_or("taille")?;
        page.fill(tiny_skia::Color::from_rgba8(24, 28, 38, 255));
        let mut c = Canvas { pix: &mut page, font: &mut font, t: Transform::identity() };
        for (i, s) in all.iter().enumerate() {
            let at = |v: usize| (v as f32 + 0.5) * size as f32;
            s.draw(&mut c, at(i % 4), at(i / 4), sway(s.pose, n));
        }
        page.save_png(format!("{out}/{n:03}.png"))?;
    }
    Ok(())
}
