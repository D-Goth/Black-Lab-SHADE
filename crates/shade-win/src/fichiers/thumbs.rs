use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

use shade_core::files::{Entry, Family, family};
use shade_win::image::{fit, icon, shell};
use tiny_skia::Pixmap;
use windows::Win32::Storage::FileSystem::{GetFileAttributesW, INVALID_FILE_ATTRIBUTES};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Shell::{SIIGBF_INCACHEONLY, SIIGBF_THUMBNAILONLY};
use windows::core::HSTRING;

use super::scan::{News, Post};

const LIMIT: usize = 64 << 20;

// [MIN-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Icon,
    Fit,
    Cover,
}

struct Job {
    key: u64,
    path: PathBuf,
    size: u32,
    kind: Kind,
}

#[derive(Default)]
struct Desk {
    jobs: Vec<Job>,
    busy: HashSet<u64>,
    over: bool,
}

// [MIN-02]
pub struct Thumbs {
    desk: Arc<(Mutex<Desk>, Condvar)>,
    done: HashMap<u64, (Option<Pixmap>, u64)>,
    want: Vec<Job>,
    turn: u64,
}

// [MIN-03]
pub fn kind_of(e: &Entry, big: bool, cover: bool) -> Option<Kind> {
    if e.dir {
        return None;
    }
    match family(e.ext()) {
        Family::Image | Family::Video if big => Some(if cover { Kind::Cover } else { Kind::Fit }),
        Family::App | Family::Link => Some(Kind::Icon),
        _ if big && e.ext().eq_ignore_ascii_case("pdf") => Some(if cover { Kind::Cover } else { Kind::Fit }),
        _ => None,
    }
}

// [MIN-04]
pub fn online_only(p: &Path) -> bool {
    let a = unsafe { GetFileAttributesW(&HSTRING::from(p.as_os_str())) };
    a != INVALID_FILE_ATTRIBUTES && a & 0x0044_1000 != 0
}

// [MIN-05]
fn make(j: &Job) -> Option<Pixmap> {
    let p = j.path.to_string_lossy();
    let far = online_only(&j.path);
    if j.kind == Kind::Icon {
        return if far { None } else { icon(&p, j.size).ok() };
    }
    let f = if far { SIIGBF_THUMBNAILONLY | SIIGBF_INCACHEONLY } else { SIIGBF_THUMBNAILONLY };
    let t = shell(&p, if j.kind == Kind::Cover { j.size * 3 / 2 } else { j.size }, f).ok()?;
    if j.kind == Kind::Cover {
        return fit(t, j.size, j.size, true);
    }
    let k = (j.size as f32 / t.width().max(t.height()) as f32).min(1.0);
    let (w, h) = ((t.width() as f32 * k) as u32, (t.height() as f32 * k) as u32);
    fit(t, w.max(1), h.max(1), false)
}

// [MIN-10]
pub fn poster(p: &Path, side: u32) -> Option<Pixmap> {
    make(&Job { key: 0, path: p.to_path_buf(), size: side, kind: Kind::Fit })
}

impl Thumbs {
    // [MIN-06]
    pub fn new(post: &Post) -> Self {
        let desk: Arc<(Mutex<Desk>, Condvar)> = Arc::default();
        for _ in 0..3 {
            let (desk, post) = (desk.clone(), post.clone());
            std::thread::spawn(move || {
                let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
                loop {
                    let Ok(mut d) = desk.0.lock() else { return };
                    let j = loop {
                        if d.over {
                            return;
                        }
                        match d.jobs.pop() {
                            Some(j) => break j,
                            None => match desk.1.wait(d) {
                                Ok(n) => d = n,
                                Err(_) => return,
                            },
                        }
                    };
                    d.busy.insert(j.key);
                    drop(d);
                    let p = make(&j);
                    post.send(News::Thumb(j.key, p));
                }
            });
        }
        Self { desk, done: HashMap::new(), want: Vec::new(), turn: 0 }
    }

    // [MIN-07]
    pub fn get(&mut self, dir: &Path, e: &Entry, size: u32, kind: Kind) -> Option<&Pixmap> {
        let mut h = DefaultHasher::new();
        (dir, &e.name, e.time, e.size, size, kind).hash(&mut h);
        let key = h.finish();
        if let Some(d) = self.done.get_mut(&key) {
            d.1 = self.turn;
            return self.done.get(&key).and_then(|d| d.0.as_ref());
        }
        self.want.push(Job { key, path: dir.join(&*e.name), size, kind });
        None
    }

    // [MIN-08]
    pub fn flush(&mut self) {
        self.turn += 1;
        let mut v = std::mem::take(&mut self.want);
        v.reverse();
        if let Ok(mut d) = self.desk.0.lock() {
            v.retain(|j| !d.busy.contains(&j.key));
            let any = !v.is_empty();
            d.jobs = v;
            if any {
                self.desk.1.notify_all();
            }
        }
    }

    // [MIN-09]
    pub fn receive(&mut self, key: u64, p: Option<Pixmap>) {
        if let Ok(mut d) = self.desk.0.lock() {
            d.busy.remove(&key);
        }
        self.done.insert(key, (p, self.turn));
        let weight = |m: &HashMap<u64, (Option<Pixmap>, u64)>| m.values().filter_map(|d| d.0.as_ref()).map(|p| p.data().len()).sum::<usize>();
        if weight(&self.done) > LIMIT || self.done.len() > 20_000 {
            let last = self.turn;
            self.done.retain(|_, d| d.1 + 2 >= last);
        }
    }
}

impl Drop for Thumbs {
    fn drop(&mut self) {
        if let Ok(mut d) = self.desk.0.lock() {
            d.over = true;
        }
        self.desk.1.notify_all();
    }
}
