use std::time::{Duration, Instant};

use shade_core::center::{Auth, Links, Paired, Wifi, profile};
use windows::Devices::Bluetooth::{BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationKind};
use windows::Devices::Radios::{Radio, RadioKind, RadioState};
use windows::Foundation::IReference;
use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, HANDLE};
use windows::Win32::NetworkManagement::WiFi::*;
use windows::core::{GUID, HSTRING, Interface, PCWSTR, Result, h};

use crate::casque;
use crate::sys::wide;

// [LIE-01]
fn radio(kind: RadioKind) -> Option<Radio> {
    Radio::GetRadiosAsync().ok()?.join().ok()?.into_iter().find(|r| r.Kind().is_ok_and(|k| k == kind))
}

fn state(kind: RadioKind) -> Option<bool> {
    radio(kind).map(|r| r.State().is_ok_and(|s| s == RadioState::On))
}

pub fn power(blue: bool) {
    let kind = if blue { RadioKind::Bluetooth } else { RadioKind::WiFi };
    let _ = Radio::RequestAccessAsync().and_then(|a| a.join());
    if let Some(r) = radio(kind) {
        let on = r.State().is_ok_and(|s| s == RadioState::On);
        let _ = r.SetStateAsync(if on { RadioState::Off } else { RadioState::On }).and_then(|a| a.join());
    }
}

// [LIE-02]
struct Wlan {
    handle: HANDLE,
    card: GUID,
}

struct Seen {
    wifi: Wifi,
    auth: DOT11_AUTH_ALGORITHM,
    tkip: bool,
}

impl Wlan {
    fn open() -> Option<Self> {
        unsafe {
            let (mut v, mut h) = (0, HANDLE::default());
            if WlanOpenHandle(2, None, &mut v, &mut h) != 0 {
                return None;
            }
            let mut w = Self { handle: h, card: GUID::zeroed() };
            let mut l = std::ptr::null_mut();
            if WlanEnumInterfaces(h, None, &mut l) != 0 || l.is_null() {
                return None;
            }
            let all = std::slice::from_raw_parts((*l).InterfaceInfo.as_ptr(), (*l).dwNumberOfItems as usize);
            let best = all.iter().find(|i| i.isState == wlan_interface_state_connected).or(all.first()).map(|i| i.InterfaceGuid);
            WlanFreeMemory(l.cast());
            w.card = best?;
            Some(w)
        }
    }

    fn list(&self) -> std::result::Result<Vec<Seen>, u32> {
        unsafe {
            let mut l = std::ptr::null_mut();
            let r = WlanGetAvailableNetworkList(self.handle, &self.card, 0, None, &mut l);
            if r != 0 || l.is_null() {
                return Err(r);
            }
            let mut v: Vec<Seen> = Vec::new();
            for n in std::slice::from_raw_parts((*l).Network.as_ptr(), (*l).dwNumberOfItems as usize) {
                let s = &n.dot11Ssid;
                let ssid = String::from_utf8_lossy(&s.ucSSID[..(s.uSSIDLength as usize).min(32)]).into_owned();
                if ssid.trim().is_empty() {
                    continue;
                }
                let new = Seen {
                    wifi: Wifi {
                        ssid,
                        profile: wide(&n.strProfileName),
                        signal: n.wlanSignalQuality.min(100),
                        secure: n.bSecurityEnabled.as_bool(),
                        known: n.dwFlags & 2 != 0,
                        on: n.dwFlags & 1 != 0,
                    },
                    auth: n.dot11DefaultAuthAlgorithm,
                    tkip: n.dot11DefaultCipherAlgorithm == DOT11_CIPHER_ALGO_TKIP,
                };
                match v.iter_mut().find(|o| o.wifi.ssid == new.wifi.ssid) {
                    Some(o) => {
                        if new.wifi.secure && !o.wifi.secure {
                            (o.auth, o.tkip) = (new.auth, new.tkip);
                        }
                        let (a, b) = (&mut o.wifi, new.wifi);
                        a.signal = a.signal.max(b.signal);
                        a.secure |= b.secure;
                        a.known |= b.known;
                        a.on |= b.on;
                        if a.profile.is_empty() {
                            a.profile = b.profile;
                        }
                    }
                    None => v.push(new),
                }
            }
            WlanFreeMemory(l.cast());
            v.sort_by_key(|s| (!s.wifi.on, !s.wifi.known, std::cmp::Reverse(s.wifi.signal)));
            Ok(v)
        }
    }

    fn forget(&self, name: &str) {
        unsafe { WlanDeleteProfile(self.handle, &self.card, &HSTRING::from(name), None) };
    }
}

impl Drop for Wlan {
    fn drop(&mut self) {
        unsafe { WlanCloseHandle(self.handle, None) };
    }
}

pub fn scan() {
    if let Some(w) = Wlan::open() {
        unsafe { WlanScan(w.handle, &w.card, None, None, None) };
    }
}

pub fn leave() {
    if let Some(w) = Wlan::open() {
        unsafe { WlanDisconnect(w.handle, &w.card, None) };
    }
}

// [LIE-03]
pub struct Joining {
    pub ssid: String,
    forget: bool,
    until: Instant,
}

pub fn join(ssid: &str, key: Option<&str>) -> Option<Joining> {
    let w = Wlan::open()?;
    let all = w.list().ok()?;
    let s = all.iter().find(|s| s.wifi.ssid == ssid)?;
    let (name, forget) = if key.is_none() && s.wifi.known {
        (s.wifi.profile.clone(), false)
    } else {
        let auth = match s.auth {
            DOT11_AUTH_ALGO_80211_OPEN if !s.wifi.secure => Auth::Open,
            DOT11_AUTH_ALGO_WPA_PSK => Auth::Wpa,
            DOT11_AUTH_ALGO_RSNA_PSK => Auth::Wpa2,
            DOT11_AUTH_ALGO_WPA3_SAE => Auth::Wpa3,
            _ => return None,
        };
        let xml = profile(ssid, key.unwrap_or_default(), auth, s.tkip)?;
        let mut why = 0;
        if unsafe { WlanSetProfile(w.handle, &w.card, 0, &HSTRING::from(xml), None, true, None, &mut why) } != 0 {
            return None;
        }
        (ssid.to_string(), !s.wifi.known)
    };
    let n = HSTRING::from(&name);
    let c = WLAN_CONNECTION_PARAMETERS {
        wlanConnectionMode: wlan_connection_mode_profile,
        strProfile: PCWSTR(n.as_ptr()),
        dot11BssType: dot11_BSS_type_any,
        ..Default::default()
    };
    if unsafe { WlanConnect(w.handle, &w.card, &c, None) } != 0 {
        if forget {
            w.forget(&name);
        }
        return None;
    }
    Some(Joining { ssid: ssid.into(), forget, until: Instant::now() + Duration::from_secs(20) })
}

// [LIE-06]
pub struct Turning {
    pub id: u128,
    pub on: bool,
    until: Instant,
}

pub fn turn(id: u128, on: bool) -> Option<Turning> {
    let v = casque::all().ok()?;
    let ok = v.iter().find(|h| h.container.to_u128() == id)?.turn(on);
    ok.then(|| Turning { id, on, until: Instant::now() + Duration::from_secs(15) })
}

// [LIE-04]
fn paired() -> Vec<Paired> {
    let on = h!("System.Devices.Aep.IsConnected");
    let kin = h!("System.Devices.Aep.ContainerId");
    let ask = |s: Result<HSTRING>| -> Result<Vec<Paired>> {
        let want: windows_collections::IIterable<HSTRING> = vec![on.clone(), kin.clone()].into();
        let all = DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&s?, &want)?.join()?;
        Ok(all
            .into_iter()
            .filter_map(|d| {
                let v = d.Properties().ok()?.Lookup(on).ok().and_then(|v| v.cast::<IReference<bool>>().ok()?.Value().ok());
                let c = d.Properties().ok()?.Lookup(kin).ok().and_then(|v| v.cast::<IReference<GUID>>().ok()?.Value().ok());
                Some(Paired { name: d.Name().ok()?.to_string(), on: v.unwrap_or(false), battery: None, sound: c.map(|c| c.to_u128()) })
            })
            .collect())
    };
    let mut v = ask(BluetoothDevice::GetDeviceSelectorFromPairingState(true)).unwrap_or_default();
    for d in ask(BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)).unwrap_or_default() {
        match v.iter_mut().find(|o| o.name == d.name) {
            Some(o) => {
                o.on |= d.on;
                o.sound = o.sound.or(d.sound);
            }
            None => v.push(d),
        }
    }
    v.retain(|d| !d.name.is_empty());
    let heard = casque::all().unwrap_or_default();
    v.iter_mut().for_each(|d| d.sound = d.sound.filter(|c| heard.iter().any(|h| h.container.to_u128() == *c)));
    if v.iter().any(|d| d.on) {
        for (name, p) in charges().unwrap_or_default() {
            if let Some(d) = v.iter_mut().find(|d| d.on && name.starts_with(&d.name)) {
                d.battery = Some(p.min(100));
            }
        }
    }
    v.sort_by_key(|d| (!d.on, d.name.to_lowercase()));
    v
}

fn charges() -> Result<Vec<(String, u8)>> {
    let key = h!("{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2");
    let want: windows_collections::IIterable<HSTRING> = vec![key.clone()].into();
    let filter = h!("System.Devices.DeviceInstanceId:~<\"BTH\"");
    let all = DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(filter, &want, DeviceInformationKind::Device)?.join()?;
    Ok(all
        .into_iter()
        .filter_map(|d| Some((d.Name().ok()?.to_string(), d.Properties().ok()?.Lookup(key).ok()?.cast::<IReference<u8>>().ok()?.Value().ok()?)))
        .collect())
}

// [LIE-05]
pub fn read(old: &Links, networks: bool, devices: bool, joining: &mut Option<Joining>, turning: &mut Option<Turning>) -> Links {
    let mut n = Links { failed: old.failed.clone(), mute: old.mute, ..Default::default() };
    if let Ok(p) = NetworkInformation::GetInternetConnectionProfile() {
        n.name = p.ProfileName().map(|s| s.to_string()).unwrap_or_default();
        n.online = p.GetNetworkConnectivityLevel().is_ok_and(|l| l == NetworkConnectivityLevel::InternetAccess);
        let id = p.NetworkAdapter().and_then(|a| a.NetworkAdapterId()).ok();
        let hosts = NetworkInformation::GetHostNames().map(|h| h.into_iter().collect::<Vec<_>>()).unwrap_or_default();
        let own = hosts.iter().find(|h| {
            let on = h.IPInformation().and_then(|i| i.NetworkAdapter()).and_then(|a| a.NetworkAdapterId()).ok();
            on.is_some() && on == id && h.RawName().is_ok_and(|r| r.to_string().contains('.'))
        });
        n.address = own.and_then(|h| h.RawName().ok()).map(|s| s.to_string()).unwrap_or_default();
    }
    (n.wifi, n.blue) = (state(RadioKind::WiFi), state(RadioKind::Bluetooth));
    if networks && n.wifi == Some(true) {
        match Wlan::open().map(|w| w.list()) {
            Some(Ok(v)) => n.networks = v.into_iter().map(|s| s.wifi).take(30).collect(),
            Some(Err(e)) => n.blocked = e == ERROR_ACCESS_DENIED.0,
            None => {}
        }
    }
    if let Some(j) = joining {
        if n.networks.iter().any(|w| w.on && w.ssid == j.ssid) {
            n.failed = None;
            *joining = None;
        } else if Instant::now() > j.until {
            if j.forget
                && let Some(w) = Wlan::open()
            {
                w.forget(&j.ssid);
            }
            n.failed = Some(j.ssid.clone());
            *joining = None;
        }
    }
    n.joining = joining.as_ref().map(|j| j.ssid.clone());
    n.paired = if (devices || turning.is_some()) && n.blue == Some(true) { paired() } else { Vec::new() };
    if let Some(t) = turning {
        if n.paired.iter().any(|p| p.sound == Some(t.id) && p.on == t.on) {
            n.mute = None;
            *turning = None;
        } else if Instant::now() > t.until {
            n.mute = Some(t.id);
            *turning = None;
        }
    }
    n.turning = turning.as_ref().map(|t| t.id);
    n
}
