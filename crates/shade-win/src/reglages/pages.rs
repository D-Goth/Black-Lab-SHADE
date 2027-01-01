use shade_core::config::{ACCENTS, Config, Kind, TINTS};
use shade_core::dock::{DockConfig, FAVOURITES};
use shade_core::files::FilesConfig;
use shade_core::icons;
use shade_core::views::View;
use shade_core::wall::{Reel, Wallpaper};
use shade_win::{assist, fond, look, police, screen, sys};

use crate::fichiers::ops;
use crate::lecteur::defaut;
use crate::{capture, depart, host, maj, session, trace};

pub const PAGES: [(&str, &str); 9] = [
    ("Apparence", icons::PALETTE),
    ("Fond d’écran", icons::IMAGE),
    ("Modules", icons::BLOCKS),
    ("Barre", icons::PANEL),
    ("Explorateur", icons::FOLDER),
    ("Captures", icons::CAMERA),
    ("Services", icons::RSS),
    ("Système", icons::SETTINGS),
    ("À propos", icons::INFO),
];

// [CCO-01]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Flag {
    Glass,
    Bar,
    Modules,
    Module(Kind),
    Ip,
    Follow,
    Replace,
    WinKey,
    Tuck,
    Bin,
    Level,
    Auto,
    Hidden,
    Preview,
    Viewer,
    Zips,
    Player,
    Updates,
    Reel,
    Mixed,
    Each,
    Actions,
    Default,
    Depart,
    SnipKey,
    SnipFix,
    SnipCopy,
    SnipSave,
    Clips,
}

// [CCO-02]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Knob {
    Hard,
    Blur,
    Radius,
    Modules,
    Bar,
    Text,
    Icons,
}

impl Knob {
    pub fn range(self) -> (f32, f32, f32, &'static str) {
        match self {
            Knob::Hard => (0.0, 100.0, 1.0, "%"),
            Knob::Blur | Knob::Radius => (0.0, 60.0, 1.0, "px"),
            Knob::Modules => (50.0, 200.0, 5.0, "%"),
            Knob::Bar => (24.0, 56.0, 2.0, "px"),
            Knob::Text => (11.0, 20.0, 0.5, "px"),
            Knob::Icons => (40.0, 256.0, 8.0, "px"),
        }
    }

    pub fn snap(self, part: f32) -> f32 {
        let (lo, hi, step, _) = self.range();
        (lo + ((hi - lo) * part.clamp(0.0, 1.0) / step).round() * step).clamp(lo, hi)
    }
}

// [CCO-03]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum List {
    Font,
    Face,
    Style,
    Back,
    Variant(Kind),
    View,
    Every,
    Place,
    Pace,
    Side,
    Menu,
}

// [CCO-04]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Go {
    City,
    Rss,
    Stocks,
    Sites,
    Disks,
    Ai,
    Reset,
    Trial,
    Journal,
    Folder,
    Task,
    Windows,
    Page,
    Search,
    Restart,
    Wall(Option<usize>),
    WallColor,
    Reel,
    NextWall,
    Snip,
    SnipFolder,
    SnipOpen,
    Player,
    Forget,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cmd {
    Page(usize),
    Close,
    Shrink,
    Flip(Flag),
    Slide(Knob),
    Accent(String),
    Tint(String),
    Other(bool),
    Choose(List),
    Go(Go),
}

// [CCO-05]
#[derive(Debug, Clone, PartialEq)]
pub enum Ctl {
    Switch(bool, Cmd),
    Slider(f32, Knob),
    Pick(String, Cmd),
    Push(String, Cmd),
    Colors(Vec<(String, Cmd)>, String, bool),
}

#[derive(Debug, Clone, Default)]
pub struct Line {
    pub label: String,
    pub note: String,
    pub ctl: Vec<Ctl>,
}

pub struct Section {
    pub title: &'static str,
    pub lines: Vec<Line>,
}

fn line(label: &str, note: &str, ctl: Vec<Ctl>) -> Line {
    Line { label: label.into(), note: note.into(), ctl }
}

fn switch(on: bool, f: Flag) -> Ctl {
    Ctl::Switch(on, Cmd::Flip(f))
}

fn push(t: &str, g: Go) -> Ctl {
    Ctl::Push(t.into(), Cmd::Go(g))
}

// [CCO-06]
pub struct State {
    pub cfg: Config,
    pub dock: DockConfig,
    pub files: FilesConfig,
    pub auto: bool,
    pub depart: bool,
    pub follow: bool,
    pub default: bool,
    pub player: bool,
    pub bar: bool,
    pub modules: bool,
    pub screens: Vec<(bool, Wallpaper)>,
    pub reel: Reel,
}

impl State {
    pub fn read() -> Self {
        let near = |n: &str| sys::config_path().map(|p| p.with_file_name(n));
        Self {
            cfg: look::config(),
            dock: near("dock.json").and_then(|p| DockConfig::load(&p).ok()).unwrap_or_default(),
            files: near("fichiers.json").map(|p| FilesConfig::load(&p)).unwrap_or_default(),
            auto: sys::autostart("SHADE"),
            depart: depart::on(),
            follow: assist::linked(),
            default: ops::is_default(),
            player: defaut::declared(),
            bar: host::running(host::Part::Bar),
            modules: host::running(host::Part::Modules),
            screens: screen::monitors().iter().map(|m| (m.primary, fond::kept(m))).collect(),
            reel: fond::reel(),
        }
    }

    pub fn knob(&mut self, k: Knob) -> &mut f32 {
        match k {
            Knob::Hard => &mut self.cfg.verre.durete,
            Knob::Blur => &mut self.cfg.verre.flou,
            Knob::Radius => &mut self.cfg.verre.arrondi,
            Knob::Modules => &mut self.cfg.taille,
            Knob::Bar => &mut self.dock.taille,
            Knob::Text => &mut self.files.texte,
            Knob::Icons => &mut self.files.taille_icones,
        }
    }

    fn slider(&self, k: Knob) -> Ctl {
        let c = match k {
            Knob::Hard => self.cfg.verre.durete,
            Knob::Blur => self.cfg.verre.flou,
            Knob::Radius => self.cfg.verre.arrondi,
            Knob::Modules => self.cfg.taille,
            Knob::Bar => self.dock.taille,
            Knob::Text => self.files.texte,
            Knob::Icons => self.files.taille_icones,
        };
        Ctl::Slider(c, k)
    }

    // [CCO-07]
    pub fn page(&self, n: usize) -> Vec<Section> {
        match n {
            0 => self.looks(),
            1 => self.walls(),
            2 => self.pieces(),
            3 => self.bar(),
            4 => self.explorer(),
            5 => self.snips(),
            6 => self.services(),
            7 => self.system(),
            _ => about(),
        }
    }

    fn looks(&self) -> Vec<Section> {
        let g = &self.cfg.verre;
        let set = |v: &[(&str, &str)], f: fn(String) -> Cmd| v.iter().map(|(_, c)| (c.to_string(), f(c.to_string()))).collect();
        let known = |v: &[(&str, &str)], now: &str| v.iter().any(|(_, c)| c.eq_ignore_ascii_case(now));
        vec![
            Section {
                title: "Couleurs",
                lines: vec![
                    line("Accent", "", vec![Ctl::Colors(set(&ACCENTS, Cmd::Accent), g.accent.clone(), !known(&ACCENTS, &g.accent))]),
                    line("Teinte du verre", "", vec![Ctl::Colors(set(&TINTS, Cmd::Tint), g.teinte.clone(), !known(&TINTS, &g.teinte))]),
                ],
            },
            Section {
                title: "Verre",
                lines: vec![
                    line("Effet de verre", "Le fond d’écran se devine derrière les fenêtres de SHADE.", vec![switch(g.actif, Flag::Glass)]),
                    line("Dureté", "De transparent à opaque.", vec![self.slider(Knob::Hard)]),
                    line("Flou", "", vec![self.slider(Knob::Blur)]),
                    line("Arrondi", "Coins des fenêtres, des menus et des modules.", vec![self.slider(Knob::Radius)]),
                ],
            },
            Section {
                title: "Polices",
                lines: vec![
                    line(
                        "Modules",
                        "Celles de SHADE ou toute police installée dans Windows.",
                        vec![Ctl::Pick(police::title(&self.cfg.police), Cmd::Choose(List::Font))],
                    ),
                    line("Barre, menus et explorateur", "", vec![Ctl::Pick(police::title(&self.cfg.interface), Cmd::Choose(List::Face))]),
                ],
            },
        ]
    }

    // [CCO-24]
    fn walls(&self) -> Vec<Section> {
        let name = |p: &str| match p.rsplit(['\\', '/']).next() {
            None | Some("") => "Aucune image, couleur seule.".to_string(),
            Some("TranscodedWallpaper") => "Image choisie dans Windows.".into(),
            Some(n) => n.into(),
        };
        let many = self.screens.len() > 1;
        let mut images: Vec<Line> = self
            .screens
            .iter()
            .enumerate()
            .map(|(i, (first, w))| {
                let label = if many { format!("Écran {}{}", i + 1, if *first { " (principal)" } else { "" }) } else { "Image".into() };
                line(&label, &name(&w.path), vec![push("Choisir…", Go::Wall(many.then_some(i)))])
            })
            .collect();
        if many {
            images.push(line("Même image partout", "", vec![push("Choisir…", Go::Wall(None))]));
        }
        let (place, color) = self.screens.first().map_or((4, 0), |s| (s.1.position, s.1.color));
        let k = color.to_le_bytes();
        let r = &self.reel;
        let folder = if r.dossier.is_empty() { "Aucun dossier choisi." } else { &r.dossier };
        let mut reel = vec![
            line("Dossier", folder, vec![push("Choisir…", Go::Reel)]),
            line("Changer d’image", "", vec![push("Suivante", Go::NextWall), Ctl::Pick(pace(r.minutes), Cmd::Choose(List::Pace))]),
            line("Ordre au hasard", "", vec![switch(r.melange, Flag::Mixed)]),
        ];
        if many {
            reel.push(line("Une image différente par écran", "", vec![switch(r.par_ecran, Flag::Each)]));
        }
        reel.insert(0, line("Diaporama", "", vec![switch(r.actif, Flag::Reel)]));
        vec![
            Section { title: "Images", lines: images },
            Section {
                title: "Présentation",
                lines: vec![
                    line("Position", "", vec![Ctl::Pick(places().iter().find(|p| p.1 == place).map_or("Remplir", |p| p.0).into(), Cmd::Choose(List::Place))]),
                    line(
                        "Couleur de fond",
                        "Visible autour de l’image, ou sans image.",
                        vec![push(&format!("#{:02x}{:02x}{:02x}", k[0], k[1], k[2]), Go::WallColor)],
                    ),
                ],
            },
            Section { title: "Diaporama", lines: reel },
        ]
    }

    fn pieces(&self) -> Vec<Section> {
        let one = |k: &Kind| {
            let p = self.cfg.modules.iter().find(|p| p.module == *k);
            let v = k.variants();
            let mut ctl = Vec::new();
            if let Some(n) = p.and_then(|p| v.get(p.variante)) {
                ctl.push(Ctl::Pick(n.to_string(), Cmd::Choose(List::Variant(*k))));
            }
            if *k == Kind::Disk {
                ctl.insert(0, push("Disques…", Go::Disks));
            }
            ctl.push(switch(self.cfg.modules.iter().any(|p| p.module == *k && p.visible), Flag::Module(*k)));
            line(k.label(), "", ctl)
        };
        vec![
            Section {
                title: "Ensemble",
                lines: vec![
                    line("Modules de bureau", "", vec![switch(self.modules, Flag::Modules)]),
                    line(
                        "Style",
                        "Dalles, cercles, sans fond, capsules ou film photo.",
                        vec![Ctl::Pick(self.cfg.style.label().into(), Cmd::Choose(List::Style))],
                    ),
                    line(
                        "Fond",
                        "Sans fond, le texte est posé directement sur l’image.",
                        vec![Ctl::Pick(BACKS.iter().find(|b| b.1 == self.cfg.fond).map_or("", |b| b.0).into(), Cmd::Choose(List::Back))],
                    ),
                    line("Taille", "", vec![self.slider(Knob::Modules)]),
                    line("Position", "Chaque module se déplace à la souris, sur l’écran de votre choix.", vec![push("Tout replacer", Go::Reset)]),
                ],
            },
            Section { title: "Modules", lines: Kind::ALL.iter().map(one).collect() },
        ]
    }

    fn bar(&self) -> Vec<Section> {
        let mut first = Vec::new();
        if !session::alone() {
            first.push(line("Barre SHADE", "", vec![switch(self.bar, Flag::Bar)]));
            first.push(line(
                "Remplacer la barre de Windows",
                "Celle de Windows revient dès que SHADE se ferme.",
                vec![switch(self.dock.remplacer_barre, Flag::Replace)],
            ));
        }
        first.push(line(
            "La touche Windows ouvre le menu SHADE",
            "Quand la barre de Windows est remplacée.",
            vec![switch(self.dock.touche_windows, Flag::WinKey)],
        ));
        vec![
            Section { title: "Barre", lines: first },
            Section {
                title: "Place",
                lines: vec![
                    line("Position", "", vec![Ctl::Pick(self.dock.cote.label().into(), Cmd::Choose(List::Side))]),
                    line(
                        "Cacher automatiquement",
                        "La barre glisse vers son bord. Amenez la souris contre ce bord pour la revoir.",
                        vec![switch(self.dock.cacher, Flag::Tuck)],
                    ),
                ],
            },
            Section {
                title: "Contenu",
                lines: vec![
                    line("Taille des icônes", "", vec![self.slider(Knob::Bar)]),
                    line("Corbeille", "", vec![switch(self.dock.corbeille, Flag::Bin)]),
                    line("Bulle du volume", "Affiche le niveau quand le son change.", vec![switch(self.dock.bulle_son, Flag::Level)]),
                    line(
                        "Historique du presse-papiers",
                        "Win+V. En mémoire seulement, effacé à la fermeture de SHADE.",
                        vec![switch(self.cfg.presse_papiers, Flag::Clips)],
                    ),
                    line("Assistants IA", "Liens ouverts par le bouton IA.", vec![push("Modifier…", Go::Ai)]),
                ],
            },
            Section {
                title: "Menu SHADE",
                lines: vec![line(
                    "Hauteur",
                    &format!("Glissez les favoris à la souris pour changer leur ordre, {FAVOURITES} au plus."),
                    vec![Ctl::Pick(self.dock.menu.label().into(), Cmd::Choose(List::Menu))],
                )],
            },
        ]
    }

    fn explorer(&self) -> Vec<Section> {
        let f = &self.files;
        vec![
            Section {
                title: "Affichage",
                lines: vec![
                    line("Vue par défaut", "Un dossier réglé à part garde sa vue.", vec![Ctl::Pick(f.vue.label().into(), Cmd::Choose(List::View))]),
                    line("Taille du texte", "", vec![self.slider(Knob::Text)]),
                    line("Taille des icônes", "", vec![self.slider(Knob::Icons)]),
                    line("Panneau d’aperçu", "", vec![switch(f.apercu, Flag::Preview)]),
                    line("Barre d’actions", "", vec![switch(f.actions, Flag::Actions)]),
                    line("Fichiers cachés", "", vec![switch(f.caches, Flag::Hidden)]),
                    line("Ouvrir les images dans SHADE", "Double-clic ou Entrée dans un dossier.", vec![switch(f.visionneuse, Flag::Viewer)]),
                    line("Ouvrir les archives comme des dossiers", "ZIP, 7z, RAR et tar, sans les extraire.", vec![switch(f.archives, Flag::Zips)]),
                    line("Lire vidéos et musique dans SHADE", "Moteur de Windows, et celui de VLC s’il est installé.", vec![switch(f.lecteur, Flag::Player)]),
                ],
            },
            Section {
                title: "Windows",
                lines: vec![
                    line("Ouvrir les dossiers et Win+E avec SHADE", "", vec![switch(self.default, Flag::Default)]),
                    line(
                        "Lecteur vidéo et audio par défaut",
                        "SHADE se propose, vous le choisissez dans les Paramètres de Windows.",
                        if self.player { vec![push("Retirer", Go::Forget), push("Choisir…", Go::Player)] } else { vec![push("Choisir…", Go::Player)] },
                    ),
                ],
            },
        ]
    }

    // [CCO-25]
    fn snips(&self) -> Vec<Section> {
        let c = &self.cfg.captures;
        let place = capture::folder().map(|d| d.display().to_string()).unwrap_or_default();
        vec![
            Section {
                title: "Capture d’écran",
                lines: vec![
                    line("Touche Impr. écran", "Avec Alt : la fenêtre active. Avec Windows : tous les écrans.", vec![switch(c.touche, Flag::SnipKey)]),
                    line(
                        "Retoucher avant de valider",
                        "Ajuster la zone, dessiner, masquer. Sinon, la capture part aussitôt.",
                        vec![switch(c.retouche, Flag::SnipFix)],
                    ),
                    line("Capturer maintenant", "", vec![push("Capturer", Go::Snip)]),
                ],
            },
            Section {
                title: "Ensuite",
                lines: vec![
                    line("Copier dans le presse-papiers", "", vec![switch(c.copier, Flag::SnipCopy)]),
                    line("Enregistrer en PNG", "", vec![switch(c.enregistrer, Flag::SnipSave)]),
                    line("Dossier", &place, vec![push("Ouvrir", Go::SnipOpen), push("Changer…", Go::SnipFolder)]),
                ],
            },
        ]
    }

    fn services(&self) -> Vec<Section> {
        let c = &self.cfg;
        let some = |n: usize, one: &str| match n {
            0 => "Rien pour l’instant.".to_string(),
            1 => format!("1 {one}."),
            n => format!("{n} {}s.", one.replace(' ', "s ")),
        };
        let every = if c.sites.minutes == 1 { "Chaque minute".into() } else { format!("Toutes les {} min", c.sites.minutes) };
        let city = if c.meteo.ville.is_empty() { "Aucune ville : rien n’est demandé." } else { &c.meteo.ville };
        vec![
            Section {
                title: "Sites et services à surveiller",
                lines: vec![
                    line("Adresses", &some(c.sites.cibles.len(), "adresse suivie"), vec![push("Modifier…", Go::Sites)]),
                    line("Vérifier", "", vec![Ctl::Pick(every, Cmd::Choose(List::Every))]),
                ],
            },
            Section {
                title: "Informations",
                lines: vec![
                    line("Météo et ciel", city, vec![push("Modifier…", Go::City)]),
                    line("Flux RSS", &some(c.rss.flux.len(), "flux suivi").replace("fluxs", "flux"), vec![push("Modifier…", Go::Rss)]),
                    line("Bourse", &some(c.bourse.valeurs.len(), "valeur suivie"), vec![push("Modifier…", Go::Stocks)]),
                    line("Adresse IP externe", "Demandée à api.ipify.org.", vec![switch(c.ip_externe, Flag::Ip)]),
                    line("Usage de Claude Code", "Seulement ce que Claude Code affiche lui-même.", vec![switch(self.follow, Flag::Follow)]),
                ],
            },
        ]
    }

    fn system(&self) -> Vec<Section> {
        let mut first = vec![
            line("Démarrer avec Windows", "À côté de l’Explorateur de Windows.", vec![switch(self.auto, Flag::Auto)]),
            line(
                "À la place de l’Explorateur, à chaque démarrage",
                "Maj à l’ouverture de session : Windows, pour cette fois.",
                vec![switch(self.depart, Flag::Depart)],
            ),
        ];
        if !session::alone() {
            first.push(line("SHADE sans l’Explorateur de Windows", "Essai jusqu’au prochain redémarrage.", vec![push("Essayer…", Go::Trial)]));
        }
        let mut tools = vec![
            line("Dossier des réglages", "", vec![push("Ouvrir", Go::Folder)]),
            line("Gestionnaire des tâches", "", vec![push("Ouvrir", Go::Task)]),
            line("Paramètres de Windows", "", vec![push("Ouvrir", Go::Windows)]),
        ];
        if trace::path().is_some_and(|p| p.is_file()) {
            tools.insert(0, line("Journal de l’essai sans l’Explorateur", "", vec![push("Ouvrir", Go::Journal)]));
        }
        let act = if matches!(maj::state(), maj::State::Ready(_)) { push("Relancer SHADE", Go::Restart) } else { push("Chercher maintenant", Go::Search) };
        let fresh = vec![
            line(
                "Mises à jour automatiques",
                "Cherchées chaque jour sur GitHub, installées si leur signature est valide.",
                vec![switch(self.cfg.maj_auto, Flag::Updates)],
            ),
            line(concat!("Version ", env!("CARGO_PKG_VERSION")), &maj::phrase(), vec![act]),
        ];
        vec![Section { title: "Démarrage", lines: first }, Section { title: "Mises à jour", lines: fresh }, Section { title: "Outils", lines: tools }]
    }
}

pub fn places() -> [(&'static str, i32); 5] {
    [("Remplir", 4), ("Ajuster", 3), ("Étirer", 2), ("Centrer", 0), ("Étendre sur tous les écrans", 5)]
}

pub fn pace(n: u32) -> String {
    match n {
        1 => "Chaque minute".into(),
        60 => "Chaque heure".into(),
        1440 => "Chaque jour".into(),
        n if n % 60 == 0 => format!("Toutes les {} heures", n / 60),
        n => format!("Toutes les {n} min"),
    }
}

pub const BACKS: [(&str, Option<bool>); 3] = [("Selon le style", None), ("Avec fond", Some(true)), ("Sans fond", Some(false))];

pub fn views() -> Vec<(View, &'static str)> {
    View::ALL.iter().map(|v| (*v, v.label())).collect()
}

fn about() -> Vec<Section> {
    vec![Section {
        title: "SHADE",
        lines: vec![
            line("Version", env!("CARGO_PKG_VERSION"), vec![]),
            line("Licence", "GPL-3.0. Logiciel libre, sans publicité ni télémétrie.", vec![push("Code source", Go::Page)]),
            line("Réseau", "Aucune demande ne part vers Internet tant que vous n’avez pas configuré un service.", vec![]),
        ],
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curseurs_par_pas() {
        assert_eq!((Knob::Hard.snap(0.5), Knob::Hard.snap(-1.0), Knob::Hard.snap(3.0)), (50.0, 0.0, 100.0));
        assert_eq!((Knob::Bar.snap(0.51), Knob::Modules.snap(0.337)), (40.0, 100.0));
    }
}
