#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod bureau;
#[cfg(windows)]
mod dock;
#[cfg(windows)]
mod fichiers;
#[cfg(windows)]
mod host;

// [HOT-01]
#[cfg(windows)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some(host::GUARD) => return host::guard(args.get(1).and_then(|p| p.parse().ok())),
        Some("--rendre") => return dock::taskbar::give_back(),
        _ => {}
    }
    if let Err(e) = host::run(args) {
        shade_win::sys::alert(&format!("SHADE n’a pas pu démarrer.\n\n{e}"));
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("SHADE fonctionne pour l’instant sous Windows 10 et 11.");
    std::process::exit(1);
}
