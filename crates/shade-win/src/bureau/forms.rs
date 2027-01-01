use shade_core::config::{Config, Kind, from_symbol, to_symbol};
use shade_core::watch;
use shade_win::prompt::{self, Answer, Field, Form};
use shade_win::{fond, look, screen, sys};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
use windows::core::{HSTRING, w};

use super::sensors;

// [FRM-01]
fn reveal(c: &mut Config, k: Kind) {
    c.modules.iter_mut().filter(|p| p.module == k).for_each(|p| p.visible = true);
}

fn lines(t: &str) -> Vec<String> {
    t.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

// [FRM-02]
pub fn city() {
    let help = "Nom de votre ville. Seul ce nom est envoyé à Open-Meteo.\nLe module Lune et ciel s’en sert aussi.\nLaissez vide pour désactiver la météo.";
    if let Some(t) = prompt::ask("Météo", help, &look::config().meteo.ville, false) {
        look::change(|c| {
            c.meteo.ville = t.trim().chars().take(80).collect();
            reveal(c, Kind::Weather);
        });
    }
}

// [FRM-03]
pub fn rss() {
    let help = "Une adresse de flux par ligne (RSS ou Atom).\nLaissez vide pour désactiver le module.";
    if let Some(t) = prompt::ask("Flux RSS", help, &look::config().rss.flux.join("\n"), true) {
        look::change(|c| {
            c.rss.flux = lines(&t);
            reveal(c, Kind::Rss);
        });
    }
}

// [FRM-04]
pub fn stocks() {
    let help = "Un code par ligne.\n\
        Devises : EUR/USD, EUR/PLN, EUR/GBP, EUR/CHF (codes à trois lettres).\n\
        Actions et indices : AIR.PA (Airbus), ^FCHI (CAC 40), BTC-EUR (Bitcoin).\n\
        Autres codes : cherchez un nom sur finance.yahoo.com, le code est affiché à côté.";
    if let Some(t) = prompt::ask("Bourse", help, &look::config().bourse.valeurs.iter().map(|s| from_symbol(s)).collect::<Vec<_>>().join("\n"), true) {
        look::change(|c| {
            c.bourse.valeurs = lines(&t).iter().map(|s| to_symbol(s)).collect();
            reveal(c, Kind::Stocks);
        });
    }
}

// [FRM-05]
pub fn sites() {
    let help = "Un site ou un service par ligne : nom = adresse.\n\
        Une adresse web (https://exemple.fr) ou une machine et son port (192.168.1.10:445).\n\
        Laissez vide pour ne rien surveiller.";
    let Some(t) = prompt::ask("Services web", help, &watch::to_text(&look::config().sites.cibles), true) else { return };
    let (v, bad) = watch::from_text(&t);
    look::change(|c| {
        c.sites.cibles = v;
        reveal(c, Kind::Sites);
    });
    if !bad.is_empty() {
        sys::alert(&format!("Ces lignes n’ont pas été comprises et ne sont pas gardées :\n{}", bad.join("\n")));
    }
}

// [FRM-06]
pub fn disks() {
    let hidden = look::config().disques_masques;
    let all = sensors::letters();
    let fields = all.iter().map(|d| Field::check(d, !hidden.contains(d))).collect();
    let help = "Les disques sont trouvés tout seuls : disques internes, clés USB et lecteurs réseau.\nDécochez ceux que vous ne voulez pas voir.";
    let form = Form { title: "Disques affichés", help, icon: shade_core::icons::DRIVE, fields, yes: "Enregistrer", no: Some("Annuler"), careful: false };
    if let Answer::Yes(v) = prompt::form(form) {
        look::change(|c| {
            c.disques_masques.retain(|d| !all.contains(d));
            c.disques_masques.extend(all.iter().zip(&v).filter(|(_, f)| !f.on()).map(|(d, _)| d.clone()));
        });
    }
}

// [FRM-07]
pub fn choose(folder: bool, from: &std::path::Path) -> Option<String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let more = if folder { FOS_PICKFOLDERS } else { Default::default() };
        d.SetOptions(d.GetOptions().ok()? | FOS_FORCEFILESYSTEM | more).ok()?;
        if !folder {
            let kinds = [COMDLG_FILTERSPEC { pszName: w!("Images"), pszSpec: w!("*.jpg;*.jpeg;*.png;*.bmp;*.webp;*.tif;*.tiff;*.heic;*.avif;*.jxr") }];
            let _ = d.SetFileTypes(&kinds);
        }
        if from.is_dir()
            && let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(from.as_os_str()), None)
        {
            let _ = d.SetFolder(&i);
        }
        let owner: HWND = GetForegroundWindow();
        d.Show(Some(owner)).ok()?;
        Some(fond::take(d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?))
    }
}

// [FRM-08]
pub fn wallpaper(on: Option<usize>) {
    let all = screen::monitors();
    let Some(m) = on.and_then(|i| all.get(i)).or(all.first()) else { return };
    let now = fond::kept(m).path;
    let Some(p) = choose(false, std::path::Path::new(&now).parent().unwrap_or(std::path::Path::new(""))) else { return };
    fond::set_reel(|r| r.actif = false);
    change(on, fond::Change { path: Some(p), ..Default::default() });
}

pub fn change(on: Option<usize>, c: fond::Change) {
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let all = screen::monitors();
        if let Err(e) = fond::set(on.and_then(|i| all.get(i)), c) {
            sys::alert(&e.message());
        }
    });
}

// [FRM-09]
pub fn reel_folder() {
    let r = fond::reel();
    if let Some(d) = choose(true, std::path::Path::new(&r.dossier)) {
        fond::set_reel(|r| (r.dossier, r.derniere, r.actif) = (d, String::new(), true));
        std::thread::spawn(|| {
            if !fond::advance() {
                sys::alert("Ce dossier ne contient aucune image utilisable en fond d’écran.");
                fond::set_reel(|r| r.actif = false);
            }
        });
    }
}

// [FRM-10]
pub fn snip_folder() {
    let now = crate::capture::folder().unwrap_or_default();
    if let Some(d) = choose(true, &now) {
        look::change(|c| c.captures.dossier = d);
    }
}
