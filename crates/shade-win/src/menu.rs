use shade_core::config::{Config, Kind, Style};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, HMENU, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, SetForegroundWindow, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, TrackPopupMenu,
};
use windows::core::{HSTRING, PCWSTR};

use crate::screen::Monitor;
use crate::sys;

// [MNU-01]
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Variant(usize),
    ModuleStyle(Option<Style>),
    Style(Style),
    Hide,
    Toggle(Kind),
    Send(String),
    Accent(&'static str),
    Tint(&'static str),
    Hardness(f32),
    Blur(f32),
    Radius(f32),
    Size(f32),
    Font(&'static str),
    Glass,
    City,
    Rss,
    Stocks,
    PublicIp,
    OpenConfig,
    Reset,
    Autostart,
    Quit,
}

// [MNU-02]
struct Builder {
    actions: Vec<Action>,
}

impl Builder {
    fn sub(&mut self, parent: HMENU, name: &str, fill: impl FnOnce(&mut Self, HMENU)) {
        if let Ok(m) = unsafe { CreatePopupMenu() } {
            fill(self, m);
            let _ = unsafe { AppendMenuW(parent, MF_POPUP, m.0 as usize, &HSTRING::from(name)) };
        }
    }

    fn item(&mut self, m: HMENU, name: &str, on: bool, a: Action) {
        self.actions.push(a);
        let f = if on { MF_STRING | MF_CHECKED } else { MF_STRING };
        let _ = unsafe { AppendMenuW(m, f, self.actions.len(), &HSTRING::from(name)) };
    }

    fn line(&mut self, m: HMENU) {
        let _ = unsafe { AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null()) };
    }
}

pub const ACCENTS: [(&str, &str); 9] = [
    ("Rouge Black-Lab", "#ff1654"),
    ("Rouge", "#ff2a2a"),
    ("Orange", "#ff8a1f"),
    ("Jaune", "#f5c542"),
    ("Vert", "#2fd08a"),
    ("Turquoise", "#17b8a6"),
    ("Bleu", "#3fa9ff"),
    ("Violet", "#a06bff"),
    ("Blanc", "#ffffff"),
];

const TINTS: [(&str, &str); 6] = [
    ("Noir fumé", "#0f0f12"),
    ("Anthracite", "#2a2a2f"),
    ("Bordeaux", "#3d0c1a"),
    ("Bleu nuit", "#12233f"),
    ("Vert bouteille", "#12332c"),
    ("Givré", "#eef1f5"),
];

// [MNU-03]
pub fn show(owner: HWND, cfg: &Config, index: Option<usize>, monitors: &[Monitor], current: Option<&str>) -> Option<Action> {
    let mut b = Builder { actions: Vec::new() };
    let root = unsafe { CreatePopupMenu() }.ok()?;
    if let Some(p) = index.and_then(|i| cfg.modules.get(i)) {
        if !p.module.variants().is_empty() {
            b.sub(root, "Variante", |b, m| {
                for (i, n) in p.module.variants().iter().enumerate() {
                    b.item(m, n, p.variante == i, Action::Variant(i));
                }
            });
        }
        b.sub(root, "Style de ce module", |b, m| {
            b.item(m, "Comme les autres", p.style.is_none(), Action::ModuleStyle(None));
            b.item(m, "Monolith", p.style == Some(Style::Monolith), Action::ModuleStyle(Some(Style::Monolith)));
            b.item(m, "Orbit", p.style == Some(Style::Orbit), Action::ModuleStyle(Some(Style::Orbit)));
        });
        if monitors.len() > 1 {
            b.sub(root, "Envoyer vers", |b, m| {
                for (i, s) in monitors.iter().enumerate() {
                    let n = format!("Écran {}{}", i + 1, if s.primary { " (principal)" } else { "" });
                    b.item(m, &n, current == Some(s.name.as_str()), Action::Send(s.name.clone()));
                }
            });
        }
        b.item(root, "Masquer ce module", false, Action::Hide);
        b.line(root);
    }
    b.sub(root, "Modules", |b, m| {
        for k in Kind::ALL {
            let on = cfg.modules.iter().any(|p| p.module == k && p.visible);
            b.item(m, k.label(), on, Action::Toggle(k));
        }
    });
    b.sub(root, "Style général", |b, m| {
        b.item(m, "Monolith", cfg.style == Style::Monolith, Action::Style(Style::Monolith));
        b.item(m, "Orbit", cfg.style == Style::Orbit, Action::Style(Style::Orbit));
    });
    b.sub(root, "Apparence", |b, m| {
        b.sub(m, "Accent", |b, m| ACCENTS.iter().for_each(|(n, c)| b.item(m, n, cfg.verre.accent.eq_ignore_ascii_case(c), Action::Accent(c))));
        b.sub(m, "Teinte", |b, m| TINTS.iter().for_each(|(n, c)| b.item(m, n, cfg.verre.teinte.eq_ignore_ascii_case(c), Action::Tint(c))));
        b.sub(m, "Dureté du verre", |b, m| steps(b, m, &[15.0, 35.0, 50.0, 62.0, 75.0, 90.0, 100.0], cfg.verre.durete, " %", Action::Hardness));
        b.sub(m, "Flou", |b, m| steps(b, m, &[0.0, 10.0, 22.0, 35.0, 50.0], cfg.verre.flou, " px", Action::Blur));
        b.sub(m, "Arrondi", |b, m| steps(b, m, &[0.0, 8.0, 14.0, 20.0, 32.0, 48.0], cfg.verre.arrondi, " px", Action::Radius));
        b.sub(m, "Taille des modules", |b, m| steps(b, m, &[60.0, 75.0, 90.0, 100.0, 110.0, 125.0, 150.0], cfg.taille, " %", Action::Size));
        b.sub(m, "Police", |b, m| {
            b.item(m, "Doto (pixel)", cfg.police == "doto", Action::Font("doto"));
            b.item(m, "DM Sans", cfg.police == "dmsans", Action::Font("dmsans"));
        });
        b.item(m, "Effet de verre", cfg.verre.actif, Action::Glass);
    });
    b.sub(root, "Services", |b, m| {
        b.item(m, "Ville de la météo…", !cfg.meteo.ville.is_empty(), Action::City);
        b.item(m, "Flux RSS…", !cfg.rss.flux.is_empty(), Action::Rss);
        b.item(m, "Valeurs de bourse…", !cfg.bourse.valeurs.is_empty(), Action::Stocks);
        b.item(m, "Afficher l’adresse IP externe", cfg.ip_externe, Action::PublicIp);
    });
    b.line(root);
    b.item(root, "Replacer les modules", false, Action::Reset);
    b.item(root, "Ouvrir le fichier de réglages", false, Action::OpenConfig);
    b.item(root, "Démarrer avec Windows", sys::autostart(), Action::Autostart);
    b.line(root);
    b.item(root, "Quitter SHADE", false, Action::Quit);
    let mut p = POINT::default();
    let pick = unsafe {
        let _ = GetCursorPos(&mut p);
        let _ = SetForegroundWindow(owner);
        let r = TrackPopupMenu(root, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, owner, None);
        let _ = DestroyMenu(root);
        r.0 as usize
    };
    pick.checked_sub(1).and_then(|i| b.actions.into_iter().nth(i))
}

// [MNU-04]
fn steps(b: &mut Builder, m: HMENU, v: &[f32], now: f32, unit: &str, f: fn(f32) -> Action) {
    for s in v {
        b.item(m, &format!("{s:.0}{unit}"), (now - s).abs() < 0.5, f(*s));
    }
}
