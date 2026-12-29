use std::path::{Path, PathBuf};
use std::thread;

use shade_win::menu::{self, Place, Row};
pub use shade_win::shell::{launch, target};
use shade_win::{bus, image, sys};
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE, HGLOBAL, HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, IDataObject};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{CF_HDROP, DROPEFFECT_COPY, DROPEFFECT_LINK, DROPEFFECT_MOVE};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegDeleteTreeW, RegSetKeyValueW};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, PCSTR, PSTR, PWSTR, Result, w};

use super::{annuler, copie};
use shade_core::files::{count, fold, place_name};
use shade_core::undo::Deed;
use shade_win::clip::global;
pub use shade_win::clip::{copy_text, read_text};

// [OPE-01]
pub enum Job {
    Copy(Vec<PathBuf>, PathBuf),
    Move(Vec<PathBuf>, PathBuf),
    Trash(Vec<PathBuf>),
    Erase(Vec<PathBuf>),
    Rename(PathBuf, String),
}

fn item(p: &Path) -> Result<IShellItem> {
    unsafe { SHCreateItemFromParsingName(&HSTRING::from(p.as_os_str()), None) }
}

// [OPE-02]
pub fn run(owner: HWND, job: Job) {
    let h = owner.0 as isize;
    match job {
        Job::Copy(v, to) => copie::start(owner, v, to, false),
        Job::Move(v, to) => copie::start(owner, v, to, true),
        job => {
            thread::spawn(move || {
                if let Job::Erase(v) = &job
                    && !sure(v)
                {
                    return;
                }
                let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
                act(HWND(h as *mut _), &job);
                bus::tell(bus::FILES);
            });
        }
    }
}

// [OPE-20]
fn sure(v: &[PathBuf]) -> bool {
    let what = match v {
        [p] => format!("« {} »", place_name(&p.to_string_lossy())),
        v => count(v.len(), "élément", "éléments"),
    };
    sys::confirm("Supprimer définitivement", &format!("Supprimer {what} sans passer par la corbeille ?\n\nCette action ne peut pas être annulée."), "Supprimer")
}

// [OPE-21]
pub fn act(owner: HWND, job: &Job) {
    let since = annuler::now().saturating_sub(10_000_000);
    classic(owner, job);
    let gone = |v: &[PathBuf]| v.iter().filter(|p| std::fs::symlink_metadata(p).is_err()).cloned().collect::<Vec<_>>();
    match job {
        Job::Rename(p, n) if p.with_file_name(n).exists() && (!p.exists() || fold(&p.file_name().unwrap_or_default().to_string_lossy()) == fold(n)) => {
            annuler::renamed(p, n);
        }
        Job::Trash(v) => {
            let v = gone(v);
            if !v.is_empty() {
                annuler::note(format!("Suppression de {}", annuler::what(&v)), Deed::Thrown(v, since));
            }
        }
        Job::Erase(v) if !gone(v).is_empty() => {
            annuler::note(format!("Suppression définitive de {}", annuler::what(v)), Deed::Fixed("Ces fichiers ne sont pas passés par la corbeille."));
        }
        _ => {}
    }
}

// [OPE-19]
pub fn classic(owner: HWND, job: &Job) {
    let r = perform(owner, job);
    if let Err(e) = r
        && e.code().0 as u32 != 0x8027_0000
        && e.code().0 as u32 != 0x8000_4004
    {
        sys::alert(&e.message());
    }
}

fn perform(owner: HWND, job: &Job) -> Result<()> {
    unsafe {
        let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        op.SetOwnerWindow(owner)?;
        let mut flags = FOF_NOCONFIRMMKDIR | FOF_ALLOWUNDO;
        match job {
            Job::Copy(v, to) => {
                let to = item(to)?;
                if v.iter().all(|p| p.parent().is_some_and(|d| item(d).and_then(|d| d.Compare(&to, SICHINT_CANONICAL.0 as u32)).is_ok_and(|c| c == 0))) {
                    flags |= FOF_RENAMEONCOLLISION;
                }
                op.SetOperationFlags(flags)?;
                for p in v {
                    op.CopyItem(&item(p)?, &to, None, None)?;
                }
            }
            Job::Move(v, to) => {
                op.SetOperationFlags(flags)?;
                let to = item(to)?;
                for p in v {
                    op.MoveItem(&item(p)?, &to, None, None)?;
                }
            }
            Job::Trash(v) => {
                op.SetOperationFlags(flags | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING)?;
                for p in v {
                    op.DeleteItem(&item(p)?, None)?;
                }
            }
            Job::Erase(v) => {
                op.SetOperationFlags(FOF_NOCONFIRMMKDIR | FOF_NOCONFIRMATION)?;
                for p in v {
                    op.DeleteItem(&item(p)?, None)?;
                }
            }
            Job::Rename(p, n) => {
                op.SetOperationFlags(flags)?;
                op.RenameItem(&item(p)?, &HSTRING::from(n), None)?;
            }
        }
        op.PerformOperations()
    }
}

fn effect_format() -> u32 {
    unsafe { RegisterClipboardFormatW(w!("Preferred DropEffect")) }
}

// [OPE-04]
pub fn copy(owner: HWND, v: &[PathBuf], cut: bool) -> Result<()> {
    let mut b: Vec<u8> = Vec::new();
    for n in [size_of::<DROPFILES>() as u32, 0, 0, 0, 1] {
        b.extend(n.to_le_bytes());
    }
    for p in v {
        b.extend(p.to_string_lossy().encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    }
    b.extend([0, 0]);
    let e = if cut { DROPEFFECT_MOVE.0 } else { DROPEFFECT_COPY.0 | DROPEFFECT_LINK.0 };
    unsafe {
        OpenClipboard(Some(owner))?;
        let _ = EmptyClipboard();
        let r = SetClipboardData(CF_HDROP.0 as u32, Some(HANDLE(global(&b)?.0)))
            .and_then(|_| SetClipboardData(effect_format(), Some(HANDLE(global(&e.to_le_bytes())?.0))));
        let _ = CloseClipboard();
        r.map(|_| ())
    }
}

// [OPE-06]
pub fn dropped(h: HDROP) -> Vec<PathBuf> {
    unsafe {
        (0..DragQueryFileW(h, u32::MAX, None))
            .map(|i| {
                let mut b = vec![0u16; DragQueryFileW(h, i, None) as usize + 1];
                DragQueryFileW(h, i, Some(&mut b));
                PathBuf::from(String::from_utf16_lossy(&b[..b.len() - 1]))
            })
            .collect()
    }
}

// [OPE-07]
pub fn can_paste() -> bool {
    unsafe { IsClipboardFormatAvailable(CF_HDROP.0 as u32) }.is_ok()
}

pub fn paste(owner: HWND, to: &Path) {
    let got = unsafe {
        if OpenClipboard(Some(owner)).is_err() {
            return;
        }
        let files = GetClipboardData(CF_HDROP.0 as u32).map(|h| dropped(HDROP(h.0))).unwrap_or_default();
        let cut = GetClipboardData(effect_format()).is_ok_and(|h| {
            let g = HGLOBAL(h.0);
            let p = GlobalLock(g).cast::<u32>();
            let m = !p.is_null() && GlobalSize(g) >= 4 && p.read_unaligned() & DROPEFFECT_MOVE.0 != 0;
            let _ = GlobalUnlock(g);
            m
        });
        if cut {
            let _ = EmptyClipboard();
        }
        let _ = CloseClipboard();
        (files, cut)
    };
    if !got.0.is_empty() {
        run(owner, if got.1 { Job::Move(got.0, to.into()) } else { Job::Copy(got.0, to.into()) });
    }
}

// [OPE-08]
fn idlists(v: &[PathBuf]) -> Vec<*mut ITEMIDLIST> {
    v.iter().map(|p| unsafe { ILCreateFromPathW(&HSTRING::from(p.as_os_str())) }).filter(|p| !p.is_null()).collect()
}

struct Lists(Vec<*mut ITEMIDLIST>);

impl Drop for Lists {
    fn drop(&mut self) {
        self.0.iter().for_each(|p| unsafe { ILFree(Some(*p)) });
    }
}

impl Lists {
    fn new(v: &[PathBuf]) -> Self {
        Self(idlists(v))
    }

    fn array(&self) -> Result<IShellItemArray> {
        let c: Vec<*const ITEMIDLIST> = self.0.iter().map(|p| *p as *const _).collect();
        unsafe { SHCreateShellItemArrayFromIDLists(&c) }
    }
}

// [OPE-09]
pub fn drag(owner: HWND, v: &[PathBuf]) -> Result<()> {
    unsafe {
        let d: IDataObject = Lists::new(v).array()?.BindToHandler(None, &BHID_DataObject)?;
        SHDoDragDrop(Some(owner), &d, None, DROPEFFECT_COPY | DROPEFFECT_MOVE | DROPEFFECT_LINK).map(|_| ())
    }
}

// [OPE-10]
pub fn shell_menu(owner: HWND, v: &[PathBuf]) -> Result<()> {
    unsafe {
        let m: IContextMenu = Lists::new(v).array()?.BindToHandler(None, &BHID_SFUIObject)?;
        let h = CreatePopupMenu()?;
        m.QueryContextMenu(h, 0, 1, 0x7FFF, CMF_NORMAL | CMF_EXPLORE).ok()?;
        let id = menu::show(rows_of(h, m.cast::<IContextMenu2>().ok().as_ref(), 0), Place::Cursor);
        let verb = id.map(|id| {
            let mut b = [0u16; 64];
            let _ = m.GetCommandString(id as usize - 1, GCS_VERBW, None, PSTR(b.as_mut_ptr().cast()), b.len() as u32);
            sys::wide(&b).to_lowercase()
        });
        let r = match id {
            Some(_) if verb.as_deref() == Some("paste") && v.len() == 1 => {
                paste(owner, &v[0]);
                Ok(())
            }
            Some(id) => m.InvokeCommand(&CMINVOKECOMMANDINFO {
                cbSize: size_of::<CMINVOKECOMMANDINFO>() as u32,
                hwnd: owner,
                lpVerb: PCSTR((id as usize - 1) as *const u8),
                nShow: SW_SHOWNORMAL.0,
                ..Default::default()
            }),
            None => Ok(()),
        };
        let _ = DestroyMenu(h);
        r
    }
}

// [OPE-18]
fn rows_of(h: HMENU, m: Option<&IContextMenu2>, depth: u32) -> Vec<Row<u32>> {
    let mut v = Vec::new();
    for i in 0..unsafe { GetMenuItemCount(Some(h)) }.max(0) as u32 {
        let mut b = [0u16; 260];
        let mut f = MENUITEMINFOW {
            cbSize: size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_FTYPE | MIIM_STATE | MIIM_ID | MIIM_SUBMENU | MIIM_STRING | MIIM_BITMAP,
            dwTypeData: PWSTR(b.as_mut_ptr()),
            cch: b.len() as u32,
            ..Default::default()
        };
        if unsafe { GetMenuItemInfoW(h, i, true, &mut f) }.is_err() {
            continue;
        }
        if f.fType.contains(MFT_SEPARATOR) {
            v.push(Row::Line);
            continue;
        }
        let t = sys::wide(&b).replace("&&", "\u{1}").replace('&', "").replace('\u{1}', "&");
        if t.is_empty() {
            continue;
        }
        let image = (!(-1..=11).contains(&(f.hbmpItem.0 as isize))).then(|| image::pixels(f.hbmpItem)).flatten();
        let image = image.and_then(|p| if p.width().max(p.height()) > 24 { image::fit(p, 20, 20, false) } else { Some(p) });
        let off = f.fState.contains(MFS_DISABLED);
        let r = if !f.hSubMenu.is_invalid() && depth < 3 {
            if let Some(m) = m {
                let _ = unsafe { m.HandleMenuMsg(WM_INITMENUPOPUP, WPARAM(f.hSubMenu.0 as usize), LPARAM(i as isize)) };
            }
            Row::sub(&t, rows_of(f.hSubMenu, m, depth + 1))
        } else {
            Row::new(&t, f.wID)
        };
        v.push(r.image(image).check(f.fState.contains(MFS_CHECKED)).when(!off));
    }
    v
}

// [OPE-13]
pub fn known(id: &windows::core::GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}

const CLASSES: [&str; 2] = ["Software\\Classes\\Directory\\shell", "Software\\Classes\\Drive\\shell"];
const WIN_E: &str = "Software\\Classes\\CLSID\\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}";

// [OPE-14]
pub fn is_default() -> bool {
    CLASSES.iter().all(|c| sys::reg_text(HKEY_CURRENT_USER, c, "").is_some_and(|v| v == "shade"))
}

// [OPE-17]
pub fn is_stale() -> bool {
    let exe = std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_default();
    let has = |k: &str| sys::reg_text(HKEY_CURRENT_USER, k, "").is_some_and(|c| c.starts_with(&format!("\"{exe}\" ")));
    is_default() && !(has(&format!("{}\\shade\\command", CLASSES[0])) && has(&format!("{WIN_E}\\shell\\opennewwindow\\command")))
}

// [OPE-15]
pub fn set_default(on: bool) -> Result<()> {
    let set = |k: &str, n: &str, v: &str| {
        let b: Vec<u16> = v.encode_utf16().chain([0]).collect();
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k), &HSTRING::from(n), REG_SZ.0, Some(b.as_ptr().cast()), (b.len() * 2) as u32) }.ok()
    };
    let exe = std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_default();
    for c in CLASSES {
        let own = format!("{c}\\shade");
        if on {
            if let Some(old) = sys::reg_text(HKEY_CURRENT_USER, c, "").filter(|v| v != "shade") {
                set(c, "ShadePrecedent", &old)?;
            }
            set(&own, "", "Ouvrir avec SHADE")?;
            set(&own, "Icon", &exe)?;
            set(&format!("{own}\\command"), "", &format!("\"{exe}\" \"%1\""))?;
            set(c, "", "shade")?;
        } else {
            match sys::reg_text(HKEY_CURRENT_USER, c, "ShadePrecedent") {
                Some(old) => {
                    set(c, "", &old)?;
                    let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(c), w!("ShadePrecedent")) };
                }
                None => {
                    let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(c), w!("")) };
                }
            }
            let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(own)) };
        }
    }
    if on {
        let k = format!("{WIN_E}\\shell\\opennewwindow\\command");
        set(&k, "", &format!("\"{exe}\" --fichiers"))?;
        set(&k, "DelegateExecute", "")?;
    } else {
        let r = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(WIN_E)) };
        if r != ERROR_SUCCESS && r.0 != 2 {
            return r.ok();
        }
    }
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copier_renommer_deplacer_supprimer() {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let d = std::env::temp_dir().join(format!("shade-ops-{}", std::process::id()));
        std::fs::create_dir_all(d.join("cible")).unwrap();
        std::fs::create_dir_all(d.join("dossier/sous")).unwrap();
        std::fs::write(d.join("été.txt"), "a").unwrap();
        std::fs::write(d.join("dossier/sous/b.txt"), "b").unwrap();
        let no = HWND::default();
        let go = |j: Job| perform(no, &j).unwrap();
        go(Job::Copy(vec![d.join("été.txt"), d.join("dossier")], d.join("cible")));
        assert!(d.join("cible/été.txt").exists() && d.join("cible/dossier/sous/b.txt").exists() && d.join("été.txt").exists());
        go(Job::Copy(vec![d.join("été.txt")], d.clone()));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 4, "une copie sur place prend un autre nom");
        go(Job::Rename(d.join("été.txt"), "hiver.txt".into()));
        assert!(d.join("hiver.txt").exists() && !d.join("été.txt").exists());
        go(Job::Move(vec![d.join("hiver.txt")], d.join("cible")));
        assert!(d.join("cible/hiver.txt").exists() && !d.join("hiver.txt").exists());
        go(Job::Trash(vec![d.join("cible"), d.join("dossier")]));
        assert!(!d.join("cible").exists() && !d.join("dossier").exists());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn presse_papiers_de_fichiers() {
        let v = [std::env::temp_dir()];
        copy(HWND::default(), &v, true).unwrap();
        assert!(can_paste());
        let got = unsafe {
            OpenClipboard(None).unwrap();
            let g = dropped(HDROP(GetClipboardData(CF_HDROP.0 as u32).unwrap().0));
            let _ = CloseClipboard();
            g
        };
        assert_eq!(got, v);
        copy_text(HWND::default(), "C:\\été").unwrap();
        assert_eq!(read_text(HWND::default()).as_deref(), Some("C:\\été"));
    }

    #[test]
    fn remplacer_puis_rendre_l_explorateur() {
        let before: Vec<_> = CLASSES.iter().map(|c| sys::reg_text(HKEY_CURRENT_USER, c, "")).collect();
        if is_default() {
            return;
        }
        set_default(true).unwrap();
        assert!(is_default());
        set_default(false).unwrap();
        assert_eq!(CLASSES.iter().map(|c| sys::reg_text(HKEY_CURRENT_USER, c, "")).collect::<Vec<_>>(), before);
    }
}
