# Nomenclature de Black-Lab SHADE

Le code ne contient pas de commentaires explicatifs : chaque élément important porte un code de référence
(`// [MOD-12]`).
Ce document associe chaque code à sa définition et à un extrait du code d'origine.

Fichier généré par `python3 scripts/nomenclature.py` à partir de `docs/nomenclature.toml` :
ne pas le modifier à la main.

## Règles

- Un code par unité : type, fonction, méthode métier, commande, module, section de style ou zone de page.
- Les accesseurs simples et les implémentations de traits standards (Display, Error, From, Default, Drop)
  relèvent du code de leur type.
- Un nouveau code prend le numéro suivant de son préfixe ; un code n'est jamais réattribué.
  Un élément supprimé garde sa définition dans `nomenclature.toml` avec `retire = true`.
- Les tests ne sont pas codés.
- `python3 scripts/nomenclature.py --check` vérifie que chaque code est défini, que chaque définition
  est utilisée, qu'aucun commentaire libre n'est présent et que ce document est à jour.

## Préfixes

| Préfixe | Périmètre | Codes |
|---|---|---|
| [`CFG`](#cfg) | Réglages (shade-core) | 14 |
| [`PNT`](#pnt) | Dessin et texte (shade-core) | 13 |
| [`GLS`](#gls) | Verre (shade-core) | 7 |
| [`SPC`](#spc) | Analyse du son (shade-core) | 7 |
| [`FLX`](#flx) | Flux et services (shade-core) | 11 |
| [`LAY`](#lay) | Placement (shade-core) | 6 |
| [`MOD`](#mod) | Modules (shade-core) | 26 |
| [`APP`](#app) | Application Windows | 29 |
| [`SYS`](#sys) | Outils Windows | 6 |
| [`SRF`](#srf) | Affichage des fenêtres | 3 |
| [`SCR`](#scr) | Écrans et fond d’écran | 6 |
| [`AUD`](#aud) | Son | 9 |
| [`SEN`](#sen) | Capteurs | 11 |
| [`SVC`](#svc) | Services en ligne | 9 |
| [`PRM`](#prm) | Saisie | 2 |
| [`MNU`](#mnu) | Menu | 4 |

## CFG

Réglages (shade-core)

### [CFG-01] Erreur de réglages

Erreur de lecture, d’écriture ou de format du fichier de réglages.

`crates/shade-core/src/config.rs` ligne 8

```rust
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("lecture ou écriture des réglages : {0}")]
    Io(#[from] std::io::Error),
    #[error("réglages illisibles : {0}")]
    Json(#[from] serde_json::Error),
}
```

### [CFG-02] Style

Style de présentation d’un module : dalles jointives (Monolith) ou cercles (Orbit).

`crates/shade-core/src/config.rs` ligne 17

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    Monolith,
    Orbit,
}
```

### [CFG-03] Module

Liste des modules disponibles, avec leur nom affiché et leurs variantes.

`crates/shade-core/src/config.rs` ligne 25

```rust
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
…
```

### [CFG-04] Placement

Un module posé : écran, position, style propre, variante et visibilité. La position est relative à l’écran, en unités indépendantes de la densité.

`crates/shade-core/src/config.rs` ligne 86

```rust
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
    pub variante: usize,
    #[serde(default = "yes")]
…
```

### [CFG-05] Verre

Réglages du verre : teinte, accent, dureté, flou et arrondi.

`crates/shade-core/src/config.rs` ligne 112

```rust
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
```

### [CFG-06] Météo

Ville choisie. Vide : aucune requête.

`crates/shade-core/src/config.rs` ligne 130

```rust
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Weather {
    pub ville: String,
}
```

### [CFG-07] Flux RSS

Adresses des flux et fréquence. Vide : aucune requête.

`crates/shade-core/src/config.rs` ligne 137

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rss {
    pub flux: Vec<String>,
    pub minutes: u32,
}
```

### [CFG-08] Bourse

Codes suivis et fréquence. Vide : aucune requête.

`crates/shade-core/src/config.rs` ligne 151

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stocks {
    pub valeurs: Vec<String>,
    pub minutes: u32,
}
```

### [CFG-09] Réglages

Ensemble des réglages enregistrés dans `reglages.json`.

`crates/shade-core/src/config.rs` ligne 165

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub style: Style,
    pub police: String,
    pub taille: f32,
    pub verre: Glass,
    pub ip_externe: bool,
    pub meteo: Weather,
    pub rss: Rss,
    pub bourse: Stocks,
    pub modules: Vec<Placement>,
…
```

### [CFG-10] Assainissement

Ramène chaque valeur dans ses bornes, écarte les adresses et codes invalides et ajoute les modules manquants (masqués).

`crates/shade-core/src/config.rs` ligne 198

```rust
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
    self.bourse.valeurs.retain(|s| is_symbol(s));
    self.bourse.valeurs.truncate(20);
…
```

### [CFG-11] Lecture

Lit les réglages ; un fichier absent donne les valeurs par défaut.

`crates/shade-core/src/config.rs` ligne 228

```rust
pub fn load(path: &Path) -> Result<Self, ConfigError> {
    match fs::read_to_string(path) {
        Ok(t) => Ok(serde_json::from_str::<Config>(t.trim_start_matches('\u{feff}'))?.sanitize()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
        Err(e) => Err(e.into()),
    }
}
```

### [CFG-12] Écriture

Écrit dans un fichier temporaire puis le renomme, pour ne jamais laisser un fichier à moitié écrit.

`crates/shade-core/src/config.rs` ligne 237

```rust
pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
```

### [CFG-13] Adresse web

N’accepte que http et https, sans espace ni caractère de contrôle.

`crates/shade-core/src/config.rs` ligne 253

```rust
pub fn is_web_url(u: &str) -> bool {
    let rest = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://"));
    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/')) && u.len() < 2048 && u.chars().all(|c| !c.is_control() && c != ' ' && c != '"')
}
```

### [CFG-14] Code de valeur

N’accepte que les caractères d’un code boursier.

`crates/shade-core/src/config.rs` ligne 259

```rust
pub fn is_symbol(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.chars().all(|c| c.is_ascii_alphanumeric() || ".-=^".contains(c))
}
```


## PNT

Dessin et texte (shade-core)

### [PNT-01] Couleur

Couleur avec opacité, lecture hexadécimale et luminance.

`crates/shade-core/src/paint.rs` ligne 7

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}
```

### [PNT-02] Erreur de police

Police illisible.

`crates/shade-core/src/paint.rs` ligne 49

```rust
#[derive(Debug, Error)]
pub enum FontError {
    #[error("police illisible : {0}")]
    Parse(#[from] ttf_parser::FaceParsingError),
}
```

### [PNT-03] Glyphe

Contour d’un caractère et sa largeur, pour une taille de 1.

`crates/shade-core/src/paint.rs` ligne 56

```rust
struct Glyph {
    path: Option<Path>,
    advance: f32,
}
```

### [PNT-04] Police

Police chargée, avec ses deux graisses et un cache de contours.

`crates/shade-core/src/paint.rs` ligne 62

```rust
pub struct Font {
    data: Vec<u8>,
    weights: [f32; 2],
    scale: f32,
    cache: HashMap<(char, bool), Glyph>,
}
```

### [PNT-05] Chargement d’une police

Vérifie la police puis calcule un facteur d’échelle pour qu’elle occupe la même largeur que la police de référence.

`crates/shade-core/src/paint.rs` ligne 98

```rust
pub fn from_bytes(data: Vec<u8>, weights: [f32; 2]) -> Result<Self, FontError> {
    Face::parse(&data, 0)?;
    let mut f = Self { data, weights, scale: 1.0, cache: HashMap::new() };
    let sample = "0123456789% GoRAM";
    let w = f.raw_width(sample, true);
    if w > 0.0 {
        f.scale = (sample.chars().count() as f32 * ADVANCE / w).clamp(0.5, 1.35);
    }
    Ok(f)
}
```

### [PNT-06] Ajustement du texte

Taille réelle d’un texte : réduite si le texte dépasse la place prévue par la maquette.

`crates/shade-core/src/paint.rs` ligne 142

```rust
pub fn fit(&mut self, t: &str, size: f32, bold: bool) -> (f32, f32) {
    let w = self.raw_width(t, bold);
    let room = t.chars().count() as f32 * ADVANCE * size * 1.04;
    let s = size * self.scale;
    let s = if w * s > room && w > 0.0 { room / w } else { s };
    (s, w * s)
}
```

### [PNT-07] Alignement

Alignement horizontal du texte.

`crates/shade-core/src/paint.rs` ligne 152

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}
```

### [PNT-08] Surface de dessin

Image, police et transformation courante ; toutes les coordonnées sont en unités de maquette.

`crates/shade-core/src/paint.rs` ligne 160

```rust
pub struct Canvas<'a> {
    pub pix: &'a mut Pixmap,
    pub font: &'a mut Font,
    pub t: Transform,
}
```

### [PNT-09] Arc

Arc de cercle tracé avec des courbes de Bézier, en degrés, 0 à droite et sens horaire.

`crates/shade-core/src/paint.rs` ligne 195

```rust
pub fn arc(&mut self, x: f32, y: f32, r: f32, start: f32, sweep: f32, w: f32, c: Color) {
    if sweep.abs() < 0.5 {
        return;
    }
    if sweep.abs() >= 359.9 {
        if let Some(p) = PathBuilder::from_circle(x, y, r) {
            self.stroke(&p, w, c, LineCap::Butt);
        }
        return;
    }
    let n = (sweep.abs() / 45.0).ceil().max(1.0) as usize;
    let d = (sweep / n as f32).to_radians();
…
```

### [PNT-10] Texte

Dessine un texte ajusté à son emplacement.

`crates/shade-core/src/paint.rs` ligne 233

```rust
pub fn text(&mut self, x: f32, y: f32, size: f32, t: &str, align: Align, bold: bool, c: Color) {
    let (s, w) = self.font.fit(t, size, bold);
    let mut px = match align {
        Align::Left => x,
        Align::Center => x - w / 2.0,
        Align::Right => x - w,
    };
    let paint = c.paint();
    for ch in t.chars() {
        let g = self.font.glyph(ch, bold);
        if let Some(p) = &g.path {
            self.pix.fill_path(p, &paint, FillRule::Winding, self.t.pre_translate(px, y).pre_scale(s, s), None);
…
```

### [PNT-11] Icône

Dessine une icône de 24 unités de côté.

`crates/shade-core/src/paint.rs` ligne 251

```rust
pub fn icon(&mut self, d: &str, x: f32, y: f32, size: f32, c: Color, filled: bool) {
    if let Some(p) = parse_icon(d) {
        let keep = self.t;
        self.t = keep.pre_translate(x - size / 2.0, y - size / 2.0).pre_scale(size / 24.0, size / 24.0);
        if filled {
            self.fill(&p, c);
        }
        self.stroke(&p, 1.8, c, LineCap::Round);
        self.t = keep;
    }
}
```

### [PNT-12] Rectangle arrondi

Contour d’un rectangle aux angles arrondis.

`crates/shade-core/src/paint.rs` ligne 272

```rust
pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let k = r * 0.447_715;
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.cubic_to(x + w - k, y, x + w, y + k, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.cubic_to(x + w, y + h - k, x + w - k, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.cubic_to(x + k, y + h, x, y + h - k, x, y + h - r);
    b.line_to(x, y + r);
…
```

### [PNT-13] Lecture d’une icône

Lit un tracé simplifié (M, L, C, Z).

`crates/shade-core/src/paint.rs` ligne 290

```rust
fn parse_icon(d: &str) -> Option<Path> {
    let mut it = d.split_ascii_whitespace();
    let mut b = PathBuilder::new();
    while let Some(op) = it.next() {
        let mut n = || it.next().and_then(|v| v.parse::<f32>().ok());
        match op {
            "M" => b.move_to(n()?, n()?),
            "L" => b.line_to(n()?, n()?),
            "C" => b.cubic_to(n()?, n()?, n()?, n()?, n()?, n()?),
            "Z" => b.close(),
            _ => return None,
        }
…
```


## GLS

Verre (shade-core)

### [GLS-01] Forme

Forme d’un module : dalle ou cercle.

`crates/shade-core/src/glass.rs` ligne 6

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Tile { x: f32, y: f32, w: f32, h: f32 },
    Disc { x: f32, y: f32, r: f32 },
}
```

### [GLS-02] Fond flouté

Fond d’écran d’un écran, réduit et flouté une seule fois puis partagé par tous les modules.

`crates/shade-core/src/glass.rs` ligne 22

```rust
pub struct Backdrop {
    pix: Pixmap,
    factor: f32,
}
```

### [GLS-03] Facteur de réduction

Un fond flouté est gardé au quart de sa taille, donc seize fois moins de mémoire. Sans flou, la taille réelle est conservée.

`crates/shade-core/src/glass.rs` ligne 29

```rust
pub fn factor_for(blur: f32) -> u32 {
    if blur >= 8.0 { 4 } else { 1 }
}
```

### [GLS-04] Flou

Trois passes de flou par moyenne, proches d’un flou gaussien.

`crates/shade-core/src/glass.rs` ligne 50

```rust
fn blur_rgba(pix: &mut Pixmap, r: usize) {
    if r == 0 {
        return;
    }
    let (w, h) = (pix.width() as usize, pix.height() as usize);
    let mut tmp = vec![0u8; w * h * 4];
    for _ in 0..3 {
        box_pass(pix.data(), &mut tmp, w, h, 4, w * 4, r);
        box_pass(&tmp, pix.data_mut(), h, w, w * 4, 4, r);
    }
}
```

### [GLS-05] Passe de flou

Moyenne glissante sur une ligne ou une colonne, à coût constant quel que soit le rayon.

`crates/shade-core/src/glass.rs` ligne 63

```rust
fn box_pass(src: &[u8], dst: &mut [u8], len: usize, lines: usize, step: usize, stride: usize, r: usize) {
    let r = r.min(len.saturating_sub(1));
    let n = (2 * r + 1) as u32;
    for l in 0..lines {
        let base = l * stride;
        for c in 0..4 {
            let at = |i: usize| src[base + i * step + c] as u32;
            let mut sum = at(0) * (r as u32 + 1) + (1..=r).map(at).sum::<u32>();
            for i in 0..len {
                dst[base + i * step + c] = ((sum + n / 2) / n) as u8;
                sum = sum + at((i + r + 1).min(len - 1)) - at(i.saturating_sub(r));
            }
…
```

### [GLS-06] Rendu du verre

Assemble le fond flouté, la teinte et le liseré, avec des bords lissés.

`crates/shade-core/src/glass.rs` ligne 80

```rust
pub fn render(pix: &mut Pixmap, back: Option<&Backdrop>, origin: (f32, f32), shapes: &[Shape], g: &Glass, scale: f32) {
    let tint = Color::hex(&g.teinte).unwrap_or(Color::INK);
    let hard = if g.actif && back.is_some() { g.durete / 100.0 } else { 1.0 };
    let edge = if text_is_dark(g, back) { Color::INK } else { Color::WHITE };
    let (w, h) = (pix.width(), pix.height());
    let Some(area) = Rect::from_xywh(0.0, 0.0, w as f32, h as f32) else { return };
    let Some(mut mask) = Mask::new(w, h) else { return };
    let paths: Vec<Path> = shapes.iter().filter_map(|s| s.path(g.arrondi * scale)).collect();
    for p in &paths {
        mask.fill_path(p, FillRule::Winding, true, Transform::identity());
    }
    if let (true, Some(b)) = (g.actif, back) {
…
```

### [GLS-07] Couleur du texte

Choisit un texte clair ou sombre selon la teinte et le fond.

`crates/shade-core/src/glass.rs` ligne 108

```rust
pub fn text_is_dark(g: &Glass, back: Option<&Backdrop>) -> bool {
    let tint = Color::hex(&g.teinte).unwrap_or(Color::INK);
    let (Some(b), true) = (back, g.actif) else { return tint.luminance() > 0.3 };
    let (m, k) = (b.average(), g.durete / 100.0);
    let mix = |a: u8, c: u8| (a as f32 * k + c as f32 * (1.0 - k)) as u8;
    Color { r: mix(tint.r, m.r), g: mix(tint.g, m.g), b: mix(tint.b, m.b), a: 1.0 }.luminance() > 0.3
}
```


## SPC

Analyse du son (shade-core)

### [SPC-01] Réglage d’analyse

Bandes, fréquences, temps d’attaque et de retombée, sensibilité.

`crates/shade-core/src/spectrum.rs` ligne 5

```rust
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    pub bands: usize,
    pub min_hz: f32,
    pub max_hz: f32,
    pub attack_ms: f32,
    pub decay_ms: f32,
    pub sensitivity_db: f32,
}
```

### [SPC-02] Réglages des variantes

Valeurs de chaque variante sonore.

`crates/shade-core/src/spectrum.rs` ligne 16

```rust
pub const BULLSEYE: Tuning = Tuning { bands: 7, min_hz: 20.0, max_hz: 20_000.0, attack_ms: 10.0, decay_ms: 250.0, sensitivity_db: 60.0 };
```

### [SPC-03] Analyseur

Mémoire circulaire des 2048 derniers échantillons et fenêtre de Hann.

`crates/shade-core/src/spectrum.rs` ligne 22

```rust
pub struct Analyzer {
    ring: Vec<f32>,
    head: usize,
    window: Vec<f32>,
    power: Vec<f32>,
}
```

### [SPC-04] Analyse

Transformée de Fourier et puissance par fréquence.

`crates/shade-core/src/spectrum.rs` ligne 49

```rust
pub fn analyze(&mut self) {
    let mut re: Vec<f32> = (0..FFT).map(|i| self.ring[(self.head + i) % FFT] * self.window[i]).collect();
    let mut im = vec![0.0; FFT];
    fft(&mut re, &mut im);
    let k = 4.0 / FFT as f32;
    for (i, p) in self.power.iter_mut().enumerate() {
        *p = ((re[i] * k).powi(2) + (im[i] * k).powi(2)).min(1.0);
    }
}
```

### [SPC-05] Bandes

Niveau de chaque bande, en échelle logarithmique de 0 à 1.

`crates/shade-core/src/spectrum.rs` ligne 60

```rust
pub fn bands(&self, t: &Tuning, rate: f32) -> [f32; 7] {
    let mut out = [0.0; 7];
    let ratio = t.max_hz / t.min_hz;
    for (i, o) in out.iter_mut().enumerate().take(t.bands) {
        let edge = |n: usize| t.min_hz * ratio.powf(n as f32 / t.bands as f32) * FFT as f32 / rate;
        let a = (edge(i) as usize).clamp(1, FFT / 2 - 1);
        let b = (edge(i + 1).ceil() as usize).clamp(a + 1, FFT / 2);
        let peak = self.power[a..b].iter().cloned().fold(0.0, f32::max);
        *o = (10.0 / t.sensitivity_db * peak.max(1e-10).log10() + 1.0).clamp(0.0, 1.0);
    }
    out
}
```

### [SPC-06] Niveaux

Niveaux affichés, qui suivent la mesure selon l’attaque et la retombée.

`crates/shade-core/src/spectrum.rs` ligne 75

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Levels(pub [f32; 7]);
```

### [SPC-07] Transformée de Fourier

Transformée rapide en base 2, sans dépendance.

`crates/shade-core/src/spectrum.rs` ligne 96

```rust
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
…
```


## FLX

Flux et services (shade-core)

### [FLX-01] Erreur de flux

Réponse vide ou illisible.

`crates/shade-core/src/feeds.rs` ligne 8

```rust
#[derive(Debug, Error)]
pub enum FeedError {
    #[error("flux XML illisible : {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("réponse JSON illisible : {0}")]
    Json(#[from] serde_json::Error),
    #[error("réponse vide")]
    Empty,
}
```

### [FLX-02] Titre

Titre d’un flux, avec sa source et son lien.

`crates/shade-core/src/feeds.rs` ligne 19

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headline {
    pub source: String,
    pub title: String,
    pub link: Option<String>,
}
```

### [FLX-03] Lecture RSS et Atom

Extrait les titres. Un lien qui n’est pas http ou https est ignoré.

`crates/shade-core/src/feeds.rs` ligne 27

```rust
pub fn parse_feed(xml: &[u8], limit: usize) -> Result<Vec<Headline>, FeedError> {
    let mut rd = Reader::from_reader(xml);
    rd.config_mut().check_end_names = false;
    let (mut buf, mut path, mut text) = (Vec::new(), Vec::<String>::new(), String::new());
    let (mut source, mut out) = (String::new(), Vec::new());
    let (mut title, mut link) = (String::new(), String::new());
    loop {
        match rd.read_event_into(&mut buf)? {
            Event::Start(e) => {
                let n = local(e.local_name().as_ref());
                if is_item(&n) {
                    title.clear();
…
```

### [FLX-04] Nettoyage

Retire les balises et les caractères de contrôle, décode les entités et limite la longueur : le texte est affiché en brut.

`crates/shade-core/src/feeds.rs` ligne 103

```rust
pub fn clean(s: &str) -> String {
    let (mut t, mut tag) = (String::new(), false);
    let s = unescape(&unescape(s));
    for c in s.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => tag = false,
            c if !tag => t.push(if c.is_whitespace() || c.is_control() { ' ' } else { c }),
            _ => {}
        }
    }
    t.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").chars().take(300).collect()
…
```

### [FLX-05] Ciel

État du ciel d’après le code météo international.

`crates/shade-core/src/feeds.rs` ligne 164

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    Clear,
    Partly,
    Cloud,
    Fog,
    Rain,
    Snow,
    Storm,
}
```

### [FLX-06] Prévision

Température actuelle et quatre jours suivants.

`crates/shade-core/src/feeds.rs` ligne 203

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Forecast {
    pub now: f32,
    pub sky: Sky,
    pub days: Vec<(String, f32, f32, Sky)>,
}
```

### [FLX-07] Lieu

Coordonnées trouvées pour la ville choisie.

`crates/shade-core/src/feeds.rs` ligne 217

```rust
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Place {
    pub latitude: f64,
    pub longitude: f64,
    pub name: String,
}
```

### [FLX-08] Lecture de la météo

Lit la réponse d’Open-Meteo.

`crates/shade-core/src/feeds.rs` ligne 249

```rust
pub fn parse_forecast(json: &[u8]) -> Result<Forecast, FeedError> {
    let m: Meteo = serde_json::from_slice(json)?;
    let d = m.daily;
    let days = d
        .time
        .iter()
        .zip(d.weather_code)
        .zip(d.temperature_2m_max.iter().zip(d.temperature_2m_min))
        .skip(1)
        .take(4)
        .map(|((t, c), (hi, lo))| (weekday(t).to_string(), *hi, lo, Sky::from_wmo(c)))
        .collect();
…
```

### [FLX-09] Jour de la semaine

Jour abrégé d’une date au format AAAA-MM-JJ.

`crates/shade-core/src/feeds.rs` ligne 265

```rust
fn weekday(iso: &str) -> &'static str {
    let mut p = iso.split('-').filter_map(|v| v.parse::<i64>().ok());
    let (Some(y), Some(m), Some(d)) = (p.next(), p.next(), p.next()) else { return "?" };
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let Some(k) = usize::try_from(m - 1).ok().and_then(|i| t.get(i)) else { return "?" };
    let y = if m < 3 { y - 1 } else { y };
    ["Dim.", "Lun.", "Mar.", "Mer.", "Jeu.", "Ven.", "Sam."][(y + y / 4 - y / 100 + y / 400 + k + d).rem_euclid(7) as usize]
}
```

### [FLX-10] Cours

Cours d’une valeur, variation en pourcentage et courbe du jour.

`crates/shade-core/src/feeds.rs` ligne 275

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Quote {
    pub symbol: String,
    pub price: f64,
    pub change: f64,
    pub currency: String,
    pub trend: Vec<f32>,
}
```

### [FLX-11] Lecture d’un cours

Lit la réponse de Yahoo Finance.

`crates/shade-core/src/feeds.rs` ligne 324

```rust
pub fn parse_quote(json: &[u8]) -> Result<Quote, FeedError> {
    let c: Chart = serde_json::from_slice(json)?;
    let r = c.chart.result.and_then(|r| r.into_iter().next()).ok_or(FeedError::Empty)?;
    let base = r.meta.chart_previous_close.filter(|b| *b > 0.0).unwrap_or(r.meta.regular_market_price);
    Ok(Quote {
        change: if base > 0.0 { (r.meta.regular_market_price / base - 1.0) * 100.0 } else { 0.0 },
        symbol: r.meta.symbol,
        price: r.meta.regular_market_price,
        currency: r.meta.currency.unwrap_or_default(),
        trend: r.indicators.quote.into_iter().next().map(|q| q.close.into_iter().flatten().collect()).unwrap_or_default(),
    })
}
```


## LAY

Placement (shade-core)

### [LAY-01] Zone

Surface disponible sur un écran, hors barre des tâches.

`crates/shade-core/src/layout.rs` ligne 3

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub w: f32,
    pub h: f32,
}
```

### [LAY-02] Élément

Module à placer, avec son style et sa taille.

`crates/shade-core/src/layout.rs` ligne 10

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub style: Style,
    pub w: f32,
    pub h: f32,
}
```

### [LAY-03] Placement automatique

Place les modules sans position choisie.

`crates/shade-core/src/layout.rs` ligne 19

```rust
pub fn arrange(area: Area, items: &[Item]) -> Vec<(f32, f32)> {
    let mut out = vec![(0.0, 0.0); items.len()];
    let tiles: Vec<usize> = (0..items.len()).filter(|i| items[*i].style == Style::Monolith).collect();
    let discs: Vec<usize> = (0..items.len()).filter(|i| items[*i].style == Style::Orbit).collect();
    monolith(area, items, &tiles, &mut out);
    orbit(area, items, &discs, &mut out);
    out
}
```

### [LAY-04] Placement Monolith

Dalles jointives en bas de l’écran, sur plusieurs rangées si besoin ; micro à gauche et volume à droite.

`crates/shade-core/src/layout.rs` ligne 29

```rust
fn monolith(area: Area, items: &[Item], ids: &[usize], out: &mut [(f32, f32)]) {
    let side = |k: Kind| matches!(k, Kind::Mic | Kind::Volume);
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut used = f32::MAX;
    for &i in ids.iter().filter(|i| !side(items[**i].kind)) {
        if used + items[i].w > area.w + 1.0 {
            rows.push(Vec::new());
            used = 0.0;
        }
        if let Some(r) = rows.last_mut() {
            r.push(i);
        }
…
```

### [LAY-05] Placement Orbit

Cercles le long des bords de l’écran.

`crates/shade-core/src/layout.rs` ligne 60

```rust
fn orbit(area: Area, items: &[Item], ids: &[usize], out: &mut [(f32, f32)]) {
    let gap = 6.0;
    let (mut right, mut down, mut left) = (area.w, None, gap);
    for &i in ids {
        let it = items[i];
        match it.kind {
            Kind::Clock => out[i] = (gap, gap),
            Kind::System => {
                left = gap + it.w + gap;
                out[i] = (gap, 2.0 * gap + it.w);
            }
            Kind::Disk => out[i] = ((area.w - it.w) / 2.0, area.h - it.h - gap),
…
```

### [LAY-06] Aimant

Colle un module au bord de l’écran ou d’un autre module proche.

`crates/shade-core/src/layout.rs` ligne 87

```rust
pub fn snap(v: f32, size: f32, limit: f32, others: &[(f32, f32)]) -> f32 {
    let mut best = (12.0, v);
    let mut test = |t: f32| {
        let d = (t - v).abs();
        if d < best.0 {
            best = (d, t);
        }
    };
    test(0.0);
    test(limit - size);
    for (a, b) in others {
        for t in [*a, *b, a - size, b - size] {
…
```


## MOD

Modules (shade-core)

### [MOD-01] Disque

Nom, occupation et espace libre d’un disque.

`crates/shade-core/src/modules.rs` ligne 14

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drive {
    pub name: String,
    pub used: f32,
    pub free: String,
}
```

### [MOD-02] Instant

Date et heure locales.

`crates/shade-core/src/modules.rs` ligne 22

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Moment {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub weekday: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}
```

### [MOD-03] Lecture en cours

Titre, artiste, avancement et état de lecture.

`crates/shade-core/src/modules.rs` ligne 34

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub progress: f32,
    pub playing: bool,
}
```

### [MOD-04] Donnée distante

Non configurée, en attente, en erreur ou disponible.

`crates/shade-core/src/modules.rs` ligne 43

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Remote<T> {
    #[default]
    Unset,
    Loading,
    Failed,
    Ready(T),
}
```

### [MOD-05] Relevé

Toutes les données affichées par les modules à un instant.

`crates/shade-core/src/modules.rs` ligne 53

```rust
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub now: Moment,
    pub tick: u64,
    pub cpu: f32,
    pub cpu_name: String,
    pub ram: f32,
    pub ram_text: String,
    pub gpu: Option<f32>,
    pub gpu_name: String,
    pub drives: Vec<Drive>,
    pub net_in: f32,
…
```

### [MOD-06] Apparence

Couleur du texte, accent et logo.

`crates/shade-core/src/modules.rs` ligne 84

```rust
pub struct Look {
    pub fg: Color,
    pub accent: Color,
    pub logos: Option<[Pixmap; 2]>,
}
```

### [MOD-07] Nombre de cercles

Nombre de cercles d’un module en style Orbit.

`crates/shade-core/src/modules.rs` ligne 115

```rust
pub fn discs(k: Kind, drives: usize) -> usize {
    match k {
        Kind::Clock | Kind::System => 3,
        Kind::Disk => drives.clamp(1, 6),
        _ => 1,
    }
}
```

### [MOD-08] Taille

Taille d’un module en unités de maquette.

`crates/shade-core/src/modules.rs` ligne 124

```rust
pub fn size(k: Kind, s: Style, drives: usize) -> (f32, f32) {
    match s {
        Style::Monolith => (
            match k {
                Kind::Clock => 280.0,
                Kind::Disk => 360.0,
                Kind::System => 440.0,
                Kind::Rss => 440.0,
                Kind::Ip | Kind::Stocks => 230.0,
                _ => 200.0,
            },
            TILE_H,
…
```

### [MOD-09] Formes

Formes de verre d’un module, à l’échelle de l’écran.

`crates/shade-core/src/modules.rs` ligne 146

```rust
pub fn shapes(k: Kind, s: Style, drives: usize, scale: f32) -> Vec<Shape> {
    match s {
        Style::Monolith => {
            let (w, h) = size(k, s, drives);
            vec![Shape::Tile { x: 0.0, y: 0.0, w: w * scale, h: h * scale }]
        }
        Style::Orbit => (0..discs(k, drives))
            .map(|i| {
                let d = (i as f32 * (DISC + GAP) + DISC / 2.0) * scale;
                let c = DISC / 2.0 * scale;
                if k == Kind::System { Shape::Disc { x: c, y: d, r: c } } else { Shape::Disc { x: d, y: c, r: c } }
            })
…
```

### [MOD-10] Module animé

Modules redessinés en continu quand il y a du son.

`crates/shade-core/src/modules.rs` ligne 163

```rust
pub fn animated(k: Kind) -> bool {
    matches!(k, Kind::Media | Kind::Mic)
}
```

### [MOD-11] Dessin d’un module

Point d’entrée du dessin.

`crates/shade-core/src/modules.rs` ligne 168

```rust
pub fn draw(c: &mut Canvas, k: Kind, s: Style, variant: usize, d: &Snapshot, l: &Look) {
    let mut p = Pen { c, d, l, v: variant };
    match s {
        Style::Monolith => p.tile(k),
        Style::Orbit => p.orbit(k),
    }
}
```

### [MOD-12] Traceur

Contexte de dessin d’un module.

`crates/shade-core/src/modules.rs` ligne 177

```rust
struct Pen<'a, 'b> {
    c: &'a mut Canvas<'b>,
    d: &'a Snapshot,
    l: &'a Look,
    v: usize,
}
```

### [MOD-13] Débit

Débit lisible.

`crates/shade-core/src/modules.rs` ligne 189

```rust
pub fn rate(bytes: f32) -> String {
    let b = bytes.max(0.0);
    if b < 1000.0 {
        format!("{b:.0} o/s")
    } else if b < 1e6 {
        format!("{:.0} Ko/s", b / 1e3)
    } else {
        format!("{:.1} Mo/s", b / 1e6).replace('.', ",")
    }
}
```

### [MOD-14] Coupe

Coupe un texte trop long.

`crates/shade-core/src/modules.rs` ligne 201

```rust
pub fn clip(t: &str, n: usize) -> String {
    if t.chars().count() <= n { t.to_string() } else { t.chars().take(n.saturating_sub(1)).collect::<String>().trim_end().to_string() + "…" }
}
```

### [MOD-15] Retour à la ligne

Répartit un texte sur quelques lignes.

`crates/shade-core/src/modules.rs` ligne 206

```rust
pub fn wrap(t: &str, n: usize, lines: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut words = t.split(' ').peekable();
    while let Some(w) = words.next() {
        let len = out.last().map(|l| l.chars().count()).unwrap_or(0);
        if len > 0 && len + 1 + w.chars().count() > n {
            if out.len() == lines {
                let rest = format!("{} {w}", out[lines - 1]);
                out[lines - 1] = clip(&format!("{rest} {}", words.collect::<Vec<_>>().join(" ")), n);
                return out;
            }
            out.push(String::new());
…
```

### [MOD-16] Titre

Titre d’un module et son trait d’accent.

`crates/shade-core/src/modules.rs` ligne 256

```rust
fn title(&mut self, x: f32, y: f32, t: &str) {
    let c = self.l.fg.alpha(0.85);
    self.mid(x, y, 16.0, &t.to_uppercase(), false, c);
    self.c.rect(x - 15.0, y + 8.0, 30.0, 2.0, self.l.accent);
}
```

### [MOD-17] Jauge circulaire

Jauge en anneau.

`crates/shade-core/src/modules.rs` ligne 263

```rust
fn ring(&mut self, x: f32, y: f32, r: f32, v: f32, w: f32, col: Color) {
    self.c.arc(x, y, r, 0.0, 360.0, w, self.l.fg.alpha(0.1));
    self.c.arc(x, y, r, -90.0, v.clamp(0.0, 1.0) * 360.0, w, col);
}
```

### [MOD-18] Bullseye

Six anneaux qui s’ouvrent depuis le bas, ou depuis le haut en variante inversée.

`crates/shade-core/src/modules.rs` ligne 269

```rust
fn bullseye(&mut self, x: f32, y: f32, lv: Levels) {
    let base = if self.v == 1 { -90.0 } else { 90.0 };
    for (i, v) in lv.0.iter().take(6).enumerate() {
        let v = v.clamp(0.0, 1.0);
        let col = if i % 2 == 0 { self.l.accent } else { self.l.fg.alpha(0.8) };
        self.c.arc(x, y, 67.0 - i as f32 * 8.0, base - v * 180.0, v * 360.0, 2.6, col);
    }
}
```

### [MOD-19] Vox

Cinq colonnes en miroir sur neuf niveaux (K.I.T.T., K.A.R.R., Vox Box).

`crates/shade-core/src/modules.rs` ligne 279

```rust
fn vox(&mut self, x: f32, y: f32, dx: f32, w: f32, h: f32, dy: f32, lv: Levels) {
    let mut b = [lv.0[0], lv.0[1], lv.0[2]];
    if self.v == 3 {
        b.reverse();
    }
    for (i, v) in [b[0], b[1], b[2], b[1], b[0]].into_iter().enumerate() {
        let n = ((v * 10.0) as i32).min(9);
        for q in 0..n {
            let col = self.l.accent.alpha((75.0 + q as f32 * 22.5) / 255.0);
            self.c.rect(x + i as f32 * dx, y - q as f32 * dy, w, h, col);
            if q > 0 {
                self.c.rect(x + i as f32 * dx, y + q as f32 * dy, w, h, col);
…
```

### [MOD-20] État d’un service

Message affiché quand une donnée distante manque.

`crates/shade-core/src/modules.rs` ligne 297

```rust
fn state(&mut self, x: f32, y: f32, what: &str, s: &Remote<()>) {
    let (a, b) = match s {
        Remote::Unset => ("À configurer", what),
        Remote::Loading => ("Chargement…", ""),
        _ => ("Indisponible", "Nouvel essai bientôt"),
    };
    let c = self.l.fg;
    self.mid(x, y, 14.0, a, true, c);
    for (i, l) in wrap(b, 16, 2).iter().enumerate() {
        self.mid(x, y + 20.0 + i as f32 * 16.0, 13.0, l, false, c.alpha(0.7));
    }
}
```

### [MOD-21] Dalle

Dessin d’un module en style Monolith.

`crates/shade-core/src/modules.rs` ligne 324

```rust
fn tile(&mut self, k: Kind) {
    let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
    let soft = fg.alpha(0.75);
    let (w, _) = size(k, Style::Monolith, d.drives.len());
    let m = w / 2.0;
    match k {
        Kind::Clock if self.v == 1 => {
            let n = &d.now;
            self.mid(m, 92.0, 84.0, &format!("{:02}:{:02}", n.hour, n.minute), true, fg);
            self.mid(m, 166.0, 70.0, &n.year.to_string(), true, fg.alpha(0.45));
            self.mid(m, 206.0, 16.0, &format!("{} {} {}", day(n), n.day, month(n)).to_uppercase(), false, soft);
            self.c.rect(m - 20.0, 218.0, 40.0, 2.0, ac);
…
```

### [MOD-22] Cible média

Avancement, anneaux sonores et bouton de lecture.

`crates/shade-core/src/modules.rs` ligne 503

```rust
fn target(&mut self, x: f32, y: f32, t: &Track) {
    let (fg, ac) = (self.l.fg, self.l.accent);
    let base = if self.v == 1 { -90.0 } else { 90.0 };
    let p = t.progress.clamp(0.0, 1.0);
    self.c.arc(x, y, 76.0, 0.0, 360.0, 2.0, fg.alpha(0.1));
    self.c.arc(x, y, 76.0, base - p * 180.0, p * 360.0, 2.4, ac);
    self.bullseye(x, y, self.d.media);
    let col = ac.alpha(if t.playing { 1.0 } else { 0.5 });
    self.c.arc(x, y, 13.0, 0.0, 360.0, 2.0, col);
    self.c.icon(if t.playing { icons::PAUSE } else { icons::PLAY }, x, y, 13.0, col, false);
}
```

### [MOD-23] Courbe

Petite courbe d’historique.

`crates/shade-core/src/modules.rs` ligne 516

```rust
fn spark(&mut self, x: f32, y: f32, w: f32, h: f32, v: &[f32], line: f32, col: Color, floor: f32) {
    if v.len() < 2 {
        return;
    }
    let hi = v.iter().cloned().fold(floor, f32::max);
    let span = (hi - floor).max(f32::EPSILON);
    let step = w / (v.len() - 1) as f32;
    let pts: Vec<_> = v.iter().enumerate().map(|(i, p)| (x + i as f32 * step, y + h - (p - floor) / span * h)).collect();
    self.c.polyline(&pts, line, col);
}
```

### [MOD-24] Cercles

Dessin d’un module en style Orbit.

`crates/shade-core/src/modules.rs` ligne 537

```rust
fn orbit(&mut self, k: Kind) {
    let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
    let soft = fg.alpha(0.75);
    let keep = self.c.t;
    for i in 0..discs(k, d.drives.len()) {
        let off = i as f32 * (DISC + GAP);
        self.c.t = if k == Kind::System { keep.pre_translate(0.0, off) } else { keep.pre_translate(off, 0.0) };
        match k {
            Kind::Clock => {
                let (n, v) = [("Heures", d.now.hour), ("Minutes", d.now.minute), ("Secondes", d.now.second)][i];
                self.title(80.0, 40.0, n);
                self.mid(80.0, 107.0, 62.0, &format!("{v:02}"), true, fg);
…
```

### [MOD-25] État sans donnée

État d’une donnée distante, sans son contenu.

`crates/shade-core/src/modules.rs` ligne 663

```rust
pub fn kind(&self) -> Remote<()> {
    match self {
        Remote::Unset => Remote::Unset,
        Remote::Loading => Remote::Loading,
        Remote::Failed => Remote::Failed,
        Remote::Ready(_) => Remote::Failed,
    }
}
```

### [MOD-26] Création de l’apparence

Charge le logo et en prépare une version sombre pour les teintes claires.

`crates/shade-core/src/modules.rs` ligne 92

```rust
pub fn new(png: &[u8]) -> Self {
    let ink = |mut p: Pixmap| {
        for c in p.pixels_mut() {
            *c = ColorU8::from_rgba(20, 20, 22, c.alpha()).premultiply();
        }
        p
    };
    Self { fg: Color::WHITE, accent: Color::WHITE, logos: Pixmap::decode_png(png).ok().map(|p| [p.clone(), ink(p)]) }
}
```


## APP

Application Windows

### [APP-01] Démarrage

Lance l’application et affiche l’erreur éventuelle.

`crates/shade-win/src/main.rs` ligne 22

```rust
#[cfg(windows)]
fn main() {
    if let Err(e) = app::run() {
        sys::alert(&format!("SHADE n’a pas pu démarrer.\n\n{e}"));
        std::process::exit(1);
    }
}
```

### [APP-02] Fenêtre de module

Fenêtre d’un module, sa position et son verre déjà calculé.

`crates/shade-win/src/app.rs` ligne 39

```rust
struct Module {
    hwnd: HWND,
    index: usize,
    screen: usize,
    scale: f32,
    at: (i32, i32),
    glass: Pixmap,
    shown: Levels,
}
```

### [APP-03] Déplacement

Déplacement en cours à la souris.

`crates/shade-win/src/app.rs` ligne 50

```rust
struct Drag {
    hwnd: HWND,
    from: POINT,
    offset: (i32, i32),
    moved: bool,
}
```

### [APP-04] État

État complet de l’application, sur le fil principal.

`crates/shade-win/src/app.rs` ligne 58

```rust
struct App {
    root: HWND,
    path: PathBuf,
    stamp: Option<SystemTime>,
    cfg: Config,
    shared: Arc<Mutex<Config>>,
    snap: Arc<Mutex<Snapshot>>,
    monitors: Vec<Monitor>,
    walls: Vec<Wallpaper>,
    backs: Vec<Option<Backdrop>>,
    modules: Vec<Module>,
    font: Font,
…
```

### [APP-05] Accès à l’état

Accès protégé contre les appels imbriqués de Windows.

`crates/shade-win/src/app.rs` ligne 87

```rust
fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}
```

### [APP-06] Boucle principale

Instance unique, densité par écran, fenêtre de contrôle et boucle de messages.

`crates/shade-win/src/app.rs` ligne 92

```rust
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _lock = CreateMutexW(None, false, w!("BlackLabShade"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Ok(());
        }
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
…
```

### [APP-07] Icône de notification

Icône près de l’horloge, avec le même menu.

`crates/shade-win/src/app.rs` ligne 126

```rust
fn tray(root: HWND, on: bool) {
    let mut d = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: root,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_TIP | NIF_ICON,
        uCallbackMessage: TRAY,
        ..Default::default()
    };
    for (d, s) in d.szTip.iter_mut().zip("SHADE".encode_utf16()) {
        *d = s;
    }
…
```

### [APP-08] Création de l’état

Charge les réglages. Un fichier illisible est renommé et conservé, jamais écrasé.

`crates/shade-win/src/app.rs` ligne 167

```rust
fn new(root: HWND) -> Result<Self, Box<dyn std::error::Error>> {
    let path = sys::config_path().ok_or("dossier des réglages introuvable")?;
    let cfg = match Config::load(&path) {
        Ok(c) => c,
        Err(e) => {
            let old = path.with_extension("json.illisible");
            std::fs::rename(&path, &old)?;
            sys::alert(&format!("{e}\n\nVos anciens réglages sont conservés dans :\n{}", old.display()));
            Config::default()
        }
    };
    if !path.exists() {
…
```

### [APP-09] Enregistrement

Enregistre les réglages et les transmet aux services.

`crates/shade-win/src/app.rs` ligne 211

```rust
fn save(&mut self) {
    if let Err(e) = self.cfg.save(&self.path) {
        sys::alert(&e.to_string());
    }
    self.stamp = stamp(&self.path);
    self.share();
}
```

### [APP-10] Reconstruction

Relit les écrans et le fond d’écran, puis replace les modules.

`crates/shade-win/src/app.rs` ligne 226

```rust
fn rebuild(&mut self) {
    let monitors = screen::monitors();
    let walls: Vec<_> = monitors.iter().map(screen::wallpaper).collect();
    self.backs =
        monitors.iter().zip(&walls).map(|(m, w)| self.cfg.verre.actif.then(|| screen::backdrop(m, &monitors, w, self.cfg.verre.flou)).flatten()).collect();
    self.monitors = monitors;
    self.walls = walls;
    self.layout();
}
```

### [APP-11] Placement des fenêtres

Crée, place et affiche une fenêtre par module visible. Un écran absent renvoie le module sur l’écran principal sans modifier le réglage.

`crates/shade-win/src/app.rs` ligne 242

```rust
fn layout(&mut self) {
    self.drives = self.snap.lock().map(|s| s.drives.len()).unwrap_or(0);
    self.look.accent = Color::hex(&self.cfg.verre.accent).unwrap_or(Color::WHITE);
    let on: Vec<usize> = (0..self.cfg.modules.len()).filter(|i| self.cfg.modules[*i].visible).collect();
    while self.modules.len() > on.len() {
        if let Some(m) = self.modules.pop() {
            let _ = unsafe { DestroyWindow(m.hwnd) };
        }
    }
    let mut spots = vec![(0, 1.0f32, (0, 0)); on.len()];
    for (s, m) in self.monitors.iter().enumerate() {
        let here: Vec<usize> = (0..on.len()).filter(|i| self.home(&self.cfg.modules[on[*i]]) == s).collect();
…
```

### [APP-12] Écoute

N’ouvre le son et le micro que si un module visible en a besoin.

`crates/shade-win/src/app.rs` ligne 295

```rust
fn listen(&self) {
    let on = |k: Kind| self.cfg.modules.iter().any(|p| p.visible && p.module == k);
    self.output.active.store(on(Kind::Media), Ordering::Relaxed);
    self.input.active.store(on(Kind::Mic), Ordering::Relaxed);
}
```

### [APP-13] Calcul du verre

Prépare le verre d’un module à sa position.

`crates/shade-win/src/app.rs` ligne 302

```rust
fn glaze(&mut self, n: usize) {
    let m = &mut self.modules[n];
    let p = &self.cfg.modules[m.index];
    let style = self.cfg.style_of(p);
    let (w, h) = size(p.module, style, self.drives);
    let Some(mut pix) = Pixmap::new((w * m.scale).ceil() as u32, (h * m.scale).ceil() as u32) else { return };
    let r = self.monitors.get(m.screen).map(|s| s.rect).unwrap_or_default();
    let origin = ((m.at.0 - r.left) as f32, (m.at.1 - r.top) as f32);
    let back = self.backs.get(m.screen).and_then(Option::as_ref);
    render(&mut pix, back, origin, &shapes(p.module, style, self.drives, m.scale), &self.cfg.verre, m.scale);
    m.glass = pix;
}
```

### [APP-14] Affichage

Dessine un module sur son verre et l’envoie à l’écran.

`crates/shade-win/src/app.rs` ligne 316

```rust
fn paint(&mut self, n: usize) {
    let m = &mut self.modules[n];
    let p = &self.cfg.modules[m.index];
    let mut pix = m.glass.clone();
    let back = self.backs.get(m.screen).and_then(Option::as_ref);
    self.look.fg = if text_is_dark(&self.cfg.verre, back) { Color::INK } else { Color::WHITE };
    let Ok(mut s) = self.snap.lock().map(|s| s.clone()) else { return };
    s.drives.resize_with(self.drives, Default::default);
    s.media = self.output.levels(Source::Output, p.variante);
    s.mic = self.input.levels(Source::Input, p.variante);
    m.shown = if p.module == Kind::Mic { s.mic } else { s.media };
    let mut c = Canvas { pix: &mut pix, font: &mut self.font, t: Transform::from_scale(m.scale, m.scale) };
…
```

### [APP-15] Cadence

Trente fois par seconde : ne redessine que ce qui a changé, et suspend les animations pendant un jeu ou une vidéo en plein écran.

`crates/shade-win/src/app.rs` ligne 333

```rust
fn tick(&mut self) {
    self.frame += 1;
    self.follow();
    let now = moment();
    let fresh = now.second != self.second;
    if fresh {
        self.second = now.second;
        self.each_second(now);
    }
    if self.frame.is_multiple_of(5) {
        self.sink();
    }
…
```

### [APP-16] Chaque seconde

Heure, volume, nombre de disques, fichier de réglages et fond d’écran.

`crates/shade-win/src/app.rs` ligne 362

```rust
fn each_second(&mut self, now: Moment) {
    let secs = self.born.elapsed().as_secs();
    let out = Volume::read(Source::Output);
    let mic = Volume::read(Source::Input);
    let count = self.snap.lock().map(|mut s| {
        s.now = now;
        s.tick = secs;
        s.news_at = (secs / 8) as usize;
        if let Some((v, m)) = out {
            (s.volume, s.muted) = (v, m);
        }
        s.mic_muted = mic.is_some_and(|m| m.1);
…
```

### [APP-17] Rechargement

Applique un fichier de réglages modifié à la main.

`crates/shade-win/src/app.rs` ligne 391

```rust
fn reload(&mut self) {
    let s = stamp(&self.path);
    if let Ok(c) = Config::load(&self.path) {
        self.font = font_of(&c.police);
        self.cfg = c;
        self.share();
        self.rebuild();
    }
    self.stamp = s;
}
```

### [APP-18] Profondeur

Garde les modules au niveau du bureau, y compris avec « Afficher le bureau ».

`crates/shade-win/src/app.rs` ligne 403

```rust
fn sink(&mut self) {
    let raised = desktop_raised();
    if self.raised == raised.is_some() && self.frame > 0 && raised.is_none() {
        return;
    }
    self.raised = raised.is_some();
    for m in &self.modules {
        let after = match raised {
            Some(d) => unsafe { GetWindow(d, GW_HWNDPREV) }.unwrap_or(HWND_TOP),
            None => HWND_BOTTOM,
        };
        if after != m.hwnd {
…
```

### [APP-19] Suivi de la souris

Déplace un module, avec l’aimant.

`crates/shade-win/src/app.rs` ligne 425

```rust
fn drag_to(&mut self, h: HWND, p: POINT) {
    let Some(d) = self.drag.as_mut().filter(|d| d.hwnd == h) else { return };
    if !d.moved && (p.x - d.from.x).abs() < 5 && (p.y - d.from.y).abs() < 5 {
        return;
    }
    d.moved = true;
    let off = d.offset;
    let Some(n) = self.find(h) else { return };
    let Some(s) = self.monitors.iter().position(|m| m.contains(p.x, p.y)) else { return };
    let r = self.monitors[s].work;
    let (w, t) = (self.modules[n].glass.width() as f32, self.modules[n].glass.height() as f32);
    let near: Vec<RECT> = self
…
```

### [APP-20] Dépôt

Enregistre la nouvelle position.

`crates/shade-win/src/app.rs` ligne 474

```rust
fn drop_at(&mut self, h: HWND) -> Option<usize> {
    let d = self.drag.take().filter(|d| d.hwnd == h)?;
    let n = self.find(h)?;
    if !d.moved {
        return Some(self.modules[n].index);
    }
    let (m, s) = (&self.modules[n], &self.monitors[self.modules[n].screen]);
    let p = &mut self.cfg.modules[m.index];
    p.ecran = Some(s.name.clone());
    p.position = Some(((m.at.0 - s.rect.left) as f32 / s.dpi, (m.at.1 - s.rect.top) as f32 / s.dpi));
    self.save();
    None
…
```

### [APP-21] Action du menu

Applique un choix du menu.

`crates/shade-win/src/app.rs` ligne 489

```rust
fn apply(&mut self, index: Option<usize>, a: Action) {
    let c = &mut self.cfg;
    let own = index.and_then(|i| c.modules.get_mut(i));
    match a {
        Action::Variant(v) => own.into_iter().for_each(|p| p.variante = v),
        Action::ModuleStyle(s) => own.into_iter().for_each(|p| (p.style, p.position) = (s, None)),
        Action::Hide => own.into_iter().for_each(|p| p.visible = false),
        Action::Send(s) => own.into_iter().for_each(|p| (p.ecran, p.position) = (Some(s.clone()), None)),
        Action::Style(s) => {
            c.style = s;
            c.modules.iter_mut().for_each(|p| (p.style, p.position) = (None, None));
        }
…
```

### [APP-22] Clic

Coupe le son ou le micro, met en pause, ouvre un titre.

`crates/shade-win/src/app.rs` ligne 525

```rust
fn click(&mut self, index: usize) {
    match self.cfg.modules[index].module {
        Kind::Volume => Volume::toggle(Source::Output),
        Kind::Mic => Volume::toggle(Source::Input),
        Kind::Media => sensors::toggle_play(),
        Kind::Rss => {
            let link = self.snap.lock().ok().and_then(|s| match &s.news {
                Remote::Ready(v) if !v.is_empty() => v[s.news_at % v.len()].link.clone(),
                _ => None,
            });
            link.iter().for_each(|l| sys::open(l));
        }
…
```

### [APP-23] Titre visé

Titre du flux RSS sous la souris.

`crates/shade-win/src/app.rs` ligne 543

```rust
fn headline(&self, index: usize, y: f32) -> Option<Headline> {
    let p = self.cfg.modules.get(index)?;
    if p.module != Kind::Rss || self.cfg.style_of(p) != Style::Monolith || !(52.0..245.0).contains(&y) {
        return None;
    }
    let s = self.snap.lock().ok()?;
    match &s.news {
        Remote::Ready(v) if !v.is_empty() => v.get((s.news_at + ((y - 52.0) / 48.0) as usize) % v.len()).cloned(),
        _ => None,
    }
}
```

### [APP-24] Création d’une fenêtre

Fenêtre transparente, sans bouton dans la barre des tâches et qui ne prend pas le focus.

`crates/shade-win/src/app.rs` ligne 561

```rust
fn window() -> Option<HWND> {
    unsafe {
        let inst = GetModuleHandleW(None).ok()?;
        let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        CreateWindowExW(ex, w!("ShadeModule"), w!("SHADE"), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst.into()), None).ok()
    }
}
```

### [APP-25] Plein écran

Détecte un jeu, une présentation ou une vidéo en plein écran.

`crates/shade-win/src/app.rs` ligne 570

```rust
fn busy() -> bool {
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|s| matches!(s, QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE))
}
```

### [APP-26] Bureau affiché

Détecte que Windows a placé le bureau devant les autres fenêtres.

`crates/shade-win/src/app.rs` ligne 575

```rust
fn desktop_raised() -> Option<HWND> {
    struct Walk {
        desk: Option<HWND>,
        raised: bool,
    }
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let w = unsafe { &mut *(l.0 as *mut Walk) };
        if !unsafe { IsWindowVisible(h) }.as_bool() {
            return true.into();
        }
        let mut b = [0u16; 32];
        let n = unsafe { GetClassNameW(h, &mut b) }.max(0) as usize;
…
```

### [APP-27] Menu

Affiche le menu et traite les choix qui demandent une saisie.

`crates/shade-win/src/app.rs` ligne 605

```rust
fn open_menu(h: HWND) {
    let data = with(|a| {
        let i = a.find(h);
        (a.root, a.cfg.clone(), i.map(|i| a.modules[i].index), a.monitors.clone(), i.and_then(|i| a.monitors.get(a.modules[i].screen)).map(|m| m.name.clone()))
    });
    let Some((root, cfg, index, monitors, at)) = data else { return };
    let Some(a) = menu::show(root, &cfg, index, &monitors, at.as_deref()) else { return };
    let lines = |t: String| t.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect::<Vec<_>>();
    let edit = |f: &dyn Fn(&mut Config)| {
        with(|a| {
            f(&mut a.cfg);
            a.cfg = a.cfg.clone().sanitize();
…
```

### [APP-28] Messages

Messages Windows reçus par les modules.

`crates/shade-win/src/app.rs` ligne 670

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let cursor = || {
        let mut p = POINT::default();
        let _ = unsafe { GetCursorPos(&mut p) };
        p
    };
    let root = with(|a| a.root == h).unwrap_or(false);
    match m {
        WM_TIMER if w.0 == FRAME => {
            with(App::tick);
        }
        TRAY if matches!(l.0 as u32 & 0xFFFF, WM_RBUTTONUP | WM_LBUTTONUP) => open_menu(h),
…
```

### [APP-29] Suivi continu

Suit la souris même hors de la fenêtre pendant un déplacement.

`crates/shade-win/src/app.rs` ligne 461

```rust
fn follow(&mut self) {
    let Some(h) = self.drag.as_ref().map(|d| d.hwnd) else { return };
    if unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0 {
        let mut p = POINT::default();
        if unsafe { GetCursorPos(&mut p) }.is_ok() {
            self.drag_to(h, p);
        }
    } else if self.drag.as_ref().is_some_and(|d| d.moved) {
        self.drop_at(h);
    }
}
```


## SYS

Outils Windows

### [SYS-01] Alerte

Message d’erreur.

`crates/shade-win/src/sys.rs` ligne 11

```rust
pub fn alert(text: &str) {
    unsafe { MessageBoxW(None, &HSTRING::from(text), w!("SHADE"), MB_OK | MB_ICONERROR) };
}
```

### [SYS-02] Ouverture

Ouvre une adresse ou un fichier avec l’application par défaut.

`crates/shade-win/src/sys.rs` ligne 16

```rust
pub fn open(target: &str) {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL) };
}
```

### [SYS-03] Chemin des réglages

`%APPDATA%\SHADE\reglages.json`, ou la variable `SHADE_REGLAGES`.

`crates/shade-win/src/sys.rs` ligne 21

```rust
pub fn config_path() -> Option<PathBuf> {
    std::env::var_os("SHADE_REGLAGES").map(PathBuf::from).or_else(|| std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("SHADE").join("reglages.json")))
}
```

### [SYS-04] Lecture du registre

Lit un texte du registre.

`crates/shade-win/src/sys.rs` ligne 26

```rust
pub fn reg_text(root: HKEY, key: &str, value: &str) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = (buf.len() * 2) as u32;
    let r = unsafe { RegGetValueW(root, &HSTRING::from(key), &HSTRING::from(value), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut len)) };
    (r == ERROR_SUCCESS).then(|| wide(&buf[..(len as usize / 2).min(buf.len())]))
}
```

### [SYS-05] Démarrage avec Windows

Clé `Run` de l’utilisateur, sans droit administrateur.

`crates/shade-win/src/sys.rs` ligne 34

```rust
pub fn autostart() -> bool {
    reg_text(HKEY_CURRENT_USER, "Software\\Microsoft\\Windows\\CurrentVersion\\Run", "SHADE").is_some()
}
```

### [SYS-06] Texte Windows

Convertit un texte UTF-16.

`crates/shade-win/src/sys.rs` ligne 48

```rust
pub fn wide(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]).trim().to_string()
}
```


## SRF

Affichage des fenêtres

### [SRF-01] Surface

Image partagée par toutes les fenêtres.

`crates/shade-win/src/surface.rs` ligne 12

```rust
pub struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    w: i32,
    h: i32,
}
```

### [SRF-02] Agrandissement

Agrandit l’image partagée si un module est plus grand.

`crates/shade-win/src/surface.rs` ligne 27

```rust
fn ensure(&mut self, w: i32, h: i32) -> Result<()> {
    if w <= self.w && h <= self.h {
        return Ok(());
    }
    let (w, h) = (w.max(self.w), h.max(self.h));
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
…
```

### [SRF-03] Envoi

Envoie l’image à une fenêtre avec sa transparence.

`crates/shade-win/src/surface.rs` ligne 71

```rust
pub fn present(&mut self, hwnd: HWND, pix: &Pixmap, at: (i32, i32)) -> Result<()> {
    let (w, h) = (pix.width() as i32, pix.height() as i32);
    self.ensure(w, h)?;
    let line = w as usize * 4;
    let dst = unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize) };
    for (y, src) in pix.data().chunks_exact(line).enumerate() {
        let o = y * self.w as usize * 4;
        for (d, s) in dst[o..o + line].as_chunks_mut::<4>().0.iter_mut().zip(src.as_chunks::<4>().0) {
            d.copy_from_slice(&[s[2], s[1], s[0], s[3]]);
        }
    }
    let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
…
```


## SCR

Écrans et fond d’écran

### [SCR-01] Écran

Nom, zones et densité d’un écran.

`crates/shade-win/src/screen.rs` ligne 19

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    pub name: String,
    pub rect: RECT,
    pub work: RECT,
    pub dpi: f32,
    pub primary: bool,
}
```

### [SCR-02] Liste des écrans

Écrans branchés, le principal en premier.

`crates/shade-win/src/screen.rs` ligne 39

```rust
pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        let out = unsafe { &mut *(out.0 as *mut Vec<Monitor>) };
        let mut i = MONITORINFOEXW { monitorInfo: MONITORINFO { cbSize: size_of::<MONITORINFOEXW>() as u32, ..Default::default() }, ..Default::default() };
        if unsafe { GetMonitorInfoW(m, (&raw mut i).cast()) }.as_bool() {
            let (mut dx, mut dy) = (96, 96);
            let _ = unsafe { GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) };
            out.push(Monitor {
                name: wide(&i.szDevice),
                rect: i.monitorInfo.rcMonitor,
                work: i.monitorInfo.rcWork,
                dpi: dx.max(48) as f32 / 96.0,
…
```

### [SCR-03] Fond d’écran

Fichier, position et couleur.

`crates/shade-win/src/screen.rs` ligne 63

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Wallpaper {
    pub path: String,
    pub position: i32,
    pub color: u32,
}
```

### [SCR-04] Fond d’un écran

Fond propre à chaque écran, avec repli sur le réglage général.

`crates/shade-win/src/screen.rs` ligne 71

```rust
pub fn wallpaper(m: &Monitor) -> Wallpaper {
    from_desktop(m).unwrap_or_else(|_| {
        let mut b = [0u16; 1024];
        let _ = unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, b.len() as u32, Some(b.as_mut_ptr().cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
        Wallpaper { path: wide(&b), position: DWPOS_FILL.0, color: 0 }
    })
}
```

### [SCR-05] Fond flouté d’un écran

Prépare le fond utilisé par le verre.

`crates/shade-win/src/screen.rs` ligne 104

```rust
pub fn backdrop(m: &Monitor, all: &[Monitor], wp: &Wallpaper, blur: f32) -> Option<Backdrop> {
    let k = Backdrop::factor_for(blur);
    let (w, h) = m.size();
    let mut pix = Pixmap::new((w as u32).div_ceil(k).max(1), (h as u32).div_ceil(k).max(1))?;
    let c = wp.color.to_le_bytes();
    pix.fill(Color::from_rgba8(c[0], c[1], c[2], 255));
    if !wp.path.is_empty() {
        let _ = paint(&mut pix, m, all, wp, k as f32);
    }
    Some(Backdrop::new(pix, k, blur))
}
```

### [SCR-06] Lecture de l’image

Décode l’image à la taille utile avec le composant de Windows, sans la charger en pleine résolution.

`crates/shade-win/src/screen.rs` ligne 117

```rust
fn paint(pix: &mut Pixmap, m: &Monitor, all: &[Monitor], wp: &Wallpaper, k: f32) -> Result<()> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let dec = f.CreateDecoderFromFilename(&HSTRING::from(&wp.path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let frame = dec.GetFrame(0)?;
        let (mut sw, mut sh) = (0, 0);
        frame.GetSize(&mut sw, &mut sh)?;
        let pos = DESKTOP_WALLPAPER_POSITION(wp.position);
        let mut area = m.rect;
        if pos == DWPOS_SPAN {
            for o in all {
                area.left = area.left.min(o.rect.left);
…
```


## AUD

Son

### [AUD-01] Source

Son du PC ou micro.

`crates/shade-win/src/audio.rs` ligne 17

```rust
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Output,
    Input,
}
```

### [AUD-02] Mesure

Fil d’écoute d’une source, actif seulement si un module visible l’utilise.

`crates/shade-win/src/audio.rs` ligne 30

```rust
pub struct Meter {
    levels: Arc<Mutex<[Levels; 4]>>,
    pub active: Arc<AtomicBool>,
}
```

### [AUD-03] Niveaux d’une variante

Niveaux correspondant à la variante affichée.

`crates/shade-win/src/audio.rs` ligne 55

```rust
pub fn levels(&self, src: Source, variant: usize) -> Levels {
    let i = match (src, variant) {
        (_, 0 | 1) => 0,
        (Source::Output, 2) => 1,
        (Source::Output, _) => 2,
        (Source::Input, _) => 3,
    };
    self.levels.lock().map(|l| l[i]).unwrap_or_default()
}
```

### [AUD-04] Périphérique

Périphérique par défaut.

`crates/shade-win/src/audio.rs` ligne 67

```rust
fn device(src: Source) -> Result<IMMDevice> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        e.GetDefaultAudioEndpoint(src.flow(), eConsole)
    }
}
```

### [AUD-05] Format

Format du son fourni par Windows.

`crates/shade-win/src/audio.rs` ligne 84

```rust
#[derive(Clone, Copy)]
struct Format {
    rate: f32,
    channels: usize,
    bytes: usize,
    float: bool,
}
```

### [AUD-06] Échantillon

Convertit un échantillon.

`crates/shade-win/src/audio.rs` ligne 105

```rust
fn sample(b: &[u8], f: Format) -> f32 {
    match (f.float, b) {
        (true, [a, b, c, d]) => f32::from_le_bytes([*a, *b, *c, *d]),
        (false, [a, b]) => i16::from_le_bytes([*a, *b]) as f32 / 32768.0,
        (false, [a, b, c]) => i32::from_le_bytes([0, *a, *b, *c]) as f32 / 2_147_483_648.0,
        (false, [a, b, c, d]) => i32::from_le_bytes([*a, *b, *c, *d]) as f32 / 2_147_483_648.0,
        _ => 0.0,
    }
}
```

### [AUD-07] Écoute

Boucle d’écoute, qui suit les changements de périphérique. Le son est analysé en mémoire, jamais enregistré ni transmis.

`crates/shade-win/src/audio.rs` ligne 116

```rust
fn listen(src: Source, out: &Mutex<[Levels; 4]>, active: &AtomicBool) -> Result<()> {
    let dev = device(src)?;
    let id = device_id(&dev)?;
    let (client, cap, fmt) = unsafe {
        let c: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
        let wf = c.GetMixFormat()?;
        let fmt = format_of(wf);
        let flags = if src == Source::Output { AUDCLNT_STREAMFLAGS_LOOPBACK } else { 0 };
        let r = c.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 2_000_000, 0, wf, None);
        CoTaskMemFree(Some(wf as *const _));
        r?;
        let cap: IAudioCaptureClient = c.GetService()?;
…
```

### [AUD-08] Lecture du tampon

Vide le tampon de Windows.

`crates/shade-win/src/audio.rs` ligne 170

```rust
fn drain(cap: &IAudioCaptureClient, an: &mut Analyzer, f: Format) -> Result<bool> {
    let mut heard = false;
    unsafe {
        while cap.GetNextPacketSize()? > 0 {
            let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
            cap.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
            if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 && !data.is_null() && f.bytes > 0 {
                let raw = std::slice::from_raw_parts(data, frames as usize * f.channels * f.bytes);
                let mut peak = 0.0f32;
                an.push(raw.chunks_exact(f.channels * f.bytes).map(|fr| {
                    let v = fr.chunks_exact(f.bytes).map(|s| sample(s, f)).sum::<f32>() / f.channels as f32;
                    peak = peak.max(v.abs());
…
```

### [AUD-09] Volume

Lecture et réglage du volume et de la coupure.

`crates/shade-win/src/audio.rs` ligne 193

```rust
pub struct Volume;
```


## SEN

Capteurs

### [SEN-01] Démarrage des capteurs

Mesures sur des fils séparés, pour ne jamais bloquer l’affichage.

`crates/shade-win/src/sensors.rs` ligne 30

```rust
pub fn start(snap: Arc<Mutex<Snapshot>>) {
    let s = snap.clone();
    thread::spawn(move || watch(&s));
    thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        loop {
            let t = now_playing();
            if let Ok(mut s) = snap.lock() {
                s.track = t;
            }
            thread::sleep(Duration::from_millis(1000));
        }
…
```

### [SEN-02] Mesures

Relevé de chaque seconde ; disques et adresse toutes les quinze secondes.

`crates/shade-win/src/sensors.rs` ligne 46

```rust
fn watch(snap: &Mutex<Snapshot>) {
    let (cpu_name, gpu_name, host) = (cpu_name(), gpu_name(), host());
    let gpu = Gpu::open();
    let mut prev = cpu_times();
    let (mut bytes, mut at) = (traffic(), Instant::now());
    let mut hist: VecDeque<(f32, f32)> = VecDeque::from(vec![(0.0, 0.0); 40]);
    for turn in 0u64.. {
        thread::sleep(Duration::from_millis(if turn == 0 { 250 } else { 1000 }));
        let t = cpu_times();
        let (idle, total) = (t.0.wrapping_sub(prev.0) as f32, t.1.wrapping_sub(prev.1) as f32);
        prev = t;
        let now = traffic();
…
```

### [SEN-03] Processeur

Temps d’activité.

`crates/shade-win/src/sensors.rs` ligne 92

```rust
fn cpu_times() -> (u64, u64) {
    let (mut i, mut k, mut u) = Default::default();
    let _ = unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) };
    (ticks(i), ticks(k) + ticks(u))
}
```

### [SEN-04] Mémoire

Mémoire utilisée.

`crates/shade-win/src/sensors.rs` ligne 99

```rust
fn memory() -> (f32, String) {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut m) }.is_err() {
        return (0.0, String::new());
    }
    let g = |v: u64| v as f64 / 1_073_741_824.0;
    let t = format!("{:.1} / {:.0} Go", g(m.ullTotalPhys - m.ullAvailPhys), g(m.ullTotalPhys));
    (m.dwMemoryLoad as f32, t.replace('.', ","))
}
```

### [SEN-05] Disques

Disques fixes, amovibles et réseau.

`crates/shade-win/src/sensors.rs` ligne 110

```rust
fn drives() -> Vec<Drive> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .filter_map(|i| {
            let c = (b'A' + i) as char;
            let root = HSTRING::from(format!("{c}:\\"));
            if !matches!(unsafe { GetDriveTypeW(&root) }, DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_REMOTE) {
                return None;
            }
            let (mut free, mut total) = (0u64, 0u64);
            unsafe { GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None) }.ok()?;
…
```

### [SEN-06] Trafic

Octets reçus et émis par les cartes physiques.

`crates/shade-win/src/sensors.rs` ligne 133

```rust
fn traffic() -> (u64, u64) {
    let mut t: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    if unsafe { GetIfTable2(&mut t) } != ERROR_SUCCESS || t.is_null() {
        return (0, 0);
    }
    let rows = unsafe { std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize) };
    let sum = rows
        .iter()
        .filter(|r| r.OperStatus == IfOperStatusUp && matches!(r.Type, 6 | 71) && r.InterfaceAndOperStatusFlags._bitfield & 1 != 0)
        .fold((0, 0), |a, r| (a.0 + r.InOctets, a.1 + r.OutOctets));
    unsafe { FreeMibTable(t.cast()) };
    sum
…
```

### [SEN-07] Carte graphique

Activité 3D.

`crates/shade-win/src/sensors.rs` ligne 148

```rust
struct Gpu {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}
```

### [SEN-08] Noms du matériel

Noms raccourcis du processeur et de la carte graphique.

`crates/shade-win/src/sensors.rs` ligne 189

```rust
fn cpu_name() -> String {
    let n = reg_text(HKEY_LOCAL_MACHINE, "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0", "ProcessorNameString").unwrap_or_default();
    short(&n, &["AMD", "Intel(R)", "Intel", "Core(TM)", "CPU", "Processor", "(R)", "(TM)"])
}
```

### [SEN-09] Adresse locale

Adresse utilisée pour sortir, sans envoyer de paquet.

`crates/shade-win/src/sensors.rs` ligne 216

```rust
fn local_ip() -> String {
    let ip = UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect("192.0.2.1:9").and_then(|_| s.local_addr()));
    ip.map(|a| a.ip().to_string()).unwrap_or_else(|_| "hors ligne".into())
}
```

### [SEN-10] Lecture en cours

Titre fourni par Windows, quel que soit le lecteur.

`crates/shade-win/src/sensors.rs` ligne 231

```rust
fn now_playing() -> Option<Track> {
    let s = session().ok()?;
    let p = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let progress =
        s.GetTimelineProperties().and_then(|t| Ok((t.Position()?.Duration, t.EndTime()?.Duration))).map(|(a, b)| if b > 0 { a as f32 / b as f32 } else { 0.0 });
    Some(Track {
        title: p.Title().map(|t| t.to_string()).unwrap_or_default(),
        artist: p.Artist().map(|t| t.to_string()).unwrap_or_default(),
        progress: progress.unwrap_or(0.0),
        playing: s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|v| v == Status::Playing),
    })
}
```

### [SEN-11] Lecture et pause

Commande du lecteur en cours.

`crates/shade-win/src/sensors.rs` ligne 245

```rust
pub fn toggle_play() {
    thread::spawn(|| {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let _ = session().and_then(|s| s.TryTogglePlayPauseAsync()?.join());
    });
}
```


## SVC

Services en ligne

### [SVC-01] Poignée

Poignée WinHTTP libérée automatiquement.

`crates/shade-win/src/services.rs` ligne 13

```rust
struct Handle(*mut std::ffi::c_void);
```

### [SVC-02] Requête

Requête GET limitée en durée et en taille, sans cookie ni identifiant.

`crates/shade-win/src/services.rs` ligne 26

```rust
pub fn get(url: &str) -> Result<Vec<u8>> {
    let u: Vec<u16> = url.encode_utf16().collect();
    let mut p = URL_COMPONENTS {
        dwStructSize: size_of::<URL_COMPONENTS>() as u32,
        dwHostNameLength: u32::MAX,
        dwUrlPathLength: u32::MAX,
        dwExtraInfoLength: u32::MAX,
        ..Default::default()
    };
    unsafe {
        WinHttpCrackUrl(&u, 0, &mut p)?;
        let part = |s: PWSTR, n: u32| if s.is_null() { String::new() } else { String::from_utf16_lossy(std::slice::from_raw_parts(s.0, n as usize)) };
…
```

### [SVC-03] Encodage

Encode un texte pour une adresse.

`crates/shade-win/src/services.rs` ligne 75

```rust
pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
```

### [SVC-04] Échéance

Prochaine requête d’un service ; nouvel essai après 90 secondes en cas d’échec.

`crates/shade-win/src/services.rs` ligne 80

```rust
struct Due {
    at: Option<Instant>,
}
```

### [SVC-05] Boucle des services

N’interroge que les services configurés.

`crates/shade-win/src/services.rs` ligne 94

```rust
pub fn start(snap: Arc<Mutex<Snapshot>>, cfg: Arc<Mutex<Config>>) {
    thread::spawn(move || {
        let mut due = [const { Due { at: None } }; 4];
        let mut seen = Config::default();
        let mut place: Option<Place> = None;
        loop {
            let Ok(c) = cfg.lock().map(|c| c.clone()) else { return };
            if c.meteo != seen.meteo {
                (due[0].at, place) = (None, None);
            }
            if c.rss != seen.rss {
                due[1].at = None;
…
```

### [SVC-06] Service météo

Open-Meteo, toutes les quinze minutes.

`crates/shade-win/src/services.rs` ligne 145

```rust
fn weather(snap: &Mutex<Snapshot>, c: &Config, place: &mut Option<Place>, due: &mut Due) {
    let city = c.meteo.ville.trim();
    if city.is_empty() {
        return put(snap, |s| s.weather = Remote::Unset);
    }
    if !due.ready() {
        return;
    }
    if place.is_none() {
        put(snap, |s| s.weather = Remote::Loading);
        let u = format!("https://geocoding-api.open-meteo.com/v1/search?count=1&language=fr&name={}", encode(city));
        *place = get(&u).ok().and_then(|b| feeds::parse_place(&b).ok());
…
```

### [SVC-07] Service RSS

Lit les flux et alterne leurs titres.

`crates/shade-win/src/services.rs` ligne 171

```rust
fn news(snap: &Mutex<Snapshot>, c: &Config, due: &mut Due) {
    if c.rss.flux.is_empty() {
        return put(snap, |s| s.news = Remote::Unset);
    }
    if !due.ready() {
        return;
    }
    let all: Vec<Vec<Headline>> = c.rss.flux.iter().filter_map(|u| feeds::parse_feed(&get(u).ok()?, 12).ok()).collect();
    let most = all.iter().map(Vec::len).max().unwrap_or(0);
    let mixed: Vec<Headline> = (0..most).flat_map(|i| all.iter().filter_map(move |f| f.get(i).cloned())).collect();
    let mut ok = false;
    put(snap, |s| {
…
```

### [SVC-08] Service bourse

Yahoo Finance, sans compte ni clé.

`crates/shade-win/src/services.rs` ligne 189

```rust
fn quotes(snap: &Mutex<Snapshot>, c: &Config, due: &mut Due) {
    if c.bourse.valeurs.is_empty() {
        return put(snap, |s| s.quotes = Remote::Unset);
    }
    if !due.ready() {
        return;
    }
    let v: Vec<_> = c
        .bourse
        .valeurs
        .iter()
        .filter_map(|s| feeds::parse_quote(&get(&format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range=1d&interval=15m", encode(s))).ok()?).ok())
…
```

### [SVC-09] Service adresse externe

ipify, désactivé par défaut.

`crates/shade-win/src/services.rs` ligne 208

```rust
fn address(snap: &Mutex<Snapshot>, c: &Config, due: &mut Due) {
    if !c.ip_externe {
        return put(snap, |s| s.ip_public = Remote::Unset);
    }
    if !due.ready() {
        return;
    }
    let ip = get("https://api.ipify.org").ok().and_then(|b| String::from_utf8(b).ok()).filter(|t| t.parse::<std::net::IpAddr>().is_ok());
    let mut ok = false;
    put(snap, |s| ok = settle(&mut s.ip_public, ip));
    due.next(ok, 30);
}
```


## PRM

Saisie

### [PRM-01] Fenêtre de saisie

Petite fenêtre de saisie, sur une ou plusieurs lignes.

`crates/shade-win/src/prompt.rs` ligne 18

```rust
pub fn ask(title: &str, help: &str, value: &str, lines: bool) -> Option<String> {
    unsafe {
        let inst = GetModuleHandleW(None).ok()?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            lpszClassName: w!("ShadeSaisie"),
            hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as usize as *mut _),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);
…
```

### [PRM-02] Messages de la saisie

Validation et annulation.

`crates/shade-win/src/prompt.rs` ligne 102

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_COMMAND if w.0 & 0xFFFF == OK => {
            let edit = ANSWER.with_borrow(|a| a.0);
            let mut b = vec![0u16; unsafe { GetWindowTextLengthW(edit) } as usize + 1];
            let n = unsafe { GetWindowTextW(edit, &mut b) } as usize;
            ANSWER.with_borrow_mut(|a| (a.1, a.2) = (Some(String::from_utf16_lossy(&b[..n])), true));
        }
        WM_COMMAND if w.0 & 0xFFFF == CANCEL => ANSWER.with_borrow_mut(|a| a.2 = true),
        WM_CLOSE => ANSWER.with_borrow_mut(|a| a.2 = true),
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
…
```


## MNU

Menu

### [MNU-01] Action

Choix possibles du menu.

`crates/shade-win/src/menu.rs` ligne 12

```rust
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
…
```

### [MNU-02] Construction

Construit les menus et associe chaque ligne à une action.

`crates/shade-win/src/menu.rs` ligne 39

```rust
struct Builder {
    actions: Vec<Action>,
}
```

### [MNU-03] Menu

Menu d’un module ou de l’icône de notification.

`crates/shade-win/src/menu.rs` ligne 84

```rust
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
…
```

### [MNU-04] Paliers

Liste de valeurs d’un réglage.

`crates/shade-win/src/menu.rs` ligne 158

```rust
fn steps(b: &mut Builder, m: HMENU, v: &[f32], now: f32, unit: &str, f: fn(f32) -> Action) {
    for s in v {
        b.item(m, &format!("{s:.0}{unit}"), (now - s).abs() < 0.5, f(*s));
    }
}
```
