use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use shade_core::dock::{App, Pin, is_noise};
use shade_win::shell::target;
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use windows::Win32::Foundation::{HWND, LPARAM, PROPERTYKEY, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDIBits, GetObjectW, HBITMAP,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, IEnumShellItems, IShellItem, IShellItem2, IShellItemImageFactory, SHCreateItemFromParsingName, SIGDN, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING, SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{GUID, HSTRING, Interface, PWSTR, Result};

use crate::app::WAKE;

const FOLDER: &str = "shell:AppsFolder";
const DESCRIPTION: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x0CEF7D53_FA64_11D1_A203_0000F81FEDEE), pid: 3 };
const TARGET: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xB9B4B3FC_2B51_4A42_B5D8_324146AFCF25), pid: 2 };

fn text(p: PWSTR) -> String {
    let s = unsafe { p.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
    s
}

// [APL-01]
pub fn all() -> Result<Vec<App>> {
    unsafe {
        let f: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(FOLDER), None)?;
        let e: IEnumShellItems = f.BindToHandler(None, &BHID_EnumItems)?;
        let mut v = Vec::new();
        loop {
            let mut one = [None];
            let mut n = 0;
            if e.Next(&mut one, Some(&mut n)).is_err() || n == 0 {
                break;
            }
            let Some(i) = one[0].take() else { break };
            let name = |k: SIGDN| i.GetDisplayName(k).map(text).unwrap_or_default();
            let (n, id) = (name(SIGDN_NORMALDISPLAY), name(SIGDN_PARENTRELATIVEPARSING));
            if !n.is_empty() && !id.is_empty() && !id.starts_with("http") && !is_noise(&n) {
                v.push(App::new(&n, &id));
            }
        }
        Ok(v)
    }
}

// [APL-02]
pub fn pin_of(a: &App) -> Pin {
    let cible = path_of(&a.id);
    let programme = unsafe {
        SHCreateItemFromParsingName::<_, _, IShellItem2>(&HSTRING::from(&cible), None).and_then(|i| i.GetString(&TARGET)).map(text).unwrap_or_default()
    };
    Pin { nom: a.name.clone(), cible, programme, appid: a.id.clone() }
}

pub fn path_of(id: &str) -> String {
    format!("{FOLDER}\\{id}")
}

// [APL-03]
pub fn windows_pins() -> Vec<Pin> {
    let mut v = Vec::new();
    if let Some(p) = std::env::current_exe().ok().map(|p| p.with_file_name("shade-fichiers.exe")).filter(|p| p.exists()) {
        let s = p.to_string_lossy().into_owned();
        v.push(Pin { programme: s.clone(), ..Pin::new("Fichiers", &s) });
    }
    let Some(dir) = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar")) else {
        return v;
    };
    let mut links: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    links.retain(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")));
    links.sort();
    for l in links {
        let Some(t) = target(&l).filter(|t| t.exists()) else { continue };
        let nom = l.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        v.push(Pin { programme: t.to_string_lossy().into_owned(), ..Pin::new(&nom, &l.to_string_lossy()) });
    }
    v
}

// [APL-04]
pub struct Picture {
    pub key: String,
    pub size: u32,
    pub icon: Option<Pixmap>,
    pub name: Option<String>,
}

pub type Order = (String, String, u32);

// [APL-05]
pub fn painter(h: HWND) -> (Sender<Order>, Receiver<Picture>) {
    let (tx, jobs) = channel::<Order>();
    let (out, rx) = channel();
    let h = h.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        while let Ok((key, path, size)) = jobs.recv() {
            let name = Path::new(&path).extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")).then(|| described(&path)).flatten();
            if out.send(Picture { icon: icon(&path, size).ok(), key, size, name }).is_err() {
                return;
            }
            let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
        }
    });
    (tx, rx)
}

// [APL-06]
fn described(path: &str) -> Option<String> {
    let i: IShellItem2 = unsafe { SHCreateItemFromParsingName(&HSTRING::from(path), None) }.ok()?;
    unsafe { i.GetString(&DESCRIPTION) }.map(text).ok().filter(|s| !s.trim().is_empty())
}

// [APL-07]
pub fn icon(path: &str, size: u32) -> Result<Pixmap> {
    unsafe {
        let i: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        let f: IShellItemImageFactory = i.cast()?;
        let b = f.GetImage(SIZE { cx: size as i32, cy: size as i32 }, SIIGBF_ICONONLY)?;
        let p = pixels(b);
        let _ = DeleteObject(b.into());
        let p = p.ok_or_else(windows::core::Error::from_thread)?;
        if p.width() == size && p.height() == size {
            return Ok(p);
        }
        let mut o = Pixmap::new(size, size).ok_or_else(windows::core::Error::from_thread)?;
        let k = size as f32 / p.width().max(p.height()) as f32;
        let (x, y) = ((size as f32 - p.width() as f32 * k) / 2.0, (size as f32 - p.height() as f32 * k) / 2.0);
        let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
        o.draw_pixmap(0, 0, p.as_ref(), &paint, Transform::from_row(k, 0.0, 0.0, k, x, y), None);
        Ok(o)
    }
}

// [APL-08]
fn pixels(b: HBITMAP) -> Option<Pixmap> {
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
