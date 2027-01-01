use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::watch::{Watch, probe};

// [CFG-01]
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("lecture ou écriture des réglages : {0}")]
    Io(#[from] std::io::Error),
    #[error("réglages illisibles : {0}")]
    Json(#[from] serde_json::Error),
}

// [CFG-02]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    Monolith,
    Orbit,
    Filament,
    Capsule,
    Pellicule,
}

impl Style {
    pub const ALL: [Style; 5] = [Style::Monolith, Style::Orbit, Style::Filament, Style::Capsule, Style::Pellicule];

    pub fn label(self) -> &'static str {
        match self {
            Style::Monolith => "Monolith",
            Style::Orbit => "Orbit",
            Style::Filament => "Filament",
            Style::Capsule => "Capsule",
            Style::Pellicule => "Pellicule",
        }
    }
}

// [CFG-03]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Clock,
    Disk,
    System,
    Media,
    Weather,
    Network,
    Ip,
    Date,
    Rss,
    Stocks,
    Mic,
    Volume,
    Usage,
    Sites,
    Buddy,
    Moon,
}

impl Kind {
    pub const ALL: [Kind; 16] = [
        Kind::Clock,
        Kind::Disk,
        Kind::System,
        Kind::Media,
        Kind::Weather,
        Kind::Network,
        Kind::Ip,
        Kind::Date,
        Kind::Rss,
        Kind::Stocks,
        Kind::Mic,
        Kind::Volume,
        Kind::Usage,
        Kind::Sites,
        Kind::Buddy,
        Kind::Moon,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Clock => "Horloge",
            Kind::Disk => "Stockage",
            Kind::System => "Dashboard",
            Kind::Media => "Média",
            Kind::Weather => "Météo",
            Kind::Network => "Réseau",
            Kind::Ip => "Infos IP",
            Kind::Date => "Calendrier",
            Kind::Rss => "Flux RSS",
            Kind::Stocks => "Bourse",
            Kind::Mic => "Micro",
            Kind::Volume => "Volume",
            Kind::Usage => "Usage IA",
            Kind::Sites => "Services web",
            Kind::Buddy => "Compagnon",
            Kind::Moon => "Lune et ciel",
        }
    }

    pub fn variants(self) -> &'static [&'static str] {
        match self {
            Kind::Clock => &["Analogique", "Numérique"],
            Kind::Buddy => &["Avec les jauges", "Compagnon seul"],
            Kind::Disk => &["Anneaux", "Barres", "Segments"],
            Kind::System => &["Avec rampe lumineuse", "Sans rampe"],
            Kind::Media => &["Bullseye", "Bullseye inversé", "Vox Box", "Vox Box inversé"],
            Kind::Mic => &["Bullseye", "Bullseye inversé", "Vox Box", "Vox Box inversé"],
            _ => &[],
        }
    }
}

// [CFG-04]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub module: Kind,
    #[serde(default)]
    pub ecran: Option<String>,
    #[serde(default)]
    pub position: Option<(f32, f32)>,
    #[serde(default)]
    pub style: Option<Style>,
    #[serde(default)]
    pub fond: Option<bool>,
    #[serde(default)]
    pub variante: usize,
    #[serde(default = "yes")]
    pub visible: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub places: BTreeMap<Style, Spot>,
}

// [CFG-22]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub ecran: Option<String>,
    pub position: (f32, f32),
}

fn yes() -> bool {
    true
}

impl Placement {
    pub fn new(module: Kind, visible: bool) -> Self {
        Self { module, ecran: None, position: None, style: None, fond: None, variante: 0, visible, places: BTreeMap::new() }
    }

    // [CFG-23]
    fn swap(&mut self, from: Style, to: Style) {
        if from == to {
            return;
        }
        match self.position.take() {
            Some(position) => self.places.insert(from, Spot { ecran: self.ecran.clone(), position }),
            None => self.places.remove(&from),
        };
        if let Some(s) = self.places.get(&to) {
            (self.ecran, self.position) = (s.ecran.clone(), Some(s.position));
        }
    }
}

// [CFG-05]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Glass {
    pub actif: bool,
    pub teinte: String,
    pub accent: String,
    pub durete: f32,
    pub flou: f32,
    pub arrondi: f32,
}

impl Default for Glass {
    fn default() -> Self {
        Self { actif: true, teinte: "#0f0f12".into(), accent: "#ff1654".into(), durete: 62.0, flou: 22.0, arrondi: 20.0 }
    }
}

// [CFG-15]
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

pub const TINTS: [(&str, &str); 6] = [
    ("Noir fumé", "#0f0f12"),
    ("Anthracite", "#2a2a2f"),
    ("Bordeaux", "#3d0c1a"),
    ("Bleu nuit", "#12233f"),
    ("Vert bouteille", "#12332c"),
    ("Givré", "#eef1f5"),
];

// [CFG-06]
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Weather {
    pub ville: String,
}

// [CFG-07]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rss {
    pub flux: Vec<String>,
    pub minutes: u32,
}

impl Default for Rss {
    fn default() -> Self {
        Self { flux: Vec::new(), minutes: 20 }
    }
}

// [CFG-08]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stocks {
    pub valeurs: Vec<String>,
    pub minutes: u32,
}

impl Default for Stocks {
    fn default() -> Self {
        Self { valeurs: Vec::new(), minutes: 10 }
    }
}

// [CFG-18]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snips {
    pub touche: bool,
    pub retouche: bool,
    pub copier: bool,
    pub enregistrer: bool,
    pub dossier: String,
}

impl Default for Snips {
    fn default() -> Self {
        Self { touche: true, retouche: true, copier: true, enregistrer: true, dossier: String::new() }
    }
}

// [CFG-09]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub style: Style,
    pub fond: Option<bool>,
    pub police: String,
    pub interface: String,
    pub taille: f32,
    pub verre: Glass,
    pub barre_active: bool,
    pub modules_actifs: bool,
    pub ip_externe: bool,
    pub maj_auto: bool,
    pub presse_papiers: bool,
    pub meteo: Weather,
    pub rss: Rss,
    pub bourse: Stocks,
    pub sites: Watch,
    pub captures: Snips,
    pub disques_masques: Vec<String>,
    pub modules: Vec<Placement>,
}

impl Default for Config {
    fn default() -> Self {
        let hidden = [Kind::Date, Kind::Rss, Kind::Stocks, Kind::Usage, Kind::Sites, Kind::Buddy, Kind::Moon];
        Self {
            style: Style::Monolith,
            fond: None,
            police: "doto".into(),
            interface: "dmsans".into(),
            taille: 100.0,
            verre: Glass::default(),
            barre_active: true,
            modules_actifs: false,
            ip_externe: false,
            maj_auto: false,
            presse_papiers: false,
            meteo: Weather::default(),
            rss: Rss::default(),
            bourse: Stocks::default(),
            sites: Watch::default(),
            captures: Snips::default(),
            disques_masques: Vec::new(),
            modules: Kind::ALL.iter().map(|k| Placement::new(*k, !hidden.contains(k))).collect(),
        }
    }
}

impl Config {
    // [CFG-10]
    pub fn sanitize(mut self) -> Self {
        let clamp = |v: f32, lo: f32, hi: f32, def: f32| if v.is_finite() { v.clamp(lo, hi) } else { def };
        self.taille = clamp(self.taille, 50.0, 200.0, 100.0);
        self.verre.durete = clamp(self.verre.durete, 0.0, 100.0, 62.0);
        self.verre.flou = clamp(self.verre.flou, 0.0, 60.0, 22.0);
        self.verre.arrondi = clamp(self.verre.arrondi, 0.0, 60.0, 20.0);
        self.rss.minutes = self.rss.minutes.clamp(5, 1440);
        self.bourse.minutes = self.bourse.minutes.clamp(5, 1440);
        self.rss.flux.retain(|u| is_web_url(u));
        self.rss.flux.truncate(20);
        self.bourse.valeurs.iter_mut().for_each(|s| *s = to_symbol(s));
        self.bourse.valeurs.retain(|s| is_symbol(s));
        self.bourse.valeurs.truncate(20);
        self.sites.minutes = self.sites.minutes.clamp(1, 1440);
        self.sites.cibles.retain(|t| probe(&t.adresse).is_some());
        self.sites.cibles.truncate(20);
        self.captures.copier |= !self.captures.enregistrer;
        self.disques_masques.truncate(26);
        self.modules.truncate(64);
        for m in &mut self.modules {
            if m.variante >= m.module.variants().len().max(1) {
                m.variante = 0;
            }
            if m.position.is_some_and(|(x, y)| !x.is_finite() || !y.is_finite()) {
                m.position = None;
            }
            m.places.retain(|_, s| s.position.0.is_finite() && s.position.1.is_finite());
        }
        for k in Kind::ALL {
            if !self.modules.iter().any(|m| m.module == k) {
                self.modules.push(Placement::new(k, false));
            }
        }
        self
    }

    // [CFG-11]
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        match fs::read_to_string(path) {
            Ok(t) => Ok(serde_json::from_str::<Config>(t.trim_start_matches('\u{feff}'))?.sanitize()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    // [CFG-12]
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        write_json(self, path)
    }

    pub fn style_of(&self, p: &Placement) -> Style {
        p.style.unwrap_or(self.style)
    }

    // [CFG-24]
    pub fn dress(&mut self, i: usize, s: Option<Style>) {
        let base = self.style;
        if let Some(p) = self.modules.get_mut(i) {
            let from = std::mem::replace(&mut p.style, s).unwrap_or(base);
            p.swap(from, s.unwrap_or(base));
        }
    }

    pub fn tidy(&mut self) {
        let base = self.style;
        for p in &mut self.modules {
            p.position = None;
            p.places.remove(&p.style.unwrap_or(base));
        }
    }

    // [CFG-20]
    pub fn bare(&self, p: &Placement) -> bool {
        !p.fond.or(self.fond).unwrap_or(self.style_of(p) != Style::Filament)
    }

    // [CFG-19]
    pub fn wear(&mut self, s: Style) {
        let was = std::mem::replace(&mut self.style, s);
        for p in &mut self.modules {
            let from = p.style.take().unwrap_or(was);
            p.swap(from, s);
        }
        if matches!(self.police.as_str(), "doto" | "dmsans") {
            self.police = if matches!(s, Style::Filament | Style::Capsule) { "dmsans" } else { "doto" }.into();
        }
    }
}

// [CFG-16]
pub fn write_json<T: Serialize>(v: &T, path: &Path) -> Result<(), ConfigError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string_pretty(v)?)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

// [CFG-13]
pub fn is_web_url(u: &str) -> bool {
    let rest = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://"));
    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/')) && u.len() < 2048 && u.chars().all(|c| !c.is_control() && c != ' ' && c != '"')
}

// [CFG-21]
pub fn to_symbol(s: &str) -> String {
    let t = s.trim().to_uppercase();
    let code = |p: &str| {
        let p = p.trim();
        match p {
            "€" => "EUR".to_string(),
            "$" | "$US" | "US$" | "$ US" | "US $" => "USD".to_string(),
            "£" => "GBP".to_string(),
            "ZŁ" | "ZŁOTY" | "ZLOTY" => "PLN".to_string(),
            _ => p.to_string(),
        }
    };
    let Some((a, b)) = t.split_once('/').map(|(a, b)| (code(a), code(b))) else { return t };
    if [&a, &b].iter().all(|c| c.len() == 3 && c.chars().all(|c| c.is_ascii_alphabetic())) { format!("{a}{b}=X") } else { t }
}

pub fn from_symbol(s: &str) -> String {
    match s.strip_suffix("=X").filter(|p| p.chars().all(|c| c.is_ascii_alphabetic())) {
        Some(p) if p.len() == 6 => format!("{}/{}", &p[..3], &p[3..]),
        Some(p) if p.len() == 3 => format!("USD/{p}"),
        _ => s.to_string(),
    }
}

// [CFG-14]
pub fn is_symbol(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.chars().all(|c| c.is_ascii_alphanumeric() || ".-=^".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valeurs_par_defaut_sans_reseau() {
        let c = Config::default();
        assert!(c.rss.flux.is_empty() && c.bourse.valeurs.is_empty() && c.meteo.ville.is_empty() && !c.ip_externe);
    }

    #[test]
    fn fichier_partiel_complete() {
        let c: Config = serde_json::from_str(r#"{"style":"orbit","verre":{"flou":900},"modules":[{"module":"mic","variante":9}]}"#).unwrap();
        let c = c.sanitize();
        assert_eq!(c.style, Style::Orbit);
        assert_eq!(c.verre.flou, 60.0);
        assert_eq!(c.modules[0].variante, 0);
        assert_eq!(c.modules.len(), Kind::ALL.len());
    }

    #[test]
    fn le_style_apporte_sa_police_sauf_choix_personnel() {
        let mut c = Config::default();
        c.modules[0].position = Some((1.0, 2.0));
        c.wear(Style::Filament);
        assert_eq!((c.style, c.police.as_str(), c.modules[0].position), (Style::Filament, "dmsans", None));
        c.wear(Style::Pellicule);
        assert_eq!(c.police, "doto");
        c.police = "Consolas".into();
        c.wear(Style::Capsule);
        assert_eq!(c.police, "Consolas");
    }

    #[test]
    fn chaque_style_garde_ses_emplacements() {
        let mut c = Config::default();
        c.modules[0].position = Some((1.0, 2.0));
        c.modules[0].ecran = Some("B".into());
        c.wear(Style::Capsule);
        assert_eq!(c.modules[0].position, None);
        c.modules[0].position = Some((30.0, 40.0));
        c.modules[0].ecran = Some("A".into());
        c.wear(Style::Monolith);
        assert_eq!((c.modules[0].position, c.modules[0].ecran.as_deref()), (Some((1.0, 2.0)), Some("B")));
        c.dress(0, Some(Style::Capsule));
        assert_eq!((c.modules[0].position, c.modules[0].ecran.as_deref()), (Some((30.0, 40.0)), Some("A")));
        let c2: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(c2, c);
        c.tidy();
        c.dress(0, None);
        assert_eq!(c.modules[0].position, Some((1.0, 2.0)));
        c.wear(Style::Capsule);
        assert_eq!(c.modules[0].position, None);
    }

    #[test]
    fn fond_du_module_puis_general_puis_style() {
        let mut c = Config::default();
        assert!(!c.bare(&c.modules[0]));
        c.wear(Style::Filament);
        assert!(c.bare(&c.modules[0]));
        c.fond = Some(true);
        assert!(!c.bare(&c.modules[0]));
        c.modules[0].fond = Some(false);
        assert!(c.bare(&c.modules[0]) && !c.bare(&c.modules[1]));
    }

    #[test]
    fn devises_ecrites_simplement() {
        let v = ["EUR/USD", " eur / pln ", "€/$ US", "€/zł", "AIR.PA", "BTC-EUR", "EURUSD=X"].map(to_symbol);
        assert_eq!(v, ["EURUSD=X", "EURPLN=X", "EURUSD=X", "EURPLN=X", "AIR.PA", "BTC-EUR", "EURUSD=X"]);
        assert_eq!(["EURPLN=X", "EUR=X", "^FCHI", "€€=X"].map(from_symbol), ["EUR/PLN", "USD/EUR", "^FCHI", "€€=X"]);
        assert!(!is_symbol(&to_symbol("A/B")));
    }

    #[test]
    fn adresses_filtrees() {
        assert!(is_web_url("https://black-lab.fr/rss"));
        for u in ["file:///c:/x", "javascript:alert(1)", "https://", "http:///x", "https://a b"] {
            assert!(!is_web_url(u), "{u}");
        }
        assert!(is_symbol("^FCHI") && is_symbol("BTC-EUR") && !is_symbol("A/B") && !is_symbol("a?b"));
    }

    #[test]
    fn aller_retour() {
        let dir = std::env::temp_dir().join(format!("shade-{}", std::process::id()));
        let p = dir.join("reglages.json");
        let mut c = Config::default();
        c.modules[0].position = Some((12.0, 34.0));
        c.save(&p).unwrap();
        assert_eq!(Config::load(&p).unwrap(), c);
        fs::write(&p, "{").unwrap();
        assert!(Config::load(&p).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
