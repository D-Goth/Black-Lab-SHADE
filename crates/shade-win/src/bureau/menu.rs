use shade_core::config::{Config, Kind, Style};
use shade_core::icons;
use shade_win::look::{self, Look};
use shade_win::menu::{Place, Row};
use shade_win::screen::Monitor;

// [MNU-01]
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Variant(usize),
    ModuleStyle(Option<Style>),
    Style(Style),
    ModuleBack(Option<bool>),
    Back(Option<bool>),
    Hide,
    Toggle(Kind),
    Send(String),
    Look(Look),
    Size(f32),
    Font(String),
    City,
    Rss,
    Stocks,
    Sites,
    Disks,
    Center,
    Follow,
    PublicIp,
    OpenConfig,
    Reset,
    Quit,
}

fn backs(auto: &str, now: Option<bool>, act: fn(Option<bool>) -> Action) -> Vec<Row<Action>> {
    [(auto, None), ("Avec fond", Some(true)), ("Sans fond", Some(false))].map(|(t, v)| Row::new(t, act(v)).check(now == v)).into()
}

// [MNU-03]
pub fn show(cfg: &Config, index: Option<usize>, monitors: &[Monitor], current: Option<&str>) -> Option<Action> {
    use Action::{Center, City, Disks, Font, Hide, ModuleStyle, OpenConfig, PublicIp, Quit, Reset, Rss, Send, Sites, Size, Stocks, Toggle, Variant};
    let mut v = Vec::new();
    if let Some(p) = index.and_then(|i| cfg.modules.get(i)) {
        if !p.module.variants().is_empty() {
            v.push(Row::sub("Variante", p.module.variants().iter().enumerate().map(|(i, n)| Row::new(n, Variant(i)).check(p.variante == i)).collect()));
        }
        v.push(Row::sub(
            "Style de ce module",
            std::iter::once(Row::new("Comme les autres", ModuleStyle(None)).check(p.style.is_none()))
                .chain(Style::ALL.iter().map(|s| Row::new(s.label(), ModuleStyle(Some(*s))).check(p.style == Some(*s))))
                .collect(),
        ));
        v.push(Row::sub("Fond de ce module", backs("Comme les autres", p.fond, Action::ModuleBack)));
        if p.module == Kind::Disk {
            v.push(Row::new("Disques affichés…", Disks).icon(icons::DRIVE));
        }
        if monitors.len() > 1 {
            let name = |i: usize, m: &Monitor| format!("Écran {}{}", i + 1, if m.primary { " (principal)" } else { "" });
            let list = monitors.iter().enumerate().map(|(i, m)| Row::new(&name(i, m), Send(m.name.clone())).check(current == Some(m.name.as_str())));
            v.push(Row::sub("Envoyer vers", list.collect()).icon(icons::MONITOR));
        }
        v.extend([Row::new("Masquer ce module", Hide).icon(icons::CLOSE), Row::Line]);
    }
    let shown = |k: Kind| cfg.modules.iter().any(|p| p.module == k && p.visible);
    v.push(Row::sub("Modules", Kind::ALL.iter().map(|k| Row::new(k.label(), Toggle(*k)).check(shown(*k))).collect()).icon(icons::BLOCKS));
    v.push(Row::sub("Style général", Style::ALL.iter().map(|s| Row::new(s.label(), Action::Style(*s)).check(cfg.style == *s)).collect()));
    v.push(Row::sub("Fond des modules", backs("Selon le style", cfg.fond, Action::Back)));
    let sizes = [60.0, 75.0, 90.0, 100.0, 110.0, 125.0, 150.0];
    v.push(Row::sub("Taille des modules", sizes.iter().map(|s| Row::new(&format!("{s:.0} %"), Size(*s)).check((cfg.taille - s).abs() < 0.5)).collect()));
    v.push(Row::sub(
        "Police",
        vec![
            Row::new("Doto (pixel)", Font("doto".into())).check(cfg.police == "doto"),
            Row::new("DM Sans", Font("dmsans".into())).check(cfg.police == "dmsans"),
            Row::new("Source Sans 3", Font("sourcesans".into())).check(cfg.police == "sourcesans"),
        ],
    ));
    v.push(look::rows(&cfg.verre, Action::Look));
    v.push(Row::sub(
        "Services",
        vec![
            Row::new("Ville de la météo et du ciel…", City).check(!cfg.meteo.ville.is_empty()),
            Row::new("Flux RSS…", Rss).check(!cfg.rss.flux.is_empty()),
            Row::new("Valeurs de bourse…", Stocks).check(!cfg.bourse.valeurs.is_empty()),
            Row::new("Sites et services à surveiller…", Sites).check(!cfg.sites.cibles.is_empty()),
            Row::new("Suivre l’usage de Claude Code", Action::Follow).check(shade_win::assist::linked()),
            Row::new("Afficher l’adresse IP externe", PublicIp).check(cfg.ip_externe),
        ],
    ));
    v.extend([
        Row::Line,
        Row::new("Centre de commande…", Center).icon(icons::SETTINGS),
        Row::new("Replacer les modules", Reset),
        Row::new("Ouvrir le fichier de réglages", OpenConfig),
        Row::Line,
        Row::new("Masquer tous les modules", Quit).icon(icons::POWER),
    ]);
    shade_win::menu::show(v, Place::Cursor)
}
