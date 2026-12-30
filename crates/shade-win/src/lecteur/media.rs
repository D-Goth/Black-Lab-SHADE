use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};

use shade_win::bus;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D11::ID3D11Device;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::StructuredStorage::PropVariantClear;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{BSTR, GUID, HRESULT, IUnknown, Interface, PCWSTR, Result, implement, s, w};

use super::EVENT;
use super::ecran::{self, Shared};
use super::moteur::{Engine, State, Track, Tracks};

type Raw = *mut std::ffi::c_void;

// [LMF-01]
struct Lib {
    file: unsafe extern "system" fn(MF_FILE_ACCESSMODE, MF_FILE_OPENMODE, MF_FILE_FLAGS, PCWSTR, *mut Raw) -> HRESULT,
    attributes: unsafe extern "system" fn(*mut Raw, u32) -> HRESULT,
    manager: unsafe extern "system" fn(*mut u32, *mut Raw) -> HRESULT,
}

#[allow(clippy::missing_transmute_annotations)]
fn lib() -> Option<&'static Lib> {
    static LIB: OnceLock<Option<Lib>> = OnceLock::new();
    LIB.get_or_init(|| unsafe {
        let m = LoadLibraryExW(w!("mfplat.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let start: unsafe extern "system" fn(u32, u32) -> HRESULT = std::mem::transmute(GetProcAddress(m, s!("MFStartup"))?);
        start(MF_VERSION, 0).ok().ok()?;
        Some(Lib {
            file: std::mem::transmute(GetProcAddress(m, s!("MFCreateFile"))?),
            attributes: std::mem::transmute(GetProcAddress(m, s!("MFCreateAttributes"))?),
            manager: std::mem::transmute(GetProcAddress(m, s!("MFCreateDXGIDeviceManager"))?),
        })
    })
    .as_ref()
}

fn take<T: Interface>(p: Raw) -> Result<T> {
    if p.is_null() { Err(E_POINTER.into()) } else { Ok(unsafe { T::from_raw(p) }) }
}

// [LMF-02]
#[implement(IMFMediaEngineNotify)]
struct Ear(isize, usize);

impl IMFMediaEngineNotify_Impl for Ear_Impl {
    fn EventNotify(&self, event: u32, _: usize, code: u32) -> Result<()> {
        if [MF_MEDIA_ENGINE_EVENT_ERROR, MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA, MF_MEDIA_ENGINE_EVENT_ENDED, MF_MEDIA_ENGINE_EVENT_FORMATCHANGE]
            .iter()
            .any(|e| e.0 as u32 == event)
        {
            bus::post(self.0, EVENT, self.1, code as isize);
        }
        Ok(())
    }
}

pub struct Player {
    engine: IMFMediaEngine,
    more: IMFMediaEngineEx,
    screen: HWND,
    card: String,
    shared: Arc<Shared>,
    _manager: IMFDXGIDeviceManager,
}

// [LMF-03]
fn share(l: &Lib, d: &ID3D11Device) -> Result<IMFDXGIDeviceManager> {
    unsafe {
        let (mut token, mut p) = (0, std::ptr::null_mut());
        (l.manager)(&mut token, &mut p).ok()?;
        let m: IMFDXGIDeviceManager = take(p)?;
        m.ResetDevice(d, token)?;
        Ok(m)
    }
}

impl Player {
    // [LMF-04]
    pub fn new(main: HWND, screen: HWND, path: &Path, turn: usize) -> Result<Self> {
        let l = lib().ok_or(E_NOTIMPL)?;
        unsafe {
            let mut p = std::ptr::null_mut();
            (l.attributes)(&mut p, 4).ok()?;
            let a: IMFAttributes = take(p)?;
            let ear: IMFMediaEngineNotify = Ear(main.0 as isize, turn).into();
            a.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &ear.cast::<IUnknown>()?)?;
            a.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32)?;
            let device = ecran::device()?;
            let manager = share(l, &device)?;
            a.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &manager.cast::<IUnknown>()?)?;
            let f: IMFMediaEngineClassFactory = CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
            let engine = f.CreateInstance(0, &a)?;
            let more: IMFMediaEngineEx = engine.cast()?;
            let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
            let mut p = std::ptr::null_mut();
            (l.file)(MF_ACCESSMODE_READ, MF_OPENMODE_FAIL_IF_NOT_EXIST, MF_FILEFLAGS_NONE, PCWSTR(name.as_ptr()), &mut p).ok()?;
            let file: IMFByteStream = take(p)?;
            more.SetSourceFromByteStream(&file, &BSTR::from_wide(&name[..name.len() - 1]))?;
            engine.Play()?;
            let shared = Arc::new(Shared::default());
            let card = ecran::card(&device);
            ecran::start(engine.clone(), device, screen, main, shared.clone());
            Ok(Self { engine, more, screen, card, shared, _manager: manager })
        }
    }

    fn text(&self, i: u32, key: &GUID) -> Option<String> {
        unsafe {
            let mut v = self.more.GetStreamAttribute(i, key).ok()?;
            let t = v.to_string();
            let _ = PropVariantClear(&mut v);
            Some(t).filter(|t| !t.is_empty() && t != "und")
        }
    }

    fn sound(&self, i: u32) -> bool {
        unsafe {
            self.more.GetStreamAttribute(i, &MF_MT_MAJOR_TYPE).is_ok_and(|mut v| {
                let p = v.Anonymous.Anonymous.Anonymous.puuid;
                let yes = v.vt().0 == 72 && !p.is_null() && *p == MFMediaType_Audio;
                let _ = PropVariantClear(&mut v);
                yes
            })
        }
    }

    fn code(&self, i: u32) -> Option<String> {
        unsafe {
            let v = self.more.GetStreamAttribute(i, &MF_MT_SUBTYPE).ok()?;
            let p = v.Anonymous.Anonymous.Anonymous.puuid;
            if v.vt().0 != 72 || p.is_null() {
                return None;
            }
            let b = (*p).data1.to_le_bytes();
            Some(if b.iter().all(|c| c.is_ascii_graphic()) { String::from_utf8_lossy(&b).into_owned() } else { format!("{:#x}", (*p).data1) })
        }
    }

    fn sounds(&self) -> Vec<u32> {
        (0..unsafe { self.more.GetNumberOfStreams() }.unwrap_or(0)).filter(|i| self.sound(*i)).collect()
    }
}

impl Engine for Player {
    fn state(&self) -> State {
        unsafe {
            if let Ok(e) = self.engine.GetError() {
                return State::Failed(e.GetErrorCode() as u32);
            }
            if self.engine.IsEnded().as_bool() {
                State::Ended
            } else if self.engine.GetReadyState() < 1 {
                State::Loading
            } else if self.engine.IsPaused().as_bool() {
                State::Paused
            } else {
                State::Playing
            }
        }
    }

    fn play(&self, on: bool) {
        let _ = unsafe { if on { self.engine.Play() } else { self.engine.Pause() } };
    }

    fn time(&self) -> f64 {
        unsafe { self.engine.GetCurrentTime() }
    }

    fn length(&self) -> f64 {
        Some(unsafe { self.engine.GetDuration() }).filter(|d| d.is_finite()).unwrap_or(0.0)
    }

    fn seek(&self, s: f64) {
        let _ = unsafe { self.engine.SetCurrentTime(s) };
    }

    // [LMF-05]
    fn volume(&self, v: f32, mute: bool) {
        unsafe {
            let _ = self.engine.SetVolume((v * v) as f64);
            let _ = self.engine.SetMuted(mute);
        }
    }

    fn rate(&self, r: f64) {
        unsafe {
            let _ = self.engine.SetDefaultPlaybackRate(r);
            let _ = self.engine.SetPlaybackRate(r);
        }
    }

    fn size(&self) -> Option<(u32, u32)> {
        let (mut w, mut h) = (0, 0);
        unsafe {
            if !self.engine.HasVideo().as_bool() {
                return None;
            }
            self.engine.GetNativeVideoSize(Some(&mut w), Some(&mut h)).ok()?;
        }
        (w > 0 && h > 0).then_some((w, h))
    }

    // [LMF-08]
    fn shape(&self) -> Option<(f64, f64)> {
        let size = self.size()?;
        let (mut w, mut h) = (0, 0);
        let ok = unsafe { self.engine.GetVideoAspectRatio(Some(&mut w), Some(&mut h)) }.is_ok() && w > 0 && h > 0;
        Some(if ok { (w as f64, h as f64) } else { (size.0 as f64, size.1 as f64) })
    }

    // [LMF-06]
    fn fit(&self) {
        let mut r = RECT::default();
        unsafe {
            let _ = GetClientRect(self.screen, &mut r);
        }
        self.shared.size.store((r.right.max(0) as u64) << 32 | r.bottom.max(0) as u64, Ordering::Relaxed);
    }

    // [LMF-07]
    fn tracks(&self) -> Tracks {
        let sound = self
            .sounds()
            .into_iter()
            .enumerate()
            .map(|(n, i)| Track {
                id: i as i32,
                name: [self.text(i, &MF_SD_STREAM_NAME), self.text(i, &MF_SD_LANGUAGE)].into_iter().flatten().next().unwrap_or(format!("Piste {}", n + 1)),
                on: unsafe { self.more.GetStreamSelection(i) }.is_ok_and(|b| b.as_bool()),
            })
            .collect();
        Tracks { sound, words: Vec::new() }
    }

    fn sound(&self, id: i32) {
        unsafe {
            for i in self.sounds() {
                let _ = self.more.SetStreamSelection(i, i as i32 == id);
            }
            let _ = self.more.ApplyStreamSelections();
        }
    }

    fn words(&self, _: i32) {}

    // [LMF-09]
    fn facts(&self) -> Vec<(&'static str, String)> {
        let number = |k| unsafe { self.more.GetStatistics(k) }.map(|v| v.to_string()).unwrap_or_default();
        let kinds = (0..unsafe { self.more.GetNumberOfStreams() }.unwrap_or(0)).filter_map(|i| self.code(i)).collect::<Vec<_>>().join(", ");
        vec![
            ("Carte", self.card.clone()),
            ("Formats", kinds),
            ("Images affichées", self.shared.frames.load(Ordering::Relaxed).to_string()),
            ("Images perdues", number(MF_MEDIA_ENGINE_STATISTIC_FRAMES_DROPPED)),
            ("Erreur d’affichage", format!("{:#x}", self.shared.fault.load(Ordering::Relaxed))),
        ]
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
    }
}
