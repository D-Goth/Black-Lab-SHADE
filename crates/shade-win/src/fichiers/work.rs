use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use shade_core::archive::{ArchiveError, Kind, Meter, free, kind, pack, stem, unpack};
use shade_core::undo::Deed;
use shade_win::prompt;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::Storage::FileSystem::{FileTimeToLocalFileTime, GetDiskFreeSpaceExW};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::core::HSTRING;

use super::annuler;

type Done = Result<Vec<PathBuf>, ArchiveError>;

// [TRV-01]
#[derive(Debug, Clone)]
pub enum Task {
    Pack(Vec<PathBuf>),
    Here(Vec<PathBuf>),
    Folder(Vec<PathBuf>),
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
        }
    }
}

pub fn archives(v: &[PathBuf]) -> bool {
    !v.is_empty() && v.iter().all(|p| kind(&p.to_string_lossy()).is_some() && p.is_file())
}

// [TRV-02]
pub fn start(t: Task, meter: Arc<Meter>, done: impl FnOnce(Done) + Send + 'static) {
    std::thread::spawn(move || {
        let r = run(&t, &meter);
        if let Ok(v) = &r
            && !v.is_empty()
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
                let got = if kind(&name) == Some(Kind::Zip) { open(p, if into { &own } else { &dir }, &name, m)? } else { foreign(p, &own, into, m)? };
                mark(p, &got);
                out.extend(if into { vec![own] } else { got });
            }
            Ok(out)
        }
    }
}

// [TRV-04]
fn open(p: &Path, to: &Path, name: &str, m: &Meter) -> Done {
    let mut key: Option<String> = None;
    loop {
        let help = match unpack(p, to, key.as_deref(), offset(), room(p.parent().unwrap_or(p)), m) {
            Err(ArchiveError::Locked) => format!("{name}\nCette archive est protégée. Le mot de passe n’est pas enregistré."),
            Err(ArchiveError::Password) => format!("{name}\nMot de passe incorrect. Réessayez."),
            r => return r,
        };
        key = Some(prompt::secret("Mot de passe", &help).ok_or(ArchiveError::Stopped)?);
    }
}

// [TRV-05]
fn foreign(p: &Path, own: &Path, into: bool, m: &Meter) -> Done {
    let io = |e: std::io::Error| ArchiveError::File(p.display().to_string(), e);
    let dir = if into { own.to_path_buf() } else { free(own.parent().unwrap_or(own), ".shade-extraction") };
    std::fs::create_dir(&dir).map_err(io)?;
    let clean = |e| {
        let _ = std::fs::remove_dir_all(&dir);
        e
    };
    let tar = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| "C:\\Windows".into()).join("System32\\tar.exe");
    let mut c = Command::new(tar)
        .arg("-xf")
        .arg(p)
        .arg("-C")
        .arg(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .map_err(|e| clean(io(e)))?;
    let err = c.stderr.take().map(|mut s| {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = std::io::Read::read_to_end(&mut s, &mut b);
            String::from_utf8_lossy(&b).lines().next().unwrap_or("").trim_start_matches("tar.exe: ").to_string()
        })
    });
    let ok = loop {
        if m.stop.load(Ordering::Relaxed) {
            let _ = c.kill();
            let _ = c.wait();
            return Err(clean(ArchiveError::Stopped));
        }
        match c.try_wait() {
            Ok(Some(s)) => break s.success(),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(clean(io(e))),
        }
    };
    if !ok {
        let t = err.and_then(|e| e.join().ok()).unwrap_or_default();
        return Err(clean(ArchiveError::Broken(t)));
    }
    let v: Vec<PathBuf> = std::fs::read_dir(&dir).map_err(io)?.flatten().map(|e| e.path()).collect();
    if into {
        return Ok(v);
    }
    let base = dir.parent().unwrap_or(&dir);
    let mut out = Vec::new();
    for f in v {
        let to = free(base, &f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        std::fs::rename(&f, &to).map_err(io)?;
        out.push(to);
    }
    let _ = std::fs::remove_dir(&dir);
    Ok(out)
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
