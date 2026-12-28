use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use shade_win::audio::{Source, Volume};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::NetworkManagement::IpHelper::{GetBestInterface, GetIfEntry2, IF_TYPE_IEEE80211, MIB_IF_ROW2};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::UI::WindowsAndMessaging::{IsWindow, PostMessageW};

use super::app::WAKE;

// [ETA-01]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Net {
    #[default]
    Off,
    Wired,
    Wifi,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Status {
    pub volume: Option<(u32, bool)>,
    pub net: Net,
    pub battery: Option<(u8, bool)>,
}

// [ETA-02]
fn read() -> Status {
    let mut p = SYSTEM_POWER_STATUS::default();
    let battery = unsafe { GetSystemPowerStatus(&mut p) }
        .ok()
        .and_then(|_| (p.BatteryFlag & 128 == 0 && p.BatteryLifePercent <= 100).then_some((p.BatteryLifePercent, p.ACLineStatus == 1)));
    let mut i = 0;
    let mut row = MIB_IF_ROW2::default();
    let net = unsafe {
        if GetBestInterface(0x0101_0101, &mut i) != 0 {
            Net::Off
        } else {
            row.InterfaceIndex = i;
            let ok = GetIfEntry2(&mut row).is_ok();
            if ok && row.Type == IF_TYPE_IEEE80211 { Net::Wifi } else { Net::Wired }
        }
    };
    Status { volume: Volume::read(Source::Output).map(|(v, m)| ((v * 100.0).round() as u32, m)), net, battery }
}

// [ETA-03]
pub fn start(h: HWND) -> Receiver<Status> {
    let (tx, rx) = channel();
    let h = h.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut last = None;
        while unsafe { IsWindow(Some(HWND(h as *mut _))) }.as_bool() {
            let s = read();
            if last != Some(s) {
                last = Some(s);
                if tx.send(s).is_err() {
                    return;
                }
                let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
            }
            std::thread::sleep(Duration::from_millis(1000));
        }
    });
    rx
}
