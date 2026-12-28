use std::path::{Path, PathBuf};

use shade_core::files::extension;
use shade_core::icons;
use shade_win::menu::Row;
use shade_win::{screen, sys};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_ALL, CLSCTX_LOCAL_SERVER, CoCreateInstance, IPersistFile};
use windows::Win32::UI::Shell::{DesktopWallpaper, FOLDERID_Desktop, IDesktopWallpaper, IShellLinkW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW};
use windows::core::{HSTRING, Interface, PCWSTR, Result, w};

use super::ops;

// [OUT-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tool {
    Wall(Option<usize>),
    Print,
    Admin,
    Reveal,
    Link(bool),
}

fn ext(p: &Path) -> String {
    extension(&p.file_name().unwrap_or_default().to_string_lossy()).to_lowercase()
}

fn picture(p: &Path) -> bool {
    matches!(ext(p).as_str(), "jpg" | "jpeg" | "jpe" | "jfif" | "png" | "bmp" | "dib" | "gif" | "tif" | "tiff" | "webp" | "heic" | "avif")
}

// [OUT-02]
pub fn rows<A>(v: &[PathBuf], f: impl Fn(Tool) -> A) -> Vec<Row<A>> {
    let mut r = Vec::new();
    if v.is_empty() || v.iter().any(|p| p.is_dir()) {
        return r;
    }
    let images = v.iter().all(|p| picture(p));
    if let [p] = v {
        let all = screen::monitors();
        let name = "Définir en fond d’écran";
        if images && all.len() > 1 {
            let mut s = vec![Row::new("Tous les écrans", f(Tool::Wall(None))), Row::Line];
            s.extend(
                all.iter()
                    .enumerate()
                    .map(|(i, m)| Row::new(&format!("Écran {}{}", i + 1, if m.primary { " (principal)" } else { "" }), f(Tool::Wall(Some(i))))),
            );
            r.push(Row::sub(name, s).icon(icons::DESKTOP));
        } else if images {
            r.push(Row::new(name, f(Tool::Wall(None))).icon(icons::DESKTOP));
        }
        let e = ext(p);
        if matches!(e.as_str(), "exe" | "bat" | "cmd" | "msc" | "lnk") {
            r.push(Row::new("Exécuter en tant qu’administrateur", f(Tool::Admin)).icon(icons::LOCK));
        }
        if e == "lnk" {
            r.push(Row::new("Ouvrir l’emplacement du fichier", f(Tool::Reveal)).icon(icons::FOLDER));
        }
    }
    if v.iter().all(|p| picture(p) || matches!(ext(p).as_str(), "pdf" | "txt" | "doc" | "docx" | "rtf" | "xls" | "xlsx" | "ppt" | "pptx")) {
        r.push(Row::new("Imprimer", f(Tool::Print)).icon(icons::FILE_TEXT));
    }
    r
}

// [OUT-03]
pub fn links<A>(v: &[PathBuf], f: impl Fn(Tool) -> A) -> Row<A> {
    let home = ops::known(&FOLDERID_Desktop);
    if v.first().and_then(|p| p.parent()) == home.as_deref() {
        return Row::new("Créer un raccourci", f(Tool::Link(false))).icon(icons::LINK);
    }
    Row::sub("Créer un raccourci", vec![Row::new("Dans ce dossier", f(Tool::Link(false))), Row::new("Sur le Bureau", f(Tool::Link(true)))]).icon(icons::LINK)
}

// [OUT-04]
pub fn run(owner: HWND, v: &[PathBuf], t: Tool) {
    let each = |verb: PCWSTR| v.iter().for_each(|p| ops::launch(owner, p, verb, None, None));
    let Some(first) = v.first() else { return };
    let r = match t {
        Tool::Wall(s) => wall(first, s),
        Tool::Link(desk) => v.iter().try_for_each(|p| link(p, desk)),
        Tool::Print => {
            each(w!("print"));
            Ok(())
        }
        Tool::Admin => {
            each(w!("runas"));
            Ok(())
        }
        Tool::Reveal => {
            match ops::target(first).and_then(|p| p.parent().map(Path::to_path_buf)).filter(|p| p.is_dir()) {
                Some(d) => super::win::open(d, true),
                None => sys::alert("L’emplacement de ce raccourci est introuvable."),
            }
            Ok(())
        }
    };
    if let Err(e) = r {
        sys::alert(&e.message());
    }
}

// [OUT-05]
fn wall(p: &Path, on: Option<usize>) -> Result<()> {
    let f = HSTRING::from(p.as_os_str());
    let set = || unsafe {
        let d: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER)?;
        let Some(m) = on.and_then(|i| screen::monitors().into_iter().nth(i)) else { return d.SetWallpaper(PCWSTR::null(), &f) };
        for i in 0..d.GetMonitorDevicePathCount()? {
            let id = screen::take(d.GetMonitorDevicePathAt(i)?);
            let h = HSTRING::from(&id);
            if !id.is_empty() && d.GetMonitorRECT(&h).is_ok_and(|r| r == m.rect) {
                return d.SetWallpaper(&h, &f);
            }
        }
        d.SetWallpaper(PCWSTR::null(), &f)
    };
    set().or_else(|_| unsafe { SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, Some(f.as_ptr() as *mut _), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) })
}

// [OUT-06]
fn link(p: &Path, desk: bool) -> Result<()> {
    let dir = if desk { ops::known(&FOLDERID_Desktop) } else { p.parent().map(Path::to_path_buf) };
    let Some(dir) = dir else { return Ok(()) };
    let stem = if p.is_dir() { p.file_name() } else { p.file_stem() }.unwrap_or_default().to_string_lossy().into_owned();
    let name = |i: u32| dir.join(if i == 1 { format!("{stem} - Raccourci.lnk") } else { format!("{stem} - Raccourci ({i}).lnk") });
    let Some(to) = (1..500).map(name).find(|t| !t.exists()) else { return Ok(()) };
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?;
        l.SetPath(&HSTRING::from(p.as_os_str()))?;
        if let Some(d) = p.parent() {
            l.SetWorkingDirectory(&HSTRING::from(d.as_os_str()))?;
        }
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(to.as_os_str()), true)
    }
}
