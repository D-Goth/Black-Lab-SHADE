use std::path::Path;

use shade_core::viewer::Picture;
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::{VT_BOOL, VT_UI1, VT_UI2};
use windows::core::{Error, HSTRING, Interface, PCWSTR, Result, w};

const MOST: u64 = 120_000_000;
const REEL: u64 = 60_000_000;

// [VIF-01]
pub struct Loaded {
    pub frames: Vec<(Picture, u32)>,
    pub size: (u32, u32),
    pub whole: bool,
}

fn number(q: &IWICMetadataQueryReader, name: PCWSTR) -> Option<u32> {
    unsafe {
        let mut v = PROPVARIANT::default();
        q.GetMetadataByName(name, &mut v).ok()?;
        let a = &v.Anonymous.Anonymous;
        let n = match a.vt {
            VT_UI1 => Some(a.Anonymous.bVal as u32),
            VT_UI2 => Some(a.Anonymous.uiVal as u32),
            VT_BOOL => Some(a.Anonymous.boolVal.0 as u32),
            _ => None,
        };
        let _ = PropVariantClear(&mut v);
        n
    }
}

// [VIF-02]
fn stand(turn: u32) -> WICBitmapTransformOptions {
    match turn {
        2 => WICBitmapTransformFlipHorizontal,
        3 => WICBitmapTransformRotate180,
        4 => WICBitmapTransformFlipVertical,
        5 => WICBitmapTransformOptions(WICBitmapTransformRotate90.0 | WICBitmapTransformFlipVertical.0),
        6 => WICBitmapTransformRotate90,
        7 => WICBitmapTransformOptions(WICBitmapTransformRotate90.0 | WICBitmapTransformFlipHorizontal.0),
        8 => WICBitmapTransformRotate270,
        _ => WICBitmapTransformRotate0,
    }
}

fn pixels(f: &IWICImagingFactory, s: &IWICBitmapSource, turn: u32) -> Result<Picture> {
    unsafe {
        let conv = f.CreateFormatConverter()?;
        conv.Initialize(s, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut from: IWICBitmapSource = conv.cast()?;
        if (2..=8).contains(&turn) {
            let held = f.CreateBitmapFromSource(&from, WICBitmapCacheOnLoad)?;
            let r = f.CreateBitmapFlipRotator()?;
            r.Initialize(&held, stand(turn))?;
            from = r.cast()?;
        }
        let (mut w, mut h) = (0, 0);
        from.GetSize(&mut w, &mut h)?;
        let mut px = vec![0u32; w as usize * h as usize];
        let bytes = std::slice::from_raw_parts_mut(px.as_mut_ptr().cast::<u8>(), px.len() * 4);
        from.CopyPixels(std::ptr::null(), w * 4, bytes)?;
        Picture::new(w, h, px).ok_or_else(Error::from_thread)
    }
}

// [VIF-03]
pub fn read(p: &Path, room: Option<(u32, u32)>) -> Result<Loaded> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let d = f.CreateDecoderFromFilename(&HSTRING::from(p.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let count = d.GetFrameCount()?;
        if d.GetContainerFormat()? == GUID_ContainerFormatGif
            && count > 1
            && let Some(l) = reel(&f, &d, count)
        {
            return Ok(l);
        }
        let ico = d.GetContainerFormat()? == GUID_ContainerFormatIco;
        let frame = if ico { (0..count).filter_map(|i| d.GetFrame(i).ok()).max_by_key(wide) } else { None };
        let frame = frame.map_or_else(|| d.GetFrame(0), Ok)?;
        let turn = frame.GetMetadataQueryReader().ok().and_then(|q| number(&q, w!("/app1/ifd/{ushort=274}"))).unwrap_or(1);
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        let (w, h) = (w.max(1), h.max(1));
        let side = (5..=8).contains(&turn);
        let size = if side { (h, w) } else { (w, h) };
        let k = room.map_or(1.0, |r| (r.0 as f64 / size.0 as f64).min(r.1 as f64 / size.1 as f64));
        let k = k.min((MOST as f64 / (w as f64 * h as f64)).sqrt()).min(1.0);
        let mut from: IWICBitmapSource = frame.cast()?;
        if k < 1.0 {
            let s = f.CreateBitmapScaler()?;
            s.Initialize(&from, ((w as f64 * k).round() as u32).max(1), ((h as f64 * k).round() as u32).max(1), WICBitmapInterpolationModeFant)?;
            from = s.cast()?;
        }
        Ok(Loaded { frames: vec![(pixels(&f, &from, turn)?, 0)], size, whole: k >= 1.0 || room.is_none() })
    }
}

fn wide(f: &IWICBitmapFrameDecode) -> u32 {
    let (mut w, mut h) = (0, 0);
    let _ = unsafe { f.GetSize(&mut w, &mut h) };
    w
}

// [VIF-04]
fn reel(f: &IWICImagingFactory, d: &IWICBitmapDecoder, count: u32) -> Option<Loaded> {
    unsafe {
        let q = d.GetMetadataQueryReader().ok()?;
        let (w, h) = (number(&q, w!("/logscrdesc/Width"))?, number(&q, w!("/logscrdesc/Height"))?);
        let n = (REEL / (w as u64 * h as u64).max(1)).min(count as u64) as u32;
        if n < 2 {
            return None;
        }
        let mut base = vec![0u32; w as usize * h as usize];
        let mut frames = Vec::new();
        for i in 0..n {
            let fr = d.GetFrame(i).ok()?;
            let q = fr.GetMetadataQueryReader().ok()?;
            let get = |n: PCWSTR| number(&q, n).unwrap_or(0);
            let (x, y) = (get(w!("/imgdesc/Left")), get(w!("/imgdesc/Top")));
            let (delay, after) = (get(w!("/grctlext/Delay")) * 10, get(w!("/grctlext/Disposal")));
            let p = pixels(f, &fr.cast().ok()?, 1).ok()?;
            let kept = (after == 3).then(|| base.clone());
            let spot = |r: u32, c: u32| (x + c < w && y + r < h).then(|| ((y + r) * w + x + c) as usize);
            for r in 0..p.h {
                for c in 0..p.w {
                    let v = p.px[(r * p.w + c) as usize];
                    if v >> 24 != 0
                        && let Some(at) = spot(r, c)
                    {
                        base[at] = v;
                    }
                }
            }
            frames.push((Picture::new(w, h, base.clone())?, if delay < 20 { 100 } else { delay }));
            match (after, kept) {
                (2, _) => (0..p.h).flat_map(|r| (0..p.w).map(move |c| (r, c))).filter_map(|(r, c)| spot(r, c)).for_each(|at| base[at] = 0),
                (_, Some(k)) => base = k,
                _ => {}
            }
        }
        Some(Loaded { frames, size: (w, h), whole: true })
    }
}
