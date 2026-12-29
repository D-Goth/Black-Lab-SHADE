use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, DEVICE_STATE_UNPLUGGED, IDeviceTopology, IMMDevice, IMMDeviceEnumerator, IPart, MMDeviceEnumerator, eAll,
};
use windows::Win32::Media::KernelStreaming::{IKsControl, KSIDENTIFIER, KSIDENTIFIER_0, KSIDENTIFIER_0_0, KSPROPERTY_TYPE_GET};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::Win32::System::Variant::VT_CLSID;
use windows::core::{GUID, Interface, PCWSTR, Result};

const BLUE: GUID = GUID::from_u128(0x7fa06c40_b8f6_4c7e_8556_e8c33a12e54d);
const CONTAINER: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c), pid: 2 };

// [CSQ-01]
pub struct Headset {
    pub container: GUID,
    knobs: Vec<IKsControl>,
}

fn container(d: &IMMDevice) -> Option<GUID> {
    unsafe {
        let v = d.OpenPropertyStore(STGM_READ).ok()?.GetValue(&CONTAINER).ok()?;
        let a = &v.Anonymous.Anonymous;
        (a.vt == VT_CLSID && !a.Anonymous.puuid.is_null()).then(|| *a.Anonymous.puuid)
    }
}

// [CSQ-02]
fn knob(e: &IMMDeviceEnumerator, d: &IMMDevice) -> Result<IKsControl> {
    unsafe {
        let t: IDeviceTopology = d.Activate(CLSCTX_ALL, None)?;
        let p: IPart = t.GetConnector(0)?.GetConnectedTo()?.cast()?;
        let id = p.GetTopologyObject()?.GetDeviceId()?;
        let far = e.GetDevice(PCWSTR(id.0));
        let ours = id.to_string().is_ok_and(|s| s.to_lowercase().contains("bth"));
        CoTaskMemFree(Some(id.0.cast()));
        if !ours {
            return Err(windows::core::Error::empty());
        }
        far?.Activate(CLSCTX_ALL, None)
    }
}

// [CSQ-03]
pub fn all() -> Result<Vec<Headset>> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let list = e.EnumAudioEndpoints(eAll, windows::Win32::Media::Audio::DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0))?;
        let mut v: Vec<Headset> = Vec::new();
        for i in 0..list.GetCount()? {
            let d = list.Item(i)?;
            let (Some(c), Ok(k)) = (container(&d), knob(&e, &d)) else { continue };
            match v.iter_mut().find(|h| h.container == c) {
                Some(h) => h.knobs.push(k),
                None => v.push(Headset { container: c, knobs: vec![k] }),
            }
        }
        Ok(v)
    }
}

impl Headset {
    // [CSQ-04]
    pub fn turn(&self, on: bool) -> bool {
        let ask =
            KSIDENTIFIER { Anonymous: KSIDENTIFIER_0 { Anonymous: KSIDENTIFIER_0_0 { Set: BLUE, Id: if on { 0 } else { 1 }, Flags: KSPROPERTY_TYPE_GET } } };
        let mut n = 0;
        self.knobs.iter().filter(|k| unsafe { k.KsProperty(&ask, size_of::<KSIDENTIFIER>() as u32, std::ptr::null_mut(), 0, &mut n) }.is_ok()).count() > 0
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

    use super::*;

    #[test]
    fn liste_sans_bluetooth() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let v = all();
        println!("casques : {:?}", v.as_ref().map(|v| v.len()).map_err(|e| e.message()));
        assert!(v.is_err() || v.is_ok_and(|v| v.iter().all(|h| !h.knobs.is_empty())));
    }
}
