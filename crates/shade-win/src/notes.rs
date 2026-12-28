use std::collections::HashSet;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::PathBuf;
use std::time::SystemTime;

use shade_core::center::{Note, toast};
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus as Access};
use windows::UI::Notifications::NotificationKinds;

// [NOT-01]
#[link(name = "winsqlite3", kind = "raw-dylib")]
unsafe extern "C" {
    fn sqlite3_open_v2(path: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_close_v2(db: *mut c_void) -> c_int;
    fn sqlite3_busy_timeout(db: *mut c_void, ms: c_int) -> c_int;
    fn sqlite3_prepare_v2(db: *mut c_void, sql: *const c_char, n: c_int, s: *mut *mut c_void, tail: *mut *const c_char) -> c_int;
    fn sqlite3_step(s: *mut c_void) -> c_int;
    fn sqlite3_bind_int64(s: *mut c_void, i: c_int, v: i64) -> c_int;
    fn sqlite3_column_int64(s: *mut c_void, i: c_int) -> i64;
    fn sqlite3_column_blob(s: *mut c_void, i: c_int) -> *const u8;
    fn sqlite3_column_bytes(s: *mut c_void, i: c_int) -> c_int;
    fn sqlite3_finalize(s: *mut c_void) -> c_int;
}

struct Base(*mut c_void);

impl Drop for Base {
    fn drop(&mut self) {
        unsafe { sqlite3_close_v2(self.0) };
    }
}

impl Base {
    fn open() -> Option<Self> {
        let p = CString::new(store()?.to_str()?).ok()?;
        let mut db = std::ptr::null_mut();
        let r = unsafe { sqlite3_open_v2(p.as_ptr(), &mut db, 1, std::ptr::null()) };
        let b = Self(db);
        if r != 0 {
            return None;
        }
        unsafe { sqlite3_busy_timeout(b.0, 300) };
        Some(b)
    }

    // [NOT-02]
    fn read(&self, id: u32) -> Option<Note> {
        const ONE: &CStr = c"SELECT n.Payload, h.PrimaryId, n.ArrivalTime FROM Notification n JOIN NotificationHandler h ON h.RecordId = n.HandlerId WHERE n.Id = ?1 ORDER BY n.ArrivalTime DESC LIMIT 1";
        unsafe {
            let mut s = std::ptr::null_mut();
            if sqlite3_prepare_v2(self.0, ONE.as_ptr(), -1, &mut s, std::ptr::null_mut()) != 0 {
                return None;
            }
            sqlite3_bind_int64(s, 1, id as i64);
            let text = |i| {
                let (p, n) = (sqlite3_column_blob(s, i), sqlite3_column_bytes(s, i));
                if p.is_null() || n <= 0 { String::new() } else { String::from_utf8_lossy(std::slice::from_raw_parts(p, n as usize)).into_owned() }
            };
            let row = (sqlite3_step(s) == 100).then(|| (text(0), text(1), sqlite3_column_int64(s, 2)));
            sqlite3_finalize(s);
            let (xml, sender, at) = row?;
            let (title, body, link) = toast(&xml)?;
            Some(Note { id, sender, title, body, link, at: (at / 10_000_000 - 11_644_473_600).max(0) as u64 })
        }
    }
}

fn store() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Microsoft\\Windows\\Notifications\\wpndatabase.db"))
}

// [NOT-03]
pub enum Reading {
    Same,
    Denied,
    Notes(Vec<Note>),
}

#[derive(Default)]
pub struct Notes {
    stamp: Option<[Option<(u64, SystemTime)>; 2]>,
    gone: HashSet<u32>,
    ids: Vec<u32>,
    retry: u32,
}

fn listener() -> Option<UserNotificationListener> {
    let l = UserNotificationListener::Current().ok()?;
    let ok = |a: windows::core::Result<Access>| a.is_ok_and(|a| a == Access::Allowed);
    (ok(l.GetAccessStatus()) || ok(l.RequestAccessAsync().and_then(|a| a.join()))).then_some(l)
}

impl Notes {
    fn stamp() -> [Option<(u64, SystemTime)>; 2] {
        let of = |p: PathBuf| std::fs::File::open(p).and_then(|f| f.metadata()).ok().and_then(|m| Some((m.len(), m.modified().ok()?)));
        [store().and_then(of), store().and_then(|p| of(p.with_extension("db-wal")))]
    }

    // [NOT-04]
    pub fn read(&mut self) -> Reading {
        let s = Some(Self::stamp());
        if s == self.stamp && self.retry == 0 {
            return Reading::Same;
        }
        let Some(l) = listener() else { return Reading::Denied };
        let Ok(all) = l.GetNotificationsAsync(NotificationKinds::Toast).and_then(|a| a.join()) else { return Reading::Same };
        let ids: Vec<u32> = all.into_iter().filter_map(|n| n.Id().ok()).collect();
        self.gone.retain(|i| ids.contains(i));
        self.stamp = s;
        if ids == self.ids && self.retry == 0 {
            return Reading::Same;
        }
        let Some(b) = Base::open() else { return Reading::Same };
        let want: Vec<u32> = ids.iter().copied().filter(|i| !self.gone.contains(i)).collect();
        let mut v: Vec<Note> = want.iter().take(100).filter_map(|i| b.read(*i)).collect();
        self.retry = if v.len() < want.len().min(100) && self.retry < 4 { self.retry + 1 } else { 0 };
        self.ids = ids;
        v.sort_by_key(|n| std::cmp::Reverse(n.at));
        Reading::Notes(v)
    }

    // [NOT-05]
    pub fn drop(&mut self, id: Option<u32>) {
        let Some(l) = listener() else { return };
        match id {
            Some(i) => {
                let _ = l.RemoveNotification(i);
                self.gone.insert(i);
            }
            None => {
                let _ = l.ClearNotifications();
                self.gone.extend(self.ids.iter().copied());
            }
        }
        (self.stamp, self.retry) = (None, 1);
    }
}
