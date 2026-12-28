use std::sync::{Arc, Mutex, Weak};

use shade_core::glass::Backdrop;
use tiny_skia::{Color, Pixmap};
use windows::Win32::Foundation::{GENERIC_READ, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPRGBA, IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant,
    WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{
    DESKTOP_WALLPAPER_POSITION, DWPOS_CENTER, DWPOS_FILL, DWPOS_FIT, DWPOS_SPAN, DWPOS_STRETCH, DesktopWallpaper, IDesktopWallpaper,
};
use windows::Win32::UI::WindowsAndMessaging::{SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW};
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR, Result};

use crate::sys::wide;

// [SCR-01]
#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    pub name: String,
    pub rect: RECT,
    pub work: RECT,
    pub dpi: f32,
    pub primary: bool,
}

impl Monitor {
    pub fn size(&self) -> (i32, i32) {
        (self.rect.right - self.rect.left, self.rect.bottom - self.rect.top)
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.rect.left && x < self.rect.right && y >= self.rect.top && y < self.rect.bottom
    }
}

// [SCR-02]
pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        let out = unsafe { &mut *(out.0 as *mut Vec<Monitor>) };
        let mut i = MONITORINFOEXW { monitorInfo: MONITORINFO { cbSize: size_of::<MONITORINFOEXW>() as u32, ..Default::default() }, ..Default::default() };
        if unsafe { GetMonitorInfoW(m, (&raw mut i).cast()) }.as_bool() {
            let (mut dx, mut dy) = (96, 96);
            let _ = unsafe { GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) };
            out.push(Monitor {
                name: wide(&i.szDevice),
                rect: i.monitorInfo.rcMonitor,
                work: i.monitorInfo.rcWork,
                dpi: dx.max(48) as f32 / 96.0,
                primary: i.monitorInfo.dwFlags & 1 != 0,
            });
        }
        true.into()
    }
    let mut v: Vec<Monitor> = Vec::new();
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut v as isize)) };
    v.sort_by_key(|m| (!m.primary, m.rect.left, m.rect.top));
    v
}

// [SCR-10]
pub fn refresh(m: &Monitor) -> u32 {
    let mut d = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    let ok = unsafe { EnumDisplaySettingsW(&HSTRING::from(&m.name), ENUM_CURRENT_SETTINGS, &mut d) }.as_bool();
    if ok && d.dmDisplayFrequency > 1 { d.dmDisplayFrequency } else { 60 }
}

// [SCR-11]
pub fn covers(m: &Monitor, r: &RECT, zoomed: bool) -> bool {
    let a = &m.rect;
    let full = r.left <= a.left && r.top <= a.top && r.right >= a.right && r.bottom >= a.bottom;
    full || zoomed && m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)
}

// [SCR-03]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Wallpaper {
    pub path: String,
    pub position: i32,
    pub color: u32,
}

// [SCR-04]
pub fn wallpaper(m: &Monitor) -> Wallpaper {
    from_desktop(m).unwrap_or_else(|_| {
        let mut b = [0u16; 1024];
        let _ = unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, b.len() as u32, Some(b.as_mut_ptr().cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
        Wallpaper { path: wide(&b), position: DWPOS_FILL.0, color: 0 }
    })
}

pub fn take(p: PWSTR) -> String {
    let s = unsafe { p.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
    s
}

fn from_desktop(m: &Monitor) -> Result<Wallpaper> {
    unsafe {
        let d: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER)?;
        let mut path = String::new();
        for i in 0..d.GetMonitorDevicePathCount()? {
            let id = take(d.GetMonitorDevicePathAt(i)?);
            let h = HSTRING::from(&id);
            if !id.is_empty() && d.GetMonitorRECT(&h).is_ok_and(|r| r == m.rect) {
                path = take(d.GetWallpaper(&h)?);
            }
        }
        if path.is_empty() {
            path = take(d.GetWallpaper(PCWSTR::null())?);
        }
        Ok(Wallpaper { path, position: d.GetPosition()?.0, color: d.GetBackgroundColor()?.0 })
    }
}

// [SCR-05]
pub fn backdrop(m: &Monitor, all: &[Monitor], wp: &Wallpaper, blur: f32) -> Option<Backdrop> {
    let k = Backdrop::factor_for(blur);
    let (w, h) = m.size();
    let mut pix = Pixmap::new((w as u32).div_ceil(k).max(1), (h as u32).div_ceil(k).max(1))?;
    let c = wp.color.to_le_bytes();
    pix.fill(Color::from_rgba8(c[0], c[1], c[2], 255));
    if !wp.path.is_empty() {
        let _ = paint(&mut pix, m, all, wp, k as f32);
    }
    Some(Backdrop::new(pix, k, blur))
}

// [SCR-08]
type Shared = (String, RECT, Wallpaper, u32, Weak<Backdrop>);

pub fn shared(m: &Monitor, all: &[Monitor], blur: f32) -> Option<(Arc<Backdrop>, Wallpaper)> {
    static CACHE: Mutex<Vec<Shared>> = Mutex::new(Vec::new());
    let wp = wallpaper(m);
    let mut c = CACHE.lock().ok()?;
    c.retain(|e| e.4.strong_count() > 0);
    if let Some(b) = c.iter().find(|e| e.0 == m.name && e.1 == m.rect && e.2 == wp && e.3 == blur.to_bits()).and_then(|e| e.4.upgrade()) {
        return Some((b, wp));
    }
    let b = Arc::new(backdrop(m, all, &wp, blur)?);
    c.push((m.name.clone(), m.rect, wp.clone(), blur.to_bits(), Arc::downgrade(&b)));
    Some((b, wp))
}

// [SCR-09]
pub fn picture_of(m: &Monitor, all: &[Monitor]) -> Vec<u32> {
    let wp = wallpaper(m);
    let (w, h) = m.size();
    let Some(mut pix) = Pixmap::new(w.max(1) as u32, h.max(1) as u32) else { return Vec::new() };
    let c = wp.color.to_le_bytes();
    pix.fill(Color::from_rgba8(c[0], c[1], c[2], 255));
    if !wp.path.is_empty() {
        let _ = paint(&mut pix, m, all, &wp, 1.0);
    }
    pix.data().as_chunks::<4>().0.iter().map(|p| 0xFF00_0000 | (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32).collect()
}

// [SCR-06]
fn paint(pix: &mut Pixmap, m: &Monitor, all: &[Monitor], wp: &Wallpaper, k: f32) -> Result<()> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let dec = f.CreateDecoderFromFilename(&HSTRING::from(&wp.path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let frame = dec.GetFrame(0)?;
        let (mut sw, mut sh) = (0, 0);
        frame.GetSize(&mut sw, &mut sh)?;
        let pos = DESKTOP_WALLPAPER_POSITION(wp.position);
        let mut area = m.rect;
        if pos == DWPOS_SPAN {
            for o in all {
                area.left = area.left.min(o.rect.left);
                area.top = area.top.min(o.rect.top);
                area.right = area.right.max(o.rect.right);
                area.bottom = area.bottom.max(o.rect.bottom);
            }
        }
        let (aw, ah) = ((area.right - area.left) as f32 / k, (area.bottom - area.top) as f32 / k);
        let (rx, ry) = (aw / sw.max(1) as f32, ah / sh.max(1) as f32);
        let (zx, zy) = match pos {
            DWPOS_STRETCH => (rx, ry),
            DWPOS_FIT => (rx.min(ry), rx.min(ry)),
            DWPOS_CENTER => (1.0 / k, 1.0 / k),
            _ => (rx.max(ry), rx.max(ry)),
        };
        let (tw, th) = (((sw as f32 * zx).round() as u32).clamp(1, 16384), ((sh as f32 * zy).round() as u32).clamp(1, 16384));
        let scaler = f.CreateBitmapScaler()?;
        scaler.Initialize(&frame, tw, th, WICBitmapInterpolationModeFant)?;
        let conv = f.CreateFormatConverter()?;
        conv.Initialize(&scaler, &GUID_WICPixelFormat32bppPRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut line = vec![0u8; tw as usize * 4];
        let ox = ((area.left - m.rect.left) as f32 / k + (aw - tw as f32) / 2.0).round() as i32;
        let oy = ((area.top - m.rect.top) as f32 / k + (ah - th as f32) / 2.0).round() as i32;
        let (pw, ph) = (pix.width() as i32, pix.height() as i32);
        let (x0, x1) = (ox.max(0), (ox + tw as i32).min(pw));
        if x1 <= x0 {
            return Ok(());
        }
        let n = (x1 - x0) as usize * 4;
        for y in oy.max(0)..(oy + th as i32).min(ph) {
            let r = windows::Win32::Graphics::Imaging::WICRect { X: x0 - ox, Y: y - oy, Width: x1 - x0, Height: 1 };
            conv.CopyPixels(&r, n as u32, &mut line[..n])?;
            let o = (y * pw + x0) as usize * 4;
            for (d, s) in pix.data_mut()[o..o + n].as_chunks_mut::<4>().0.iter_mut().zip(line.as_chunks::<4>().0) {
                d.copy_from_slice(&[s[0], s[1], s[2], 255]);
            }
        }
        Ok(())
    }
}

// [SCR-07]
pub fn picture(path: &str, w: u32, h: u32) -> Result<(Pixmap, u32, u32)> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let frame = f.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let (mut sw, mut sh) = (0, 0);
        frame.GetSize(&mut sw, &mut sh)?;
        let z = (w as f32 / sw.max(1) as f32).min(h as f32 / sh.max(1) as f32).min(1.0);
        let (tw, th) = (((sw as f32 * z) as u32).max(1), ((sh as f32 * z) as u32).max(1));
        let scaler = f.CreateBitmapScaler()?;
        scaler.Initialize(&frame, tw, th, WICBitmapInterpolationModeFant)?;
        let conv = f.CreateFormatConverter()?;
        conv.Initialize(&scaler, &GUID_WICPixelFormat32bppPRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut pix = Pixmap::new(tw, th).ok_or_else(windows::core::Error::from_thread)?;
        conv.CopyPixels(std::ptr::null(), tw * 4, pix.data_mut())?;
        Ok((pix, sw, sh))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_jeu_ne_couvre_que_son_ecran() {
        let m = |x: i32, w: i32| {
            let rect = RECT { left: x, top: 0, right: x + w, bottom: 1440 };
            Monitor { name: String::new(), rect, work: rect, dpi: 1.0, primary: x == 0 }
        };
        let (main, side) = (m(0, 2560), m(2560, 1920));
        let game = RECT { left: 0, top: 0, right: 2560, bottom: 1440 };
        assert!(covers(&main, &game, false) && !covers(&side, &game, false));
        let large = RECT { left: 2552, top: -8, right: 4488, bottom: 1400 };
        assert!(covers(&side, &large, true) && !covers(&main, &large, true) && !covers(&side, &large, false));
    }
}
