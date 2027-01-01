#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod bureau;
#[cfg(windows)]
mod calcul;
#[cfg(windows)]
mod capture;
#[cfg(windows)]
mod depart;
#[cfg(windows)]
mod dock;
#[cfg(windows)]
mod fichiers;
#[cfg(windows)]
mod focus;
#[cfg(windows)]
mod host;
#[cfg(windows)]
mod images;
#[cfg(windows)]
mod lecteur;
#[cfg(windows)]
mod maj;
#[cfg(windows)]
mod plan;
#[cfg(windows)]
mod presse;
#[cfg(windows)]
mod reglages;
#[cfg(windows)]
mod session;
#[cfg(windows)]
mod taches;
#[cfg(windows)]
mod trace;
#[cfg(windows)]
mod vue;

// [HOT-01]
#[cfg(windows)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some(host::GUARD) => return host::guard(args.get(1).and_then(|p| p.parse().ok())),
        Some(session::RUN) => return std::env::current_exe().iter().for_each(|e| session::run(e, false)),
        Some(depart::START) => return depart::run(args.get(1).cloned()),
        Some(shade_core::assist::RELAY) => return shade_win::assist::relay(),
        Some(taches::agir::ORDER) => taches::agir::helper(&args[1..]),
        Some(lecteur::ORDER) => {
            journal();
            return lecteur::main(args.get(1).map(Into::into));
        }
        Some("--rendre") => return depart::give_back(),
        _ => {}
    }
    journal();
    let args = if args.first().is_some_and(|a| a == maj::AFTER) {
        maj::wait(args.get(1).and_then(|p| p.parse().ok()));
        Vec::new()
    } else {
        args
    };
    if let Err(e) = host::run(args) {
        shade_win::sys::crisis(&format!("SHADE n’a pas pu démarrer.\n\n{e}"));
        std::process::exit(1);
    }
}

// [HOT-12]
#[cfg(windows)]
fn journal() {
    std::panic::set_hook(Box::new(|i| {
        let Some(p) = shade_win::sys::config_path().map(|p| p.with_file_name("plantage.txt")) else { return };
        let old = std::fs::read_to_string(&p).unwrap_or_default();
        let kept: String = old.lines().rev().take(40).collect::<Vec<_>>().into_iter().rev().map(|l| format!("{l}\n")).collect();
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = std::fs::write(p, format!("{kept}{at} {} : {i}\n", env!("CARGO_PKG_VERSION")));
    }));
}

#[cfg(not(windows))]
fn main() {
    eprintln!("SHADE fonctionne pour l’instant sous Windows 10 et 11.");
    std::process::exit(1);
}
