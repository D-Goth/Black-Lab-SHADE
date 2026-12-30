use std::path::{Path, PathBuf};

use shade_core::player::Kind;
use shade_win::{bus, image};
use tiny_skia::Pixmap;
use windows::Win32::Foundation::{HWND, PROPERTYKEY};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Shell::PropertiesSystem::{GPS_DEFAULT, IPropertyStore, SHGetPropertyStoreFromParsingName};
use windows::Win32::UI::Shell::{SIIGBF_BIGGERSIZEOK, SIIGBF_THUMBNAILONLY};
use windows::core::{GUID, HSTRING};

use super::TAGS;

const MUSIC: GUID = GUID::from_u128(0x56a3372e_ce9c_11d2_9f0e_006097c686f6);
const TITLE: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xf29f85e0_4ff9_1068_ab91_08002b27b3d9), pid: 2 };
const ARTIST: PROPERTYKEY = PROPERTYKEY { fmtid: MUSIC, pid: 2 };
const ALBUM: PROPERTYKEY = PROPERTYKEY { fmtid: MUSIC, pid: 4 };
const COVERS: [&str; 6] = ["cover.jpg", "folder.jpg", "front.jpg", "cover.png", "folder.png", "front.png"];
pub const SIDE: u32 = 512;

// [LFI-01]
#[derive(Default)]
pub struct Card {
    pub turn: usize,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover: Option<Pixmap>,
}

fn read(s: &IPropertyStore, k: &PROPERTYKEY) -> String {
    unsafe { s.GetValue(k) }.map(|v| v.to_string().trim().to_string()).unwrap_or_default()
}

fn cover(p: &Path) -> Option<Pixmap> {
    let get = |p: &Path| image::shell(&p.to_string_lossy(), SIDE, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK).ok();
    get(p).or_else(|| COVERS.iter().map(|n| p.with_file_name(n)).find(|c| c.is_file()).and_then(|c| get(&c))).and_then(|p| image::fit(p, SIDE, SIDE, true))
}

// [LFI-02]
pub fn ask(main: HWND, p: PathBuf, kind: Option<Kind>, turn: usize) {
    let h = main.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let mut c = Card { turn, ..Default::default() };
        if let Ok(s) = unsafe { SHGetPropertyStoreFromParsingName::<_, _, IPropertyStore>(&HSTRING::from(p.as_os_str()), None, GPS_DEFAULT) } {
            (c.title, c.artist, c.album) = (read(&s, &TITLE), read(&s, &ARTIST), read(&s, &ALBUM));
        }
        if kind == Some(Kind::Audio) {
            c.cover = cover(&p);
        }
        let b = Box::into_raw(Box::new(c));
        if !bus::post(h, TAGS, 0, b as isize) {
            drop(unsafe { Box::from_raw(b) });
        }
    });
}
