use std::ffi::{CStr, c_char, c_void};
use std::io::Read;
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use shade_core::archive::{ArchiveError, Meter, parts};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{HSTRING, PCSTR, PCWSTR, w};

type Ptr = *mut c_void;

// [BIB-01]
struct Lib {
    new: unsafe extern "C" fn() -> Ptr,
    free: unsafe extern "C" fn(Ptr) -> i32,
    filters: unsafe extern "C" fn(Ptr) -> i32,
    formats: unsafe extern "C" fn(Ptr) -> i32,
    open: unsafe extern "C" fn(Ptr, PCWSTR, usize) -> i32,
    next: unsafe extern "C" fn(Ptr, *mut Ptr) -> i32,
    data: unsafe extern "C" fn(Ptr, *mut u8, usize) -> isize,
    bytes: unsafe extern "C" fn(Ptr, i32) -> i64,
    error: unsafe extern "C" fn(Ptr) -> *const c_char,
    wide: unsafe extern "C" fn(Ptr) -> *const u16,
    utf8: unsafe extern "C" fn(Ptr) -> *const c_char,
    hard: unsafe extern "C" fn(Ptr) -> *const u16,
    raw: unsafe extern "C" fn(Ptr) -> *const c_char,
    rawhard: unsafe extern "C" fn(Ptr) -> *const c_char,
    format: unsafe extern "C" fn(Ptr) -> i32,
    size: unsafe extern "C" fn(Ptr) -> i64,
    time: unsafe extern "C" fn(Ptr) -> i64,
    timed: unsafe extern "C" fn(Ptr) -> i32,
    kind: unsafe extern "C" fn(Ptr) -> u16,
}

// [BIB-02]
#[allow(clippy::missing_transmute_annotations)]
fn lib() -> Option<&'static Lib> {
    static LIB: OnceLock<Option<Lib>> = OnceLock::new();
    LIB.get_or_init(|| unsafe {
        let m = LoadLibraryExW(w!("archiveint.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        macro_rules! get {
            ($n:literal) => {
                std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(m, PCSTR(concat!($n, "\0").as_ptr()))?)
            };
        }
        Some(Lib {
            new: get!("archive_read_new"),
            free: get!("archive_read_free"),
            filters: get!("archive_read_support_filter_all"),
            formats: get!("archive_read_support_format_all"),
            open: get!("archive_read_open_filename_w"),
            next: get!("archive_read_next_header"),
            data: get!("archive_read_data"),
            bytes: get!("archive_filter_bytes"),
            error: get!("archive_error_string"),
            wide: get!("archive_entry_pathname_w"),
            utf8: get!("archive_entry_pathname_utf8"),
            hard: get!("archive_entry_hardlink_w"),
            raw: get!("archive_entry_pathname"),
            rawhard: get!("archive_entry_hardlink"),
            format: get!("archive_format"),
            size: get!("archive_entry_size"),
            time: get!("archive_entry_mtime"),
            timed: get!("archive_entry_mtime_is_set"),
            kind: get!("archive_entry_filetype"),
        })
    })
    .as_ref()
}

struct Open(&'static Lib, Ptr);

impl Drop for Open {
    fn drop(&mut self) {
        unsafe { (self.0.free)(self.1) };
    }
}

impl Open {
    fn error(&self) -> String {
        let p = unsafe { (self.0.error)(self.1) };
        if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() }
    }

    fn fault(&self) -> ArchiveError {
        let t = self.error();
        let low = t.to_lowercase();
        if low.contains("encrypt") || low.contains("passphrase") { ArchiveError::Locked } else { ArchiveError::Broken(t) }
    }
}

// [BIB-03]
struct Body<'a>(&'a Open, bool, &'a Meter);

impl Read for Body<'_> {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        if self.2.check().is_err() {
            self.1 = true;
            return Err(std::io::ErrorKind::Other.into());
        }
        let n = unsafe { (self.0.0.data)(self.0.1, b.as_mut_ptr(), b.len()) };
        if n < 0 {
            self.1 = true;
            return Err(std::io::Error::other(self.0.error()));
        }
        self.2.done.store(unsafe { (self.0.0.bytes)(self.0.1, -1) }.max(0) as u64, Ordering::Relaxed);
        Ok(n as usize)
    }
}

// [BIB-04]
pub struct Head {
    pub at: Vec<String>,
    pub dir: bool,
    pub link: Option<Vec<String>>,
    pub size: u64,
    pub time: Option<SystemTime>,
}

fn wide(p: *const u16) -> Option<String> {
    (!p.is_null()).then(|| unsafe { PCWSTR(p).to_string() }.ok()).flatten()
}

// [BIB-06]
fn plain(p: *const c_char) -> Option<String> {
    let s = (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) })?.to_str().ok()?;
    (!s.is_ascii()).then(|| s.into())
}

fn head(l: &Lib, a: Ptr, e: Ptr) -> Option<Head> {
    unsafe {
        let tar = (l.format)(a) & 0xFF0000 == 0x30000;
        let raw = |f: unsafe extern "C" fn(Ptr) -> *const c_char| if tar { plain(f(e)) } else { None };
        let name = raw(l.raw).or_else(|| wide((l.wide)(e))).or_else(|| {
            let p = (l.utf8)(e);
            (!p.is_null()).then(|| CStr::from_ptr(p).to_string_lossy().into_owned())
        })?;
        let kind = (l.kind)(e) & 0xF000;
        let dir = kind == 0x4000 || name.ends_with('/');
        let link = raw(l.rawhard).or_else(|| wide((l.hard)(e))).and_then(|n| parts(&n));
        if !dir && link.is_none() && !matches!(kind, 0 | 0x8000) {
            return None;
        }
        let time = ((l.timed)(e) != 0).then(|| UNIX_EPOCH + Duration::from_secs((l.time)(e).max(0) as u64));
        Some(Head { at: parts(&name)?, dir, link, size: (l.size)(e).max(0) as u64, time })
    }
}

// [BIB-05]
pub fn walk(p: &Path, m: &Meter, mut each: impl FnMut(Head, &mut dyn Read) -> Result<(), ArchiveError>) -> Result<(), ArchiveError> {
    let l = lib().ok_or_else(|| ArchiveError::Broken("ce Windows ne sait pas lire ce format".into()))?;
    m.total.store(std::fs::metadata(p).map(|d| d.len()).unwrap_or(0), Ordering::Relaxed);
    let a = Open(l, unsafe { (l.new)() });
    if a.1.is_null() {
        return Err(ArchiveError::Broken("mémoire insuffisante".into()));
    }
    unsafe {
        (l.filters)(a.1);
        (l.formats)(a.1);
        if (l.open)(a.1, PCWSTR(HSTRING::from(p.as_os_str()).as_ptr()), 1 << 17) != 0 {
            return Err(a.fault());
        }
    }
    loop {
        m.check()?;
        let mut e: Ptr = std::ptr::null_mut();
        match unsafe { (l.next)(a.1, &mut e) } {
            1 => return Ok(()),
            0 | -20 => {}
            -10 => continue,
            _ => return Err(a.fault()),
        }
        m.done.store(unsafe { (l.bytes)(a.1, -1) }.max(0) as u64, Ordering::Relaxed);
        let Some(h) = head(l, a.1, e) else { continue };
        let mut b = Body(&a, false, m);
        let r = each(h, &mut b);
        if b.1 {
            m.check()?;
            return Err(a.fault());
        }
        r?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shade_core::archive::{Catalogue, Item};

    #[test]
    fn lire_un_7z_avec_accents() {
        let seven = Path::new("C:\\Program Files\\7-Zip\\7z.exe");
        if !seven.exists() {
            return;
        }
        let d = std::env::temp_dir().join(format!("shade-7z-{}", std::process::id()));
        std::fs::create_dir_all(d.join("Été/sous")).unwrap();
        std::fs::write(d.join("Été/sous/漢字.txt"), "bonjour").unwrap();
        for n in ["a.7z", "a.tar"] {
            let ok = std::process::Command::new(seven).args(["a", "-bso0", n, "Été"]).current_dir(&d).status().unwrap().success();
            assert!(ok);
            let (mut v, mut text) = (Vec::new(), String::new());
            walk(&d.join(n), &Meter::default(), |h, r| {
                if !h.dir {
                    r.read_to_string(&mut text).unwrap();
                }
                v.push(Item { at: h.at, dir: h.dir, size: h.size, time: h.time });
                Ok(())
            })
            .unwrap();
            let c = Catalogue(v);
            assert_eq!(c.level("Été\\sous").unwrap().iter().map(|e| (e.name.to_string(), e.size)).collect::<Vec<_>>(), [("漢字.txt".to_string(), 7)], "{n}");
            assert_eq!(text, "bonjour");
        }
        std::fs::write(d.join("faux.7z"), "rien").unwrap();
        assert!(walk(&d.join("faux.7z"), &Meter::default(), |_, _| Ok(())).is_err());
        std::fs::remove_dir_all(d).unwrap();
    }
}
