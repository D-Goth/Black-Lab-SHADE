use shade_core::paint::Font;
use shade_core::ui::Brush;
use windows::Win32::Foundation::LPARAM;
use windows::Win32::Graphics::Gdi::*;
use windows::core::HSTRING;

use crate::{look, shell};

const TABLES: [&[u8; 4]; 24] = [
    b"CFF ", b"CFF2", b"GDEF", b"GPOS", b"GSUB", b"HVAR", b"MVAR", b"OS/2", b"VORG", b"avar", b"cmap", b"fpgm", b"fvar", b"glyf", b"gvar", b"head", b"hhea",
    b"hmtx", b"kern", b"loca", b"maxp", b"name", b"post", b"prep",
];

// [POL-01]
pub fn families() -> Vec<String> {
    unsafe extern "system" fn each(f: *const LOGFONTW, _: *const TEXTMETRICW, kind: u32, l: LPARAM) -> i32 {
        let (f, v) = unsafe { (&*f, &mut *(l.0 as *mut Vec<String>)) };
        let n = crate::sys::wide(&f.lfFaceName);
        if kind != RASTER_FONTTYPE && f.lfCharSet != SYMBOL_CHARSET && !n.is_empty() && !n.starts_with('@') {
            v.push(n);
        }
        1
    }
    let mut v: Vec<String> = Vec::new();
    unsafe {
        let dc = CreateCompatibleDC(None);
        let all = LOGFONTW { lfCharSet: DEFAULT_CHARSET, ..Default::default() };
        EnumFontFamiliesExW(dc, &all, Some(each), LPARAM(&raw mut v as isize), 0);
        let _ = DeleteDC(dc);
    }
    v.sort_by_key(|n| n.to_lowercase());
    v.dedup();
    v
}

// [POL-02]
fn data(name: &str, weight: i32) -> Option<Vec<u8>> {
    unsafe {
        let dc = CreateCompatibleDC(None);
        let f = CreateFontW(
            -64,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_TT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            DEFAULT_QUALITY,
            DEFAULT_PITCH.0 as u32,
            &HSTRING::from(name),
        );
        let old = SelectObject(dc, f.into());
        let mut face = [0u16; 64];
        GetTextFaceW(dc, Some(&mut face));
        let same = crate::sys::wide(&face).eq_ignore_ascii_case(name);
        let read = |t: &[u8; 4]| {
            let tag = u32::from_le_bytes(*t);
            let n = GetFontData(dc, tag, 0, None, 0);
            if n == GDI_ERROR as u32 || n == 0 {
                return None;
            }
            let mut b = vec![0u8; n as usize];
            (GetFontData(dc, tag, 0, Some(b.as_mut_ptr().cast()), n) == n).then_some((*t, b))
        };
        let v: Vec<_> = if same { TABLES.iter().filter_map(|t| read(t)).collect() } else { Vec::new() };
        SelectObject(dc, old);
        let _ = DeleteObject(f.into());
        let _ = DeleteDC(dc);
        (!v.is_empty()).then(|| pack(&v))
    }
}

// [POL-03]
fn pack(v: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
    let cff = v.iter().any(|t| t.0.starts_with(b"CFF"));
    let mut out: Vec<u8> = if cff { b"OTTO".to_vec() } else { vec![0, 1, 0, 0] };
    out.extend((v.len() as u16).to_be_bytes());
    out.extend([0; 6]);
    let mut at = 12 + v.len() * 16;
    for (t, b) in v {
        out.extend(t);
        out.extend([0; 4]);
        out.extend((at as u32).to_be_bytes());
        out.extend((b.len() as u32).to_be_bytes());
        at += b.len().next_multiple_of(4);
    }
    for (_, b) in v {
        out.extend(b);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    out
}

// [POL-04]
pub fn find(name: &str) -> Option<Font> {
    let f = match name {
        "doto" => Font::doto(),
        "dmsans" => Font::sans(),
        "sourcesans" => Font::source(),
        n if n.contains(['\\', '/']) => Font::from_bytes(std::fs::read(n).ok()?, [400.0, 700.0]),
        n => {
            let plain = data(n, 400)?;
            let strong = data(n, 700).filter(|b| *b != plain);
            Font::family(plain, strong)
        }
    };
    let mut f = f.ok()?.with_fallback(shell::fallback);
    f.outline('a', false)?;
    f.name = name.into();
    Some(f)
}

pub fn title(name: &str) -> String {
    match name {
        "doto" => "Doto (pixel)".into(),
        "dmsans" => "DM Sans".into(),
        "sourcesans" => "Source Sans 3".into(),
        n => n.rsplit(['\\', '/']).next().unwrap_or(n).into(),
    }
}

// [POL-05]
pub fn brush() -> Option<Brush> {
    let n = look::config().interface;
    let f = find(&n).or_else(|| {
        let mut f = Font::sans().ok()?.with_fallback(shell::fallback);
        f.name = n;
        Some(f)
    })?;
    Some(Brush::new(f))
}

pub fn refresh(b: &mut Brush) -> bool {
    if b.font.name == look::config().interface {
        return false;
    }
    if let Some(n) = brush() {
        *b = n;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polices_de_windows() {
        let v = families();
        assert!(v.iter().any(|n| n == "Segoe UI"), "{v:?}");
        for n in ["Segoe UI", "Consolas", "Cambria"] {
            let mut f = find(n).unwrap_or_else(|| panic!("{n}"));
            assert!(f.advance('W', false) > f.advance('i', false) || n == "Consolas", "{n}");
            assert!(f.outline('é', true).is_some(), "{n}");
        }
        assert!(find("Police qui n’existe pas").is_none());
        let bad: Vec<_> = v.iter().filter(|n| find(n).is_none()).collect();
        println!("{} polices, illisibles : {bad:?}", v.len());
    }
}
