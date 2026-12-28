use std::ffi::c_void;

use shade_core::center::{Choice, Sound, Voice};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, PWSTR, Result};

const POLICY: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
const POLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

fn text(p: PWSTR) -> String {
    let s = unsafe { p.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
    s
}

fn devices() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn program(pid: u32) -> String {
    let mut b = [0u16; 1024];
    let mut n = b.len() as u32;
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(p);
        if ok { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() }
    }
}

// [MIX-01]
fn list(flow: EDataFlow) -> Result<Vec<Choice>> {
    unsafe {
        let e = devices()?;
        let now = e.GetDefaultAudioEndpoint(flow, eConsole).and_then(|d| d.GetId()).map(text).unwrap_or_default();
        let all = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
        let mut v = Vec::new();
        for i in 0..all.GetCount()? {
            let d = all.Item(i)?;
            let id = text(d.GetId()?);
            let name = d.OpenPropertyStore(STGM_READ).and_then(|s| s.GetValue(&PKEY_Device_FriendlyName)).map(|v| v.to_string()).unwrap_or_default();
            v.push(Choice { on: id == now, name, id });
        }
        Ok(v)
    }
}

// [MIX-02]
fn sessions() -> Result<Vec<(String, String, ISimpleAudioVolume)>> {
    unsafe {
        let m: IAudioSessionManager2 = devices()?.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
        let all = m.GetSessionEnumerator()?;
        let mut v = Vec::new();
        for i in 0..all.GetCount()? {
            let c: IAudioSessionControl2 = all.GetSession(i)?.cast()?;
            if c.GetState()? == AudioSessionStateExpired {
                continue;
            }
            let system = c.IsSystemSoundsSession() == HRESULT(0);
            let pid = c.GetProcessId().unwrap_or(0);
            if pid == std::process::id() {
                continue;
            }
            let path = if system { String::new() } else { program(pid) };
            if path.is_empty() && !system {
                continue;
            }
            let own = c.GetDisplayName().map(text).unwrap_or_default();
            let stem = path.rsplit('\\').next().unwrap_or_default();
            let stem = stem.strip_suffix(".exe").unwrap_or(stem);
            let name = match () {
                _ if system => "Sons de Windows".into(),
                _ if !own.is_empty() && !own.starts_with('@') => own,
                _ => shade_core::center::program(stem),
            };
            v.push((path, name, c.cast()?));
        }
        Ok(v)
    }
}

fn level(flow: EDataFlow) -> Result<IAudioEndpointVolume> {
    unsafe { devices()?.GetDefaultAudioEndpoint(flow, eConsole)?.Activate(CLSCTX_ALL, None) }
}

// [MIX-03]
pub fn read() -> Sound {
    let get = |f| level(f).and_then(|v| unsafe { Ok((v.GetMasterVolumeLevelScalar()?, v.GetMute()?.as_bool())) }).ok();
    let mut voices: Vec<Voice> = Vec::new();
    for (program, name, v) in sessions().unwrap_or_default() {
        if voices.iter().any(|o| o.program == program) {
            continue;
        }
        let (level, muted) = unsafe { (v.GetMasterVolume().unwrap_or(1.0), v.GetMute().is_ok_and(|m| m.as_bool())) };
        voices.push(Voice { program, name, level, muted });
    }
    voices.sort_by_key(|v| (v.program.is_empty(), v.name.to_lowercase()));
    Sound { output: get(eRender), input: get(eCapture), outputs: list(eRender).unwrap_or_default(), inputs: list(eCapture).unwrap_or_default(), voices }
}

// [MIX-04]
pub fn set(input: bool, to: f32) {
    if let Ok(v) = level(if input { eCapture } else { eRender }) {
        unsafe {
            let _ = v.SetMasterVolumeLevelScalar(to.clamp(0.0, 1.0), std::ptr::null());
            let _ = v.SetMute(false, std::ptr::null());
        }
    }
}

pub fn voice(program: &str, to: Option<f32>) {
    for (_, _, v) in sessions().unwrap_or_default().iter().filter(|s| s.0 == program) {
        unsafe {
            match to {
                Some(x) => {
                    let _ = v.SetMasterVolume(x.clamp(0.0, 1.0), std::ptr::null());
                    let _ = v.SetMute(false, std::ptr::null());
                }
                None => {
                    let m = v.GetMute().is_ok_and(|m| m.as_bool());
                    let _ = v.SetMute(!m, std::ptr::null());
                }
            }
        }
    }
}

// [MIX-05]
pub fn choose(id: &str) {
    type Set = unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT;
    unsafe {
        let Ok(u) = CoCreateInstance::<_, IUnknown>(&POLICY, None, CLSCTX_ALL) else { return };
        let mut p = std::ptr::null_mut();
        if u.query(&POLICY_CONFIG, &mut p).is_err() || p.is_null() {
            return;
        }
        let own = IUnknown::from_raw(p);
        let table = *(p as *const *const usize);
        let f: Set = std::mem::transmute(*table.add(13));
        let id = HSTRING::from(id);
        for role in [eConsole, eMultimedia, eCommunications] {
            let _ = f(own.as_raw(), PCWSTR(id.as_ptr()), role);
        }
    }
}
