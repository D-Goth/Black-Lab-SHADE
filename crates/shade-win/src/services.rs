use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use shade_core::config::Config;
use shade_core::feeds::{self, Headline, Place};
use shade_core::modules::{Remote, Snapshot};
use windows::Win32::Networking::WinHttp::*;
use windows::core::{Error, HRESULT, HSTRING, PCWSTR, PWSTR, Result, w};

const LIMIT: usize = 3 << 20;

// [SVC-01]
struct Handle(*mut std::ffi::c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn handle(p: *mut std::ffi::c_void) -> Result<Handle> {
    if p.is_null() { Err(Error::from_thread()) } else { Ok(Handle(p)) }
}

// [SVC-02]
pub fn get(url: &str) -> Result<Vec<u8>> {
    let u: Vec<u16> = url.encode_utf16().collect();
    let mut p = URL_COMPONENTS {
        dwStructSize: size_of::<URL_COMPONENTS>() as u32,
        dwHostNameLength: u32::MAX,
        dwUrlPathLength: u32::MAX,
        dwExtraInfoLength: u32::MAX,
        ..Default::default()
    };
    unsafe {
        WinHttpCrackUrl(&u, 0, &mut p)?;
        let part = |s: PWSTR, n: u32| if s.is_null() { String::new() } else { String::from_utf16_lossy(std::slice::from_raw_parts(s.0, n as usize)) };
        let host = HSTRING::from(part(p.lpszHostName, p.dwHostNameLength));
        let path = HSTRING::from(format!("{}{}", part(p.lpszUrlPath, p.dwUrlPathLength), part(p.lpszExtraInfo, p.dwExtraInfoLength)));
        let s = handle(WinHttpOpen(w!("Mozilla/5.0 (compatible; SHADE)"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(s.0, 8000, 8000, 10_000, 15_000)?;
        let c = handle(WinHttpConnect(s.0, &host, p.nPort, 0))?;
        let flags = if p.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        let r = handle(WinHttpOpenRequest(c.0, w!("GET"), &path, PCWSTR::null(), PCWSTR::null(), std::ptr::null(), flags))?;
        let zip = (WINHTTP_DECOMPRESSION_FLAG_GZIP | WINHTTP_DECOMPRESSION_FLAG_DEFLATE).to_ne_bytes();
        let _ = WinHttpSetOption(Some(r.0), WINHTTP_OPTION_DECOMPRESSION, Some(&zip));
        WinHttpSendRequest(r.0, None, None, 0, 0, 0)?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut())?;
        let (mut code, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(
            r.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut code).cast()),
            &mut n,
            std::ptr::null_mut(),
        )?;
        if code != 200 {
            return Err(Error::new(HRESULT(0x8019_0000_u32 as i32 | code as i32), format!("réponse {code}")));
        }
        let mut out = Vec::new();
        let mut buf = [0u8; 16384];
        loop {
            let mut got = 0;
            WinHttpReadData(r.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut got)?;
            if got == 0 || out.len() > LIMIT {
                return Ok(out);
            }
            out.extend_from_slice(&buf[..got as usize]);
        }
    }
}

// [SVC-03]
pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

// [SVC-04]
struct Due {
    at: Option<Instant>,
}

impl Due {
    fn ready(&self) -> bool {
        self.at.is_none_or(|t| Instant::now() >= t)
    }
    fn next(&mut self, ok: bool, minutes: u32) {
        self.at = Some(Instant::now() + Duration::from_secs(if ok { minutes as u64 * 60 } else { 90 }));
    }
}

// [SVC-05]
pub fn start(snap: Arc<Mutex<Snapshot>>, cfg: Arc<Mutex<Config>>) {
    thread::spawn(move || {
        let mut due = [const { Due { at: None } }; 4];
        let mut seen = Config::default();
        let mut place: Option<Place> = None;
        loop {
            let Ok(c) = cfg.lock().map(|c| c.clone()) else { return };
            if c.meteo != seen.meteo {
                (due[0].at, place) = (None, None);
            }
            if c.rss != seen.rss {
                due[1].at = None;
            }
            if c.bourse != seen.bourse {
                due[2].at = None;
            }
            if c.ip_externe != seen.ip_externe {
                due[3].at = None;
            }
            seen = c;
            weather(&snap, &seen, &mut place, &mut due[0]);
            news(&snap, &seen, &mut due[1]);
            quotes(&snap, &seen, &mut due[2]);
            address(&snap, &seen, &mut due[3]);
            thread::sleep(Duration::from_secs(1));
        }
    });
}

fn put(snap: &Mutex<Snapshot>, f: impl FnOnce(&mut Snapshot)) {
    if let Ok(mut s) = snap.lock() {
        f(&mut s);
    }
}

fn settle<T>(slot: &mut Remote<T>, v: Option<T>) -> bool {
    match v {
        Some(v) => {
            *slot = Remote::Ready(v);
            true
        }
        None => {
            if !matches!(slot, Remote::Ready(_)) {
                *slot = Remote::Failed;
            }
            false
        }
    }
}

// [SVC-06]
fn weather(snap: &Mutex<Snapshot>, c: &Config, place: &mut Option<Place>, due: &mut Due) {
    let city = c.meteo.ville.trim();
    if city.is_empty() {
        return put(snap, |s| s.weather = Remote::Unset);
    }
    if !due.ready() {
        return;
    }
    if place.is_none() {
        put(snap, |s| s.weather = Remote::Loading);
        let u = format!("https://geocoding-api.open-meteo.com/v1/search?count=1&language=fr&name={}", encode(city));
        *place = get(&u).ok().and_then(|b| feeds::parse_place(&b).ok());
    }
    let f = place.as_ref().and_then(|p| {
        let u = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=5",
            p.latitude, p.longitude
        );
        feeds::parse_forecast(&get(&u).ok()?).ok()
    });
    let mut ok = false;
    put(snap, |s| ok = settle(&mut s.weather, f));
    due.next(ok, 15);
}

// [SVC-07]
fn news(snap: &Mutex<Snapshot>, c: &Config, due: &mut Due) {
    if c.rss.flux.is_empty() {
        return put(snap, |s| s.news = Remote::Unset);
    }
    if !due.ready() {
        return;
    }
    let all: Vec<Vec<Headline>> = c.rss.flux.iter().filter_map(|u| feeds::parse_feed(&get(u).ok()?, 12).ok()).collect();
    let most = all.iter().map(Vec::len).max().unwrap_or(0);
    let mixed: Vec<Headline> = (0..most).flat_map(|i| all.iter().filter_map(move |f| f.get(i).cloned())).collect();
    let mut ok = false;
    put(snap, |s| {
        ok = settle(&mut s.news, (!mixed.is_empty()).then_some(mixed));
    });
    due.next(ok, c.rss.minutes);
}

// [SVC-08]
fn quotes(snap: &Mutex<Snapshot>, c: &Config, due: &mut Due) {
    if c.bourse.valeurs.is_empty() {
        return put(snap, |s| s.quotes = Remote::Unset);
    }
    if !due.ready() {
        return;
    }
    let v: Vec<_> = c
        .bourse
        .valeurs
        .iter()
        .filter_map(|s| feeds::parse_quote(&get(&format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range=1d&interval=15m", encode(s))).ok()?).ok())
        .collect();
    let mut ok = false;
    put(snap, |s| ok = settle(&mut s.quotes, (!v.is_empty()).then_some(v)));
    due.next(ok, c.bourse.minutes);
}

// [SVC-09]
fn address(snap: &Mutex<Snapshot>, c: &Config, due: &mut Due) {
    if !c.ip_externe {
        return put(snap, |s| s.ip_public = Remote::Unset);
    }
    if !due.ready() {
        return;
    }
    let ip = get("https://api.ipify.org").ok().and_then(|b| String::from_utf8(b).ok()).filter(|t| t.parse::<std::net::IpAddr>().is_ok());
    let mut ok = false;
    put(snap, |s| ok = settle(&mut s.ip_public, ip));
    due.next(ok, 30);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caracteres_reserves_encodes() {
        assert_eq!(encode("Saint-Étienne & co"), "Saint-%C3%89tienne%20%26%20co");
        assert_eq!(encode("^FCHI"), "%5EFCHI");
    }

    #[test]
    #[ignore = "demande un accès à internet"]
    fn services_en_ligne() {
        let place = feeds::parse_place(&get("https://geocoding-api.open-meteo.com/v1/search?count=1&language=fr&name=Paris").unwrap()).unwrap();
        let u = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,weather_code&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=5",
            place.latitude, place.longitude
        );
        println!("{:?}", feeds::parse_forecast(&get(&u).unwrap()).unwrap());
        println!("{:?}", feeds::parse_feed(&get("https://blog.rust-lang.org/feed.xml").unwrap(), 2).unwrap());
        println!("{:?}", feeds::parse_quote(&get("https://query1.finance.yahoo.com/v8/finance/chart/%5EFCHI?range=1d&interval=15m").unwrap()).unwrap());
    }
}
