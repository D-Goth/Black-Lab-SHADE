use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::ConfigError;
use crate::icons;
use crate::views::View;

// [FIC-01]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: Box<str>,
    key: Box<str>,
    pub size: u64,
    pub time: u64,
    pub dir: bool,
    pub hidden: bool,
    pub link: bool,
}

impl Entry {
    pub fn new(name: &str, size: u64, time: u64, dir: bool, hidden: bool, link: bool) -> Self {
        Self { name: name.into(), key: fold(name).into(), size, time, dir, hidden, link }
    }

    pub fn ext(&self) -> &str {
        if self.dir { "" } else { extension(&self.name) }
    }

    pub fn matches(&self, folded: &str) -> bool {
        folded.is_empty() || self.key.contains(folded)
    }

    pub fn starts(&self, folded: &str) -> bool {
        self.key.starts_with(folded)
    }
}

// [FIC-02]
pub fn extension(n: &str) -> &str {
    let base = n.rsplit(['\\', '/']).next().unwrap_or(n);
    match base.rfind('.') {
        Some(i) if i > 0 => &base[i + 1..],
        _ => "",
    }
}

// [FIC-03]
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' | 'ì' => 'i',
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

// [FIC-04]
pub fn natural(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let run = |s: &[u8], mut k: usize| {
                while k + 1 < s.len() && s[k] == b'0' && s[k + 1].is_ascii_digit() {
                    k += 1;
                }
                let start = k;
                while k < s.len() && s[k].is_ascii_digit() {
                    k += 1;
                }
                (start, k)
            };
            let ((s, e), (t, f)) = (run(a, i), run(b, j));
            let o = (e - s).cmp(&(f - t)).then_with(|| a[s..e].cmp(&b[t..f]));
            if o != Ordering::Equal {
                return o;
            }
            (i, j) = (e, f);
        } else {
            if a[i] != b[j] {
                return a[i].cmp(&b[j]);
            }
            i += 1;
            j += 1;
        }
    }
    (a.len() - i).cmp(&(b.len() - j))
}

// [FIC-05]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    #[default]
    Nom,
    Date,
    Type,
    Taille,
}

impl Sort {
    // [FIC-20]
    pub fn downward(self) -> bool {
        matches!(self, Sort::Date | Sort::Taille)
    }
}

// [FIC-06]
pub fn sort(v: &mut [Entry], by: Sort, down: bool) {
    v.sort_unstable_by(|a, b| {
        let name = || natural(&a.key, &b.key).then_with(|| a.name.cmp(&b.name));
        let o = match by {
            Sort::Nom => name(),
            Sort::Date => a.time.cmp(&b.time).then_with(name),
            Sort::Type => fold(a.ext()).cmp(&fold(b.ext())).then_with(name),
            Sort::Taille => a.size.cmp(&b.size).then_with(name),
        };
        b.dir.cmp(&a.dir).then(if down { o.reverse() } else { o })
    });
}

// [FIC-07]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Folder,
    Image,
    Audio,
    Video,
    Archive,
    Code,
    Text,
    Sheet,
    App,
    Disk,
    Font,
    Link,
    Data,
    Other,
}

// [FIC-08]
pub fn family(e: &str) -> Family {
    let e = e.to_ascii_lowercase();
    match e.as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "ico" | "heic" | "avif" | "tif" | "tiff" | "psd" | "raw" | "cr2" | "nef" | "arw" | "dng" => {
            Family::Image
        }
        "mp3" | "flac" | "wav" | "ogg" | "opus" | "m4a" | "aac" | "wma" | "aiff" | "mid" => Family::Audio,
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" | "flv" | "m4v" | "mpg" | "ts" => Family::Video,
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "bz2" | "zst" | "cab" | "jar" => Family::Archive,
        "rs" | "py" | "js" | "mjs" | "tsx" | "jsx" | "html" | "htm" | "css" | "php" | "c" | "h" | "cpp" | "hpp" | "cs" | "java" | "go" | "rb" | "lua"
        | "sh" | "bat" | "cmd" | "ps1" | "json" | "xml" | "yml" | "yaml" | "toml" | "sql" | "vue" | "svelte" | "wgsl" => Family::Code,
        "txt" | "md" | "pdf" | "doc" | "docx" | "odt" | "rtf" | "log" | "ini" | "cfg" | "conf" | "inc" | "epub" | "ppt" | "pptx" | "odp" => Family::Text,
        "xls" | "xlsx" | "ods" | "csv" | "tsv" => Family::Sheet,
        "exe" | "msi" | "appx" | "msix" | "com" | "scr" => Family::App,
        "iso" | "img" | "vhd" | "vhdx" | "vmdk" | "vdi" | "qcow2" => Family::Disk,
        "ttf" | "otf" | "woff" | "woff2" => Family::Font,
        "lnk" | "url" => Family::Link,
        "db" | "sqlite" | "sqlite3" | "dll" | "sys" | "dat" | "bin" => Family::Data,
        _ => Family::Other,
    }
}

// [FIC-09]
pub fn face(e: &Entry) -> (&'static str, Option<[u8; 3]>) {
    match if e.dir { Family::Folder } else { family(e.ext()) } {
        Family::Folder => (icons::FOLDER, None),
        Family::Image => (icons::IMAGE, Some([86, 180, 233])),
        Family::Audio => (icons::MUSIC, Some([214, 122, 220])),
        Family::Video => (icons::FILM, Some([150, 130, 245])),
        Family::Archive => (icons::ARCHIVE, Some([232, 178, 74])),
        Family::Code => (icons::FILE_CODE, Some([84, 200, 170])),
        Family::Text => (icons::FILE_TEXT, Some([200, 204, 212])),
        Family::Sheet => (icons::SHEET, Some([96, 200, 110])),
        Family::App => (icons::APP, Some([120, 170, 250])),
        Family::Disk => (icons::DISC, Some([190, 190, 200])),
        Family::Font => (icons::FONT, Some([220, 170, 140])),
        Family::Link => (icons::LINK, Some([150, 200, 230])),
        Family::Data => (icons::DATABASE, Some([150, 154, 164])),
        Family::Other => (icons::FILE, Some([160, 164, 174])),
    }
}

// [FIC-10]
pub fn type_name(e: &Entry) -> String {
    if e.dir {
        return if e.link { "Dossier lié".into() } else { "Dossier".into() };
    }
    let x = e.ext();
    let n = match family(x) {
        Family::Image => "Image",
        Family::Audio => "Audio",
        Family::Video => "Vidéo",
        Family::Archive => "Archive",
        Family::Sheet => "Tableur",
        Family::App => "Application",
        Family::Disk => "Image disque",
        Family::Font => "Police",
        Family::Link => return "Raccourci".into(),
        _ => "Fichier",
    };
    if x.is_empty() { n.into() } else { format!("{n} {}", x.to_uppercase()) }
}

// [FIC-11]
pub fn weight(b: u64) -> String {
    const U: [&str; 6] = ["o", "Ko", "Mo", "Go", "To", "Po"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1023.5 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 || v >= 99.95 { format!("{v:.0} {}", U[i]) } else { format!("{v:.1} {}", U[i]).replace('.', ",") }
}

// [FIC-12]
pub fn count(n: usize, one: &str, many: &str) -> String {
    let d = n.to_string();
    let mut s = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            s.push('\u{a0}');
        }
        s.push(c);
    }
    format!("{s} {}", if n < 2 { one } else { many })
}

// [FIC-13]
pub fn valid_name(n: &str) -> Result<(), &'static str> {
    let t = n.trim();
    if t.is_empty() || t == "." || t == ".." {
        return Err("Indiquez un nom.");
    }
    if n.chars().any(|c| "\\/:*?\"<>|".contains(c) || c.is_control()) {
        return Err("Un nom ne peut pas contenir \\ / : * ? \" < > |");
    }
    if n.ends_with(['.', ' ']) {
        return Err("Un nom ne peut pas finir par un point ou une espace.");
    }
    let stem = n.split('.').next().unwrap_or("").to_ascii_uppercase();
    let numbered = |p: &str| stem.strip_prefix(p).is_some_and(|d| d.len() == 1 && d != "0" && d.chars().all(|c| c.is_ascii_digit()));
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || numbered("COM") || numbered("LPT") {
        return Err("Ce nom est réservé par Windows.");
    }
    Ok(())
}

// [FIC-18]
pub fn place_name(p: &str) -> String {
    let t = p.trim_end_matches(['\\', '/']);
    let mut v = t.rsplit(['\\', '/']).filter(|s| !s.is_empty());
    match (v.next(), v.next(), t.starts_with("\\\\")) {
        (Some(share), Some(host), true) => format!("{share} ({host})"),
        (Some(n), _, _) => n.into(),
        _ => p.into(),
    }
}

// [FIC-19]
pub fn shift(v: &mut [String], p: &str, up: bool) -> bool {
    let Some(i) = v.iter().position(|x| x == p) else { return false };
    let j = if up { i.checked_sub(1) } else { Some(i + 1).filter(|j| *j < v.len()) };
    j.inspect(|j| v.swap(i, *j)).is_some()
}

// [FIC-14]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilesConfig {
    pub caches: bool,
    pub apercu: bool,
    pub visionneuse: bool,
    pub archives: bool,
    pub lecteur: bool,
    pub double: bool,
    pub partage: f32,
    pub actions: bool,
    pub hauteur_ligne: f32,
    pub texte: f32,
    pub tri: Sort,
    pub decroissant: bool,
    pub favoris: Vec<String>,
    pub machines: Vec<String>,
    pub fenetre: Option<[i32; 4]>,
    pub agrandie: bool,
    pub vue: View,
    pub taille_icones: f32,
    pub vues: BTreeMap<String, View>,
    pub tris: BTreeMap<String, (Sort, bool)>,
}

impl Default for FilesConfig {
    fn default() -> Self {
        Self {
            caches: false,
            apercu: true,
            visionneuse: true,
            archives: true,
            lecteur: false,
            double: false,
            partage: 0.5,
            actions: true,
            hauteur_ligne: 32.0,
            texte: 14.0,
            tri: Sort::Nom,
            decroissant: false,
            favoris: Vec::new(),
            machines: Vec::new(),
            fenetre: None,
            agrandie: false,
            vue: View::Details,
            taille_icones: 96.0,
            vues: BTreeMap::new(),
            tris: BTreeMap::new(),
        }
    }
}

impl FilesConfig {
    // [FIC-15]
    pub fn load(p: &Path) -> Self {
        let mut c: Self = std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        c.hauteur_ligne = if c.hauteur_ligne.is_finite() { c.hauteur_ligne.clamp(22.0, 64.0) } else { 32.0 };
        c.texte = if c.texte.is_finite() { c.texte.clamp(11.0, 24.0) } else { 14.0 };
        c.taille_icones = if c.taille_icones.is_finite() { c.taille_icones.clamp(40.0, 256.0) } else { 96.0 };
        c.partage = if c.partage.is_finite() { c.partage.clamp(0.2, 0.8) } else { 0.5 };
        c.favoris.truncate(60);
        c.machines.truncate(20);
        c
    }

    // [FIC-16]
    pub fn view_of(&self, dir: &Path) -> View {
        let pc = dir.as_os_str().is_empty();
        self.vues.get(&fold(&dir.to_string_lossy())).copied().unwrap_or(if pc { View::Tuiles } else { self.vue })
    }

    pub fn set_view(&mut self, dir: &Path, v: View) {
        let k = fold(&dir.to_string_lossy());
        if v == self.vue && !k.is_empty() {
            self.vues.remove(&k);
        } else {
            if self.vues.len() >= 500
                && let Some(old) = self.vues.keys().find(|o| !o.is_empty()).cloned()
            {
                self.vues.remove(&old);
            }
            self.vues.insert(k, v);
        }
    }

    // [FIC-21]
    pub fn everywhere(&mut self, v: View) {
        let pc = self.view_of(Path::new(""));
        self.vue = v;
        self.vues.clear();
        self.vues.insert(String::new(), pc);
    }

    // [FIC-22]
    pub fn sort_of(&self, dir: &Path) -> (Sort, bool) {
        self.tris.get(&fold(&dir.to_string_lossy())).copied().unwrap_or((self.tri, self.decroissant))
    }

    pub fn set_sort(&mut self, dir: &Path, by: Sort, down: bool) {
        let k = fold(&dir.to_string_lossy());
        if (by, down) == (self.tri, self.decroissant) {
            self.tris.remove(&k);
            return;
        }
        if self.tris.len() >= 500
            && !self.tris.contains_key(&k)
            && let Some(old) = self.tris.keys().next().cloned()
        {
            self.tris.remove(&old);
        }
        self.tris.insert(k, (by, down));
    }

    pub fn sort_everywhere(&mut self, by: Sort, down: bool) {
        (self.tri, self.decroissant) = (by, down);
        self.tris.clear();
    }

    pub fn save(&self, p: &Path) -> Result<(), ConfigError> {
        crate::config::write_json(self, p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(n: &str) -> Entry {
        Entry::new(n, 0, 0, false, false, false)
    }

    #[test]
    fn tri_naturel() {
        let mut v = vec![f("photo10.jpg"), f("Photo2.jpg"), f("élan"), f("zèbre"), f("eau"), Entry::new("Z", 0, 0, true, false, false), f("photo 002")];
        sort(&mut v, Sort::Nom, false);
        assert_eq!(v.iter().map(|e| &*e.name).collect::<Vec<_>>(), ["Z", "eau", "élan", "photo 002", "Photo2.jpg", "photo10.jpg", "zèbre"]);
        assert_eq!(natural("a007", "a7"), Ordering::Equal);
        assert_eq!(natural("a", "a1"), Ordering::Less);
    }

    #[test]
    fn tri_coherent_sur_un_grand_dossier() {
        let mut v: Vec<Entry> =
            (0..60_000u64).map(|i| Entry::new(&format!("f{}_{}", i * 7919 % 1000, i), i * 31 % 977, i, i % 50 == 0, false, false)).collect();
        for by in [Sort::Nom, Sort::Date, Sort::Type, Sort::Taille] {
            for down in [false, true] {
                sort(&mut v, by, down);
                assert!(v.windows(2).all(|w| w[0].dir >= w[1].dir));
            }
        }
    }

    #[test]
    fn tailles_et_extensions() {
        assert_eq!((weight(0), weight(1023), weight(1536), weight(150 * 1024 * 1024)), ("0 o".into(), "1023 o".into(), "1,5 Ko".into(), "150 Mo".into()));
        assert_eq!((extension("a.tar.gz"), extension(".gitignore"), extension("sans")), ("gz", "", ""));
        assert_eq!(count(1_234_567, "élément", "éléments"), "1\u{a0}234\u{a0}567 éléments");
    }

    #[test]
    fn noms_refuses() {
        for n in ["", " ", "a/b", "a:b", "nul", "COM1.txt", "fin.", "..", "a\u{1}"] {
            assert!(valid_name(n).is_err(), "{n:?}");
        }
        for n in ["rapport.pdf", ".gitignore", "COM10", "été 2026", "lpt"] {
            assert!(valid_name(n).is_ok(), "{n}");
        }
    }

    #[test]
    fn favoris() {
        assert_eq!([r"\\nas\films", r"\\nas\films\", r"D:\Projets\shade", r"Z:\"].map(place_name), ["films (nas)", "films (nas)", "shade", "Z:"]);
        let mut v: Vec<String> = ["a", "b", "c"].map(String::from).into();
        assert!(shift(&mut v, "c", true) && v == ["a", "c", "b"]);
        assert!(!shift(&mut v, "a", true) && !shift(&mut v, "b", false) && !shift(&mut v, "x", true));
        assert!(shift(&mut v, "a", false) && v == ["c", "a", "b"]);
    }

    #[test]
    fn tri_propre_a_chaque_dossier() {
        let (a, b) = (Path::new("C:\\Captures"), Path::new("C:\\Videos"));
        let mut c = FilesConfig::default();
        c.set_sort(a, Sort::Date, true);
        c.set_sort(b, Sort::Type, false);
        assert_eq!(
            (c.sort_of(Path::new("c:\\captures")), c.sort_of(b), c.sort_of(Path::new("C:\\"))),
            ((Sort::Date, true), (Sort::Type, false), (Sort::Nom, false))
        );
        let back: FilesConfig = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        c.set_sort(b, Sort::Nom, false);
        assert_eq!(c.tris.len(), 1);
        for i in 0..600 {
            c.set_sort(Path::new(&format!("C:\\{i}")), Sort::Taille, true);
        }
        assert_eq!(c.tris.len(), 500);
        c.sort_everywhere(Sort::Date, true);
        assert_eq!((c.sort_of(a), c.sort_of(b), c.tris.len()), ((Sort::Date, true), (Sort::Date, true), 0));
    }

    #[test]
    fn vue_de_ce_pc() {
        let (pc, d) = (Path::new(""), Path::new("C:\\a"));
        let mut c = FilesConfig::default();
        assert_eq!((c.view_of(pc), c.view_of(d)), (View::Tuiles, View::Details));
        c.set_view(pc, View::Details);
        assert_eq!(c.view_of(pc), View::Details);
        for i in 0..600 {
            c.set_view(Path::new(&format!("C:\\{i}")), View::Liste);
        }
        c.everywhere(View::Icones);
        assert_eq!((c.view_of(pc), c.view_of(d), c.vues.len()), (View::Details, View::Icones, 1));
    }
}
