#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod audio;
#[cfg(windows)]
mod menu;
#[cfg(windows)]
mod prompt;
#[cfg(windows)]
mod sensors;
#[cfg(windows)]
mod services;
#[cfg(windows)]
mod surface;

#[cfg(windows)]
use shade_win::{screen, sys};

// [APP-01]
#[cfg(windows)]
fn main() {
    sys::dark_menus();
    if let Err(e) = app::run() {
        sys::alert(&format!("SHADE n’a pas pu démarrer.\n\n{e}"));
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("SHADE fonctionne pour l’instant sous Windows 10 et 11.");
    std::process::exit(1);
}
