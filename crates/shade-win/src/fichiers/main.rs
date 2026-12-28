#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod ops;
#[cfg(windows)]
mod scan;
#[cfg(windows)]
mod tab;
#[cfg(windows)]
mod view;
#[cfg(windows)]
mod win;

// [FEN-01]
#[cfg(windows)]
fn main() {
    shade_win::sys::dark_menus();
    if let Err(e) = win::run() {
        shade_win::sys::alert(&format!("L’explorateur n’a pas pu démarrer.\n\n{e}"));
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("L’explorateur de SHADE fonctionne pour l’instant sous Windows 10 et 11.");
    std::process::exit(1);
}
