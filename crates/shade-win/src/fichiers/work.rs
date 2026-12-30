use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use shade_core::archive::{self, ArchiveError, Catalogue, Item, Kind, Meter, Sink, Want, free, kind, pack, stem};
use shade_core::undo::Deed;
use shade_win::prompt;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Storage::FileSystem::{FileTimeToLocalFileTime, GetDiskFreeSpaceExW};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::core::HSTRING;

use super::{annuler, biblio};

type Done = Result<Vec<PathBuf>, ArchiveError>;

// [TRV-01]
#[derive(Debug, Clone)]
pub enum Task {
    Pack(Vec<PathBuf>),
    Here(Vec<PathBuf>),
    Folder(Vec<PathBuf>),
    Pull(PathBuf, Vec<Vec<String>>, PathBuf),
}

impl Task {
    pub fn label(&self) -> String {
        let name = |v: &[PathBuf]| match v {
            [p] => p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            v => format!("{} éléments", v.len()),
        };
        match self {
            Task::Pack(v) => format!("Compression : {}", name(v)),
            Task::Here(v) | Task::Folder(v) => format!("Extraction : {}", name(v)),
            Task::Pull(z, ..) => format!("Extraction : {}", name(std::slice::from_ref(z))),
        }
    }
}

pub fn archives(v: &[PathBuf]) -> bool {
    !v.is_empty() && v.iter().all(|p| kind(&p.to_string_lossy()).is_some() && p.is_file())
}

// [TRV-02]
pub fn now(z: &Path, picks: &[Vec<String>]) -> Done {
    let (want, to) = (Want::new(picks), scratch());
    let got = if kind(&z.to_string_lossy()) == Some(Kind::Zip) {
        archive::pull(z, &want, &to, None, offset(), room(&std::env::temp_dir()), &Meter::default())?
    } else {
        foreign(z, &want, &to, &Meter::default())?
    };
    mark(z, &got);
    Ok(got)
}

pub fn start(t: Task, meter: Arc<Meter>, done: impl FnOnce(Done) + Send + 'static) {
    std::thread::spawn(move || {
        let r = run(&t, &meter);
        if let Ok(v) = &r
            && !v.is_empty()
            && !lent(&v[0])
        {
            let name = t.label().replacen(" :", " de", 1);
            if matches!(t, Task::Pack(_)) {
                annuler::made(name, v);
            } else {
                annuler::note(name, Deed::Fixed("Supprimez vous-même les fichiers extraits."));
            }
        }
        done(r);
    });
}

fn offset() -> i64 {
    let n = |f: FILETIME| (f.dwHighDateTime as i64) << 32 | f.dwLowDateTime as i64;
    let utc = unsafe { GetSystemTimeAsFileTime() };
    let mut local = FILETIME::default();
    let _ = unsafe { FileTimeToLocalFileTime(&utc, &mut local) };
    (n(local) - n(utc)) / 10_000_000
}

fn room(dir: &Path) -> u64 {
    let mut n = 0;
    match unsafe { GetDiskFreeSpaceExW(&HSTRING::from(dir.as_os_str()), Some(&mut n), None, None) } {
        Ok(()) => n,
        Err(_) => u64::MAX,
    }
}

// [TRV-03]
fn run(t: &Task, m: &Meter) -> Done {
    let home = |p: &Path| p.parent().map(Path::to_path_buf).unwrap_or_default();
    match t {
        Task::Pack(v) => {
            let Some(p) = v.first() else { return Ok(Vec::new()) };
            let dir = home(p);
            let from = if v.len() == 1 { p.as_path() } else { dir.as_path() };
            let name = from.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Archive".into());
            let name = if v.len() == 1 && p.is_file() { stem(&name).to_string() } else { name };
            let to = free(&dir, &format!("{name}.zip"));
            pack(v, &to, offset(), m)?;
            Ok(vec![to])
        }
        Task::Here(v) | Task::Folder(v) => {
            let mut out = Vec::new();
            for p in v {
                m.done.store(0, Ordering::Relaxed);
                m.total.store(0, Ordering::Relaxed);
                let (dir, name) = (home(p), p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                let own = free(&dir, stem(&name));
                let into = matches!(t, Task::Folder(_));
                let got = take(p, &Want::default(), if into { &own } else { &dir }, m)?;
                out.extend(if into { vec![own] } else { got });
            }
            Ok(out)
        }
        Task::Pull(z, picks, to) => take(z, &Want::new(picks), to, m),
    }
}

// [TRV-04]
fn open(p: &Path, want: &Want, to: &Path, name: &str, m: &Meter) -> Done {
    let mut key: Option<String> = None;
    loop {
        let help = match archive::pull(p, want, to, key.as_deref(), offset(), room(p.parent().unwrap_or(p)), m) {
            Err(ArchiveError::Locked) => format!("{name}\nCette archive est protégée. Le mot de passe n’est pas enregistré."),
            Err(ArchiveError::Password) => format!("{name}\nMot de passe incorrect. Réessayez."),
            r => return r,
        };
        key = Some(prompt::secret("Mot de passe", &help, "Extraire").ok_or(ArchiveError::Stopped)?);
    }
}

// [TRV-05]
fn foreign(p: &Path, want: &Want, to: &Path, m: &Meter) -> Done {
    let mut sink = Sink::new(to)?;
    let r = biblio::walk(p, m, |h, r: &mut dyn std::io::Read| {
        let Some(from) = want.cut(&h.at) else { return Ok(()) };
        let v = &h.at[from..];
        if h.dir {
            return sink.place(v, true).map(|_| ());
        }
        if let Some(l) = &h.link {
            let Some(n) = want.cut(l) else { return Ok(()) };
            let (a, b) = (sink.place(&l[n..], false)?, sink.place(v, false)?);
            return std::fs::copy(&a, &b).map(|_| ()).map_err(|e| ArchiveError::File(b.display().to_string(), e));
        }
        sink.write(v, &mut { r }, p, h.time, &Meter::default()).map(|_| ())
    });
    sink.finish(r)
}

// [TRV-07]
fn take(p: &Path, want: &Want, to: &Path, m: &Meter) -> Done {
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let got = if kind(&name) == Some(Kind::Zip) { open(p, want, to, &name, m)? } else { foreign(p, want, to, m)? };
    mark(p, &got);
    Ok(got)
}

// [TRV-08]
type Kept = (PathBuf, u64, Option<SystemTime>, Arc<Catalogue>);

pub fn catalogue(p: &Path) -> Result<Arc<Catalogue>, ArchiveError> {
    static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());
    let d = std::fs::metadata(p).map_err(|e| ArchiveError::File(p.display().to_string(), e))?;
    let (len, when) = (d.len(), d.modified().ok());
    if let Ok(v) = KEPT.lock()
        && let Some(k) = v.iter().find(|k| k.0 == p && k.1 == len && k.2 == when)
    {
        return Ok(k.3.clone());
    }
    let c = if kind(&p.to_string_lossy()) == Some(Kind::Zip) {
        archive::catalogue(p, offset())?
    } else {
        let mut v = Vec::new();
        biblio::walk(p, &Meter::default(), |h, _| {
            v.push(Item { at: h.at, dir: h.dir, size: h.size, time: h.time });
            Ok(())
        })?;
        Catalogue(v)
    };
    let c = Arc::new(c);
    if let Ok(mut v) = KEPT.lock() {
        v.retain(|k| k.0 != p);
        v.insert(0, (p.into(), len, when, c.clone()));
        v.truncate(4);
    }
    Ok(c)
}

// [TRV-09]
pub fn inside(p: &Path) -> Option<(PathBuf, String)> {
    archive::inside(&p.to_string_lossy(), |f| Path::new(f).is_file()).map(|(a, b)| (a.into(), b))
}

// [TRV-10]
fn shelf() -> PathBuf {
    std::env::temp_dir().join("SHADE-archives")
}

pub fn scratch() -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    shelf().join(format!("{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)))
}

pub fn lent(p: &Path) -> bool {
    p.starts_with(shelf())
}

pub fn sweep() {
    let mine = format!("{}-", std::process::id());
    for e in std::fs::read_dir(shelf()).into_iter().flatten().flatten() {
        if !e.file_name().to_string_lossy().starts_with(&mine) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

// [TRV-06]
fn mark(zip: &Path, got: &[PathBuf]) {
    let zone = |p: &Path| {
        let mut s = p.as_os_str().to_os_string();
        s.push(":Zone.Identifier");
        PathBuf::from(s)
    };
    let Ok(origin) = std::fs::read(zone(zip)) else { return };
    let mut todo = got.to_vec();
    while let Some(p) = todo.pop() {
        let Ok(d) = std::fs::symlink_metadata(&p) else { continue };
        if d.is_dir() && !d.is_symlink() {
            todo.extend(std::fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path()));
        } else if d.is_file() {
            let _ = std::fs::write(zone(&p), &origin);
        }
    }
}
