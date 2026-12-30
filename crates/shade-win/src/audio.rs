use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use shade_core::spectrum::{Analyzer, BULLSEYE, Levels, Tuning, VOX, VOX_FAST, VOX_SLOW};
use windows::Win32::Foundation::HWND;
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, AUDIO_VOLUME_NOTIFICATION_DATA, EDataFlow, IAudioCaptureClient,
    IAudioClient, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, WAVEFORMATEXTENSIBLE, eCapture, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::UI::WindowsAndMessaging::IsWindow;
use windows::core::{Result, implement};

use crate::bus;
use crate::tempo::{self, Tempo};

const TUNINGS: [Tuning; 4] = [BULLSEYE, VOX_FAST, VOX_SLOW, VOX];

// [AUD-01]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Output,
    Input,
}

impl Source {
    fn flow(self) -> EDataFlow {
        if self == Source::Output { eRender } else { eCapture }
    }
}

// [AUD-02]
pub struct Meter {
    levels: Arc<Mutex<[Levels; 4]>>,
    pub active: Arc<AtomicBool>,
}

impl Meter {
    pub fn start(src: Source, loud: Arc<AtomicBool>) -> Self {
        let m = Self { levels: Arc::default(), active: Arc::new(AtomicBool::new(false)) };
        let (l, a) = (m.levels.clone(), m.active.clone());
        thread::spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            tempo::listening();
            while Arc::strong_count(&a) > 1 {
                if a.load(Ordering::Relaxed) {
                    let _ = listen(src, &l, &a, &loud);
                    if let Ok(mut g) = l.lock() {
                        *g = Default::default();
                    }
                }
                thread::sleep(Duration::from_millis(700));
            }
        });
        m
    }

    // [AUD-03]
    pub fn levels(&self, src: Source, variant: usize) -> Levels {
        let i = match (src, variant) {
            (_, 0 | 1) => 0,
            (Source::Output, 2) => 1,
            (Source::Output, _) => 2,
            (Source::Input, _) => 3,
        };
        self.levels.lock().map(|l| l[i]).unwrap_or_default()
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        self.active.store(false, Ordering::Relaxed);
    }
}

// [AUD-04]
fn device(src: Source) -> Result<IMMDevice> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        e.GetDefaultAudioEndpoint(src.flow(), eConsole)
    }
}

fn device_id(d: &IMMDevice) -> Result<String> {
    unsafe {
        let p = d.GetId()?;
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(s)
    }
}

// [AUD-05]
#[derive(Clone, Copy)]
struct Format {
    rate: f32,
    channels: usize,
    bytes: usize,
    float: bool,
}

unsafe fn format_of(p: *const WAVEFORMATEX) -> Format {
    let f = unsafe { p.read_unaligned() };
    let tag = if f.wFormatTag == 0xFFFE {
        let e = unsafe { (p as *const WAVEFORMATEXTENSIBLE).read_unaligned() };
        let g = e.SubFormat;
        g.data1 as u16
    } else {
        f.wFormatTag
    };
    Format { rate: f.nSamplesPerSec as f32, channels: f.nChannels.max(1) as usize, bytes: f.wBitsPerSample as usize / 8, float: tag == 3 }
}

// [AUD-06]
fn sample(b: &[u8], f: Format) -> f32 {
    match (f.float, b) {
        (true, [a, b, c, d]) => f32::from_le_bytes([*a, *b, *c, *d]),
        (false, [a, b]) => i16::from_le_bytes([*a, *b]) as f32 / 32768.0,
        (false, [a, b, c]) => i32::from_le_bytes([0, *a, *b, *c]) as f32 / 2_147_483_648.0,
        (false, [a, b, c, d]) => i32::from_le_bytes([*a, *b, *c, *d]) as f32 / 2_147_483_648.0,
        _ => 0.0,
    }
}

// [AUD-07]
fn listen(src: Source, out: &Mutex<[Levels; 4]>, active: &AtomicBool, loud: &AtomicBool) -> Result<()> {
    let dev = device(src)?;
    let id = device_id(&dev)?;
    let (client, cap, fmt) = unsafe {
        let c: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
        let wf = c.GetMixFormat()?;
        let fmt = format_of(wf);
        let flags = if src == Source::Output { AUDCLNT_STREAMFLAGS_LOOPBACK } else { 0 };
        let r = c.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 2_000_000, 0, wf, None);
        CoTaskMemFree(Some(wf as *const _));
        r?;
        let cap: IAudioCaptureClient = c.GetService()?;
        c.Start()?;
        (c, cap, fmt)
    };
    let tempo = Tempo::default();
    let mut an = Analyzer::default();
    let mut lv = [Levels::default(); 4];
    let (mut last, mut heard, mut checked) = (Instant::now(), Instant::now(), Instant::now());
    let r = loop {
        tempo.wait(Duration::from_millis(8));
        if !active.load(Ordering::Relaxed) {
            break Ok(());
        }
        match drain(&cap, &mut an, fmt) {
            Ok(true) => heard = Instant::now(),
            Ok(false) => {}
            Err(e) => break Err(e),
        }
        let dt = last.elapsed().as_secs_f32() * 1000.0;
        last = Instant::now();
        let quiet = heard.elapsed() > Duration::from_millis(120);
        if !quiet {
            loud.store(true, Ordering::Relaxed);
            an.analyze();
        } else if lv.iter().all(Levels::silent) {
            thread::sleep(Duration::from_millis(40));
        }
        for (l, t) in lv.iter_mut().zip(&TUNINGS) {
            l.follow(if quiet { [0.0; 7] } else { an.bands(t, fmt.rate) }, t, dt);
        }
        if let Ok(mut g) = out.lock() {
            *g = lv;
        }
        if checked.elapsed() > Duration::from_secs(3) {
            checked = Instant::now();
            if device(src).and_then(|d| device_id(&d)).is_ok_and(|n| n != id) {
                break Ok(());
            }
        }
    };
    let _ = unsafe { client.Stop() };
    r
}

// [AUD-08]
fn drain(cap: &IAudioCaptureClient, an: &mut Analyzer, f: Format) -> Result<bool> {
    let mut heard = false;
    unsafe {
        while cap.GetNextPacketSize()? > 0 {
            let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
            cap.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
            if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 && !data.is_null() && f.bytes > 0 {
                let raw = std::slice::from_raw_parts(data, frames as usize * f.channels * f.bytes);
                let mut peak = 0.0f32;
                an.push(raw.chunks_exact(f.channels * f.bytes).map(|fr| {
                    let v = fr.chunks_exact(f.bytes).map(|s| sample(s, f)).sum::<f32>() / f.channels as f32;
                    peak = peak.max(v.abs());
                    v
                }));
                heard |= peak > 1e-5;
            }
            cap.ReleaseBuffer(frames)?;
        }
    }
    Ok(heard)
}

// [AUD-09]
pub struct Volume;

impl Volume {
    fn endpoint(src: Source) -> Result<IAudioEndpointVolume> {
        unsafe { device(src)?.Activate(CLSCTX_ALL, None) }
    }

    pub fn read(src: Source) -> Option<(f32, bool)> {
        let e = Self::endpoint(src).ok()?;
        unsafe { Some((e.GetMasterVolumeLevelScalar().ok()?, e.GetMute().ok()?.as_bool())) }
    }

    pub fn step(src: Source, d: f32) {
        touch();
        if let Ok(e) = Self::endpoint(src) {
            unsafe {
                let v = e.GetMasterVolumeLevelScalar().unwrap_or(0.0);
                let _ = e.SetMasterVolumeLevelScalar((v + d).clamp(0.0, 1.0), std::ptr::null());
                let _ = e.SetMute(false, std::ptr::null());
            }
        }
    }

    pub fn toggle(src: Source) {
        touch();
        if let Ok(e) = Self::endpoint(src) {
            unsafe {
                if let Ok(m) = e.GetMute() {
                    let _ = e.SetMute(!m.as_bool(), std::ptr::null());
                }
            }
        }
    }
}

static TOUCHED: Mutex<Option<Instant>> = Mutex::new(None);

// [AUD-10]
fn touch() {
    if let Ok(mut t) = TOUCHED.lock() {
        *t = Some(Instant::now());
    }
}

pub fn ours() -> bool {
    TOUCHED.lock().is_ok_and(|t| t.is_some_and(|t| t.elapsed() < Duration::from_millis(600)))
}

// [AUD-11]
#[implement(IAudioEndpointVolumeCallback)]
struct Ear {
    hwnd: isize,
    msg: u32,
}

impl IAudioEndpointVolumeCallback_Impl for Ear_Impl {
    fn OnNotify(&self, p: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        if let Some(d) = unsafe { p.as_ref() } {
            bus::post(self.hwnd, self.msg, (d.fMasterVolume * 100.0).round() as usize, d.bMuted.as_bool() as isize);
        }
        Ok(())
    }
}

pub fn overhear(hwnd: isize, msg: u32) {
    thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let ear: IAudioEndpointVolumeCallback = Ear { hwnd, msg }.into();
        let mut held: Option<(String, IAudioEndpointVolume)> = None;
        while IsWindow(Some(HWND(hwnd as *mut _))).as_bool() {
            let id = device(Source::Output).and_then(|d| device_id(&d)).unwrap_or_default();
            if held.as_ref().is_none_or(|h| h.0 != id) {
                if let Some((_, e)) = held.take() {
                    let _ = e.UnregisterControlChangeNotify(&ear);
                }
                held = Volume::endpoint(Source::Output).ok().filter(|e| e.RegisterControlChangeNotify(&ear).is_ok()).map(|e| (id, e));
            }
            thread::sleep(Duration::from_secs(2));
        }
        if let Some((_, e)) = held {
            let _ = e.UnregisterControlChangeNotify(&ear);
        }
    });
}
