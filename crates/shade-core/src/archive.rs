use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use thiserror::Error;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

use crate::files::{extension, valid_name};

// [ARC-01]
#[derive(Debug, Error)]
pub enum ArchiveError {
    #[error("Cette archive est protégée par un mot de passe.")]
    Locked,
    #[error("Mot de passe incorrect.")]
    Password,
    #[error("Opération annulée.")]
    Stopped,
    #[error("Place insuffisante sur le disque.")]
    Room,
    #[error("Archive illisible : {0}")]
    Broken(String),
    #[error("{0} : {1}")]
    File(String, std::io::Error),
}

type Result<T> = std::result::Result<T, ArchiveError>;

fn at(p: &Path) -> impl FnOnce(std::io::Error) -> ArchiveError + '_ {
    move |e| ArchiveError::File(p.display().to_string(), e)
}

fn broken(e: zip::result::ZipError) -> ArchiveError {
    use zip::result::ZipError::*;
    match e {
        InvalidPassword => ArchiveError::Password,
        UnsupportedArchive(m) if m == zip::result::ZipError::PASSWORD_REQUIRED => ArchiveError::Locked,
        e => ArchiveError::Broken(e.to_string()),
    }
}

// [ARC-02]
#[derive(Debug, Default)]
pub struct Meter {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub stop: AtomicBool,
}

impl Meter {
    pub fn part(&self) -> Option<f32> {
        let t = self.total.load(Ordering::Relaxed);
        (t > 0).then(|| (self.done.load(Ordering::Relaxed) as f32 / t as f32).min(1.0))
    }

    fn check(&self) -> Result<()> {
        if self.stop.load(Ordering::Relaxed) { Err(ArchiveError::Stopped) } else { Ok(()) }
    }
}

// [ARC-03]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Zip,
    Other,
}

pub fn kind(name: &str) -> Option<Kind> {
    match extension(name).to_ascii_lowercase().as_str() {
        "zip" => Some(Kind::Zip),
        "7z" | "rar" | "tar" | "tgz" | "tbz2" | "txz" | "tzst" | "cab" => Some(Kind::Other),
        "gz" | "xz" | "bz2" | "zst" if stem(name).len() + 4 < name.len() => Some(Kind::Other),
        _ => None,
    }
}

pub fn stem(name: &str) -> &str {
    let e = extension(name);
    let s = if e.is_empty() { name } else { &name[..name.len() - e.len() - 1] };
    match s.len().checked_sub(4) {
        Some(n) if s.is_char_boundary(n) && n > 0 && s[n..].eq_ignore_ascii_case(".tar") => &s[..n],
        _ => s,
    }
}

// [ARC-04]
pub fn free(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if fs::symlink_metadata(&p).is_err() {
        return p;
    }
    let e = extension(name);
    let (s, dot) = if e.is_empty() { (name, "") } else { (&name[..name.len() - e.len() - 1], ".") };
    (2..).map(|i| dir.join(format!("{s} ({i}){dot}{e}"))).find(|p| fs::symlink_metadata(p).is_err()).unwrap_or(p)
}

// [ARC-05]
pub fn parts(name: &str) -> Option<Vec<String>> {
    let mut v = Vec::new();
    for c in name.split(['/', '\\']).filter(|c| !c.is_empty() && *c != ".") {
        if c == ".." {
            return None;
        }
        let c: String = c.chars().map(|c| if c.is_control() || "<>:\"|?*".contains(c) { '_' } else { c }).collect();
        let c = c.trim_end_matches(['.', ' ']);
        let c = if c.is_empty() { "_" } else { c };
        v.push(if valid_name(c).is_ok() { c.to_string() } else { format!("_{c}") });
    }
    (!v.is_empty() && v.len() < 128).then_some(v)
}

// [ARC-06]
fn civil(t: SystemTime, offset: i64) -> Option<DateTime> {
    let s = t.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64 + offset;
    let (days, r) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    DateTime::from_date_and_time(y.try_into().ok()?, m as u8, (doy - (153 * mp + 2) / 5 + 1) as u8, (r / 3600) as u8, (r / 60 % 60) as u8, (r % 60) as u8).ok()
}

fn instant(d: DateTime, offset: i64) -> SystemTime {
    let (y, m) = (d.year() as i64 - (d.month() <= 2) as i64, d.month() as i64);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d.day() as i64 - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    let s = days * 86_400 + d.hour() as i64 * 3600 + d.minute() as i64 * 60 + d.second() as i64 - offset;
    UNIX_EPOCH + Duration::from_secs(s.max(0) as u64)
}

fn pump(r: &mut impl Read, w: &mut impl Write, from: &Path, to: &Path, m: &Meter) -> Result<u64> {
    let mut b = vec![0u8; 1 << 17];
    let mut n = 0;
    loop {
        m.check()?;
        let k = r.read(&mut b).map_err(at(from))?;
        if k == 0 {
            return Ok(n);
        }
        w.write_all(&b[..k]).map_err(at(to))?;
        n += k as u64;
        m.done.fetch_add(k as u64, Ordering::Relaxed);
    }
}

// [ARC-07]
fn walk(p: &Path, rel: String, out: &mut Vec<(PathBuf, String, bool, u64)>, m: &Meter) -> Result<()> {
    m.check()?;
    let d = fs::symlink_metadata(p).map_err(at(p))?;
    if d.is_symlink() {
        return Ok(());
    }
    out.push((p.into(), rel.clone(), d.is_dir(), d.len()));
    if d.is_dir() {
        let mut v: Vec<_> = fs::read_dir(p).map_err(at(p))?.flatten().collect();
        v.sort_by_key(|e| e.file_name());
        for e in v {
            walk(&e.path(), format!("{rel}/{}", e.file_name().to_string_lossy()), out, m)?;
        }
    } else {
        m.total.fetch_add(d.len(), Ordering::Relaxed);
    }
    Ok(())
}

// [ARC-08]
pub fn pack(from: &[PathBuf], to: &Path, offset: i64, m: &Meter) -> Result<()> {
    let mut all = Vec::new();
    for p in from {
        let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        walk(p, n, &mut all, m)?;
    }
    let tmp = to.with_extension("zip.partiel");
    let r = write(&all, &tmp, offset, m).and_then(|_| fs::rename(&tmp, to).map_err(at(to)));
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

fn write(all: &[(PathBuf, String, bool, u64)], to: &Path, offset: i64, m: &Meter) -> Result<()> {
    let mut z = ZipWriter::new(BufWriter::with_capacity(1 << 18, File::create_new(to).map_err(at(to))?));
    for (p, name, dir, len) in all {
        let when = fs::metadata(p).and_then(|d| d.modified()).ok().and_then(|t| civil(t, offset)).unwrap_or_default();
        let base = SimpleFileOptions::default().last_modified_time(when);
        if *dir {
            z.add_directory(name.as_str(), base).map_err(broken)?;
            continue;
        }
        let packed = matches!(
            extension(name).to_ascii_lowercase().as_str(),
            "zip"
                | "7z"
                | "rar"
                | "gz"
                | "xz"
                | "zst"
                | "jpg"
                | "jpeg"
                | "png"
                | "webp"
                | "avif"
                | "mp3"
                | "ogg"
                | "opus"
                | "flac"
                | "mp4"
                | "mkv"
                | "webm"
                | "docx"
                | "xlsx"
                | "pptx"
        );
        let how = if packed { CompressionMethod::Stored } else { CompressionMethod::Deflated };
        z.start_file(name.as_str(), base.compression_method(how).large_file(*len >= u32::MAX as u64)).map_err(broken)?;
        pump(&mut File::open(p).map_err(at(p))?, &mut z, p, to, m)?;
    }
    z.finish().map_err(broken)?.into_inner().map_err(|e| at(to)(e.into_error()))?;
    Ok(())
}

// [ARC-09]
pub fn unpack(zip: &Path, to: &Path, password: Option<&str>, offset: i64, room: u64, m: &Meter) -> Result<Vec<PathBuf>> {
    let mut z = ZipArchive::new(BufReader::new(File::open(zip).map_err(at(zip))?)).map_err(broken)?;
    let need: u64 = (0..z.len()).filter_map(|i| z.by_index_raw(i).ok().map(|f| f.size())).fold(0, u64::saturating_add);
    if need > room {
        return Err(ArchiveError::Room);
    }
    m.total.store(need, Ordering::Relaxed);
    let mut roots: HashMap<String, PathBuf> = HashMap::new();
    let made = !to.exists();
    let r = fs::create_dir_all(to).map_err(at(to)).and_then(|_| read(&mut z, zip, to, password, offset, m, &mut roots));
    let mut v: Vec<PathBuf> = roots.into_values().collect();
    v.sort();
    if let Err(e) = r {
        for p in &v {
            let _ = if p.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) };
        }
        if made {
            let _ = fs::remove_dir(to);
        }
        return Err(e);
    }
    Ok(v)
}

fn read(
    z: &mut ZipArchive<BufReader<File>>,
    zip: &Path,
    to: &Path,
    password: Option<&str>,
    offset: i64,
    m: &Meter,
    roots: &mut HashMap<String, PathBuf>,
) -> Result<()> {
    for i in 0..z.len() {
        m.check()?;
        let mut f = match password {
            Some(p) => z.by_index_decrypt(i, p.as_bytes()),
            None => z.by_index(i),
        }
        .map_err(broken)?;
        let Some(v) = f.name().ok().and_then(|n| parts(&n)).filter(|_| !f.is_symlink()) else { continue };
        let root = roots.entry(v[0].to_lowercase()).or_insert_with(|| free(to, &v[0]));
        let p = v[1..].iter().fold(root.clone(), |p, c| p.join(c));
        if f.is_dir() {
            fs::create_dir_all(&p).map_err(at(&p))?;
            continue;
        }
        if let Some(d) = p.parent() {
            fs::create_dir_all(d).map_err(at(d))?;
        }
        let mut o = File::create(&p).map_err(at(&p))?;
        let (size, when) = (f.size(), f.last_modified());
        let r = pump(&mut (&mut f).take(size.saturating_add(1)), &mut o, zip, &p, m);
        let n = match r {
            Err(ArchiveError::File(_, e)) if e.kind() == std::io::ErrorKind::InvalidData || e.kind() == std::io::ErrorKind::InvalidInput => {
                return Err(if password.is_some() { ArchiveError::Password } else { ArchiveError::Broken(e.to_string()) });
            }
            r => r?,
        };
        if n > size {
            return Err(ArchiveError::Broken("taille annoncée fausse".into()));
        }
        if let Some(w) = when {
            let _ = o.set_modified(instant(w, offset));
        }
    }
    Ok(())
}

// [ARC-10]
pub fn list(zip: &Path, max: usize) -> Result<(usize, u64, bool, Vec<String>)> {
    let mut z = ZipArchive::new(BufReader::new(File::open(zip).map_err(at(zip))?)).map_err(broken)?;
    let (mut size, mut locked, mut v) = (0u64, false, Vec::new());
    for i in 0..z.len() {
        let Ok(f) = z.by_index_raw(i) else { continue };
        size = size.saturating_add(f.size());
        locked |= f.encrypted();
        if v.len() < max {
            v.push(f.name().map(|n| n.into_owned()).unwrap_or_default());
        }
    }
    Ok((z.len(), size, locked, v))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("shade-zip-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn make(p: &Path, files: &[(&str, &[u8])], password: Option<&str>) {
        let mut z = ZipWriter::new(File::create(p).unwrap());
        for (n, b) in files {
            let o = SimpleFileOptions::default();
            let o = match password {
                Some(p) => o.with_aes_encryption(zip::AesMode::Aes256, p),
                None => o,
            };
            z.start_file(*n, o).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn aller_retour() {
        let d = dir("tour");
        fs::create_dir_all(d.join("Été/vide")).unwrap();
        fs::write(d.join("Été/漢字.txt"), "bonjour ".repeat(50_000)).unwrap();
        fs::write(d.join("seul.txt"), "x").unwrap();
        let then = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        File::options().write(true).open(d.join("seul.txt")).unwrap().set_modified(then).unwrap();
        let (z, m) = (d.join("a.zip"), Meter::default());
        pack(&[d.join("Été"), d.join("seul.txt")], &z, 3600, &m).unwrap();
        assert_eq!(m.part(), Some(1.0));
        assert!(fs::metadata(&z).unwrap().len() < 20_000);
        let v = unpack(&z, &d.join("sortie"), None, 3600, u64::MAX, &Meter::default()).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(fs::read_to_string(d.join("sortie/Été/漢字.txt")).unwrap().len(), 400_000);
        assert!(d.join("sortie/Été/vide").is_dir());
        assert_eq!(fs::metadata(d.join("sortie/seul.txt")).unwrap().modified().unwrap(), then);
        unpack(&z, &d, None, 0, u64::MAX, &Meter::default()).unwrap();
        assert!(d.join("Été (2)/漢字.txt").exists() && d.join("seul (2).txt").exists(), "rien n’est écrasé");
        assert_eq!(list(&z, 2).unwrap().0, 4);
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn noms_dangereux() {
        let d = dir("noms");
        let z = d.join("a.zip");
        make(&z, &[("../../dehors.txt", b"x"), ("/racine.txt", b"y"), ("ok/flux.txt:cache", b"z"), ("CON.txt", b"w"), ("fin. ", b"v")], None);
        unpack(&z, &d.join("s"), None, 0, u64::MAX, &Meter::default()).unwrap();
        let mut n: Vec<String> = fs::read_dir(d.join("s")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        n.sort();
        assert_eq!(n, ["_CON.txt", "fin", "ok", "racine.txt"]);
        assert!(d.join("s/ok/flux.txt_cache").exists() && !d.parent().unwrap().join("dehors.txt").exists());
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn mot_de_passe_place_et_annulation() {
        let d = dir("cle");
        let z = d.join("a.zip");
        make(&z, &[("a.txt", b"secret"), ("b.txt", b"secret")], Some("bon"));
        let go = |p: Option<&str>, room: u64, m: &Meter| unpack(&z, &d.join("s"), p, 0, room, m);
        assert!(matches!(go(None, 99, &Meter::default()), Err(ArchiveError::Locked)));
        assert!(matches!(go(Some("faux"), 99, &Meter::default()), Err(ArchiveError::Password)));
        assert!(matches!(go(Some("bon"), 5, &Meter::default()), Err(ArchiveError::Room)));
        let m = Meter::default();
        m.stop.store(true, Ordering::Relaxed);
        assert!(matches!(go(Some("bon"), 99, &m), Err(ArchiveError::Stopped)));
        assert!(!d.join("s").exists(), "un échec ne laisse rien");
        go(Some("bon"), 99, &Meter::default()).unwrap();
        assert_eq!(fs::read(d.join("s/a.txt")).unwrap(), b"secret");
        fs::write(&z, b"PK pas une archive").unwrap();
        assert!(matches!(go(None, 99, &Meter::default()), Err(ArchiveError::Broken(_))));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn noms_d_archives() {
        assert_eq!((stem("a.tar.gz"), stem("é.zip"), stem("sans"), stem(".tar.gz")), ("a", "é", "sans", ".tar"));
        assert_eq!(
            (kind("a.ZIP"), kind("a.tar.xz"), kind("a.gz"), kind("a.txt"), kind("a.rar")),
            (Some(Kind::Zip), Some(Kind::Other), None, None, Some(Kind::Other))
        );
    }
}
