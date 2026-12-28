use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDIBits,
    GetObjectW, HBITMAP, SelectObject,
};
use windows::Win32::UI::Shell::{IShellItem, IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF, SIIGBF_ICONONLY};
use windows::Win32::UI::WindowsAndMessaging::{DI_NORMAL, DrawIconEx, HICON};
use windows::core::{Error, HSTRING, Interface, Result};

// [IMG-01]
pub fn shell(path: &str, size: u32, f: SIIGBF) -> Result<Pixmap> {
    unsafe {
        let i: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        let b = i.cast::<IShellItemImageFactory>()?.GetImage(SIZE { cx: size as i32, cy: size as i32 }, f)?;
        let p = pixels(b);
        let _ = DeleteObject(b.into());
        p.ok_or_else(Error::from_thread)
    }
}

// [IMG-02]
pub fn fit(p: Pixmap, w: u32, h: u32, cover: bool) -> Option<Pixmap> {
    if p.width() == w && p.height() == h {
        return Some(p);
    }
    let mut o = Pixmap::new(w, h)?;
    let (a, b) = (w as f32 / p.width() as f32, h as f32 / p.height() as f32);
    let k = if cover { a.max(b) } else { a.min(b) };
    let (x, y) = ((w as f32 - p.width() as f32 * k) / 2.0, (h as f32 - p.height() as f32 * k) / 2.0);
    let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
    o.draw_pixmap(0, 0, p.as_ref(), &paint, Transform::from_row(k, 0.0, 0.0, k, x, y), None);
    Some(o)
}

// [IMG-03]
pub fn of_icon(icon: HICON, size: i32) -> Option<Pixmap> {
    unsafe {
        let draw = |white: bool| {
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: size,
                    biHeight: -size,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let dc = CreateCompatibleDC(None);
            let mut bits = std::ptr::null_mut();
            let r = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok().filter(|_| !bits.is_null()).map(|b| {
                let old = SelectObject(dc, b.into());
                let n = (size * size) as usize;
                let px = std::slice::from_raw_parts_mut(bits.cast::<[u8; 4]>(), n);
                px.fill([if white { 255 } else { 0 }; 4]);
                let ok = DrawIconEx(dc, 0, 0, icon, size, size, 0, None, DI_NORMAL).is_ok();
                let _ = GdiFlush();
                let v = px.to_vec();
                SelectObject(dc, old);
                let _ = DeleteObject(b.into());
                ok.then_some(v)
            });
            let _ = DeleteDC(dc);
            r.flatten()
        };
        let (dark, light) = (draw(false)?, draw(true)?);
        let mut p = Pixmap::new(size as u32, size as u32)?;
        for ((o, d), l) in p.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(dark).zip(light) {
            let a = 255 - (0..3).map(|i| l[i].saturating_sub(d[i])).max().unwrap_or(0);
            *o = [d[2].min(a), d[1].min(a), d[0].min(a), a];
        }
        Some(p)
    }
}

// [APL-07]
pub fn icon(path: &str, size: u32) -> Result<Pixmap> {
    fit(shell(path, size, SIIGBF_ICONONLY)?, size, size, false).ok_or_else(Error::from_thread)
}

// [APL-08]
pub fn pixels(b: HBITMAP) -> Option<Pixmap> {
    unsafe {
        let mut m = BITMAP::default();
        GetObjectW(b.into(), size_of::<BITMAP>() as i32, Some((&raw mut m).cast()));
        let (w, h) = (m.bmWidth, m.bmHeight.abs());
        let mut p = Pixmap::new(w as u32, h as u32)?;
        let mut i = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let dc = CreateCompatibleDC(None);
        let n = GetDIBits(dc, b, 0, h as u32, Some(p.data_mut().as_mut_ptr().cast()), &mut i, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        if n == 0 {
            return None;
        }
        let px = p.data_mut().as_chunks_mut::<4>().0;
        let solid = px.iter().all(|c| c[3] == 0);
        for c in px {
            let a = if solid { 255 } else { c[3] };
            *c = [c[2].min(a), c[1].min(a), c[0].min(a), a];
        }
        Some(p)
    }
}
