use std::ffi::{CStr, CString, c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use shade_win::{bus, sys};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{HSTRING, PCSTR};

use super::GONE;
use super::moteur::{Engine, State, Track, Tracks};

type Ptr = *mut c_void;

#[repr(C)]
struct Described {
    id: i32,
    name: *const c_char,
    next: *mut Described,
}

// [LVL-01]
struct Lib {
    make: unsafe extern "C" fn(i32, *const *const c_char) -> Ptr,
    media: unsafe extern "C" fn(Ptr, *const c_char) -> Ptr,
    drop_media: unsafe extern "C" fn(Ptr),
    player: unsafe extern "C" fn(Ptr) -> Ptr,
    drop_player: unsafe extern "C" fn(Ptr),
    window: unsafe extern "C" fn(Ptr, Ptr),
    mouse: unsafe extern "C" fn(Ptr, u32),
    keys: unsafe extern "C" fn(Ptr, u32),
    play: unsafe extern "C" fn(Ptr) -> i32,
    pause: unsafe extern "C" fn(Ptr, i32),
    stop: unsafe extern "C" fn(Ptr),
    state: unsafe extern "C" fn(Ptr) -> i32,
    time: unsafe extern "C" fn(Ptr) -> i64,
    seek: unsafe extern "C" fn(Ptr, i64),
    length: unsafe extern "C" fn(Ptr) -> i64,
    volume: unsafe extern "C" fn(Ptr, i32) -> i32,
    mute: unsafe extern "C" fn(Ptr, i32),
    rate: unsafe extern "C" fn(Ptr, f32) -> i32,
    size: unsafe extern "C" fn(Ptr, u32, *mut u32, *mut u32) -> i32,
    sounds: unsafe extern "C" fn(Ptr) -> *mut Described,
    sound: unsafe extern "C" fn(Ptr) -> i32,
    set_sound: unsafe extern "C" fn(Ptr, i32) -> i32,
    words: unsafe extern "C" fn(Ptr) -> *mut Described,
    word: unsafe extern "C" fn(Ptr) -> i32,
    set_word: unsafe extern "C" fn(Ptr, i32) -> i32,
    of: unsafe extern "C" fn(Ptr) -> Ptr,
    streams: unsafe extern "C" fn(Ptr, *mut *mut *mut Stream) -> u32,
    drop_streams: unsafe extern "C" fn(*mut *mut Stream, u32),
    counts: unsafe extern "C" fn(Ptr, *mut Counts) -> i32,
    aspect: unsafe extern "C" fn(Ptr, *const c_char),
    release: unsafe extern "C" fn(*mut Described),
}

#[repr(C)]
struct Picture {
    height: u32,
    width: u32,
    sar_num: u32,
    sar_den: u32,
    rate_num: u32,
    rate_den: u32,
    turned: i32,
}

#[repr(C)]
struct Stream {
    codec: u32,
    fourcc: u32,
    id: i32,
    kind: i32,
    profile: i32,
    level: i32,
    video: *const Picture,
}

#[repr(C)]
#[derive(Default)]
struct Counts {
    read: i32,
    input: f32,
    demuxed: i32,
    demux: f32,
    corrupted: i32,
    broken: i32,
    decoded: i32,
    sound: i32,
    shown: i32,
    lost: i32,
    more: [i32; 8],
}

struct Core(Lib, Ptr);

unsafe impl Send for Core {}
unsafe impl Sync for Core {}

static CORE: OnceLock<Option<Core>> = OnceLock::new();

// [LVL-02]
fn folder() -> Option<PathBuf> {
    let p = PathBuf::from(sys::reg_text(HKEY_LOCAL_MACHINE, "SOFTWARE\\VideoLAN\\VLC", "InstallDir")?);
    p.join("libvlc.dll").is_file().then_some(p)
}

pub fn here() -> bool {
    folder().is_some() && !matches!(CORE.get(), Some(None))
}

pub fn ready() -> bool {
    CORE.get().is_some()
}

// [LVL-03]
const OPTIONS: [&CStr; 6] =
    [c"--intf=dummy", c"--no-video-title-show", c"--no-osd", c"--no-snapshot-preview", c"--no-metadata-network-access", c"--no-media-library"];

#[allow(clippy::missing_transmute_annotations)]
fn load() -> Option<Core> {
    unsafe {
        let m = LoadLibraryExW(&HSTRING::from(folder()?.join("libvlc.dll").as_os_str()), None, LOAD_WITH_ALTERED_SEARCH_PATH).ok()?;
        macro_rules! get {
            ($n:literal) => {
                std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(m, PCSTR(concat!("libvlc_", $n, "\0").as_ptr()))?)
            };
        }
        let version: unsafe extern "C" fn() -> *const c_char = get!("get_version");
        if !CStr::from_ptr(version()).to_bytes().starts_with(b"3.") {
            return None;
        }
        let l = Lib {
            make: get!("new"),
            media: get!("media_new_path"),
            drop_media: get!("media_release"),
            player: get!("media_player_new_from_media"),
            drop_player: get!("media_player_release"),
            window: get!("media_player_set_hwnd"),
            mouse: get!("video_set_mouse_input"),
            keys: get!("video_set_key_input"),
            play: get!("media_player_play"),
            pause: get!("media_player_set_pause"),
            stop: get!("media_player_stop"),
            state: get!("media_player_get_state"),
            time: get!("media_player_get_time"),
            seek: get!("media_player_set_time"),
            length: get!("media_player_get_length"),
            volume: get!("audio_set_volume"),
            mute: get!("audio_set_mute"),
            rate: get!("media_player_set_rate"),
            size: get!("video_get_size"),
            sounds: get!("audio_get_track_description"),
            sound: get!("audio_get_track"),
            set_sound: get!("audio_set_track"),
            words: get!("video_get_spu_description"),
            word: get!("video_get_spu"),
            set_word: get!("video_set_spu"),
            of: get!("media_player_get_media"),
            streams: get!("media_tracks_get"),
            drop_streams: get!("media_tracks_release"),
            counts: get!("media_get_stats"),
            aspect: get!("video_set_aspect_ratio"),
            release: get!("track_description_list_release"),
        };
        let args = OPTIONS.map(CStr::as_ptr);
        let i = (l.make)(args.len() as i32, args.as_ptr());
        (!i.is_null()).then_some(Core(l, i))
    }
}

// [LVL-04]
pub fn wake(main: HWND, msg: u32) {
    let h = main.0 as isize;
    std::thread::spawn(move || {
        CORE.get_or_init(load);
        bus::post(h, msg, 0, 0);
    });
}

pub struct Player {
    core: &'static Core,
    p: Ptr,
    main: isize,
    screen: isize,
}

impl Player {
    // [LVL-05]
    pub fn new(main: HWND, screen: HWND, path: &Path) -> Option<Self> {
        let core = CORE.get()?.as_ref()?;
        let name = CString::new(path.to_str()?).ok()?;
        unsafe {
            let m = (core.0.media)(core.1, name.as_ptr());
            if m.is_null() {
                return None;
            }
            let p = (core.0.player)(m);
            (core.0.drop_media)(m);
            if p.is_null() {
                return None;
            }
            (core.0.window)(p, screen.0);
            (core.0.mouse)(p, 0);
            (core.0.keys)(p, 0);
            let v = Self { core, p, main: main.0 as isize, screen: screen.0 as isize };
            ((core.0.play)(p) == 0).then_some(v)
        }
    }

    fn list(&self, first: *mut Described, now: i32) -> Vec<Track> {
        let mut v = Vec::new();
        let mut d = first;
        unsafe {
            while let Some(x) = d.as_ref() {
                let name = if x.name.is_null() { String::new() } else { CStr::from_ptr(x.name).to_string_lossy().into_owned() };
                v.push(Track { id: x.id, name: if x.id < 0 { "Aucun".into() } else { name }, on: x.id == now });
                d = x.next;
            }
            if !first.is_null() {
                (self.core.0.release)(first);
            }
        }
        v
    }
}

impl Engine for Player {
    // [LVL-06]
    fn state(&self) -> State {
        match unsafe { (self.core.0.state)(self.p) } {
            3 => State::Playing,
            4 => State::Paused,
            5 | 6 => State::Ended,
            7 => State::Failed(0),
            _ => State::Loading,
        }
    }

    fn play(&self, on: bool) {
        unsafe { (self.core.0.pause)(self.p, !on as i32) };
    }

    fn time(&self) -> f64 {
        unsafe { (self.core.0.time)(self.p) }.max(0) as f64 / 1000.0
    }

    fn length(&self) -> f64 {
        unsafe { (self.core.0.length)(self.p) }.max(0) as f64 / 1000.0
    }

    fn seek(&self, s: f64) {
        unsafe { (self.core.0.seek)(self.p, (s * 1000.0) as i64) };
    }

    fn volume(&self, v: f32, mute: bool) {
        unsafe {
            (self.core.0.volume)(self.p, (v * 100.0).round() as i32);
            (self.core.0.mute)(self.p, mute as i32);
        }
    }

    fn rate(&self, r: f64) {
        unsafe { (self.core.0.rate)(self.p, r as f32) };
    }

    fn size(&self) -> Option<(u32, u32)> {
        let (mut w, mut h) = (0, 0);
        let ok = unsafe { (self.core.0.size)(self.p, 0, &mut w, &mut h) } == 0;
        (ok && w > 0 && h > 0).then_some((w, h))
    }

    // [LVL-08]
    fn shape(&self) -> Option<(f64, f64)> {
        let (w, h) = self.size().filter(|_| self.time() > 0.0)?;
        let mut out = (w as f64, h as f64);
        unsafe {
            let m = (self.core.0.of)(self.p);
            if m.is_null() {
                return Some(out);
            }
            let mut v: *mut *mut Stream = std::ptr::null_mut();
            let n = (self.core.0.streams)(m, &mut v);
            for i in 0..n as usize {
                let Some(p) = (*v.add(i)).as_ref().filter(|s| s.kind == 1).and_then(|s| s.video.as_ref()) else { continue };
                if p.sar_num > 0 && p.sar_den > 0 {
                    out.0 = w as f64 * p.sar_num as f64 / p.sar_den as f64;
                }
                if p.turned >= 4 {
                    out = (out.1, out.0);
                }
                break;
            }
            if !v.is_null() {
                (self.core.0.drop_streams)(v, n);
            }
            (self.core.0.drop_media)(m);
        }
        Some(out)
    }

    fn fit(&self) {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(HWND(self.screen as *mut _), &mut r) };
        if let Some(t) = CString::new(format!("{}:{}", r.right, r.bottom)).ok().filter(|_| r.right > 16 && r.bottom > 16) {
            unsafe { (self.core.0.aspect)(self.p, t.as_ptr()) };
        }
    }

    fn tracks(&self) -> Tracks {
        unsafe {
            Tracks {
                sound: self.list((self.core.0.sounds)(self.p), (self.core.0.sound)(self.p)).into_iter().filter(|t| t.id >= 0).collect(),
                words: self.list((self.core.0.words)(self.p), (self.core.0.word)(self.p)),
            }
        }
    }

    fn sound(&self, id: i32) {
        unsafe { (self.core.0.set_sound)(self.p, id) };
    }

    fn words(&self, id: i32) {
        unsafe { (self.core.0.set_word)(self.p, id) };
    }

    // [LVL-09]
    fn facts(&self) -> Vec<(&'static str, String)> {
        let mut c = Counts::default();
        unsafe {
            let m = (self.core.0.of)(self.p);
            if !m.is_null() {
                (self.core.0.counts)(m, &mut c);
                (self.core.0.drop_media)(m);
            }
        }
        vec![("Images décodées", c.decoded.to_string()), ("Images affichées", c.shown.to_string()), ("Images perdues", c.lost.to_string())]
    }
}

// [LVL-07]
impl Drop for Player {
    fn drop(&mut self) {
        let (core, p, main, screen) = (self.core, self.p as isize, self.main, self.screen);
        std::thread::spawn(move || {
            unsafe {
                (core.0.stop)(p as Ptr);
                (core.0.drop_player)(p as Ptr);
            }
            bus::post(main, GONE, screen as usize, 0);
        });
    }
}
