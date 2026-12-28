#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod apps;
#[cfg(windows)]
mod bar;
#[cfg(windows)]
mod launcher;
#[cfg(windows)]
mod panel;
#[cfg(windows)]
mod status;
#[cfg(windows)]
mod taskbar;
#[cfg(windows)]
mod tasks;

// [DAP-01]
#[cfg(windows)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some(taskbar::GUARD) => return taskbar::guard(args.get(1).and_then(|p| p.parse().ok())),
        Some("--rendre") => return taskbar::give_back(),
        _ => {}
    }
    shade_win::sys::dark_menus();
    if let Err(e) = app::run() {
        taskbar::give_back();
        shade_win::sys::alert(&format!("La barre de SHADE n’a pas pu démarrer.\n\n{e}"));
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("La barre de SHADE fonctionne pour l’instant sous Windows 10 et 11.");
    std::process::exit(1);
}
