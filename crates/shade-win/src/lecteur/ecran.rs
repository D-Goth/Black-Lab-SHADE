use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use shade_win::bus;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Media::MediaFoundation::{IMFMediaEngine, MFARGB};
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::core::{IUnknown, Interface, Result};

use super::GONE;

const FLAGS: DXGI_SWAP_CHAIN_FLAG = DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT;

// [LEI-01]
fn make(kind: D3D_DRIVER_TYPE, flags: D3D11_CREATE_DEVICE_FLAG) -> Result<ID3D11Device> {
    let mut d = None;
    unsafe {
        D3D11CreateDevice(None, kind, HMODULE::default(), flags | D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d), None, None)?;
        let d: ID3D11Device = d.ok_or(E_POINTER)?;
        let _ = d.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
        Ok(d)
    }
}

pub fn device() -> Result<ID3D11Device> {
    make(D3D_DRIVER_TYPE_HARDWARE, D3D11_CREATE_DEVICE_VIDEO_SUPPORT)
        .or_else(|_| make(D3D_DRIVER_TYPE_WARP, D3D11_CREATE_DEVICE_VIDEO_SUPPORT))
        .or_else(|_| make(D3D_DRIVER_TYPE_WARP, D3D11_CREATE_DEVICE_FLAG(0)))
}

pub fn card(d: &ID3D11Device) -> String {
    let name = || unsafe { Ok::<_, windows::core::Error>(d.cast::<IDXGIDevice>()?.GetAdapter()?.GetDesc()?.Description) };
    name().map(|n| shade_win::sys::wide(&n)).unwrap_or_default()
}

// [LEI-02]
#[derive(Default)]
pub struct Shared {
    pub stop: AtomicBool,
    pub size: AtomicU64,
    pub frames: AtomicU32,
    pub fault: AtomicU32,
}

struct Chain {
    swap: IDXGISwapChain2,
    turn: HANDLE,
    size: (u32, u32),
}

impl Drop for Chain {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.turn) };
    }
}

impl Chain {
    // [LEI-03]
    fn new(d: &ID3D11Device, screen: HWND, size: (u32, u32)) -> Result<Self> {
        unsafe {
            let f: IDXGIFactory2 = d.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: size.0,
                Height: size.1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 3,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                Flags: FLAGS.0 as u32,
                ..Default::default()
            };
            let s = f.CreateSwapChainForHwnd(&d.cast::<IUnknown>()?, screen, &desc, None, None::<&IDXGIOutput>)?;
            let _ = f.MakeWindowAssociation(screen, DXGI_MWA_NO_ALT_ENTER | DXGI_MWA_NO_WINDOW_CHANGES);
            let swap: IDXGISwapChain2 = s.cast()?;
            swap.SetMaximumFrameLatency(1)?;
            Ok(Self { turn: swap.GetFrameLatencyWaitableObject(), swap, size })
        }
    }

    // [LEI-04]
    fn show(&mut self, e: &IMFMediaEngine, size: (u32, u32)) -> Result<()> {
        unsafe {
            if size != self.size {
                self.swap.ResizeBuffers(0, size.0, size.1, DXGI_FORMAT_UNKNOWN, FLAGS)?;
                self.size = size;
            }
            let t: ID3D11Texture2D = self.swap.GetBuffer(0)?;
            let r = RECT { left: 0, top: 0, right: size.0 as i32, bottom: size.1 as i32 };
            let black = MFARGB { rgbAlpha: 255, ..Default::default() };
            e.TransferVideoFrame(&t, None, &r, Some(&black))?;
            self.swap.Present(1, DXGI_PRESENT(0)).ok()
        }
    }
}

struct Work {
    engine: IMFMediaEngine,
    device: ID3D11Device,
    screen: isize,
    main: isize,
    shared: Arc<Shared>,
}

unsafe impl Send for Work {}

// [LEI-05]
pub fn start(engine: IMFMediaEngine, device: ID3D11Device, screen: HWND, main: HWND, shared: Arc<Shared>) {
    let w = Work { engine, device, screen: screen.0 as isize, main: main.0 as isize, shared };
    std::thread::spawn(move || run(w));
}

fn run(w: Work) {
    let w = w;
    let mut chain: Option<Chain> = None;
    let mut ready = false;
    while !w.shared.stop.load(Ordering::Relaxed) {
        let s = w.shared.size.load(Ordering::Relaxed);
        let size = ((s >> 32) as u32, s as u32);
        if size.0 < 2 || size.1 < 2 || !unsafe { w.engine.HasVideo() }.as_bool() {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        let (fresh, late) = next(&w.engine, chain.as_ref().is_none_or(|c| c.size != size));
        if !fresh && !(late && ready) {
            std::thread::sleep(Duration::from_millis(3));
            continue;
        }
        ready |= fresh;
        let r = match &mut chain {
            Some(c) => {
                unsafe { WaitForSingleObject(c.turn, 100) };
                c.show(&w.engine, size)
            }
            None => Chain::new(&w.device, HWND(w.screen as *mut _), size).and_then(|c| chain.insert(c).show(&w.engine, size)),
        };
        match r {
            Ok(()) => {
                w.shared.frames.fetch_add(fresh as u32, Ordering::Relaxed);
            }
            Err(e) => {
                w.shared.fault.store(e.code().0 as u32, Ordering::Relaxed);
                chain = None;
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
    drop(chain);
    let _ = unsafe { w.engine.Shutdown() };
    bus::post(w.main, GONE, w.screen as usize, 0);
}

// [LEI-06]
fn next(e: &IMFMediaEngine, late: bool) -> (bool, bool) {
    let mut at = 0;
    (unsafe { (Interface::vtable(e).OnVideoStreamTick)(e.as_raw(), &mut at) } == S_OK, late)
}
