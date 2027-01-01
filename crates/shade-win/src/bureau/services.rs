use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::Life;
use shade_core::config::{Config, Kind, from_symbol};
use shade_core::feeds::{self, Headline, Place, Quote};
use shade_core::modules::{Remote, Snapshot};
use shade_core::moon::{self, Spot};
use shade_core::watch::{Health, Probe, Site, Target, Watch, judge, probe};
use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows::Win32::Globalization::GetUserDefaultGeoName;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::System::Time::{
    DYNAMIC_TIME_ZONE_INFORMATION, FileTimeToSystemTime, GetDynamicTimeZoneInformation, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTimeEx,
};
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
struct Reply {
    code: u32,
    body: Handle,
    _link: Handle,
    _session: Handle,
}

fn request(url: &str) -> Result<Reply> {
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
        Ok(Reply { code, body: r, _link: c, _session: s })
    }
}

pub fn get(url: &str) -> Result<Vec<u8>> {
    fetch(url, LIMIT)
}

pub fn fetch(url: &str, most: usize) -> Result<Vec<u8>> {
    let r = request(url)?;
    if r.code != 200 {
        return Err(Error::new(HRESULT(0x8019_0000_u32 as i32 | r.code as i32), format!("réponse {}", r.code)));
    }
    unsafe {
        let mut out = Vec::new();
        let mut buf = [0u8; 16384];
        loop {
            let mut got = 0;
            WinHttpReadData(r.body.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut got)?;
            if got == 0 || out.len() > most {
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
pub fn start(snap: Arc<Mutex<Snapshot>>, cfg: Arc<Mutex<Config>>, life: Life) {
    let (s, c) = (snap.clone(), cfg.clone());
    thread::spawn(move || sites(&s, &c, life));
    thread::spawn(move || {
        let mut due = [const { Due { at: None } }; 4];
        let mut seen = Config::default();
        let mut place: Option<Place> = None;
        let mut sky = None;
        while life.on() {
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
            heavens(&snap, &seen, place.as_ref(), &mut sky);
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

// [SVC-12]
fn zone() -> (String, String) {
    let (mut z, mut land) = (DYNAMIC_TIME_ZONE_INFORMATION::default(), [0u16; 16]);
    unsafe {
        GetDynamicTimeZoneInformation(&mut z);
        GetUserDefaultGeoName(&mut land);
    }
    let text = |v: &[u16]| String::from_utf16_lossy(v.split(|c| *c == 0).next().unwrap_or_default());
    (text(&z.TimeZoneKeyName), text(&land))
}

// [SVC-13]
fn offset(t: i64) -> i64 {
    const EPOCH: i64 = 11_644_473_600;
    let ticks = ((t + EPOCH) * 10_000_000) as u64;
    let file = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let (mut utc, mut local, mut back) = (SYSTEMTIME::default(), SYSTEMTIME::default(), FILETIME::default());
    let ok = unsafe {
        FileTimeToSystemTime(&file, &mut utc).is_ok()
            && SystemTimeToTzSpecificLocalTimeEx(None, &utc, &mut local).is_ok()
            && SystemTimeToFileTime(&local, &mut back).is_ok()
    };
    let moved = (back.dwHighDateTime as u64) << 32 | back.dwLowDateTime as u64;
    if ok { (moved as i64 - ticks as i64) / 10_000_000 } else { 0 }
}

// [SVC-14]
fn heavens(snap: &Mutex<Snapshot>, c: &Config, place: Option<&Place>, last: &mut Option<(u64, Spot)>) {
    if !c.modules.iter().any(|p| p.visible && matches!(p.module, Kind::Moon | Kind::Buddy)) {
        *last = None;
        return;
    }
    let now = shade_win::assist::now();
    let (zone, land) = zone();
    let own = place.filter(|p| moon::shares(&p.timezone, &zone)).map(|p| Spot { city: p.name.clone(), latitude: p.latitude, longitude: p.longitude });
    let Some(spot) = own.or_else(|| moon::spot(&zone, &land)) else {
        *last = None;
        return put(snap, |s| s.heaven = Remote::Unset);
    };
    if last.as_ref().is_some_and(|(t, s)| *t == now / 60 && *s == spot) {
        return;
    }
    let h = moon::heaven(now as i64, &spot, offset);
    put(snap, |s| s.heaven = Remote::Ready(h));
    *last = Some((now / 60, spot));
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
        .map(|s| {
            let page = get(&format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range=1d&interval=15m", encode(s))).ok();
            (s, page.and_then(|p| feeds::parse_quote(&p).ok()))
        })
        .collect();
    let mut ok = false;
    put(snap, |s| {
        let old = if let Remote::Ready(o) = &s.quotes { o.clone() } else { Vec::new() };
        let any = v.iter().any(|q| q.1.is_some());
        let row = |(code, q): (&String, Option<Quote>)| {
            let symbol = from_symbol(code);
            q.map(|q| Quote { symbol: symbol.clone(), ..q }).or_else(|| old.iter().find(|o| o.symbol == symbol).cloned()).unwrap_or(Quote {
                symbol,
                price: 0.0,
                change: 0.0,
                currency: String::new(),
                trend: Vec::new(),
            })
        };
        ok = settle(&mut s.quotes, any.then(|| v.into_iter().map(row).collect()));
    });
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

// [SVC-10]
fn sites(snap: &Mutex<Snapshot>, cfg: &Mutex<Config>, life: Life) {
    let mut due = Due { at: None };
    let mut seen = Watch::default();
    let mut all: Vec<Site> = Vec::new();
    while life.on() {
        thread::sleep(Duration::from_millis(500));
        let Ok(w) = cfg.lock().map(|c| c.sites.clone()) else { return };
        if w != seen {
            due.at = None;
            let site = |t: &Target| {
                let past = all.iter().find(|s| s.target == t.adresse).cloned().unwrap_or_default();
                Site { target: t.adresse.clone(), name: t.nom.clone(), ..past }
            };
            all = w.cibles.iter().map(site).collect();
            put(snap, |s| s.sites = if all.is_empty() { Remote::Unset } else { Remote::Ready(all.clone()) });
            seen = w;
        }
        if all.is_empty() || !due.ready() {
            continue;
        }
        thread::scope(|s| {
            for site in &mut all {
                s.spawn(|| {
                    let (h, note) = probe(&site.target).map_or((Health::Unknown, String::new()), |p| test(&p));
                    site.push(h, note);
                });
            }
        });
        put(snap, |s| s.sites = Remote::Ready(all.clone()));
        due.next(true, seen.minutes);
    }
}

// [SVC-11]
fn test(p: &Probe) -> (Health, String) {
    let from = Instant::now();
    let ms = || format!("{} ms", from.elapsed().as_millis());
    match p {
        Probe::Web(u) => match request(u) {
            Ok(r) if judge(r.code) == Health::Up => (Health::Up, ms()),
            Ok(r) => (judge(r.code), format!("erreur {}", r.code)),
            Err(e) => match e.code().0 as u32 & 0xFFFF {
                ERROR_WINHTTP_SECURE_FAILURE => (Health::Warn, "certificat".into()),
                ERROR_WINHTTP_TIMEOUT => (Health::Down, "trop lent".into()),
                ERROR_WINHTTP_NAME_NOT_RESOLVED => (Health::Down, "introuvable".into()),
                _ => (Health::Down, "hors ligne".into()),
            },
        },
        Probe::Port(h, n) => {
            let Some(a) = (h.as_str(), *n).to_socket_addrs().ok().and_then(|mut a| a.next()) else { return (Health::Down, "introuvable".into()) };
            match TcpStream::connect_timeout(&a, Duration::from_secs(5)) {
                Ok(_) => (Health::Up, ms()),
                Err(_) => (Health::Down, "hors ligne".into()),
            }
        }
    }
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
    fn ciel_du_pc() {
        let (z, _) = zone();
        assert!(!z.is_empty());
        assert!(offset(1_798_801_200).abs() <= 14 * 3600 && offset(1_798_801_200) % 900 == 0);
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
        for s in ["^FCHI", "EURUSD=X", "EURPLN=X", "USDEUR=X"] {
            let u = format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range=1d&interval=15m", encode(s));
            println!("{s} {:?}", get(&u).ok().and_then(|b| feeds::parse_quote(&b).ok()).map(|q| (q.symbol, q.price, q.currency, q.change)));
        }
    }
}
