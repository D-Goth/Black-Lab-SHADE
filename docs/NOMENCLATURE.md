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
| [`FIL`](#fil) | Style Filament (shade-core) | 4 |
| [`CPS`](#cps) | Style Capsule (shade-core) | 5 |
| [`PEL`](#pel) | Style Pellicule (shade-core) | 4 |
| [`CLP`](#clp) | Historique du presse-papiers (shade-core) | 7 |
| [`ENS`](#ens) | Placement des fenêtres (shade-core) | 3 |
| [`CLA`](#cla) | Clavier des panneaux | 2 |
| [`PRS`](#prs) | Presse-papiers | 11 |
| [`VUF`](#vuf) | Vue des fenêtres | 7 |
| [`GDT`](#gdt) | Tâches (shade-core) | 10 |
| [`HIS`](#his) | Historique des mesures (shade-core) | 8 |
| [`MES`](#mes) | Mesures du PC | 12 |
| [`SRV`](#srv) | Services de Windows | 4 |
| [`CNX`](#cnx) | Connexions réseau | 2 |
| [`DMR`](#dmr) | Programmes de démarrage | 6 |
| [`AGI`](#agi) | Actions sur les tâches | 6 |
| [`HIW`](#hiw) | Enregistrement de l’historique | 6 |
| [`CPC`](#cpc) | Fiche du PC | 1 |
| [`GES`](#ges) | Gestionnaire des tâches | 20 |
| [`GED`](#ged) | Gestionnaire des tâches : dessin | 15 |
| [`DEP`](#dep) | SHADE à chaque démarrage | 14 |
| [`ANU`](#anu) | Journal des opérations à annuler (shade-core) | 5 |
| [`ANN`](#ann) | Annulation sous Windows | 5 |
| [`CSQ`](#csq) | Casques et enceintes Bluetooth | 4 |
| [`CPT`](#cpt) | Zones et retouches de capture (shade-core) | 13 |
| [`CAP`](#cap) | Capture d’écran | 10 |
| [`CAZ`](#caz) | Choix de la zone à capturer | 12 |
| [`CAN`](#can) | Note après une capture | 5 |
| [`CFG`](#cfg) | Réglages (shade-core) | 23 |
| [`PNT`](#pnt) | Dessin et texte (shade-core) | 18 |
| [`GLS`](#gls) | Verre (shade-core) | 10 |
| [`SPC`](#spc) | Analyse du son (shade-core) | 7 |
| [`FLX`](#flx) | Flux et services (shade-core) | 11 |
| [`LAY`](#lay) | Placement (shade-core) | 8 |
| [`MOD`](#mod) | Modules (shade-core) | 44 |
| [`APP`](#app) | Application Windows | 36 |
| [`SYS`](#sys) | Outils Windows | 9 |
| [`SRF`](#srf) | Affichage des fenêtres | 5 |
| [`SCR`](#scr) | Écrans et fond d’écran | 12 |
| [`AUD`](#aud) | Son | 11 |
| [`SEN`](#sen) | Capteurs | 13 |
| [`SVC`](#svc) | Services en ligne | 14 |
| [`PRM`](#prm) | Saisie | 9 |
| [`MNU`](#mnu) | Menu | 2 |
| [`UIX`](#uix) | Interface des fenêtres (shade-core) | 22 |
| [`FIC`](#fic) | Fichiers (shade-core) | 21 |
| [`RES`](#res) | Adresses réseau (shade-core) | 7 |
| [`JET`](#jet) | Fiches de la corbeille (shade-core) | 3 |
| [`COR`](#cor) | Corbeille de SHADE | 7 |
| [`TRF`](#trf) | Transfert de fichiers (shade-core) | 13 |
| [`CPI`](#cpi) | Copie sous Windows et sa fenêtre | 12 |
| [`PAR`](#par) | Machines et partages du réseau | 12 |
| [`EXP`](#exp) | Lecture des dossiers | 21 |
| [`BIB`](#bib) | Archives lues par Windows | 6 |
| [`OPE`](#ope) | Opérations de Windows | 21 |
| [`ONG`](#ong) | Onglets | 13 |
| [`VUE`](#vue) | Dessin de l’explorateur | 30 |
| [`FEN`](#fen) | Fenêtre de l’explorateur | 72 |
| [`DCK`](#dck) | Barre des tâches (shade-core) | 26 |
| [`DAP`](#dap) | Barre : application | 55 |
| [`BAR`](#bar) | Barre de Windows | 8 |
| [`TSK`](#tsk) | Fenêtres ouvertes | 4 |
| [`ETA`](#eta) | État du PC | 3 |
| [`APL`](#apl) | Applications et icônes | 9 |
| [`PAN`](#pan) | Fenêtres de verre | 4 |
| [`LAN`](#lan) | Menu SHADE | 10 |
| [`CLC`](#clc) | Calcul (shade-core) | 15 |
| [`LUN`](#lun) | Lune et soleil (shade-core) | 13 |
| [`CIE`](#cie) | Module Lune et ciel (shade-core) | 4 |
| [`CLW`](#clw) | Calculatrice | 9 |
| [`DOC`](#doc) | Barre : dessin | 13 |
| [`HOT`](#hot) | Application | 14 |
| [`BUS`](#bus) | Échanges internes | 2 |
| [`ASP`](#asp) | Apparence commune | 5 |
| [`MEN`](#men) | Menus en verre | 18 |
| [`IMG`](#img) | Images de Windows | 3 |
| [`MIN`](#min) | Miniatures | 10 |
| [`AFF`](#aff) | Vues de l’explorateur (shade-core) | 7 |
| [`ZNE`](#zne) | Zone de notification (shade-core) | 5 |
| [`ZNT`](#znt) | Zone de notification | 6 |
| [`APV`](#apv) | Aperçus des fenêtres | 3 |
| [`SES`](#ses) | Session sans l’Explorateur | 17 |
| [`PLN`](#pln) | Bureau (shade-core) | 3 |
| [`PLA`](#pla) | Bureau | 17 |
| [`ARC`](#arc) | Archives (shade-core) | 16 |
| [`TRV`](#trv) | Travaux sur les archives | 10 |
| [`TMP`](#tmp) | Cadence | 3 |
| [`OUT`](#out) | Outils du menu contextuel | 6 |
| [`IAA`](#iaa) | Usage des assistants (shade-core) | 13 |
| [`RIA`](#ria) | Relevé de Claude Code | 8 |
| [`TRA`](#tra) | Journal de l’essai sans l’Explorateur | 5 |
| [`CTR`](#ctr) | Panneaux de la barre (shade-core) | 7 |
| [`CEN`](#cen) | Panneaux de la barre | 13 |
| [`MIX`](#mix) | Sorties audio et applications | 5 |
| [`LIE`](#lie) | Réseau et Bluetooth | 6 |
| [`NOT`](#not) | Notifications de Windows | 5 |
| [`SUR`](#sur) | Surveillance de services (shade-core) | 8 |
| [`POL`](#pol) | Polices de Windows | 5 |
| [`FRM`](#frm) | Saisies des modules | 10 |
| [`CCO`](#cco) | Centre de commande | 25 |
| [`CPG`](#cpg) | Compagnon (shade-core) | 6 |
| [`VIS`](#vis) | Visionneuse d’images (shade-core) | 9 |
| [`VIF`](#vif) | Visionneuse d’images | 19 |
| [`LEC`](#lec) | Lecteur (shade-core) | 11 |
| [`SST`](#sst) | Sous-titres (shade-core) | 7 |
| [`LCT`](#lct) | Lecteur vidéo et audio | 31 |
| [`LFI`](#lfi) | Lecteur : pochettes et titres | 2 |
| [`LTO`](#lto) | Lecteur : touches multimédia | 3 |
| [`LDF`](#ldf) | Lecteur : application par défaut | 5 |
| [`LEI`](#lei) | Lecteur : affichage de l’image | 6 |
| [`LMF`](#lmf) | Lecteur : moteur de Windows | 9 |
| [`LVL`](#lvl) | Lecteur : moteur de VLC | 9 |
| [`MAJ`](#maj) | Mises à jour (shade-core) | 4 |
| [`MJW`](#mjw) | Mises à jour sous Windows | 10 |
| [`FND`](#fnd) | Fonds d’écran (shade-core) | 7 |
| [`FDW`](#fdw) | Fonds d’écran | 11 |

## FIL

Style Filament (shade-core)

### [FIL-01] Texte de Filament

Les grands chiffres sont fins, le reste garde une graisse lisible.

`crates/shade-core/src/modules/filament.rs` ligne 7

```rust
pub(super) fn ink(&mut self, x: f32, y: f32, s: f32, t: &str, a: Align, b: bool, c: Color) {
    self.c.font.thin = s >= 26.0;
    self.c.text(x, y, s, t, a, b, c);
    self.c.font.thin = false;
}
```

### [FIL-02] Fil de mesure

Trait fin, partie remplie et perle au bout.

`crates/shade-core/src/modules/filament.rs` ligne 14

```rust
pub(super) fn thread(&mut self, x: f32, y: f32, w: f32, v: f32, bead: bool, col: Color) {
    let v = v.clamp(0.0, 1.0);
    self.c.rrect(x, y - 1.0, w, 2.0, 1.0, self.l.fg.alpha(LINE));
    self.c.rrect(x, y - 2.5, w * v, 5.0, 2.5, col);
    if bead {
        self.c.disc(x + w * v, y, 6.5, col);
    }
}
```

### [FIL-03] Onde sonore

Traits fins centrés, avec la partie déjà lue en couleur.

`crates/shade-core/src/modules/filament.rs` ligne 24

```rust
fn wave(&mut self, x: f32, y: f32, w: f32, h: f32, lv: Levels, played: f32) {
    let n = (w / 6.0) as usize;
    for i in 0..n {
        let t = 4.0 + (h - 4.0) * mirror(lv, i, n) * (0.45 + 0.55 * (i as f32 * 1.9).sin().abs());
        let on = (i as f32) < played * n as f32;
        self.c.rrect(x + i as f32 * 6.0, y - t / 2.0, 3.0, t, 1.5, if on { self.l.accent } else { self.l.fg.alpha(0.65) });
    }
}
```

### [FIL-04] Style Filament

Modules dessinés au trait, sans fond au départ.

`crates/shade-core/src/modules/filament.rs` ligne 40

```rust
pub(super) fn filament(&mut self, k: Kind) {
    use Align::{Center, Left, Right};
    if k == Kind::Buddy {
        return self.tile(k);
    }
    let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
    let soft = fg.alpha(0.8);
    let w = size(k, Style::Filament, count(k, d)).0 - 2.0 * PAD;
    let keep = self.c.t;
    self.c.t = keep.pre_translate(PAD, PAD);
    match k {
        Kind::Moon => self.sky(Style::Filament, 0),
…
```


## CPS

Style Capsule (shade-core)

### [CPS-01] Emplacement des capsules

Nombre, position et largeur des capsules d’un module.

`crates/shade-core/src/modules/capsule.rs` ligne 8

```rust
pub fn pills(k: Kind, drives: usize) -> Vec<(f32, f32, f32)> {
    match k {
        Kind::System => (0..3).map(|i| (i as f32 * TIGHT, 0.0, TIGHT - 10.0)).collect(),
        Kind::Disk => (0..drives.clamp(1, 6)).map(|i| (0.0, i as f32 * STEP, 270.0)).collect(),
        Kind::Stocks => (0..drives.clamp(1, 20)).map(|i| ((i / 10) as f32 * 280.0, (i % 10) as f32 * STEP, 270.0)).collect(),
        Kind::Usage | Kind::Moon => (0..2).map(|i| (0.0, i as f32 * STEP, 270.0)).collect(),
        Kind::Clock => vec![(0.0, 0.0, 246.0)],
        Kind::Weather => vec![(0.0, 0.0, 210.0)],
        _ => vec![(0.0, 0.0, 270.0)],
    }
}
```

### [CPS-02] Bouton d’une capsule

Icône ronde, avec un anneau quand il y a une mesure.

`crates/shade-core/src/modules/capsule.rs` ligne 22

```rust
pub(super) fn knob(&mut self, x: f32, y: f32, d: &str, v: Option<f32>, col: Color) {
    let fg = self.l.fg;
    match v {
        Some(v) => self.ring(x + 30.0, y + 30.0, 21.0, v, 4.0, col),
        None => self.c.disc(x + 30.0, y + 30.0, 21.0, fg.alpha(0.12)),
    }
    self.c.icon(d, x + 30.0, y + 30.0, 19.0, fg, false);
}
```

### [CPS-03] Capsule remplie

Remplissage qui suit l’arrondi du bord.

`crates/shade-core/src/modules/capsule.rs` ligne 38

```rust
fn brim(&mut self, x: f32, y: f32, w: f32, h: f32, v: f32, col: Color) {
    let (r, end) = (h / 2.0, w * v.clamp(0.0, 1.0));
    let half = |t: f32| {
        let e = (r - t).max(t - (w - r)).max(0.0);
        (r * r - e * e).max(0.0).sqrt()
    };
    let mut at: Vec<f32> = (0..=12).map(|i| r * (1.0 - (i as f32 * std::f32::consts::FRAC_PI_2 / 12.0).cos())).collect();
    at.extend(at.clone().iter().rev().map(|t| w - t));
    at.retain(|t| *t < end);
    at.push(end);
    let mut b = PathBuilder::new();
    b.move_to(x, y + r);
…
```

### [CPS-04] Barres sonores d’une capsule

Barres sonores d’une capsule.

`crates/shade-core/src/modules/capsule.rs` ligne 59

```rust
fn beats(&mut self, x: f32, n: usize, lv: Levels) {
    for i in 0..n {
        let h = 4.0 + 28.0 * mirror(lv, i, n);
        self.c.rrect(x + i as f32 * 7.0, 30.0 - h / 2.0, 4.0, h, 2.0, self.l.accent);
    }
}
```

### [CPS-05] Style Capsule

Modules en pastilles d’une ligne.

`crates/shade-core/src/modules/capsule.rs` ligne 73

```rust
pub(super) fn capsule(&mut self, k: Kind) {
    use Align::{Left, Right};
    let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
    let soft = fg.alpha(0.75);
    let spots = pills(k, count(k, d));
    let w = spots[0].2;
    match k {
        Kind::Moon => self.sky(Style::Capsule, 0),
        Kind::Clock => {
            let n = &d.now;
            self.ring(30.0, 30.0, 21.0, n.second as f32 / 60.0, 4.0, ac);
            self.mid(30.0, 35.0, 14.0, &format!("{:02}", n.second), true, fg);
…
```


## PEL

Style Pellicule (shade-core)

### [PEL-01] Fond de pellicule

Film continu d’un module à l’autre, avec des perforations percées dans le verre.

`crates/shade-core/src/modules/pellicule.rs` ligne 12

```rust
pub fn film(pix: &mut Pixmap, back: Option<&Backdrop>, origin: (f32, f32), w: f32, g: &Glass, scale: f32) {
    let g = Glass { arrondi: 0.0, durete: (g.durete + 14.0).min(100.0), ..g.clone() };
    render(pix, back, origin, &[Shape::Tile { x: -4.0, y: 0.0, w: w * scale + 8.0, h: (FILM - 4.0) * scale }], &g, scale);
    let mut hole = Paint { blend_mode: BlendMode::Source, ..Default::default() };
    hole.set_color_rgba8(0, 0, 0, 1);
    for i in 0..(w / PITCH) as usize {
        for y in [10.0, FILM - 30.0] {
            if let Some(p) = rounded(i as f32 * PITCH + 6.5, y, 17.0, 15.0, 4.0) {
                pix.fill_path(&p, &hole, FillRule::Winding, Transform::from_scale(scale, scale), None);
            }
        }
    }
…
```

### [PEL-02] Jauge en blocs

Jauge en blocs.

`crates/shade-core/src/modules/pellicule.rs` ligne 28

```rust
fn blocks(&mut self, x: f32, y: f32, w: f32, v: f32, col: Color) {
    let n = (w / 10.0) as usize;
    for i in 0..n {
        let on = (i as f32 + 0.5) < v.clamp(0.0, 1.0) * n as f32;
        self.c.rect(x + i as f32 * 10.0, y, 7.0, 8.0, if on { col } else { self.l.fg.alpha(0.14) });
    }
}
```

### [PEL-03] Colonnes sonores

Colonnes sonores.

`crates/shade-core/src/modules/pellicule.rs` ligne 37

```rust
fn towers(&mut self, x: f32, base: f32, n: usize, lv: Levels) {
    for i in 0..n {
        for q in 0..(blend(lv, i, n) * 11.0) as i32 {
            let col = self.l.accent.alpha((0.35 + q as f32 * 0.07).min(1.0));
            self.c.rect(x + i as f32 * 11.0, base - q as f32 * 8.0, 8.0, 5.0, col);
        }
    }
}
```

### [PEL-04] Style Pellicule

Modules en vues numérotées d’un film photo.

`crates/shade-core/src/modules/pellicule.rs` ligne 47

```rust
pub(super) fn pellicule(&mut self, k: Kind) {
    use Align::{Left, Right};
    let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
    let soft = fg.alpha(0.8);
    let (w, _) = size(k, Style::Pellicule, count(k, d));
    let (m, l, r) = (w / 2.0, 18.0, w - 18.0);
    let at = Kind::ALL.iter().position(|o| *o == k).unwrap_or(0) + 1;
    self.c.rrect(4.0, TOP, w - 8.0, FRAME, 6.0, fg.alpha(0.06));
    self.c.text(10.0, 42.0, 12.0, &format!("{at}A"), Left, true, ac);
    self.c.text(w - 10.0, 42.0, 12.0, &k.label().to_uppercase(), Right, true, ac);
    self.mid(m, 244.0, 10.0, if at % 2 == 1 { "BLACK-LAB 400" } else { "SHADE" }, true, ac.alpha(0.75));
    match k {
…
```


## CLP

Historique du presse-papiers (shade-core)

### [CLP-01] Copie gardée

Texte, image ou fichiers, dans les formats d’origine.

`crates/shade-core/src/clips.rs` ligne 16

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub id: u64,
    pub what: What,
    pub text: String,
    pub data: Vec<(u32, Vec<u8>)>,
    pub at: u64,
    pub pinned: bool,
}
```

### [CLP-02] Description courte

Nombre de caractères ou de fichiers, taille d’une image.

`crates/shade-core/src/clips.rs` ligne 36

```rust
pub fn label(&self) -> String {
    match self.what {
        What::Text => count(self.text.chars().count(), "caractère", "caractères"),
        What::Image(w, h) => format!("Image  ·  {w} × {h}"),
        What::Files(n) => count(n, "fichier", "fichiers"),
    }
}
```

### [CLP-03] Historique

En mémoire seulement, jamais sur le disque.

`crates/shade-core/src/clips.rs` ligne 46

```rust
#[derive(Debug, Default)]
pub struct Clips {
    list: Vec<Clip>,
    next: u64,
}
```

### [CLP-04] Ajout

Une copie déjà présente remonte en tête. 50 copies et 96 Mo au plus, sans compter les épinglées pour le nombre.

`crates/shade-core/src/clips.rs` ligne 62

```rust
pub fn add(&mut self, what: What, text: &str, data: Vec<(u32, Vec<u8>)>, at: u64) -> bool {
    let text: String = text.chars().take(SEEN).collect();
    let mut c = Clip { id: self.next, what, text, data, at, pinned: false };
    if c.weight() == 0 || c.weight() > LARGE || what == What::Text && c.text.trim().is_empty() {
        return false;
    }
    self.next += 1;
    if let Some(i) = self.list.iter().position(|o| o.same(&c)) {
        let old = self.list.remove(i);
        (c.id, c.pinned) = (old.id, old.pinned);
    }
    self.list.insert(0, c);
…
```

### [CLP-05] Recherche

Les épinglées d’abord, puis les plus récentes.

`crates/shade-core/src/clips.rs` ligne 99

```rust
pub fn find(&self, q: &str) -> Vec<u64> {
    let q = q.trim().to_lowercase();
    let hit = |c: &&Clip| q.is_empty() || c.text.to_lowercase().contains(&q) || c.label().to_lowercase().contains(&q);
    let part = |on: bool| self.list.iter().filter(move |c| c.pinned == on).filter(hit).map(|c| c.id);
    part(true).chain(part(false)).collect()
}
```

### [CLP-06] Lecture d’une image

Refuse toute image incomplète ou de taille anormale.

`crates/shade-core/src/clips.rs` ligne 108

```rust
pub fn picture(b: &[u8]) -> Option<Shot> {
    let word = |i: usize| b.get(i..i + 4).and_then(|x| x.try_into().ok()).map(i32::from_le_bytes);
    let half = |i: usize| b.get(i..i + 2).and_then(|x| x.try_into().ok()).map(u16::from_le_bytes);
    let (head, w, h) = (word(0)? as usize, word(4)?, word(8)?);
    let (bits, packing) = (half(14)?, word(16)?);
    let tall = h.checked_abs()?;
    if !(40..=200).contains(&head) || !(1..=20_000).contains(&w) || !(1..=20_000).contains(&tall) || !matches!((bits, packing), (24, 0) | (32, 0 | 3)) {
        return None;
    }
    let start = head + if packing == 3 && head == 40 { 12 } else { 0 };
    let step = bits as usize / 8;
    let line = (w as usize * step).div_ceil(4) * 4;
…
```

### [CLP-07] Ancienneté

Temps écoulé en mots.

`crates/shade-core/src/clips.rs` ligne 130

```rust
pub fn ago(secs: u64) -> String {
    match secs {
        0..60 => "À l’instant".into(),
        60..3600 => format!("Il y a {} min", secs / 60),
        3600..86_400 => format!("Il y a {} h", secs / 3600),
        _ => format!("Il y a {} j", secs / 86_400),
    }
}
```


## ENS

Placement des fenêtres (shade-core)

### [ENS-01] Rangées

Répartit les fenêtres en rangées de largeur proche.

`crates/shade-core/src/overview.rs` ligne 3

```rust
fn rows(v: &[(f32, f32)], n: usize) -> Vec<std::ops::Range<usize>> {
    let wide: Vec<f32> = v.iter().map(|(w, h)| w / h.max(1.0)).collect();
    let goal = wide.iter().sum::<f32>() / n as f32;
    let (mut out, mut from, mut sum) = (Vec::new(), 0, 0.0);
    for (i, w) in wide.iter().enumerate() {
        let left = n - out.len();
        if i > from && left > 1 && (sum + w / 2.0 > goal || v.len() - i < left) {
            out.push(from..i);
            (from, sum) = (i, 0.0);
        }
        sum += w;
    }
…
```

### [ENS-02] Placement

Garde la répartition qui montre les plus grandes images. Une petite fenêtre n’est jamais agrandie.

`crates/shade-core/src/overview.rs` ligne 20

```rust
pub fn layout(v: &[(f32, f32)], room: Box2, gap: f32, head: f32) -> Vec<Box2> {
    if v.is_empty() {
        return Vec::new();
    }
    let v: Vec<(f32, f32)> = v.iter().map(|(w, h)| (w.max(1.0), h.max(1.0))).map(|(w, h)| (w.clamp(h * 0.45, h * 3.2), h)).collect();
    let mut best: (f32, Vec<Box2>) = (0.0, Vec::new());
    for n in 1..=v.len().min(8) {
        let all = rows(&v, n);
        let lines = all.len() as f32;
        let most = (room.h - gap * (lines - 1.0)) / lines - head;
        if most <= 1.0 {
            continue;
…
```

### [ENS-03] Flèches

Trouve la fenêtre la plus proche dans la direction demandée.

`crates/shade-core/src/overview.rs` ligne 70

```rust
pub fn toward(v: &[Box2], from: usize, way: Way) -> usize {
    let mid = |b: &Box2| (b.x + b.w / 2.0, b.y + b.h / 2.0);
    let Some(a) = v.get(from).map(mid) else { return 0 };
    let far = |b: &Box2| {
        let c = mid(b);
        let (dx, dy) = (c.0 - a.0, c.1 - a.1);
        let (ahead, side) = match way {
            Way::Left => (-dx, dy),
            Way::Right => (dx, dy),
            Way::Up => (-dy, dx),
            Way::Down => (dy, dx),
        };
…
```


## CLA

Clavier des panneaux

### [CLA-01] Prise du clavier

Pour un panneau ouvert par un raccourci. Windows peut refuser au premier essai.

`crates/shade-win/src/focus.rs` ligne 8

```rust
pub struct Focus {
    hwnd: HWND,
    tries: u32,
    held: bool,
}
```

### [CLA-02] Fermeture

Au clic à côté ou au changement de fenêtre.

`crates/shade-win/src/focus.rs` ligne 28

```rust
pub fn lost(&mut self, family: &[HWND]) -> bool {
    let ours = |h: HWND| h == self.hwnd || family.contains(&h) || matches!(taskbar::class(h).as_str(), "ShadeMenu" | "ShadeSaisie");
    let front = unsafe { GetForegroundWindow() };
    let mut p = POINT::default();
    let under = unsafe {
        let _ = GetCursorPos(&mut p);
        GetAncestor(WindowFromPoint(p), GA_ROOT)
    };
    if (tapped(VK_LBUTTON) | tapped(VK_RBUTTON)) && !ours(under) || self.held && !front.is_invalid() && !ours(front) {
        return true;
    }
    if ours(front) {
…
```


## PRS

Presse-papiers

### [PRS-01] Veille

Windows prévient SHADE à chaque copie. Active seulement si l’historique l’est.

`crates/shade-win/src/presse.rs` ligne 54

```rust
pub fn start() {
    if !look::config().presse_papiers || ON.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| unsafe {
        let Ok(inst) = GetModuleHandleW(None) else { return };
        let class = WNDCLASSW { lpfnWndProc: Some(hear), hInstance: inst.into(), lpszClassName: WATCH, ..Default::default() };
        RegisterClassW(&class);
        let Ok(h) = CreateWindowExW(WINDOW_EX_STYLE(0), WATCH, w!(""), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(inst.into()), None) else {
            ON.store(false, Ordering::SeqCst);
            return;
        };
…
```

### [PRS-02] Arrêt

Efface tout l’historique.

`crates/shade-win/src/presse.rs` ligne 79

```rust
pub fn stop() {
    bus::post(WATCHER.load(Ordering::SeqCst), WM_CLOSE, 0, 0);
    if let Ok(mut s) = STORE.lock() {
        s.clear(true);
    }
}
```

### [PRS-03] Copies privées

Ignore ce que l’application d’origine demande de ne pas garder, comme les mots de passe.

`crates/shade-win/src/presse.rs` ligne 128

```rust
fn secret() -> bool {
    if has(format(w!("ExcludeClipboardContentFromMonitorProcessing"))) || has(format(w!("Clipboard Viewer Ignore"))) {
        return true;
    }
    let f = format(w!("CanIncludeInClipboardHistory"));
    has(f) && bytes(f, 64).is_some_and(|b| b.iter().take(4).all(|x| *x == 0))
}
```

### [PRS-04] Lecture d’une copie

Attend que l’application ait fini de copier.

`crates/shade-win/src/presse.rs` ligne 139

```rust
fn grab() -> Option<Found> {
    if secret() {
        return None;
    }
    let (text, files, image) = (CF_UNICODETEXT.0 as u32, CF_HDROP.0 as u32, CF_DIB.0 as u32);
    if has(files) {
        let b = bytes(files, LARGE)?;
        let d = HDROP(unsafe { GetClipboardData(files) }.ok()?.0);
        let n = unsafe { DragQueryFileW(d, u32::MAX, None) };
        let name = |i: u32| {
            let mut b = [0u16; 1024];
            let k = unsafe { DragQueryFileW(d, i, Some(&mut b)) } as usize;
…
```

### [PRS-05] Remise en place

Rend la copie dans ses formats d’origine.

`crates/shade-win/src/presse.rs` ligne 192

```rust
fn put(h: HWND, c: &Clip) -> bool {
    opened(h, || unsafe {
        let _ = EmptyClipboard();
        c.data.iter().fold(false, |ok, (f, b)| clip::global(b).and_then(|g| SetClipboardData(*f, Some(HANDLE(g.0)))).is_ok() || ok)
    })
    .unwrap_or(false)
}
```

### [PRS-06] Ouverture

Une seconde demande ferme le panneau.

`crates/shade-win/src/presse.rs` ligne 240

```rust
pub fn open() {
    let h = WINDOW.load(Ordering::SeqCst);
    if h != 0 {
        bus::post(h, WM_CLOSE, 0, 0);
        return;
    }
    let last = unsafe { GetForegroundWindow() }.0 as isize;
    std::thread::spawn(move || {
        if WINDOW.compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            return;
        }
        run(HWND(last as *mut _));
…
```

### [PRS-07] Messages du panneau

Souris, clavier et nouvelles copies.

`crates/shade-win/src/presse.rs` ligne 295

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    match m {
        WM_TIMER => {
            if with(|s| s.focus.as_mut().is_some_and(|f| f.lost(&[]))) == Some(true) {
                let _ = unsafe { DestroyWindow(h) };
            }
        }
        FRESH => {
            with(Sheet::search);
        }
        WM_MOUSEMOVE => {
…
```

### [PRS-08] Collage

Rend la main à l’application, puis envoie Ctrl+V. Abandonne si elle n’est pas revenue devant.

`crates/shade-win/src/presse.rs` ligne 394

```rust
fn paste(last: HWND) {
    unsafe {
        if !IsWindow(Some(last)).as_bool() {
            return;
        }
        let _ = SetForegroundWindow(last);
        let end = Instant::now() + Duration::from_millis(600);
        let held = || [VK_LWIN, VK_RWIN, VK_CONTROL, VK_SHIFT, VK_MENU, VK_RETURN].iter().any(|k| GetAsyncKeyState(k.0 as i32) < 0);
        while Instant::now() < end && (GetForegroundWindow() != last || held()) {
            std::thread::sleep(Duration::from_millis(15));
        }
        if GetForegroundWindow() != last || held() {
…
```

### [PRS-09] Place du panneau

Sous le curseur de texte quand il est connu, sinon au centre.

`crates/shade-win/src/presse.rs` ligne 415

```rust
fn spot(last: HWND, all: &[Monitor], w: i32, h: i32) -> Option<([i32; 4], Monitor)> {
    let mut i = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    let mut p = POINT::default();
    let near = unsafe {
        let r = GetGUIThreadInfo(GetWindowThreadProcessId(last, None), &mut i).is_ok() && !i.hwndCaret.is_invalid() && i.rcCaret.bottom > i.rcCaret.top;
        p = if r { POINT { x: i.rcCaret.left, y: i.rcCaret.bottom + 8 } } else { p };
        r && ClientToScreen(i.hwndCaret, &mut p).as_bool()
    };
    if !near {
        let _ = unsafe { GetCursorPos(&mut p) };
    }
    let m = all.iter().find(|m| m.contains(p.x, p.y)).or(all.first())?.clone();
…
```

### [PRS-10] Touches

Flèches, Suppr et Ctrl+P pour épingler.

`crates/shade-win/src/presse.rs` ligne 505

```rust
fn key(&mut self, k: VIRTUAL_KEY) {
    let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
    let id = self.ids.get(self.at).copied();
    match k {
        VK_UP => self.at = self.at.saturating_sub(1),
        VK_DOWN => self.at = (self.at + 1).min(self.ids.len().saturating_sub(1)),
        VK_HOME => self.at = 0,
        VK_END => self.at = self.ids.len().saturating_sub(1),
        VK_BACK => {
            self.query.erase(true, ctrl);
            self.search();
        }
…
```

### [PRS-11] Dessin du panneau

Seules les copies visibles sont dessinées.

`crates/shade-win/src/presse.rs` ligne 553

```rust
fn draw(&mut self) {
    let (k, at, on) = (self.k, self.panel.at, look::config().presse_papiers);
    let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: 1 };
    self.panel.begin(at, (self.glass.arrondi * k).min(24.0 * k), &skin);
    let (ink, accent, view) = (self.ink, self.accent, self.view());
    let shade = Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 1.0 };
    let rows = self.rows();
    self.full = rows.last().map_or(0.0, |r| r.0.y + r.0.h);
    self.scroll = self.scroll.clamp(0.0, (self.full - view.h).max(0.0));
    let (f, b, w) = (&mut self.panel.frame, &mut self.brush, at[2] as f32);
    self.hits.clear();
    f.fill(Box2::new(0.0, 0.0, w, at[3] as f32), shade.alpha(0.25));
…
```


## VUF

Vue des fenêtres

### [VUF-01] Un panneau par écran

Chaque fenêtre reste sur son écran.

`crates/shade-win/src/vue.rs` ligne 34

```rust
struct Pane {
    panel: Panel,
    monitor: Monitor,
    back: Option<Arc<Backdrop>>,
    ink: Color,
    cards: Vec<(Box2, usize)>,
    live: Vec<isize>,
}
```

### [VUF-02] Ouverture

Une seconde demande referme la vue.

`crates/shade-win/src/vue.rs` ligne 82

```rust
pub fn open() {
    match WINDOW.compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => {
            std::thread::spawn(|| {
                run();
                WINDOW.store(0, Ordering::SeqCst);
            });
        }
        Err(h) => {
            bus::post(h, WM_CLOSE, 0, 0);
        }
    }
…
```

### [VUF-03] Messages de la vue

Clic, clic du milieu pour fermer, clavier.

`crates/shade-win/src/vue.rs` ligne 147

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let id = h.0 as isize;
    match m {
        WM_TIMER => {
            let gone = with(|v| {
                let mine: Vec<HWND> = v.panes.iter().map(|p| p.panel.hwnd).collect();
                v.turn += 1;
                if v.turn.is_multiple_of(5) && v.reload(false) {
                    v.arrange();
                    v.draw();
                }
…
```

### [VUF-04] Fenêtres suivies

L’ordre reste stable quand une fenêtre s’ouvre ou se ferme.

`crates/shade-win/src/vue.rs` ligne 245

```rust
fn reload(&mut self, force: bool) -> bool {
    let q = self.query.text().trim().to_lowercase();
    let mut v = self.tasks.list();
    v.retain(|t| q.is_empty() || t.title.to_lowercase().contains(&q) || t.exe.rsplit('\\').next().is_some_and(|e| e.to_lowercase().contains(&q)));
    if !force {
        let was: Vec<isize> = self.all.iter().map(|t| t.hwnd).collect();
        v.sort_by_key(|t| was.iter().position(|h| *h == t.hwnd).unwrap_or(usize::MAX));
    }
    let same = v.len() == self.all.len() && v.iter().zip(&self.all).all(|(a, b)| a.hwnd == b.hwnd && a.title == b.title);
    if same && !force {
        return false;
    }
…
```

### [VUF-05] Images en direct

Dessinées par Windows, sans copie d’écran.

`crates/shade-win/src/vue.rs` ligne 271

```rust
fn arrange(&mut self) {
    let place = |t: &Task| {
        let h = HWND(t.hwnd as *mut _);
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let mut r = RECT::default();
        unsafe {
            if IsIconic(h).as_bool() && GetWindowPlacement(h, &mut p).is_ok() {
                r = p.rcNormalPosition;
            } else {
                let _ = GetWindowRect(h, &mut r);
            }
        }
…
```

### [VUF-06] Touches

Flèches, Tab, Suppr et recherche.

`crates/shade-win/src/vue.rs` ligne 350

```rust
fn key(&mut self, k: VIRTUAL_KEY) {
    let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
    let n = self.all.len();
    if k == VK_BACK {
        let mut q = self.query.clone();
        q.erase(true, false);
        return self.filter(q);
    }
    if n == 0 {
        return;
    }
    let way = match k {
…
```

### [VUF-07] Dessin de la vue

Fond flouté, titre et icône. Les fenêtres réduites sont montrées par leur icône.

`crates/shade-win/src/vue.rs` ligne 384

```rust
fn draw(&mut self) {
    let (accent, b) = (self.accent, &mut self.brush);
    let glass = Glass { actif: true, durete: 45.0, ..self.glass.clone() };
    for p in &mut self.panes {
        let k = p.monitor.dpi;
        let (w, h) = p.monitor.size();
        let ink = p.ink;
        let skin = Skin { back: p.back.as_deref(), monitor: &p.monitor, glass: &glass, k, turn: 1 };
        p.panel.begin([p.monitor.rect.left, p.monitor.rect.top, w, h], 0.0, &skin);
        let f = &mut p.panel.frame;
        let t = self.query.text();
        let t = if t.is_empty() { "Écrivez pour chercher une fenêtre".to_string() } else { t };
…
```


## GDT

Tâches (shade-core)

### [GDT-01] Processus mesuré

Ce qui est connu d’un processus à un instant donné.

`crates/shade-core/src/tasks.rs` ligne 9

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Proc {
    pub pid: u32,
    pub start: i64,
    pub file: String,
    pub path: String,
    pub title: String,
    pub maker: String,
    pub version: String,
    pub note: String,
    pub threads: u32,
    pub handles: u32,
…
```

### [GDT-02] Programme

Tous les processus d’un même fichier, avec leurs totaux.

`crates/shade-core/src/tasks.rs` ligne 90

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub key: String,
    pub name: String,
    pub file: String,
    pub path: String,
    pub kind: Kind,
    pub items: Vec<usize>,
    pub v: [f64; 5],
}
```

### [GDT-03] Regroupement

Filtre, regroupe et trie : applications, arrière-plan, puis Windows.

`crates/shade-core/src/tasks.rs` ligne 121

```rust
pub fn groups(all: &[Proc], by: Col, down: bool, query: &str) -> Vec<Group> {
    let q = query.trim().to_lowercase();
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut v: Vec<Group> = Vec::new();
    for (i, p) in all.iter().enumerate() {
        let key = key_of(p);
        let hit = q.is_empty() || p.pid.to_string() == q || [&p.file, &p.title, &p.path, &p.note].into_iter().any(|t| t.to_lowercase().contains(&q));
        if !hit {
            continue;
        }
        let n = *at.entry(key.clone()).or_insert_with(|| {
            v.push(Group { key, name: p.name().to_string(), file: p.file.clone(), path: p.path.clone(), kind: Kind::System, items: Vec::new(), v: [0.0; 5] });
…
```

### [GDT-04] Valeurs lisibles

Pourcentages, tailles et débits. Un tiret remplace une valeur négligeable.

`crates/shade-core/src/tasks.rs` ligne 173

```rust
pub fn percent(v: f64) -> String {
    match v {
        v if v < 0.05 => "–".into(),
        v if v >= 99.95 => format!("{v:.0} %"),
        v => comma(format!("{v:.1} %")),
    }
}
```

### [GDT-05] Intensité

Part de couleur derrière une valeur, de 0 à 1.

`crates/shade-core/src/tasks.rs` ligne 205

```rust
pub fn heat(c: Col, v: f64) -> f32 {
    (match c {
        Col::Nom => 0.0,
        Col::Cpu | Col::Gpu => (v / 40.0).sqrt(),
        Col::Memoire => (v / 4.3e9).sqrt(),
        Col::Lecture | Col::Ecriture => (v / 2.0e8).sqrt(),
    } as f32)
        .clamp(0.0, 1.0)
}
```

### [GDT-06] Programme d’une commande

Isole le fichier lancé par une ligne de commande.

`crates/shade-core/src/tasks.rs` ligne 226

```rust
pub fn program(line: &str) -> String {
    let t = line.trim();
    if let Some(r) = t.strip_prefix('"') {
        return r.split('"').next().unwrap_or_default().to_string();
    }
    let low = t.to_lowercase();
    match low.find(".exe") {
        Some(i) if t.is_char_boundary(i + 4) => t[..i + 4].to_string(),
        _ => t.split_whitespace().next().unwrap_or_default().to_string(),
    }
}
```

### [GDT-07] Réglages du gestionnaire

Fichier `taches.json`. L’historique est coupé au départ.

`crates/shade-core/src/tasks.rs` ligne 239

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TasksConfig {
    pub fenetre: Option<[i32; 4]>,
    pub agrandie: bool,
    pub epingle: bool,
    pub tri: Col,
    pub decroissant: bool,
    pub historique: bool,
    pub jours: u32,
}
```

### [GDT-08] Ordre

Action qui peut demander les droits d’administrateur.

`crates/shade-core/src/tasks.rs` ligne 271

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    End(Vec<(u32, i64)>),
    Service(Verb, String),
    Startup(bool, String, String),
    Task(bool, String),
}
```

### [GDT-09] Ordre transmis

Écrit et relit un ordre. Toute forme inattendue est refusée.

`crates/shade-core/src/tasks.rs` ligne 302

```rust
pub fn args(&self) -> String {
    let on = |b: &bool| if *b { "oui" } else { "non" };
    match self {
        Order::End(v) => format!("fin {}", v.iter().map(|(p, s)| format!("{p}:{s}")).collect::<Vec<_>>().join(",")),
        Order::Service(v, n) => format!("service {} {}", ["lancer", "arreter", "relancer"][*v as usize], hexed(n)),
        Order::Startup(b, place, n) => format!("demarrage {} {place} {}", on(b), hexed(n)),
        Order::Task(b, n) => format!("tache {} {}", on(b), hexed(n)),
    }
}
```

### [GDT-10] Parties de la carte graphique

Nom lisible de chaque partie : 3D, décodage vidéo, copie, calcul.

`crates/shade-core/src/tasks.rs` ligne 75

```rust
pub fn engine(n: &str) -> String {
    let k: String = n.chars().filter(|c| c.is_alphabetic()).collect::<String>().to_lowercase();
    match k.as_str() {
        "d" => "3D".into(),
        "videodecode" => "Décodage vidéo".into(),
        "videoencode" => "Encodage vidéo".into(),
        "videocodec" => "Codec vidéo".into(),
        "videoprocessing" => "Traitement vidéo".into(),
        "copy" => "Copie".into(),
        k if k.contains("compute") => "Calcul".into(),
        _ => n.trim().into(),
    }
…
```


## HIS

Historique des mesures (shade-core)

### [HIS-01] Mesure enregistrée

Une ligne de l’historique, toutes les 5 secondes.

`crates/shade-core/src/history.rs` ligne 8

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    pub at: u32,
    pub cpu: f32,
    pub mem: f32,
    pub disk: f32,
    pub gpu: f32,
    pub read: u32,
    pub write: u32,
    pub rx: u32,
    pub tx: u32,
}
```

### [HIS-02] Noms numérotés

Chaque nom de programme n’est écrit qu’une fois par jour.

`crates/shade-core/src/history.rs` ligne 45

```rust
#[derive(Default)]
pub struct Names {
    ids: HashMap<String, u16>,
}
```

### [HIS-03] Programmes gourmands

Écrit les programmes qui occupent le plus le processeur et la mémoire.

`crates/shade-core/src/history.rs` ligne 79

```rust
pub fn tops(&mut self, at: u32, v: &[Busy]) -> Vec<u8> {
    let mut b = Vec::new();
    let mut rows = Vec::new();
    for x in v.iter().take(255) {
        let mut n = x.name.as_str();
        while n.len() > 120 {
            n = &n[..(0..120).rev().find(|i| n.is_char_boundary(*i)).unwrap_or(0)];
        }
        let next = self.ids.len() as u16;
        if !self.ids.contains_key(n) {
            if next == u16::MAX {
                continue;
…
```

### [HIS-04] Relecture

S’arrête à la première donnée illisible et garde ce qui précède.

`crates/shade-core/src/history.rs` ligne 133

```rust
pub fn read(b: &[u8]) -> Day {
    let mut d = Day::default();
    let Some(rest) = b.strip_prefix(HEAD) else { return d };
    let mut names: HashMap<u16, String> = HashMap::new();
    let mut c = Cursor(rest);
    while one(&mut c, &mut d, &mut names).is_some() {}
    d
}
```

### [HIS-05] Un fichier par jour

Fichiers `.historique` : dossier, liste et ajout.

`crates/shade-core/src/history.rs` ligne 183

```rust
pub fn file(dir: &Path, day: u32) -> PathBuf {
    dir.join(format!("{day:06}.historique"))
}
```

### [HIS-06] Conservation

Supprime les jours trop anciens, puis les plus vieux si la place dépasse la limite.

`crates/shade-core/src/history.rs` ligne 211

```rust
pub fn prune(dir: &Path, today: u32, keep: u32, most: u64) {
    let v = days(dir);
    let mut total: u64 = v.iter().map(|d| d.2).sum();
    for (n, p, len) in v {
        if n + keep <= today || (total > most && n < today) {
            let _ = std::fs::remove_file(p);
            total -= len;
        }
    }
}
```

### [HIS-07] Fin manquante

Repère un enregistrement interrompu sans fermeture normale.

`crates/shade-core/src/history.rs` ligne 240

```rust
pub fn unfinished(d: &Day) -> Option<u32> {
    let last = d.points.last().map(|p| p.at).max(d.facts.last().map(|f| f.0))?;
    (!matches!(d.facts.last(), Some((t, Fact::Stop)) if *t >= last)).then_some(last)
}
```

### [HIS-08] Courbe

Moyenne et pointe par colonne. Les trous restent vides.

`crates/shade-core/src/history.rs` ligne 267

```rust
pub fn plot(v: &[Point], m: Metric, from: u32, to: u32, n: usize) -> Vec<Option<(f32, f32)>> {
    let mut sum = vec![(0.0f32, 0.0f32, 0u32); n.max(1)];
    let wide = (to.saturating_sub(from)).max(1) as f64;
    for p in v.iter().filter(|p| p.at >= from && p.at <= to) {
        let i = (((p.at - from) as f64 / wide * n as f64) as usize).min(sum.len() - 1);
        let x = p.value(m);
        sum[i] = (sum[i].0 + x, sum[i].1.max(x), sum[i].2 + 1);
    }
    let mut out: Vec<Option<(f32, f32)>> = sum.into_iter().map(|(s, top, k)| (k > 0).then_some((s / k as f32, top))).collect();
    let reach = (PACE as f64 * 2.5 / wide * n as f64).ceil() as usize;
    let mut last: Option<usize> = None;
    for i in 0..out.len() {
…
```


## MES

Mesures du PC

### [MES-01] État du PC

Toutes les mesures d’un même instant.

`crates/shade-win/src/taches/mesure.rs` ligne 95

```rust
#[derive(Debug, Clone, Default)]
pub struct State {
    pub procs: Vec<Proc>,
    pub cpu: f32,
    pub cores: Vec<f32>,
    pub base: u32,
    pub mhz: f32,
    pub cpu_name: String,
    pub mem: Mem,
    pub disks: Vec<Disk>,
    pub nets: Vec<Net>,
    pub cards: Vec<Card>,
…
```

### [MES-02] Question à Windows

Agrandit la réserve jusqu’à recevoir toute la réponse.

`crates/shade-win/src/taches/mesure.rs` ligne 170

```rust
fn ask(class: i32, buf: &mut Vec<u64>) -> Option<usize> {
    for _ in 0..8 {
        let mut n = 0u32;
        let r = unsafe { NtQuerySystemInformation(SYSTEM_INFORMATION_CLASS(class), buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut n) };
        if r.is_ok() {
            return Some(n as usize);
        }
        if r.0 as u32 != 0xC000_0004 {
            return None;
        }
        buf.resize((n as usize / 8 + 8192).max(buf.len() * 2), 0);
    }
…
```

### [MES-03] Compteurs

Compteurs de performance de Windows : carte graphique, disques et vitesse du processeur.

`crates/shade-win/src/taches/mesure.rs` ligne 222

```rust
struct Counters {
    query: PDH_HQUERY,
    list: Vec<PDH_HCOUNTER>,
}
```

### [MES-04] Cartes graphiques

Nom et mémoire, sans les cartes simulées.

`crates/shade-win/src/taches/mesure.rs` ligne 282

```rust
fn cards() -> Vec<Card> {
    let mut v: Vec<Card> = Vec::new();
    let Ok(f) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else { return v };
    for i in 0..16 {
        let Ok(a) = (unsafe { f.EnumAdapters1(i) }) else { break };
        let Ok(d) = (unsafe { a.GetDesc1() }) else { continue };
        let luid = format!("luid_0x{:08x}_0x{:08x}", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart);
        if d.Flags & 2 == 0 && (d.VendorId, d.DeviceId) != (0x1414, 0x8C) && !v.iter().any(|c| c.luid == luid) {
            v.push(Card { name: wide(&d.Description), luid, total: d.DedicatedVideoMemory as u64, ..Default::default() });
        }
    }
    v
…
```

### [MES-05] Fiche d’un programme

Description, éditeur et version, lus une seule fois sur un fil à part.

`crates/shade-win/src/taches/mesure.rs` ligne 297

```rust
fn about(path: &str) -> About {
    unsafe {
        let p = HSTRING::from(path);
        let n = GetFileVersionInfoSizeW(&p, None);
        let mut b = vec![0u8; n as usize];
        if n == 0 || GetFileVersionInfoW(&p, None, n, b.as_mut_ptr().cast()).is_err() {
            return About::default();
        }
        let look = |k: &str| {
            let (mut at, mut len) = (std::ptr::null_mut::<c_void>(), 0u32);
            (VerQueryValueW(b.as_ptr().cast(), &HSTRING::from(k), &mut at, &mut len).as_bool() && !at.is_null() && len > 0).then_some((at, len))
        };
…
```

### [MES-06] Préparation

Ouvre les compteurs et lance la surveillance des disques.

`crates/shade-win/src/taches/mesure.rs` ligne 364

```rust
pub fn new() -> Self {
    let (asks, rx) = channel::<String>();
    let abouts: Arc<Mutex<HashMap<String, About>>> = Arc::default();
    let known = abouts.clone();
    thread::spawn(move || {
        while let Ok(p) = rx.recv() {
            let a = about(&p);
            if let Ok(mut k) = known.lock() {
                k.insert(p, a);
            }
        }
    });
…
```

### [MES-07] Relevé

Mesure le processeur, la mémoire, le réseau, la carte graphique et les processus.

`crates/shade-win/src/taches/mesure.rs` ligne 405

```rust
pub fn take(&mut self) -> State {
    let dt = self.at.map_or(0.0, |t| t.elapsed().as_secs_f64());
    self.at = Some(Instant::now());
    self.turn += 1;
    if self.turn % 15 == 1 {
        self.names = services::by_process();
        if self.turn > 1 {
            self.gpu = graphics();
        }
    }
    let mut s = State { base: self.base, cpu_name: self.cpu_name.clone(), uptime: unsafe { GetTickCount64() } / 1000, ..Default::default() };
    self.processor(&mut s);
…
```

### [MES-08] Charge graphique

Par carte et par processus.

`crates/shade-win/src/taches/mesure.rs` ligne 466

```rust
fn graphics(&mut self, s: &mut State) -> HashMap<u32, f32> {
    let mut load: HashMap<u32, HashMap<String, f64>> = HashMap::new();
    s.cards = self.cards.clone();
    if let Some(c) = self.gpu.as_ref().filter(|c| c.collect()) {
        let v = c.read(0);
        for (n, x) in v.iter().filter(|x| x.1 > 0.0) {
            if let Some(pid) = tag(n, "pid_").and_then(|p| p.parse().ok()) {
                *load.entry(pid).or_default().entry(tag(n, "engtype_").unwrap_or_default().to_string()).or_default() += x;
            }
        }
        let used = c.read(1);
        for card in &mut s.cards {
…
```

### [MES-09] Relevé des processus

Une seule question à Windows pour tous. Les écarts entre deux relevés donnent les débits.

`crates/shade-win/src/taches/mesure.rs` ligne 488

```rust
fn processes(&mut self, s: &mut State, dt: f64, gpu: &HashMap<u32, f32>) {
    let mut buf = std::mem::take(&mut self.buf);
    let got = ask(5, &mut buf);
    let shown = windowed();
    let cpus = self.cores.len().max(1) as f64;
    let mut past = HashMap::with_capacity(self.past.len());
    let mut at = 0usize;
    let end = got.unwrap_or(0).min(buf.len() * 8);
    while at + size_of::<Raw>() <= end {
        let r = unsafe { &*buf.as_ptr().cast::<u8>().add(at).cast::<Raw>() };
        let pid = r.pid as u32;
        if pid != 0 {
…
```

### [MES-10] Identité d’un disque

Modèle, numéro de série, capacité et température, sans droits d’administrateur.

`crates/shade-win/src/taches/mesure.rs` ligne 598

```rust
fn identity(index: u32) -> Option<Disk> {
    let f = std::fs::OpenOptions::new().access_mode(0).open(format!("\\\\.\\PhysicalDrive{index}")).ok()?;
    let (d, raw) = control::<STORAGE_DEVICE_DESCRIPTOR>(&f, IOCTL_STORAGE_QUERY_PROPERTY, property(StorageDeviceProperty), 2048)?;
    let bytes: Vec<u8> = raw.iter().flat_map(|w| w.to_le_bytes()).collect();
    let text = |at: u32| {
        let t = bytes.get(at as usize..).filter(|_| at > 0).unwrap_or_default();
        String::from_utf8_lossy(&t[..t.iter().position(|b| *b == 0).unwrap_or(0)]).trim().to_string()
    };
    let size = control::<DISK_GEOMETRY_EX>(&f, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, None, 512).map_or(0, |g| g.0.DiskSize.max(0) as u64);
    let heat = control::<STORAGE_TEMPERATURE_DATA_DESCRIPTOR>(&f, IOCTL_STORAGE_QUERY_PROPERTY, property(StorageDeviceTemperatureProperty), 512);
    let bus = match d.BusType.0 {
        3 => "ATA",
…
```

### [MES-11] Disques à part

Chaque disque est interrogé sur son propre fil : un disque en panne ne bloque rien.

`crates/shade-win/src/taches/mesure.rs` ligne 632

```rust
fn watch_disks(out: &Arc<Mutex<Vec<Disk>>>, alive: &Arc<AtomicBool>) {
    let (shared, live) = (out.clone(), alive.clone());
    thread::spawn(move || {
        let busy: Arc<Mutex<HashSet<u32>>> = Arc::default();
        for turn in 0u32.. {
            if !live.load(Ordering::Relaxed) {
                return;
            }
            if turn.is_multiple_of(20) {
                let now = present();
                if let Ok(mut v) = shared.lock() {
                    v.retain(|d| now.contains(&d.index));
…
```

### [MES-12] Charge de chaque partie

Regroupe les mesures par partie de la carte, de la plus occupée à la moins occupée.

`crates/shade-win/src/taches/mesure.rs` ligne 352

```rust
fn parts<'a>(v: impl Iterator<Item = &'a (String, f64)>) -> Vec<(String, f32)> {
    let mut all: HashMap<String, Vec<(String, f64)>> = HashMap::new();
    for x in v {
        all.entry(engine(tag(&x.0, "engtype_").unwrap_or_default())).or_default().push(x.clone());
    }
    let mut v: Vec<(String, f32)> = all.into_iter().map(|(n, x)| (n, busiest(x))).filter(|p| !p.0.is_empty()).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v
}
```


## SRV

Services de Windows

### [SRV-01] Service

État, démarrage et description.

`crates/shade-win/src/taches/services.rs` ligne 7

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Service {
    pub name: String,
    pub title: String,
    pub about: String,
    pub state: u32,
    pub start: &'static str,
    pub pid: u32,
}
```

### [SRV-02] Liste des services

Parcourt tous les services de Windows.

`crates/shade-win/src/taches/services.rs` ligne 43

```rust
fn each(mut f: impl FnMut(&ENUM_SERVICE_STATUS_PROCESSW)) {
    let Ok(m) = manager(SC_MANAGER_ENUMERATE_SERVICE) else { return };
    let mut from = 0u32;
    loop {
        let mut b = vec![0u64; 32_768];
        let (mut need, mut n) = (0, 0);
        let len = b.len() * 8;
        let bytes = unsafe { std::slice::from_raw_parts_mut(b.as_mut_ptr().cast::<u8>(), len) };
        let r = unsafe {
            EnumServicesStatusExW(m.0, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, Some(bytes), &mut need, &mut n, Some(&mut from), PCWSTR::null())
        };
        let all = unsafe { std::slice::from_raw_parts(b.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(), n as usize) };
…
```

### [SRV-03] Détail d’un service

Type de démarrage et description, gardés après la première lecture.

`crates/shade-win/src/taches/services.rs` ligne 82

```rust
fn detail(m: &Handle, name: &str) -> (&'static str, String) {
    let Ok(s) = (unsafe { OpenServiceW(m.0, &HSTRING::from(name), SERVICE_QUERY_CONFIG) }).map(Handle) else { return ("", String::new()) };
    let mut b = vec![0u64; 1024];
    let mut n = 0;
    let conf = b.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
    let start = if unsafe { QueryServiceConfigW(s.0, Some(conf), 8192, &mut n) }.is_ok() {
        let late = || {
            let mut d = [0u8; 4];
            let mut n = 0;
            unsafe { QueryServiceConfig2W(s.0, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, Some(&mut d), &mut n) }.is_ok() && d[0] != 0
        };
        match unsafe { (*conf).dwStartType } {
…
```

### [SRV-04] Commande d’un service

Démarre, arrête ou relance, puis attend le résultat, 20 secondes au plus.

`crates/shade-win/src/taches/services.rs` ligne 143

```rust
pub fn command(v: Verb, name: &str) -> Result<()> {
    let m = manager(SC_MANAGER_CONNECT)?;
    let rights = SERVICE_QUERY_STATUS | if v == Verb::Stop { 0 } else { SERVICE_START } | if v == Verb::Start { 0 } else { SERVICE_STOP };
    let s = unsafe { OpenServiceW(m.0, &HSTRING::from(name), rights) }.map(Handle)?;
    let wait = |want: SERVICE_STATUS_CURRENT_STATE| {
        for _ in 0..100 {
            if state_of(&s)? == want {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        Err(Error::new(windows::Win32::Foundation::ERROR_SERVICE_REQUEST_TIMEOUT.to_hresult(), "Le service n’a pas répondu à temps."))
…
```


## CNX

Connexions réseau

### [CNX-01] Connexion

Programme, adresses, ports et état.

`crates/shade-win/src/taches/liens.rs` ligne 6

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Link {
    pub pid: u32,
    pub kind: &'static str,
    pub near: String,
    pub port: u16,
    pub far: String,
    pub to: u16,
    pub state: u32,
}
```

### [CNX-02] Tables de connexions

TCP et UDP, IPv4 et IPv6. Lecture seule.

`crates/shade-win/src/taches/liens.rs` ligne 43

```rust
fn table<T: Copy>(ask: impl Fn(Option<*mut c_void>, *mut u32) -> u32) -> Vec<T> {
    let mut n = 0u32;
    ask(None, &mut n);
    for _ in 0..5 {
        let mut b = vec![0u32; n as usize / 4 + 512];
        n = (b.len() * 4) as u32;
        if ask(Some(b.as_mut_ptr().cast()), &mut n) == 0 {
            let count = (b[0] as usize).min((b.len() * 4 - 4) / size_of::<T>());
            return unsafe { std::slice::from_raw_parts(b.as_ptr().add(1).cast::<T>(), count) }.to_vec();
        }
    }
    Vec::new()
…
```


## DMR

Programmes de démarrage

### [DMR-01] Programme de démarrage

Registre, dossier Démarrage ou tâche planifiée.

`crates/shade-win/src/taches/demarrage.rs` ligne 30

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub line: String,
    pub path: String,
    pub on: bool,
    pub place: Place,
    pub kind: &'static str,
    pub key: String,
    pub missing: bool,
}
```

### [DMR-02] Autorisation

Même réglage que le Gestionnaire des tâches de Windows.

`crates/shade-win/src/taches/demarrage.rs` ligne 59

```rust
fn approved(root: HKEY, kind: &str, name: &str) -> bool {
    let (mut b, mut n) = ([0u8; 64], 64u32);
    let (k, v) = (HSTRING::from(format!("{APPROVED}\\{kind}")), HSTRING::from(name));
    let r = unsafe { RegGetValueW(root, &k, &v, RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr().cast()), Some(&mut n)) };
    r != ERROR_SUCCESS || n == 0 || b[0] & 1 == 0
}
```

### [DMR-03] Tâche planifiée

Seulement celles lancées au démarrage du PC ou à l’ouverture de session.

`crates/shade-win/src/taches/demarrage.rs` ligne 111

```rust
fn task(t: &IRegisteredTask) -> Result<Option<Entry>> {
    unsafe {
        let d = t.Definition()?;
        let (tr, mut n) = (d.Triggers()?, 0);
        tr.Count(&mut n)?;
        let starts = (1..=n).filter_map(|i| tr.get_Item(i).ok()).any(|x| {
            let mut k = TASK_TRIGGER_TYPE2::default();
            x.Type(&mut k).is_ok() && matches!(k, TASK_TRIGGER_BOOT | TASK_TRIGGER_LOGON)
        });
        if !starts {
            return Ok(None);
        }
…
```

### [DMR-04] Tous les programmes de démarrage

Votre compte, tous les comptes, puis les tâches.

`crates/shade-win/src/taches/demarrage.rs` ligne 161

```rust
pub fn all() -> Vec<Entry> {
    let mut v = Vec::new();
    keys(&mut v, HKEY_CURRENT_USER, Place::Mine, RUN, "Run");
    folder(&mut v, HKEY_CURRENT_USER, Place::Mine, ops::known(&FOLDERID_Startup));
    keys(&mut v, HKEY_LOCAL_MACHINE, Place::Machine, RUN, "Run");
    keys(&mut v, HKEY_LOCAL_MACHINE, Place::Machine, RUN32, "Run32");
    folder(&mut v, HKEY_LOCAL_MACHINE, Place::Machine, ops::known(&FOLDERID_CommonStartup));
    let _ = service().and_then(|s| unsafe { s.GetFolder(&BSTR::from("\\")) }).and_then(|f| tasks(&mut v, &f, 0));
    v.sort_by_cached_key(|e| (e.place as u8, e.name.to_lowercase()));
    v
}
```

### [DMR-05] Activer ou désactiver

Rien n’est supprimé.

`crates/shade-win/src/taches/demarrage.rs` ligne 174

```rust
pub fn set(e: &Entry, on: bool) -> Result<()> {
    if e.place == Place::Task {
        set_task(&e.key, on)
    } else {
        approve(if e.place == Place::Mine { HKEY_CURRENT_USER } else { HKEY_LOCAL_MACHINE }, e.kind, &e.key, on)
    }
}
```

### [DMR-06] Chemin réparé

Corrige « Démarrer avec Windows » quand `shade.exe` a été déplacé.

`crates/shade-win/src/taches/demarrage.rs` ligne 203

```rust
pub fn repair() {
    let Some(line) = reg_text(HKEY_CURRENT_USER, RUN, "SHADE") else { return };
    let old = program(&line);
    let here = std::env::current_exe().unwrap_or_default();
    if lost(&old) && here.is_file() {
        shade_win::sys::set_autostart("SHADE", true);
        crate::depart::log("démarrage avec Windows : chemin de shade.exe corrigé");
    }
}
```


## AGI

Actions sur les tâches

### [AGI-01] Arrêt d’un processus

Vérifie l’heure de lancement, pour ne jamais arrêter un autre programme qui aurait repris le même numéro. Refuse les processus vitaux de Windows.

`crates/shade-win/src/taches/agir.rs` ligne 40

```rust
pub fn end(pid: u32, start: i64) -> Result<()> {
    let Some(p) = open(pid, start, PROCESS_TERMINATE | PROCESS_SYNCHRONIZE)? else { return Ok(()) };
    let mut vital = false.into();
    if unsafe { IsProcessCritical(p.0, &mut vital) }.is_ok() && vital.as_bool() {
        return Err(Error::new(E_ACCESSDENIED, VITAL));
    }
    unsafe {
        TerminateProcess(p.0, 1)?;
        if WaitForSingleObject(p.0, 4000) != WAIT_OBJECT_0 {
            return Err(Error::new(windows::Win32::Foundation::E_FAIL, "Le programme ne s’est pas arrêté."));
        }
    }
…
```

### [AGI-02] Priorités

Lecture et changement de priorité. Le temps réel n’est pas proposé.

`crates/shade-win/src/taches/agir.rs` ligne 69

```rust
pub const RANKS: [(&str, PROCESS_CREATION_FLAGS); 6] = [
    ("Haute", HIGH_PRIORITY_CLASS),
    ("Supérieure à la normale", ABOVE_NORMAL_PRIORITY_CLASS),
    ("Normale", NORMAL_PRIORITY_CLASS),
    ("Inférieure à la normale", BELOW_NORMAL_PRIORITY_CLASS),
    ("Basse", IDLE_PRIORITY_CLASS),
    ("Temps réel", REALTIME_PRIORITY_CLASS),
];
```

### [AGI-03] Exécution d’un ordre

Commune à SHADE et à son aide avec droits d’administrateur.

`crates/shade-win/src/taches/agir.rs` ligne 91

```rust
fn obey(o: &Order) -> Result<()> {
    match o {
        Order::End(v) => v.iter().try_for_each(|(p, s)| end(*p, *s)),
        Order::Service(v, n) => services::command(*v, n),
        Order::Startup(on, kind, n) => demarrage::approve(HKEY_LOCAL_MACHINE, kind, n, *on),
        Order::Task(on, n) => demarrage::set_task(n, *on),
    }
}
```

### [AGI-04] Aide avec droits d’administrateur

Relance SHADE pour un seul ordre, après l’accord demandé par Windows, puis se ferme.

`crates/shade-win/src/taches/agir.rs` ligne 101

```rust
pub fn helper(args: &[String]) -> ! {
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    std::process::exit(match Order::parse(args) {
        Some(o) => obey(&o).map_or_else(|e| e.code().0, |_| 0),
        None => 2,
    })
}
```

### [AGI-05] Ordre avec repli

Essaie sans droits, puis les demande si Windows refuse.

`crates/shade-win/src/taches/agir.rs` ligne 133

```rust
pub fn run(o: Order) -> bool {
    let r = match &o {
        Order::Startup(..) => Err(Error::from_hresult(E_ACCESSDENIED)),
        o => obey(o),
    };
    let r = match r {
        Err(e) if e.code() == E_ACCESSDENIED && e.message() != VITAL => elevated(&o),
        r => r,
    };
    match r {
        Ok(()) => true,
        Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => false,
…
```

### [AGI-06] Fin de tâche

Demande confirmation et prévient si c’est SHADE lui-même.

`crates/shade-win/src/taches/agir.rs` ligne 158

```rust
pub fn finish(name: &str, all: &[&Proc]) -> bool {
    let ids: Vec<(u32, i64)> = all.iter().map(|p| (p.pid, p.start)).collect();
    if vital(&ids) {
        sys::alert(&format!("« {name} » ne peut pas être arrêté.\n\n{VITAL}"));
        return false;
    }
    let mine = all.iter().any(|p| p.file.eq_ignore_ascii_case("shade.exe") || p.file.eq_ignore_ascii_case("garde.exe"));
    let t = match (mine, ids.len()) {
        (true, _) => "C’est SHADE lui-même : la barre, les modules et cette fenêtre se fermeront.".to_string(),
        (_, 1) => "Le travail non enregistré dans ce programme sera perdu.".to_string(),
        (_, n) => format!("Ses {n} processus seront arrêtés. Le travail non enregistré sera perdu."),
    };
…
```


## HIW

Enregistrement de l’historique

### [HIW-01] Dossier de l’historique

Dans `%LOCALAPPDATA%\SHADE\historique`.

`crates/shade-win/src/taches/journal.rs` ligne 31

```rust
pub fn dir() -> Option<PathBuf> {
    match std::env::var_os("SHADE_REGLAGES") {
        Some(p) => PathBuf::from(p).parent().map(|d| d.join("historique")),
        None => std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("SHADE").join("historique")),
    }
}
```

### [HIW-02] Heure locale

Tient compte de l’heure d’été.

`crates/shade-win/src/taches/journal.rs` ligne 43

```rust
pub fn local(at: u32) -> SYSTEMTIME {
    let n = (at as u64 + 11_644_473_600) * 10_000_000;
    let f = FILETIME { dwLowDateTime: n as u32, dwHighDateTime: (n >> 32) as u32 };
    let (mut u, mut l) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        let _ = FileTimeToSystemTime(&f, &mut u);
        if SystemTimeToTzSpecificLocalTime(None, &u, &mut l).is_err() {
            return u;
        }
    }
    l
}
```

### [HIW-03] Début et fin

L’arrêt normal est noté, y compris à l’extinction de Windows.

`crates/shade-win/src/taches/journal.rs` ligne 69

```rust
pub fn start() {
    if !config().historique || ON.swap(true, Ordering::SeqCst) {
        return;
    }
    let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || record(turn));
}
```

### [HIW-04] Arrêt précédent

Note un arrêt brutal si le PC a redémarré sans fermeture normale.

`crates/shade-win/src/taches/journal.rs` ligne 85

```rust
fn close_last(t: u32) {
    let Some(d) = dir() else { return };
    let Some(last) = history::unfinished(&history::range(&d, t.saturating_sub(40 * 86_400), t)) else { return };
    let boot = t.saturating_sub((unsafe { GetTickCount64() } / 1000) as u32);
    write(last, &history::fact(last, if boot > last { Fact::Crash } else { Fact::Stop }));
}
```

### [HIW-05] Enregistrement

Une mesure toutes les 5 secondes. Un retard anormal devient un gel ou une veille.

`crates/shade-win/src/taches/journal.rs` ligne 107

```rust
fn record(turn: u64) {
    let mine = || ON.load(Ordering::SeqCst) && TURN.load(Ordering::SeqCst) == turn;
    let t = now();
    close_last(t);
    write(t, &history::fact(t, Fact::Start));
    let mut s = Sampler::new();
    let (mut names, mut day) = (Names::default(), 0);
    s.take();
    for n in 0u64.. {
        let (from, slept) = (Instant::now(), awake());
        while from.elapsed().as_secs() < PACE as u64 {
            std::thread::sleep(Duration::from_millis(250));
…
```

### [HIW-06] Effacement

Supprime toutes les mesures.

`crates/shade-win/src/taches/journal.rs` ligne 162

```rust
pub fn erase() {
    let Some(d) = dir() else { return };
    let _pen = PEN.lock();
    for (_, p, _) in history::days(&d) {
        let _ = std::fs::remove_file(p);
    }
    TURN.fetch_add(1, Ordering::SeqCst);
    ON.store(false, Ordering::SeqCst);
}
```


## CPC

Fiche du PC

### [CPC-01] Fiche du PC

Système, matériel, affichage et disques.

`crates/shade-win/src/taches/pc.rs` ligne 29

```rust
pub fn cards(s: &State) -> Vec<Card> {
    let nt = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let bios = "HARDWARE\\DESCRIPTION\\System\\BIOS";
    let build = read(nt, "CurrentBuildNumber");
    let mut name = read(nt, "ProductName");
    if build.parse::<u32>().is_ok_and(|b| b >= 22_000) {
        name = name.replace("Windows 10", "Windows 11");
    }
    let two = |a: &str, b: &str| format!("{} {}", read(bios, a), read(bios, b)).trim().to_string();
    let line = |a: &str, b: String| (a.to_string(), b);
    let mut v: Vec<Card> = vec![
        ("Système", vec![line("Nom", host()), line("Windows", name), line("Version", format!("{}  ·  {build}", read(nt, "DisplayVersion")))]),
…
```


## GES

Gestionnaire des tâches

### [GES-01] Ouverture

Une seule fenêtre à la fois.

`crates/shade-win/src/taches/mod.rs` ligne 66

```rust
pub fn open() {
    match WINDOW.compare_exchange(0, ALONE, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => {
            std::thread::spawn(|| {
                if let Err(e) = run() {
                    sys::alert(&format!("Le gestionnaire des tâches n’a pas pu s’ouvrir.\n\n{e}"));
                }
                WINDOW.store(0, Ordering::SeqCst);
                host::ended();
            });
        }
        Err(h) if h != ALONE => {
…
```

### [GES-02] Fil des mesures

Une mesure par seconde, seulement quand la fenêtre est ouverte.

`crates/shade-win/src/taches/mod.rs` ligne 234

```rust
fn meter(h: isize, tx: Sender<News>, stop: Arc<AtomicBool>, held: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut s = Sampler::new();
        s.take();
        std::thread::sleep(Duration::from_millis(250));
        while !stop.load(Ordering::Relaxed) {
            let from = Instant::now();
            if !held.load(Ordering::Relaxed) && (tx.send(News::State(Box::new(s.take()))).is_err() || !bus::post(h, NEWS, 0, 0)) {
                return;
            }
            while from.elapsed() < Duration::from_millis(1000) && !stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(50));
…
```

### [GES-03] Fil des lectures

Services, connexions, démarrage et historique, sans bloquer la fenêtre.

`crates/shade-win/src/taches/mod.rs` ligne 252

```rust
fn reader(h: isize, rx: Receiver<Ask>, tx: Sender<News>) {
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        while let Ok(a) = rx.recv() {
            let n = match a {
                Ask::Services(old) => News::Services(services::all(&old)),
                Ask::Links => News::Links(liens::all()),
                Ask::Start => News::Start(demarrage::all()),
                Ask::Past(a, b) => News::Past(Box::new(journal::dir().map(|d| shade_core::history::range(&d, a, b)).unwrap_or_default())),
                Ask::Pc(s) => News::Pc(pc::cards(&s)),
            };
            if tx.send(n).is_err() || !bus::post(h, NEWS, 0, 0) {
…
```

### [GES-04] Fenêtre

Reprend sa place et sa taille.

`crates/shade-win/src/taches/mod.rs` ligne 271

```rust
fn run() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        OleInitialize(None)?;
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            hIcon: sys::icon(true),
            hIconSm: sys::icon(false),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
…
```

### [GES-05] Messages de la fenêtre

Souris, clavier, taille et nouvelles mesures.

`crates/shade-win/src/taches/mod.rs` ligne 351

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = with(|a| (l.0 as i16 as f32 / a.k, (l.0 >> 16) as i16 as f32 / a.k)).unwrap_or_default();
    match m {
        WM_NCCALCSIZE if w.0 != 0 => {
            if unsafe { IsZoomed(h) }.as_bool() {
                let p = unsafe { &mut *(l.0 as *mut NCCALCSIZE_PARAMS) };
                let d = unsafe { GetDpiForWindow(h) };
                let e = unsafe { GetSystemMetricsForDpi(SM_CXFRAME, d) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, d) };
                p.rgrc[0].left += e;
                p.rgrc[0].right -= e;
                p.rgrc[0].top += e;
                p.rgrc[0].bottom -= e;
…
```

### [GES-06] Clic

Actions qui touchent la fenêtre, puis celles des pages.

`crates/shade-win/src/taches/mod.rs` ligne 486

```rust
fn press(h: HWND, x: Hit) {
    match x {
        Hit::Close => {
            bus::post(h.0 as isize, WM_CLOSE, 0, 0);
        }
        Hit::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Hit::Grow => {
            let _ = unsafe { ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }) };
        }
        Hit::Pin => {
…
```

### [GES-07] Actions

Lancées sur un autre fil : la fenêtre reste utilisable.

`crates/shade-win/src/taches/mod.rs` ligne 532

```rust
fn act(h: HWND, d: Do) {
    match d {
        Do::End | Do::Again => {
            let Some(Some(t)) = with(|a| a.target()) else { return };
            later(h, move || {
                let v: Vec<&Proc> = t.all.iter().collect();
                if d == Do::Again {
                    agir::relaunch(&t.name, &v, &t.path);
                    return true;
                }
                agir::finish(&t.name, &v)
            });
…
```

### [GES-08] Menu contextuel

Selon la page et la ligne choisie.

`crates/shade-win/src/taches/mod.rs` ligne 621

```rust
fn options(h: HWND) {
    let rows = with(|a| a.menu()).unwrap_or_default();
    match menu::show(rows, Place::Cursor) {
        Some(Act::Do(d)) => act(h, d),
        Some(Act::Rank(f)) => {
            if let Some(Some(t)) = with(|a| a.target()) {
                rank(&t, f);
            }
        }
        Some(Act::Fold) => {
            with(|a| {
                let k = a.pick.key.clone();
…
```

### [GES-09] Préparation de la fenêtre

État de départ et fils de travail.

`crates/shade-win/src/taches/mod.rs` ligne 649

```rust
fn new(hwnd: HWND, cfg: TasksConfig) -> Result<Self, Box<dyn std::error::Error>> {
    let (tx, rx) = channel();
    let (asks, arx) = channel();
    let (stop, held): (Arc<AtomicBool>, Arc<AtomicBool>) = Default::default();
    let id = hwnd.0 as isize;
    reader(id, arx, tx.clone());
    meter(id, tx, stop.clone(), held.clone());
    let glass = look::config().verre;
    let mut a = Self {
        hwnd,
        frame: Frame::new(1, 1),
        brush: Some(police::brush().ok_or("police introuvable")?),
…
```

### [GES-10] Verre

Suit les réglages d’apparence de SHADE.

`crates/shade-win/src/taches/mod.rs` ligne 732

```rust
fn reglass(&mut self) {
    self.glass = look::config().verre;
    let mut r = RECT::default();
    let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
    let all = screen::monitors();
    let m = all.iter().find(|m| m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)).or(all.first()).cloned();
    self.back = m.filter(|_| self.glass.actif).and_then(|m| screen::shared(&m, &all, self.glass.flou).map(|b| (b.0, m)));
    self.ink = if text_is_dark(&self.glass, self.back.as_ref().map(|b| &*b.0)) { Color::INK } else { Color::WHITE };
    self.accent = Color::hex(&self.glass.accent).unwrap_or(Color::WHITE);
    self.based = None;
    self.dirty();
}
```

### [GES-11] Réception

Range chaque nouvelle à sa place.

`crates/shade-win/src/taches/mod.rs` ligne 809

```rust
fn receive(&mut self) {
    while let Ok(n) = self.rx.try_recv() {
        if !matches!(n, News::State(_)) {
            self.waiting = self.waiting.saturating_sub(1);
        }
        match n {
            News::State(s) => self.adopt(*s),
            News::Services(v) => {
                self.services = v;
                self.arrange();
            }
            News::Links(v) => {
…
```

### [GES-12] Nouvelle mesure

Met à jour les courbes de la dernière minute.

`crates/shade-win/src/taches/mod.rs` ligne 836

```rust
fn adopt(&mut self, s: State) {
    self.turn += 1;
    let (disk, read, write) = s.disk();
    let (rx, tx) = s.net();
    let q = &mut self.series;
    let mut add = |k: &str, a: f32, b: f32| mesure::push(q, k, [a, b]);
    add("cpu", s.cpu, 0.0);
    add("mem", s.mem.part(), 0.0);
    add("disk", disk, (read + write) as f32);
    add("net", (rx + tx) as f32, 0.0);
    add("gpu", s.gpu(), 0.0);
    s.cores.iter().enumerate().for_each(|(i, c)| add(&format!("core{i}"), *c, 0.0));
…
```

### [GES-13] Actualisation

Une seule lecture en attente à la fois.

`crates/shade-win/src/taches/mod.rs` ligne 888

```rust
fn refresh(&mut self) {
    if self.waiting > 0 {
        return;
    }
    let a = match self.page {
        SERVICES => Ask::Services(self.services.clone()),
        LINKS => Ask::Links,
        START => Ask::Start,
        PC => Ask::Pc(Box::new(self.state.clone())),
        PAST => {
            self.past.asked = Instant::now();
            self.past.to = journal::now();
…
```

### [GES-14] Tri et recherche

L’ordre ne bouge pas sous la souris.

`crates/shade-win/src/taches/mod.rs` ligne 913

```rust
fn arrange(&mut self) {
    let q = self.query.text();
    let low = q.trim().to_lowercase();
    let has = |v: &[&str]| low.is_empty() || v.iter().any(|t| t.to_lowercase().contains(&low));
    let (by, down) = self.sorts[self.page];
    let turn = |o: std::cmp::Ordering| if down { o.reverse() } else { o };
    let fold = |t: &str| t.to_lowercase();
    match self.page {
        PROCS | PERF => {
            let mut v = groups(&self.state.procs, self.cfg.tri, self.cfg.decroissant, &q);
            if self.steady() {
                let was: HashMap<&str, usize> = self.groups.iter().enumerate().map(|(i, g)| (g.key.as_str(), i)).collect();
…
```

### [GES-15] Cible

Processus visés par une action.

`crates/shade-win/src/taches/mod.rs` ligne 1004

```rust
fn target(&self) -> Option<Target> {
    let all: Vec<Proc> = match self.pick.one {
        Some(o) => self.state.procs.iter().filter(|p| (p.pid, p.start) == o).cloned().collect(),
        None => self.state.procs.iter().filter(|p| key_of(p) == self.pick.key).cloned().collect(),
    };
    let p = all.first()?;
    Some(Target { name: p.name().to_string(), path: p.path.clone(), all })
}
```

### [GES-16] Navigation

Pages, tris, choix et réglages d’affichage.

`crates/shade-win/src/taches/mod.rs` ligne 1029

```rust
fn go(&mut self, x: Hit) {
    self.typing = x == Hit::Find;
    match x {
        Hit::Page(n) if n != self.page => {
            self.page = n;
            self.query = Edit::default();
            self.chosen = None;
            self.order.clear();
            self.refresh();
            self.arrange();
        }
        Hit::Wipe => {
…
```

### [GES-17] Souris

Ligne visée, double-clic et barre de défilement.

`crates/shade-win/src/taches/mod.rs` ligne 1109

```rust
fn down(&mut self, p: (f32, f32)) -> Option<Hit> {
    let hit = self.under(p);
    if hit.is_none() && self.full > self.view.h && p.0 > self.view.x + self.view.w - 14.0 && self.view.has(p.0, p.1) {
        self.bar = Some((p.1, self.scroll[self.page]));
        unsafe { SetCapture(self.hwnd) };
    }
    if hit == Some(Hit::Graph) {
        self.point(p);
        return None;
    }
    if hit != Some(Hit::Find) && self.typing {
        self.typing = false;
…
```

### [GES-18] Clavier

Ctrl+F, Suppr, flèches, F5, Ctrl+Tab. Écrire lance la recherche.

`crates/shade-win/src/taches/mod.rs` ligne 1193

```rust
fn key(&mut self, k: VIRTUAL_KEY) -> Option<Hit> {
    let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
    let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
    let page = |n: usize| Some(Hit::Page(n % PAGES));
    match k {
        VK_TAB if ctrl => return page(self.page + if shift { PAGES - 1 } else { 1 }),
        VK_F if ctrl => return Some(Hit::Find),
        VK_F5 => self.refresh(),
        VK_ESCAPE if !self.query.is_empty() || self.typing => {
            self.query = Edit::default();
            self.typing = false;
            self.arrange();
…
```

### [GES-19] Parcours au clavier

Saute les titres et garde la ligne visible.

`crates/shade-win/src/taches/mod.rs` ligne 1254

```rust
fn walk(&mut self, next: bool) {
    let real = |l: &Line| !matches!(l, Line::Title(_));
    let (n, now) = if self.page == PROCS {
        let me = |l: &Line| match l {
            Line::Group(g) => self.pick.one.is_none() && self.groups[*g].key == self.pick.key,
            Line::Child(_, p) => self.pick.one == Some((self.state.procs[*p].pid, self.state.procs[*p].start)),
            Line::Title(_) => false,
        };
        (self.lines.len(), self.lines.iter().position(me))
    } else {
        (self.order.len(), self.order.iter().position(|i| self.name_at(*i) == self.chosen))
    };
…
```

### [GES-20] Lignes du menu

Actions possibles pour le choix en cours.

`crates/shade-win/src/taches/mod.rs` ligne 1296

```rust
fn menu(&self) -> Vec<Row<Act>> {
    let copy = |n: &str, t: String| (!t.is_empty()).then(|| Row::new(n, Act::Copy(t)));
    let mut v = Vec::new();
    match self.page {
        PROCS => {
            let (Some(t), Some(g)) = (self.target(), self.picked()) else { return v };
            let now = t.all.first().map_or("", |p| agir::rank(p.pid, p.start));
            if g.items.len() > 1 && self.pick.one.is_none() {
                v.push(Row::new(if self.unfolded.contains(&g.key) { "Replier" } else { "Déplier" }, Act::Fold).icon(icons::CHEVRON));
                v.push(Row::Line);
            }
            v.push(Row::new("Fin de tâche\tSuppr", Act::Do(Do::End)).icon(icons::CLOSE));
…
```


## GED

Gestionnaire des tâches : dessin

### [GED-01] Crayon

Dessin en unités de maquette, à toute échelle.

`crates/shade-win/src/taches/dessin.rs` ligne 40

```rust
struct Pen {
    f: Frame,
    b: Brush,
    k: f32,
    ink: Color,
    accent: Color,
    hits: Vec<(Box2, Hit)>,
    hot: Option<Hit>,
}
```

### [GED-02] Courbe

Dernière minute, la plus récente à droite.

`crates/shade-win/src/taches/dessin.rs` ligne 91

```rust
fn plot(&mut self, r: Box2, v: impl ExactSizeIterator<Item = f32>, c: Color, whole: bool) {
    let v: Vec<f32> = v.collect();
    if v.is_empty() {
        return;
    }
    let r = self.at(r);
    let keep = mesure::KEEP;
    let n = (keep - 1) as f32;
    let gap = keep.saturating_sub(v.len()) as f32;
    let at = |x: f32| {
        let p = x / r.w * n - gap;
        if p < 0.0 {
…
```

### [GED-03] Page entière

Cadre, page choisie et barre de défilement.

`crates/shade-win/src/taches/dessin.rs` ligne 149

```rust
pub(super) fn draw(&mut self) {
    let Some(b) = self.brush.take() else { return };
    let f = std::mem::replace(&mut self.frame, Frame::new(1, 1));
    let (w, h) = (f.w as f32 / self.k, f.h as f32 / self.k);
    let mut p = Pen { f, b, k: self.k, ink: self.ink, accent: self.accent, hits: Vec::new(), hot: self.hot };
    self.shell(&mut p, w, h);
    let room = Box2::new(SIDE + 18.0, TOP, w - SIDE - 36.0, h - TOP - 44.0);
    self.view = room;
    self.full = 0.0;
    match self.page {
        PROCS => self.processes(&mut p, room),
        PERF => self.performance(&mut p, room),
…
```

### [GED-04] Cadre

Pages, recherche, boutons de fenêtre et pied.

`crates/shade-win/src/taches/dessin.rs` ligne 188

```rust
fn shell(&mut self, p: &mut Pen, w: f32, h: f32) {
    let dark = Color { r: 255 - self.ink.r, g: 255 - self.ink.g, b: 255 - self.ink.b, a: 1.0 };
    p.fill(Box2::new(0.0, 0.0, w, h), dark.alpha(0.22));
    p.fill(Box2::new(0.0, 0.0, SIDE, h), dark.alpha(0.24));
    p.text(24.0, 38.0, 17.0, "SHADE", Align::Left, true, 1.0);
    let accent = self.accent;
    p.fill(Box2::new(24.0, 48.0, 26.0, 2.0), accent);
    for (i, (n, d)) in NAMES.into_iter().enumerate() {
        let r = Box2::new(12.0, 68.0 + i as f32 * 42.0, SIDE - 24.0, 36.0);
        let hot = p.hit(r, Hit::Page(i));
        let on = i == self.page;
        if on || hot {
…
```

### [GED-05] Résumé

Cinq tuiles : processeur, mémoire, disque, réseau, carte graphique.

`crates/shade-win/src/taches/dessin.rs` ligne 284

```rust
fn tiles(&self, p: &mut Pen, x: f32, w: f32) {
    let s = &self.state;
    let (disk, read, write) = s.disk();
    let (rx, tx) = s.net();
    let zero = |t: String| if t == "–" { "0 Ko/s".to_string() } else { t };
    let net = zero(rate(rx + tx));
    let (net, unit) = net.split_once(' ').unwrap_or((&net, ""));
    let g = |b: u64| format!("{:.1}", b as f64 / 1_073_741_824.0).replace('.', ",");
    let vram: (u64, u64) = s.cards.iter().fold((0, 0), |a, c| (a.0 + c.used, a.1.max(c.total)));
    let v = [
        ("Processeur", format!("{:.0}", s.cpu), " %".to_string(), format!("{:.2} GHz", s.mhz / 1000.0).replace('.', ","), "cpu", 100.0),
        ("Mémoire", g(s.mem.total - s.mem.free), format!(" / {} Go", g(s.mem.total)), format!("{} Go libres", g(s.mem.free)), "mem", 100.0),
…
```

### [GED-06] Liste des processus

Seules les lignes visibles sont dessinées.

`crates/shade-win/src/taches/dessin.rs` ligne 343

```rust
fn processes(&mut self, p: &mut Pen, room: Box2) {
    self.tiles(p, room.x, room.w);
    let side = if room.w > 940.0 { 286.0 } else { 0.0 };
    let y = room.y + 124.0;
    let t = Box2::new(room.x, y, room.w - if side > 0.0 { side + 12.0 } else { 0.0 }, room.h - 124.0);
    let c = p.ink.alpha(0.05);
    p.round(t, 14.0, c);
    let (accent, ink) = (self.accent, self.ink);
    let step = ((t.w - 260.0) / 5.0).clamp(58.0, 88.0);
    let at = |i: usize| t.x + t.w - 22.0 - (4 - i) as f32 * step;
    let n = self.groups.iter().map(|g| g.items.len()).sum::<usize>();
    let head = Box2::new(t.x, t.y, at(0) - step - t.x, 48.0);
…
```

### [GED-07] Fiche du programme choisi

Courbes, détails et actions.

`crates/shade-win/src/taches/dessin.rs` ligne 445

```rust
fn about(&mut self, p: &mut Pen, r: Box2) {
    let (accent, ink) = (self.accent, self.ink);
    p.round(r, 14.0, ink.alpha(0.05));
    let Some(t) = self.target() else {
        p.icon(icons::ROWS, r.x + r.w / 2.0 - 13.0, r.y + r.h / 2.0 - 44.0, 26.0, ink.alpha(0.35));
        p.text(r.x + r.w / 2.0, r.y + r.h / 2.0 + 6.0, 13.0, "Choisissez un programme", Align::Center, false, 0.55);
        return;
    };
    let px = (30.0 * p.k).round() as u32;
    match (!t.path.is_empty()).then(|| self.icons.get(&t.path, px, || t.path.clone())).flatten() {
        Some(img) => p.f.image(img, (r.x + 20.0) * p.k, (r.y + 22.0) * p.k),
        None => p.icon(icons::APP, r.x + 20.0, r.y + 22.0, 30.0, accent),
…
```

### [GED-08] Éléments mesurés

Un par processeur, mémoire, carte, réseau et disque.

`crates/shade-win/src/taches/dessin.rs` ligne 513

```rust
pub(super) fn sides(&self) -> Vec<(String, String, String, &'static str)> {
    let s = &self.state;
    let g = |b: u64| format!("{:.1}", b as f64 / 1_073_741_824.0).replace('.', ",");
    let mut v = vec![
        ("cpu".to_string(), "Processeur".to_string(), format!("{:.0} %  ·  {:.2} GHz", s.cpu, s.mhz / 1000.0).replace('.', ","), CHIP),
        ("mem".into(), "Mémoire".into(), format!("{} / {} Go  ·  {:.0} %", g(s.mem.total - s.mem.free), g(s.mem.total), s.mem.part()), icons::ROWS),
    ];
    for c in &s.cards {
        let t = if c.total > 0 { format!("{:.0} %  ·  {} / {} Go", c.load, g(c.used), g(c.total)) } else { format!("{:.0} %", c.load) };
        v.push((format!("gpu:{}", c.luid), "Carte graphique".into(), t, icons::MONITOR));
    }
    let zero = |x: f64| if x < 512.0 { "0 Ko/s".into() } else { rate(x) };
…
```

### [GED-09] Performances

Un disque qui ne répond plus est signalé.

`crates/shade-win/src/taches/dessin.rs` ligne 540

```rust
fn performance(&mut self, p: &mut Pen, room: Box2) {
    let (accent, ink) = (self.accent, self.ink);
    let list = self.sides();
    if !list.iter().any(|s| s.0 == self.side) {
        self.side = "cpu".into();
    }
    self.view = Box2::new(room.x, room.y, 280.0, room.h);
    self.full = list.len() as f32 * 72.0 - 8.0;
    p.clip(Some(self.view));
    for (i, (key, n, m, d)) in list.iter().enumerate() {
        let r = Box2::new(room.x, room.y + i as f32 * 72.0 - self.scroll[PERF], 268.0, 64.0);
        if r.y + r.h < room.y || r.y > room.y + room.h {
…
```

### [GED-10] Démarrage

Un interrupteur par programme. Les fichiers manquants sont signalés.

`crates/shade-win/src/taches/dessin.rs` ligne 727

```rust
fn startup(&mut self, p: &mut Pen, room: Box2) {
    let (accent, ink) = (self.accent, self.ink);
    self.full = self.order.len().checked_sub(1).map_or(self.above(), |i| self.row_at(i).0 + CARD) + 12.0;
    p.clip(Some(room));
    let mut y = room.y - self.scroll[START];
    let w = room.w - 14.0;
    if self.query.is_empty() {
        p.text(room.x + 8.0, y + 20.0, 12.5, "Bureau", Align::Left, true, 0.6);
        let r = Box2::new(room.x, y + 32.0, w, CARD);
        p.round(r, 14.0, ink.alpha(0.055));
        let on = depart::on();
        p.icon(icons::DESKTOP, r.x + 20.0, r.y + 18.0, 20.0, if on { accent } else { ink.alpha(0.5) });
…
```

### [GED-11] Tableau

Colonnes triables, commun aux services et aux connexions.

`crates/shade-win/src/taches/dessin.rs` ligne 793

```rust
fn table(&mut self, p: &mut Pen, t: Box2, cols: &[(&str, f32, Align)], rows: &dyn Fn(usize) -> (Vec<String>, Option<Color>), foot: &str) {
    let (accent, ink) = (self.accent, self.ink);
    p.round(t, 14.0, ink.alpha(0.05));
    let whole: f32 = cols.iter().map(|c| c.1).sum();
    let mut x = t.x + 12.0;
    let edges: Vec<(f32, f32)> = cols
        .iter()
        .map(|c| {
            let w = (t.w - 36.0) * c.1 / whole;
            x += w;
            (x - w, w)
        })
…
```

### [GED-12] Services

Tableau et commandes.

`crates/shade-win/src/taches/dessin.rs` ligne 857

```rust
fn services(&mut self, p: &mut Pen, room: Box2) {
    use Align::{Left, Right};
    let all = self.services.clone();
    let on = all.iter().filter(|s| s.state == 4).count();
    let cols = [("Service", 3.0, Left), ("Nom", 1.7, Left), ("PID", 0.8, Right), ("État", 1.2, Left), ("Démarrage", 1.5, Left), ("Description", 3.6, Left)];
    let row = |i: usize| {
        let s: &Service = &all[i];
        let pid = if s.pid == 0 { String::new() } else { s.pid.to_string() };
        let c = if s.state == 4 { Color::GREEN } else { Color::WHITE.alpha(0.3) };
        (vec![s.title.clone(), s.name.clone(), pid, s.state().into(), s.start.into(), s.about.clone()], Some(c))
    };
    let picked = self.chosen.as_ref().and_then(|c| all.iter().find(|s| s.name == *c)).cloned();
…
```

### [GED-13] Connexions

Tableau relié aux processus.

`crates/shade-win/src/taches/dessin.rs` ligne 888

```rust
fn links(&mut self, p: &mut Pen, room: Box2) {
    use Align::{Left, Right};
    let ink = self.ink;
    let names: HashMap<u32, String> = self.state.procs.iter().map(|p| (p.pid, p.name().to_string())).collect();
    let all = self.links.clone();
    let n = |f: &dyn Fn(&&Link) -> bool| all.iter().filter(f).count();
    let foot = format!(
        "En écoute {}  ·  Établies {}  ·  UDP {}      Double-clic : voir le processus",
        n(&|l| l.state == 2),
        n(&|l| l.state == 5),
        n(&|l| l.kind.starts_with("UDP"))
    );
…
```

### [GED-14] Historique

Courbe, événements, et programmes au moment choisi.

`crates/shade-win/src/taches/dessin.rs` ligne 926

```rust
fn past(&mut self, p: &mut Pen, room: Box2) {
    let (accent, ink) = (self.accent, self.ink);
    let on = self.cfg.historique;
    let top = Box2::new(room.x, room.y, room.w, 54.0);
    p.round(top, 14.0, ink.alpha(0.055));
    p.text(top.x + 18.0, top.y + 23.0, 13.5, if on { "Enregistrement en cours" } else { "Enregistrement coupé" }, Align::Left, true, 1.0);
    let t = "Une mesure toutes les 5 s et les programmes les plus gourmands, sur ce PC seulement. Rien n’est envoyé.";
    p.fit(top.x + 18.0, top.y + 41.0, 12.0, t, Align::Left, false, 0.55, top.w - 350.0);
    p.switch(top.x + top.w - 60.0, top.y + 15.0, on, Hit::Do(Do::Record));
    let keep = if self.cfg.jours == 1 { "Gardé 1 jour".to_string() } else { format!("Gardé {} jours", self.cfg.jours) };
    p.button(Box2::new(top.x + top.w - 210.0, top.y + 10.0, 136.0, 34.0), icons::CALENDAR, &keep, false, true, Hit::Do(Do::Keep));
    p.button(
…
```

### [GED-15] Ce PC

Cartes réparties sur deux colonnes.

`crates/shade-win/src/taches/dessin.rs` ligne 1073

```rust
fn computer(&mut self, p: &mut Pen, room: Box2) {
    let (accent, ink) = (self.accent, self.ink);
    let cols = if room.w > 820.0 { 2 } else { 1 };
    let cw = (room.w - 14.0 - (cols - 1) as f32 * 12.0) / cols as f32;
    let mut y = vec![0.0f32; cols];
    p.clip(Some(room));
    for (t, rows) in &self.cards {
        let c = (0..cols).min_by(|a, b| y[*a].total_cmp(&y[*b])).unwrap_or(0);
        let r = Box2::new(room.x + c as f32 * (cw + 12.0), room.y + y[c] - self.scroll[PC], cw, 52.0 + rows.len() as f32 * 28.0);
        p.round(r, 14.0, ink.alpha(0.055));
        p.text(r.x + 20.0, r.y + 28.0, 14.0, t, Align::Left, true, 1.0);
        p.fill(Box2::new(r.x + 20.0, r.y + 36.0, 18.0, 2.0), accent);
…
```


## DEP

SHADE à chaque démarrage

### [DEP-01] Gardien installé

Copie de SHADE à part : supprimer shade.exe ne laisse pas un écran vide.

`crates/shade-win/src/depart.rs` ligne 41

```rust
fn keeper() -> Option<PathBuf> {
    let d = match std::env::var_os("SHADE_REGLAGES") {
        Some(p) => PathBuf::from(p).parent()?.to_path_buf(),
        None => PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("SHADE"),
    };
    Some(d.join("garde.exe"))
}
```

### [DEP-02] Installer le gardien

Remplace la copie même si l’ancienne est en cours d’utilisation.

`crates/shade-win/src/depart.rs` ligne 62

```rust
fn install(exe: &Path) -> std::io::Result<()> {
    let k = keeper().ok_or(std::io::ErrorKind::NotFound)?;
    if fs::read(&k).ok().zip(fs::read(exe).ok()).is_some_and(|(a, b)| a == b) {
        return Ok(());
    }
    if let Some(d) = k.parent() {
        fs::create_dir_all(d)?;
    }
    let (fresh, old) = (k.with_extension("nouveau"), k.with_extension("ancien"));
    fs::copy(exe, &fresh)?;
    if k.exists() {
        let _ = fs::remove_file(&old);
…
```

### [DEP-03] Inscrire ou retirer

Bureau du compte seulement. Une valeur qui existait avant est gardée puis rendue.

`crates/shade-win/src/depart.rs` ligne 82

```rust
pub fn set(want: bool) -> Result<(), String> {
    if !want {
        if !on() {
            return Ok(());
        }
        let ok = match sys::reg_text(HKEY_CURRENT_USER, LOGON, "ShadePrecedent") {
            Some(old) => put(LOGON, "Shell", &old) && drop_value(HKEY_CURRENT_USER, LOGON, "ShadePrecedent"),
            None => drop_value(HKEY_CURRENT_USER, LOGON, "Shell"),
        };
        count(0);
        log(if ok { "option coupée" } else { "option : Windows a refusé de la couper" });
        return if ok { Ok(()) } else { Err("Windows a refusé de retirer SHADE du démarrage.".into()) };
…
```

### [DEP-04] Mettre à jour l’inscription

Suit un déplacement de shade.exe et met le gardien à la même version.

`crates/shade-win/src/depart.rs` ligne 110

```rust
pub fn refresh() {
    let Ok(exe) = std::env::current_exe() else { return };
    if !on() || keeper().is_some_and(|k| k == exe) {
        return;
    }
    if let Some(l) = line(&exe).filter(|l| value().as_ref() != Some(l)) {
        put(LOGON, "Shell", &l);
    }
    let _ = install(&exe);
}
```

### [DEP-05] Compte des essais

Écrit avant chaque démarrage, effacé quand tout va bien.

`crates/shade-win/src/depart.rs` ligne 147

```rust
pub fn count(n: u32) {
    let Some(p) = ledger() else { return };
    let _ = if n == 0 { fs::remove_file(p) } else { p.parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| fs::write(p, n.to_string())) };
}
```

### [DEP-06] Ouverture de session

Mode sans échec, Maj, programme absent et essais ratés sont vérifiés avant de lancer SHADE.

`crates/shade-win/src/depart.rs` ligne 157

```rust
pub fn run(target: Option<String>) {
    let shift = || unsafe { GetAsyncKeyState(VK_SHIFT.0 as i32) } < 0;
    let safe = unsafe { GetSystemMetrics(SM_CLEANBOOT) } != 0;
    let held = shift() && {
        std::thread::sleep(Duration::from_millis(400));
        shift()
    };
    trim();
    log(&format!("ouverture de session, gardien {}", env!("CARGO_PKG_VERSION")));
    if safe || held {
        log(if safe { "mode sans échec : place laissée à Windows" } else { "Maj maintenue : place laissée à Windows" });
        session::back();
…
```

### [DEP-07] Démarrage réussi

SHADE a tenu 45 secondes.

`crates/shade-win/src/depart.rs` ligne 196

```rust
pub fn settled() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(45));
        count(0);
        log("démarrage réussi");
    });
}
```

### [DEP-08] Programmes de démarrage

Drapeaux de Windows posés avant tout, pour que rien ne soit lancé deux fois.

`crates/shade-win/src/depart.rs` ligne 232

```rust
pub fn programs() {
    std::thread::spawn(|| {
        if DUE[0].swap(false, Ordering::Relaxed) {
            entries().iter().for_each(|c| launch(c));
        }
        if DUE[1].swap(false, Ordering::Relaxed) {
            [FOLDERID_Startup, FOLDERID_CommonStartup].iter().filter_map(ops::known).for_each(|d| folder(&d));
        }
    });
}
```

### [DEP-09] Dossier Démarrage

Celui du compte et celui de la machine.

`crates/shade-win/src/depart.rs` ligne 244

```rust
fn folder(d: &Path) {
    let mut v: Vec<PathBuf> = fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    v.sort();
    for p in v {
        let name = p.file_name().unwrap_or_default();
        if name.eq_ignore_ascii_case("desktop.ini") || refused("StartupFolder", name) {
            continue;
        }
        unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(p.as_os_str()), None, &HSTRING::from(d.as_os_str()), SW_SHOWNORMAL) };
    }
}
```

### [DEP-10] Tout rendre

Commande de réparation.

`crates/shade-win/src/depart.rs` ligne 326

```rust
pub fn give_back() {
    let _ = set(false);
    let host = unsafe { FindWindowW(w!("ShadeHote"), None) };
    if let Ok(h) = host.as_ref().copied()
        && session::running()
    {
        let _ = unsafe { PostMessageW(Some(h), WM_CLOSE, Default::default(), Default::default()) };
        return;
    }
    if crate::dock::taskbar::bars().is_empty() {
        session::back();
    }
…
```

### [DEP-11] Choisir

Explique les façons de revenir avant d’activer.

`crates/shade-win/src/depart.rs` ligne 342

```rust
pub fn choose() {
    if on() {
        if let Err(e) = set(false) {
            sys::alert(&e);
        }
        return;
    }
    let t = "SHADE s’ouvrira à la place de l’Explorateur de Windows à chaque ouverture de session, pour votre compte seulement.\n\n\
        Pour revenir à Windows :\n\
        •  Maj maintenue à l’ouverture de session : Windows, pour cette fois ;\n\
        •  Ctrl+Alt+Maj+E en cas de blocage ;\n\
        •  cette option, à couper ici ;\n\
…
```

### [DEP-12] Liste des programmes

Registre du compte et de la machine, sans ceux désactivés dans le Gestionnaire des tâches.

`crates/shade-win/src/depart.rs` ligne 257

```rust
pub fn values(root: HKEY, key: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    let mut h = HKEY::default();
    unsafe {
        if RegOpenKeyExW(root, &HSTRING::from(key), None, KEY_READ, &mut h) != ERROR_SUCCESS {
            return v;
        }
        for i in 0.. {
            let mut name = [0u16; 1024];
            let mut n = name.len() as u32;
            let r = RegEnumValueW(h, i, Some(PWSTR(name.as_mut_ptr())), &mut n, None, None, None, None);
            if r != ERROR_SUCCESS {
…
```

### [DEP-13] Lancer un programme

Depuis le dossier du compte, sans droits supplémentaires.

`crates/shade-win/src/depart.rs` ligne 302

```rust
fn launch(line: &str) {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
    let mut c: Vec<u16> = line.encode_utf16().chain([0]).collect();
    let (si, mut pi) = (STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() }, PROCESS_INFORMATION::default());
    unsafe {
        let at = HSTRING::from(home.as_os_str());
        if CreateProcessW(None, Some(PWSTR(c.as_mut_ptr())), None, None, false, Default::default(), None, &at, &si, &mut pi).is_ok() {
            let _ = CloseHandle(pi.hProcess);
            let _ = CloseHandle(pi.hThread);
        }
    }
}
```

### [DEP-14] Journal du démarrage

Note chaque prise et chaque retour de place dans `journal-demarrage.txt`, à côté des réglages. Rien n’est envoyé. 300 lignes au plus.

`crates/shade-win/src/depart.rs` ligne 130

```rust
pub fn log(s: &str) {
    let Some(p) = diary() else { return };
    let t = unsafe { GetLocalTime() };
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(p) {
        let _ = writeln!(f, "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {s}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    }
}
```


## ANU

Journal des opérations à annuler (shade-core)

### [ANU-01] Fichier créé

Taille et date retenues, pour savoir s’il a changé depuis.

`crates/shade-core/src/undo.rs` ligne 13

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub path: PathBuf,
    pub size: u64,
    pub at: Option<SystemTime>,
}
```

### [ANU-02] Trajet

Dossiers créés, fichiers posés et fichiers remplacés par une opération.

`crates/shade-core/src/undo.rs` ligne 32

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trip {
    pub dirs: Vec<(PathBuf, PathBuf)>,
    pub fresh: Vec<PathBuf>,
    pub steps: Vec<Step>,
    pub made: Vec<Made>,
    pub replaced: usize,
}
```

### [ANU-03] Pile

Quarante opérations et cent mille fichiers au plus ; les plus anciennes partent en premier.

`crates/shade-core/src/undo.rs` ligne 82

```rust
#[derive(Debug, Default)]
pub struct Pile(Vec<(String, Deed)>);
```

### [ANU-04] Tri avant la corbeille

Un dossier copié part en entier seulement s’il ne contient rien d’autre que la copie intacte.

`crates/shade-core/src/undo.rs` ligne 108

```rust
#[derive(Debug, Default, PartialEq)]
pub struct Sweep {
    pub trash: Vec<PathBuf>,
    pub kept: usize,
}
```

### [ANU-05] Recherche dans la corbeille

Retrouve la fiche la plus récente, postérieure à la suppression.

`crates/shade-core/src/undo.rs` ligne 152

```rust
pub fn lost(want: &[PathBuf], since: u64, all: &[Gone]) -> (Vec<usize>, usize) {
    let mut near: HashMap<String, usize> = HashMap::new();
    for (i, g) in all.iter().enumerate().filter(|(_, g)| g.time >= since) {
        let at = near.entry(fold(&g.from)).or_insert(i);
        if g.time > all[*at].time {
            *at = i;
        }
    }
    let v: Vec<usize> = want.iter().filter_map(|p| near.get(&fold(&p.to_string_lossy())).copied()).collect();
    let missing = want.len() - v.len();
    (v, missing)
}
```


## ANN

Annulation sous Windows

### [ANN-01] Noter

Ajoute une opération au journal, en mémoire seulement.

`crates/shade-win/src/fichiers/annuler.rs` ligne 21

```rust
pub fn note(name: String, d: Deed) {
    if let Ok(mut p) = PILE.lock() {
        p.push(name, d);
    }
}
```

### [ANN-02] Texte du menu

Indique la prochaine opération annulée.

`crates/shade-win/src/fichiers/annuler.rs` ligne 40

```rust
pub fn label() -> Option<String> {
    let p = PILE.lock().ok()?;
    let n = p.last()?;
    let low: String = n.chars().take(1).flat_map(char::to_lowercase).chain(n.chars().skip(1)).collect();
    let short = if low.chars().count() > 46 { format!("{}…", low.chars().take(45).collect::<String>()) } else { low };
    Some(format!("Annuler : {short}\tCtrl+Z"))
}
```

### [ANN-03] Créations et renommages

Une création se défait par la corbeille, un renommage par le trajet inverse.

`crates/shade-win/src/fichiers/annuler.rs` ligne 49

```rust
pub fn made(name: String, v: &[PathBuf]) {
    let mut t = Trip::default();
    for p in v {
        let p = PathBuf::from(long(p).to_os_string());
        match Made::read(&p) {
            Some(m) => t.made.push(m),
            None => t.fresh.push(p),
        }
    }
    note(name, Deed::Made(t));
}
```

### [ANN-04] Annuler

Une annulation à la fois. Ce qui ne peut pas l’être est expliqué, sans passer à l’opération d’avant.

`crates/shade-win/src/fichiers/annuler.rs` ligne 69

```rust
pub fn undo(owner: HWND) {
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    let Some((name, d)) = PILE.lock().ok().and_then(|mut p| p.pop()) else { return BUSY.store(false, Ordering::SeqCst) };
    let h = owner.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let left = |n: usize| format!("{name} : {} en place, car remplacés ou modifiés depuis.", count(n, "fichier reste", "fichiers restent"));
        let mut bad = None;
        match d {
            Deed::Fixed(t) => bad = Some(format!("{name}\n\n{t}")),
…
```

### [ANN-05] Chemin court

Retire le préfixe des chemins longs, refusé par la corbeille de Windows.

`crates/shade-win/src/fichiers/annuler.rs` ligne 117

```rust
fn short(p: &Path) -> PathBuf {
    let t = p.to_string_lossy();
    match t.strip_prefix("\\\\?\\UNC\\") {
        Some(r) => format!("\\\\{r}").into(),
        None => t.strip_prefix("\\\\?\\").unwrap_or(&t).into(),
    }
}
```


## CSQ

Casques et enceintes Bluetooth

### [CSQ-01] Casque

Appareil Bluetooth et ses commandes audio.

`crates/shade-win/src/casque.rs` ligne 13

```rust
pub struct Headset {
    pub container: GUID,
    knobs: Vec<IKsControl>,
}
```

### [CSQ-02] Commande audio

Remonte de la sortie son jusqu’au pilote Bluetooth de Windows.

`crates/shade-win/src/casque.rs` ligne 27

```rust
fn knob(e: &IMMDeviceEnumerator, d: &IMMDevice) -> Result<IKsControl> {
    unsafe {
        let t: IDeviceTopology = d.Activate(CLSCTX_ALL, None)?;
        let p: IPart = t.GetConnector(0)?.GetConnectedTo()?.cast()?;
        let id = p.GetTopologyObject()?.GetDeviceId()?;
        let far = e.GetDevice(PCWSTR(id.0));
        let ours = id.to_string().is_ok_and(|s| s.to_lowercase().contains("bth"));
        CoTaskMemFree(Some(id.0.cast()));
        if !ours {
            return Err(windows::core::Error::empty());
        }
        far?.Activate(CLSCTX_ALL, None)
…
```

### [CSQ-03] Liste

Sorties et micros Bluetooth, connectés ou non.

`crates/shade-win/src/casque.rs` ligne 43

```rust
pub fn all() -> Result<Vec<Headset>> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let list = e.EnumAudioEndpoints(eAll, windows::Win32::Media::Audio::DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0))?;
        let mut v: Vec<Headset> = Vec::new();
        for i in 0..list.GetCount()? {
            let d = list.Item(i)?;
            let (Some(c), Ok(k)) = (container(&d), knob(&e, &d)) else { continue };
            match v.iter_mut().find(|h| h.container == c) {
                Some(h) => h.knobs.push(k),
                None => v.push(Headset { container: c, knobs: vec![k] }),
            }
…
```

### [CSQ-04] Connecter

Ordre de connexion ou de déconnexion prévu par Windows.

`crates/shade-win/src/casque.rs` ligne 62

```rust
pub fn turn(&self, on: bool) -> bool {
    let ask =
        KSIDENTIFIER { Anonymous: KSIDENTIFIER_0 { Anonymous: KSIDENTIFIER_0_0 { Set: BLUE, Id: if on { 0 } else { 1 }, Flags: KSPROPERTY_TYPE_GET } } };
    let mut n = 0;
    self.knobs.iter().filter(|k| unsafe { k.KsProperty(&ask, size_of::<KSIDENTIFIER>() as u32, std::ptr::null_mut(), 0, &mut n) }.is_ok()).count() > 0
}
```


## CPT

Zones et retouches de capture (shade-core)

### [CPT-01] Zone

Rectangle en pixels de l’image figée, avec ses calculs.

`crates/shade-core/src/snip.rs` ligne 8

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
```

### [CPT-02] Poignées

Huit points autour de la zone ; le centre sert à la déplacer.

`crates/shade-core/src/snip.rs` ligne 68

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grip {
    pub x: i32,
    pub y: i32,
}
```

### [CPT-03] Ajuster la zone

Déplace un bord ou toute la zone, sans sortir de l’image.

`crates/shade-core/src/snip.rs` ligne 96

```rust
pub fn pull(a: Area, g: Grip, d: Spot, room: Area) -> Area {
    if g == (Grip { x: 0, y: 0 }) {
        return Area { x: a.x + d.0, y: a.y + d.1, ..a }.within(room);
    }
    let edge = |s: i32, lo: i32, hi: i32, d: i32| match s {
        -1 => (lo + d, hi),
        1 => (lo, hi + d),
        _ => (lo, hi),
    };
    let ((x0, x1), (y0, y1)) = (edge(g.x, a.x, a.right(), d.0), edge(g.y, a.y, a.bottom(), d.1));
    let mut r = Area::between(room.clamp((x0, y0)), room.clamp((x1, y1)));
    (r.w, r.h) = (r.w.max(1), r.h.max(1));
…
```

### [CPT-04] Retouche

Crayon, flèche, cadre ou masque.

`crates/shade-core/src/snip.rs` ligne 120

```rust
pub struct Mark {
    pub tool: Tool,
    pub pts: Vec<Spot>,
    pub size: f32,
    pub color: Color,
    ink: Option<(Pixmap, Spot)>,
}
```

### [CPT-05] Tracé

Prépare une seule fois le dessin du crayon et de la flèche.

`crates/shade-core/src/snip.rs` ligne 158

```rust
fn trace(&self) -> Option<(Pixmap, Spot)> {
    let b = self.bounds();
    let mut pix = Pixmap::new(b.w as u32, b.h as u32)?;
    let at = |p: Spot| ((p.0 - b.x) as f32, (p.1 - b.y) as f32);
    let mut path = PathBuilder::new();
    let first = at(*self.pts.first()?);
    path.move_to(first.0, first.1);
    let mut head = None;
    if self.tool == Tool::Arrow {
        let end = at(*self.pts.last()?);
        let (dx, dy) = (end.0 - first.0, end.1 - first.1);
        let far = dx.hypot(dy).max(0.001);
…
```

### [CPT-06] Dessiner une retouche

Le masque est un aplat de la couleur moyenne : rien ne peut être reconstitué dessous.

`crates/shade-core/src/snip.rs` ligne 202

```rust
pub fn draw(&mut self, f: &mut Frame, from: Spot, shot: &Shot) {
    if self.empty() {
        return;
    }
    let a = self.span();
    let (x, y, w, h) = ((a.x - from.0) as f32, (a.y - from.1) as f32, a.w as f32, a.h as f32);
    match self.tool {
        Tool::Hide => f.fill(Box2::new(x, y, w, h), shot.average(a)),
        Tool::Frame => {
            let s = self.size.round().min(w / 2.0).min(h / 2.0).max(1.0);
            for b in
                [Box2::new(x, y, w, s), Box2::new(x, y + h - s, w, s), Box2::new(x, y + s, s, h - 2.0 * s), Box2::new(x + w - s, y + s, s, h - 2.0 * s)]
…
```

### [CPT-07] Image capturée

Pixels de tous les écrans.

`crates/shade-core/src/snip.rs` ligne 231

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}
```

### [CPT-08] Couleur moyenne

Calculée sur environ 4000 points au plus.

`crates/shade-core/src/snip.rs` ligne 248

```rust
pub fn average(&self, a: Area) -> Color {
    let Some(a) = a.meet(self.room()) else { return Color::INK };
    let step = ((a.w as f32 * a.h as f32 / 4000.0).sqrt() as usize).max(1);
    let (mut s, mut n) = ([0u64; 3], 0);
    for y in (a.y..a.bottom()).step_by(step) {
        for x in (a.x..a.right()).step_by(step) {
            let p = self.px[(y * self.w + x) as usize];
            s = [s[0] + (p >> 16 & 255) as u64, s[1] + (p >> 8 & 255) as u64, s[2] + (p & 255) as u64];
            n += 1;
        }
    }
    let [r, g, b] = s.map(|v| (v / n.max(1)) as u8);
…
```

### [CPT-09] Découper

Garde la zone choisie et y fond les retouches.

`crates/shade-core/src/snip.rs` ligne 264

```rust
pub fn cut(&self, a: Area, marks: &mut [Mark]) -> Option<Shot> {
    let a = a.meet(self.room())?;
    let mut f = Frame::new(a.w, a.h);
    for (row, y) in f.px.chunks_exact_mut(a.w as usize).zip(a.y..) {
        let o = (y * self.w + a.x) as usize;
        row.copy_from_slice(&self.px[o..o + a.w as usize]);
    }
    marks.iter_mut().for_each(|m| m.draw(&mut f, (a.x, a.y), self));
    Some(Shot { w: a.w, h: a.h, px: f.px })
}
```

### [CPT-10] Miniature

Réduction par moyenne, pour la note.

`crates/shade-core/src/snip.rs` ligne 276

```rust
pub fn small(&self, w: u32, h: u32) -> Option<Pixmap> {
    let k = (w as f32 / self.w as f32).min(h as f32 / self.h as f32).min(1.0);
    let (tw, th) = (((self.w as f32 * k) as i32).max(1), ((self.h as f32 * k) as i32).max(1));
    let mut o = Pixmap::new(tw as u32, th as u32)?;
    for (n, p) in o.pixels_mut().iter_mut().enumerate() {
        let (x, y) = (n as i32 % tw, n as i32 / tw);
        let (x0, y0) = (x * self.w / tw, y * self.h / th);
        let (x1, y1) = (((x + 1) * self.w / tw).max(x0 + 1), ((y + 1) * self.h / th).max(y0 + 1));
        let c = self.average(Area::new(x0, y0, x1 - x0, y1 - y0));
        *p = PremultipliedColorU8::from_rgba(c.r, c.g, c.b, 255)?;
    }
    Some(o)
…
```

### [CPT-11] PNG

Image sans perte pour le fichier.

`crates/shade-core/src/snip.rs` ligne 291

```rust
pub fn png(&self) -> Option<Vec<u8>> {
    let mut o = Pixmap::new(self.w as u32, self.h as u32)?;
    for (d, p) in o.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(&self.px) {
        *d = [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255];
    }
    o.encode_png().ok()
}
```

### [CPT-12] Format du presse-papiers

Image Windows non compressée, lue par toutes les applications.

`crates/shade-core/src/snip.rs` ligne 300

```rust
pub fn dib(&self) -> Vec<u8> {
    let mut v = Vec::with_capacity(40 + self.px.len() * 4);
    v.extend(40u32.to_le_bytes());
    v.extend(self.w.to_le_bytes());
    v.extend(self.h.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(32u16.to_le_bytes());
    v.extend([0; 24]);
    for row in self.px.chunks_exact(self.w as usize).rev() {
        v.extend(row.iter().flat_map(|p| (p | 0xFF00_0000).to_le_bytes()));
    }
    v
…
```

### [CPT-13] Place des outils

Sous la zone, au-dessus, ou dedans s’il n’y a pas de place.

`crates/shade-core/src/snip.rs` ligne 316

```rust
pub fn bar_spot(a: Area, room: Area, w: i32, h: i32, gap: i32) -> Area {
    let x = a.right() - w;
    let y = if a.bottom() + gap + h <= room.bottom() - gap {
        a.bottom() + gap
    } else if a.y - gap - h >= room.y + gap {
        a.y - gap - h
    } else {
        a.bottom() - gap - h
    };
    Area { x, y, w, h }.within(room.grow(-gap))
}
```


## CAP

Capture d’écran

### [CAP-01] Façons de capturer

Au choix, fenêtre active, ou tous les écrans.

`crates/shade-win/src/capture/mod.rs` ligne 32

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Choose,
    Window,
    Screens,
}
```

### [CAP-02] Écoute de la touche

Fil à part. Le raccourci de Windows complète l’écoute quand une fenêtre d’administrateur est devant.

`crates/shade-win/src/capture/mod.rs` ligne 61

```rust
pub fn watch() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    ON.store(look::config().captures.touche, Ordering::Relaxed);
    if !STARTED.swap(true, Ordering::Relaxed) {
        std::thread::spawn(listen);
    } else {
        let _ = unsafe { PostThreadMessageW(KEYS.load(Ordering::Relaxed), TURN, WPARAM(0), LPARAM(0)) };
    }
}
```

### [CAP-03] Impr. écran

Garde la touche pour SHADE. Ctrl et Maj la laissent aux autres applications.

`crates/shade-win/src/capture/mod.rs` ligne 103

```rust
unsafe extern "system" fn keyboard(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let i = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
    if n == HC_ACTION as i32 && i.vkCode == VK_SNAPSHOT.0 as u32 && ON.load(Ordering::Relaxed) {
        let held = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
        if !held(VK_CONTROL) && !held(VK_SHIFT) {
            if matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
                nudge();
                start(if held(VK_LWIN) || held(VK_RWIN) {
                    Mode::Screens
                } else if held(VK_MENU) {
                    Mode::Window
                } else {
…
```

### [CAP-04] Touche neutre

Évite que Windows ouvre son menu, ou celui de la fenêtre, quand Alt ou Windows est relâchée.

`crates/shade-win/src/capture/mod.rs` ligne 125

```rust
pub fn nudge() {
    let v = [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP]
        .map(|f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, ..Default::default() } } });
    unsafe { SendInput(&v, size_of::<INPUT>() as i32) };
}
```

### [CAP-05] Capturer

Une seule capture à la fois. L’écran est figé avant d’afficher quoi que ce soit.

`crates/shade-win/src/capture/mod.rs` ligne 132

```rust
pub fn start(mode: Mode) {
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let _ = unsafe { OleInitialize(None) };
        note::hide();
        let done = scene().map(|s| take(s, mode));
        BUSY.store(false, Ordering::SeqCst);
        match done {
            Ok(Some((shot, m))) => note::finish(shot, &m),
            Ok(None) => {}
…
```

### [CAP-06] Scène

Image de tous les écrans et cadres des fenêtres au même moment.

`crates/shade-win/src/capture/mod.rs` ligne 162

```rust
fn scene() -> Result<Scene> {
    let monitors = screen::monitors();
    if monitors.is_empty() {
        return Err(Error::from_thread());
    }
    unsafe {
        let _ = DwmFlush();
        let [x, y, w, h] = [SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN].map(|m| GetSystemMetrics(m));
        let shot = grab(x, y, w, h)?;
        let mut s = Scene { shot, origin: (x, y), monitors, windows: Vec::new() };
        let mut v: Vec<RECT> = Vec::new();
        let _ = EnumWindows(Some(each), LPARAM(&raw mut v as isize));
…
```

### [CAP-07] Fenêtres à proposer

Écarte les fenêtres cachées, réduites ou traversées par la souris.

`crates/shade-win/src/capture/mod.rs` ligne 187

```rust
fn visible(h: HWND) -> bool {
    unsafe {
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
        IsWindowVisible(h).as_bool()
            && !IsIconic(h).as_bool()
            && cloaked == 0
            && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 == 0
            && !matches!(class(h).as_str(), "Progman" | "WorkerW" | "ShadePlan")
    }
}
```

### [CAP-08] Copie de l’écran

Lecture par Windows, sans rien injecter dans les autres programmes.

`crates/shade-win/src/capture/mod.rs` ligne 210

```rust
fn grab(x: i32, y: i32, w: i32, h: i32) -> Result<Shot> {
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
…
```

### [CAP-09] Dossier

Celui des réglages, sinon « Captures d’écran » de Windows.

`crates/shade-win/src/capture/mod.rs` ligne 242

```rust
pub fn folder() -> Option<PathBuf> {
    let d = look::config().captures.dossier;
    if !d.is_empty() {
        return Some(d.into());
    }
    [FOLDERID_Screenshots, FOLDERID_Pictures].iter().find_map(|id| unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_CREATE, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0.cast()));
        s.map(PathBuf::from)
    })
}
```

### [CAP-10] Enregistrer

Nom daté ; un fichier existant n’est jamais remplacé.

`crates/shade-win/src/capture/mod.rs` ligne 256

```rust
fn save(shot: &Shot) -> std::io::Result<PathBuf> {
    let err = |t: &str| std::io::Error::other(t.to_string());
    let png = shot.png().ok_or_else(|| err("image trop grande"))?;
    let dir = folder().ok_or_else(|| err("dossier des captures introuvable"))?;
    std::fs::create_dir_all(&dir)?;
    let t = unsafe { GetLocalTime() };
    let name = format!("Capture {}-{:02}-{:02} {:02}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond);
    for n in 1..1000 {
        let p = dir.join(if n == 1 { format!("{name}.png") } else { format!("{name} ({n}).png") });
        match std::fs::File::create_new(&p) {
            Ok(mut f) => {
                std::io::Write::write_all(&mut f, &png)?;
…
```


## CAZ

Choix de la zone à capturer

### [CAZ-01] Étapes

Chercher, tracer, garder, ajuster, dessiner.

`crates/shade-win/src/capture/choix.rs` ligne 41

```rust
enum Step {
    Seek(Option<Area>),
    Press(Spot, Option<Area>),
    Trace(Spot),
    Keep,
    Pull(Spot, Area, Grip),
    Draw,
}
```

### [CAZ-02] Choisir

Affiche l’image figée sur tous les écrans jusqu’à la validation ou l’annulation.

`crates/shade-win/src/capture/choix.rs` ligne 76

```rust
pub fn pick(scene: Scene) -> Option<(Shot, Monitor)> {
    let c = look::config();
    let (x, y) = scene.origin;
    let (w, h) = (scene.shot.w, scene.shot.h);
    let mut at = POINT::default();
    let hwnd = unsafe {
        let class = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None).ok()?.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
…
```

### [CAZ-03] Messages de la fenêtre

Le dessin est demandé après chaque message, une fois l’état rendu.

`crates/shade-win/src/capture/choix.rs` ligne 142

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as i32, (l.0 >> 16) as i16 as i32);
    match m {
        WM_PAINT => {
            if with(Pick::paint).is_none() {
                let _ = unsafe { ValidateRect(Some(h), None) };
            }
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_DPICHANGED => {}
        WM_SETCURSOR if l.0 as u32 & 0xFFFF == HTCLIENT => {
            with(|p| p.point());
…
```

### [CAZ-04] Fenêtre visée

Première fenêtre sous la souris, sinon l’écran entier.

`crates/shade-win/src/capture/choix.rs` ligne 202

```rust
fn aim(&self) -> Option<Area> {
    self.scene.windows.iter().find(|a| a.has(self.mouse)).copied().or_else(|| self.screen())
}
```

### [CAZ-05] Outils

Boutons affichés quand la zone est choisie.

`crates/shade-win/src/capture/choix.rs` ligne 218

```rust
fn bar(&self) -> Option<Area> {
    let a = self.area.filter(|_| matches!(self.step, Step::Keep))?;
    let k = self.k();
    let m = self.scene.area(&self.scene.monitor((a.right() - 1, a.bottom() - 1)).work);
    Some(bar_spot(a, m, ((BAR.len() as f32 * 38.0 + 12.0) * k) as i32, (46.0 * k) as i32, (10.0 * k) as i32))
}
```

### [CAZ-06] Redessiner le nécessaire

Limite le dessin à l’ancienne et à la nouvelle zone.

`crates/shade-win/src/capture/choix.rs` ligne 257

```rust
fn change(&mut self, f: impl FnOnce(&mut Self)) {
    let old = self.trace();
    let was = self.stamp();
    f(self);
    if self.stamp() == was {
        return;
    }
    let a = old.join(self.trace()).grow(2);
    let r = RECT { left: a.x, top: a.y, right: a.right(), bottom: a.bottom() };
    let _ = unsafe { InvalidateRect(Some(self.hwnd), Some(&r), false) };
}
```

### [CAZ-07] Souris

Suit la zone, le trait ou la poignée.

`crates/shade-win/src/capture/choix.rs` ligne 288

```rust
fn motion(&mut self, p: Spot) {
    self.mouse = p;
    let room = self.scene.shot.room();
    let slack = (4.0 * self.k()) as i32;
    match self.step {
        Step::Seek(_) => self.step = Step::Seek(self.aim()),
        Step::Press(from, _) if (p.0 - from.0).abs().max((p.1 - from.1).abs()) > slack => self.step = Step::Trace(from),
        Step::Draw => {
            let p = self.area.map_or(p, |a| a.clamp(p));
            if let Some(m) = self.marks.last_mut() {
                m.extend(p);
            }
…
```

### [CAZ-08] Boutons de la souris

Un clic prend la fenêtre visée, un glissement trace une zone.

`crates/shade-win/src/capture/choix.rs` ligne 311

```rust
fn down(&mut self, p: Spot) {
    self.mouse = p;
    match self.step {
        Step::Seek(_) => self.step = Step::Press(p, self.aim()),
        Step::Keep if self.under(p).is_some() => {}
        Step::Keep => {
            let Some(a) = self.area else { return };
            let k = self.k();
            if let Some(t) = self.tool.filter(|_| a.has(p)) {
                self.marks.push(Mark::new(t, p, (3.5 * k).round(), self.accent));
                self.step = Step::Draw;
            } else if let Some(g) = grip(a, p, (8.0 * k) as i32) {
…
```

### [CAZ-09] Clavier

Espace, A, Entrée, Ctrl+C, Ctrl+Z, flèches et Échap.

`crates/shade-win/src/capture/choix.rs` ligne 381

```rust
fn key(&mut self, k: VIRTUAL_KEY) {
    let (ctrl, shift) = (held(VK_CONTROL), held(VK_SHIFT));
    let seek = matches!(self.step, Step::Seek(_));
    match k {
        VK_ESCAPE => self.done = Some(false),
        VK_SPACE if seek => {
            if let Some(a) = self.screen() {
                self.keep(a);
            }
        }
        VK_A if seek => self.keep(self.scene.shot.room()),
        _ if !matches!(self.step, Step::Keep) => {}
…
```

### [CAZ-10] Pointeur

Forme selon ce qui est sous la souris.

`crates/shade-win/src/capture/choix.rs` ligne 415

```rust
fn point(&self) {
    let shape = match (self.area, &self.step) {
        (Some(_), Step::Keep) if self.under(self.mouse).is_some() => IDC_HAND,
        (Some(a), Step::Keep) if self.tool.is_some() && a.has(self.mouse) => IDC_CROSS,
        (Some(a), Step::Keep) => match grip(a, self.mouse, (8.0 * self.k()) as i32) {
            Some(Grip { x: 0, y: 0 }) => IDC_SIZEALL,
            Some(Grip { x: _, y: 0 }) => IDC_SIZEWE,
            Some(Grip { x: 0, y: _ }) => IDC_SIZENS,
            Some(Grip { x, y }) if x == y => IDC_SIZENWSE,
            Some(_) => IDC_SIZENESW,
            None => IDC_CROSS,
        },
…
```

### [CAZ-11] Affichage

Envoie à l’écran la seule partie redessinée.

`crates/shade-win/src/capture/choix.rs` ligne 433

```rust
fn paint(&mut self) {
    let mut ps = PAINTSTRUCT::default();
    unsafe {
        let dc = BeginPaint(self.hwnd, &mut ps);
        let r = ps.rcPaint;
        if let Some(a) = Area::new(r.left, r.top, r.right - r.left, r.bottom - r.top).meet(self.scene.shot.room()) {
            self.draw(a);
            let i = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: self.frame.w,
                    biHeight: -a.h,
…
```

### [CAZ-12] Dessin

Image assombrie, zone claire, retouches, poignées et outils.

`crates/shade-win/src/capture/choix.rs` ligne 459

```rust
fn draw(&mut self, a: Area) {
    let lit = self.lit();
    let copy = |f: &mut Frame, from: &[u32], a: Area| {
        for y in a.y..a.bottom() {
            let o = (y * f.w + a.x) as usize;
            f.px[o..o + a.w as usize].copy_from_slice(&from[o..o + a.w as usize]);
        }
    };
    copy(&mut self.frame, &self.dark, a);
    let k = self.k();
    if let Some(l) = lit {
        if let Some(both) = l.meet(a) {
…
```


## CAN

Note après une capture

### [CAN-01] Cacher la note

Avant une nouvelle capture, pour qu’elle n’y figure pas.

`crates/shade-win/src/capture/note.rs` ligne 66

```rust
pub fn hide() {
    let h = NOTE.load(Ordering::SeqCst);
    if h != 0 {
        unsafe {
            SendMessageTimeoutW(HWND(h as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 300, None);
            let _ = DwmFlush();
            let _ = DwmFlush();
        }
    }
}
```

### [CAN-02] Copier l’image

Réessaie pendant un court instant si une autre application tient le presse-papiers.

`crates/shade-win/src/capture/note.rs` ligne 78

```rust
fn copy(owner: HWND, s: &Shot) -> bool {
    let bytes = s.dib();
    for _ in 0..12 {
        unsafe {
            if OpenClipboard(Some(owner)).is_ok() {
                let _ = EmptyClipboard();
                let r = clip::global(&bytes).and_then(|g| SetClipboardData(CF_DIB.0 as u32, Some(HANDLE(g.0))));
                let _ = CloseClipboard();
                return r.is_ok();
            }
        }
        std::thread::sleep(Duration::from_millis(25));
…
```

### [CAN-03] Terminer

Copie tout de suite, puis enregistre sur un autre fil.

`crates/shade-win/src/capture/note.rs` ligne 95

```rust
pub fn finish(shot: Shot, m: &Monitor) {
    let c = look::config();
    let Some(mut n) = Note::new(&shot, m) else { return };
    let h = n.panel.hwnd;
    n.copied = c.captures.copier && copy(h, &shot);
    n.waits = c.captures.enregistrer;
    let failed = c.captures.copier && !n.copied;
    n.draw();
    n.panel.show(true);
    NOTE.store(h.0 as isize, Ordering::SeqCst);
    IT.with(|i| *i.borrow_mut() = Some(n));
    if c.captures.enregistrer {
…
```

### [CAN-04] Messages de la note

Se ferme seule, sauf si la souris est dessus.

`crates/shade-win/src/capture/note.rs` ligne 144

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    match m {
        SAVED => {
            let p = unsafe { Box::from_raw(l.0 as *mut PathBuf) };
            with(|n| {
                n.path = Some(*p);
                n.waits = false;
                n.draw();
            });
        }
        WM_MOUSEMOVE => {
…
```

### [CAN-05] Dessin de la note

Miniature, état et boutons.

`crates/shade-win/src/capture/note.rs` ligne 238

```rust
fn draw(&mut self) {
    let k = self.monitor.dpi;
    let glass = look::config().verre;
    let ink = if text_is_dark(&glass, self.back.as_deref()) { Color::INK } else { Color::WHITE };
    let tall = self.thumb.as_ref().map_or(0.0, |t| t.height() as f32);
    let (w, h) = (300.0 * k, tall + 78.0 * k);
    let a = self.monitor.work;
    let at = [a.right - (w + 16.0 * k) as i32, a.bottom - (h + 16.0 * k) as i32, w as i32, h as i32];
    let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &glass, k, turn: 0 };
    self.panel.begin(at, glass.arrondi.min(18.0) * k, &skin);
    let (f, b) = (&mut self.panel.frame, &mut self.brush);
    self.hits.clear();
…
```


## CFG

Réglages (shade-core)

### [CFG-01] Erreur de réglages

Erreur de lecture, d’écriture ou de format du fichier de réglages.

`crates/shade-core/src/config.rs` ligne 11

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

`crates/shade-core/src/config.rs` ligne 20

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    Monolith,
    Orbit,
    Filament,
    Capsule,
    Pellicule,
}
```

### [CFG-03] Module

Liste des modules disponibles, avec leur nom affiché et leurs variantes.

`crates/shade-core/src/config.rs` ligne 45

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

`crates/shade-core/src/config.rs` ligne 121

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
    pub fond: Option<bool>,
    #[serde(default)]
…
```

### [CFG-05] Verre

Réglages du verre : teinte, accent, dureté, flou et arrondi.

`crates/shade-core/src/config.rs` ligne 172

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

`crates/shade-core/src/config.rs` ligne 212

```rust
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Weather {
    pub ville: String,
}
```

### [CFG-07] Flux RSS

Adresses des flux et fréquence. Vide : aucune requête.

`crates/shade-core/src/config.rs` ligne 219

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

`crates/shade-core/src/config.rs` ligne 233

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

`crates/shade-core/src/config.rs` ligne 264

```rust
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
…
```

### [CFG-10] Assainissement

Ramène chaque valeur dans ses bornes, écarte les adresses et codes invalides et ajoute les modules manquants (masqués).

`crates/shade-core/src/config.rs` ligne 315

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
    self.bourse.valeurs.iter_mut().for_each(|s| *s = to_symbol(s));
    self.bourse.valeurs.retain(|s| is_symbol(s));
…
```

### [CFG-11] Lecture

Lit les réglages ; un fichier absent donne les valeurs par défaut.

`crates/shade-core/src/config.rs` ligne 352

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

`crates/shade-core/src/config.rs` ligne 361

```rust
pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
    write_json(self, path)
}
```

### [CFG-13] Adresse web

N’accepte que http et https, sans espace ni caractère de contrôle.

`crates/shade-core/src/config.rs` ligne 416

```rust
pub fn is_web_url(u: &str) -> bool {
    let rest = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://"));
    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/')) && u.len() < 2048 && u.chars().all(|c| !c.is_control() && c != ' ' && c != '"')
}
```

### [CFG-14] Code de valeur

N’accepte que les caractères d’un code boursier.

`crates/shade-core/src/config.rs` ligne 447

```rust
pub fn is_symbol(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.chars().all(|c| c.is_ascii_alphanumeric() || ".-=^".contains(c))
}
```

### [CFG-15] Couleurs proposées

Accents et teintes proposés dans les menus de toutes les applications.

`crates/shade-core/src/config.rs` ligne 190

```rust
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
```

### [CFG-16] Écriture d’un réglage

Écrit un fichier temporaire puis le renomme, pour ne jamais laisser de réglages à moitié écrits.

`crates/shade-core/src/config.rs` ligne 405

```rust
pub fn write_json<T: Serialize>(v: &T, path: &Path) -> Result<(), ConfigError> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string_pretty(v)?)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
```

### [CFG-18] Réglages des captures

Touche, retouche, presse-papiers, fichier et dossier. Si rien n’est enregistré, la copie reste active.

`crates/shade-core/src/config.rs` ligne 247

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snips {
    pub touche: bool,
    pub retouche: bool,
    pub copier: bool,
    pub enregistrer: bool,
    pub dossier: String,
}
```

### [CFG-19] Changement de style

Remet les modules en place et apporte la police du style, sauf si l’utilisateur en a choisi une autre.

`crates/shade-core/src/config.rs` ligne 392

```rust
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
```

### [CFG-20] Module sans fond

Le choix du module passe avant le choix général, qui passe avant celui du style.

`crates/shade-core/src/config.rs` ligne 387

```rust
pub fn bare(&self, p: &Placement) -> bool {
    !p.fond.or(self.fond).unwrap_or(self.style_of(p) != Style::Filament)
}
```

### [CFG-21] Devises en clair

EUR/PLN, ou les signes des monnaies, traduits vers le code attendu par la source des cours, et l’inverse à l’affichage.

`crates/shade-core/src/config.rs` ligne 422

```rust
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
…
```

### [CFG-22] Emplacement retenu

Écran et position d’un module pour un style.

`crates/shade-core/src/config.rs` ligne 141

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub ecran: Option<String>,
    pub position: (f32, f32),
}
```

### [CFG-23] Passage d’un style à l’autre

Retient l’emplacement du style quitté et reprend celui du style choisi.

`crates/shade-core/src/config.rs` ligne 157

```rust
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
```

### [CFG-24] Style et emplacement d’un module

Changement de style d’un seul module, et remise en place automatique pour le style en cours.

`crates/shade-core/src/config.rs` ligne 370

```rust
pub fn dress(&mut self, i: usize, s: Option<Style>) {
    let base = self.style;
    if let Some(p) = self.modules.get_mut(i) {
        let from = std::mem::replace(&mut p.style, s).unwrap_or(base);
        p.swap(from, s.unwrap_or(base));
    }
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

`crates/shade-core/src/paint.rs` ligne 51

```rust
#[derive(Debug, Error)]
pub enum FontError {
    #[error("police illisible : {0}")]
    Parse(#[from] ttf_parser::FaceParsingError),
}
```

### [PNT-03] Glyphe

Contour d’un caractère et sa largeur, pour une taille de 1.

`crates/shade-core/src/paint.rs` ligne 58

```rust
struct Glyph {
    path: Option<Path>,
    advance: f32,
}
```

### [PNT-04] Police

Police chargée, avec ses deux graisses et un cache de contours.

`crates/shade-core/src/paint.rs` ligne 66

```rust
pub struct Font {
    pub name: String,
    data: Vec<u8>,
    strong: Option<Vec<u8>>,
    more: Vec<Vec<u8>>,
    find: Option<Finder>,
    dots: bool,
    weights: [f32; 2],
    scale: f32,
    pub thin: bool,
    cache: HashMap<(char, bool, bool), Glyph>,
}
```

### [PNT-05] Chargement d’une police

Vérifie la police puis calcule un facteur d’échelle pour qu’elle occupe la même largeur que la police de référence.

`crates/shade-core/src/paint.rs` ligne 109

```rust
pub fn from_bytes(data: Vec<u8>, weights: [f32; 2]) -> Result<Self, FontError> {
    Face::parse(&data, 0)?;
    let mut f = Self {
        name: String::new(),
        data,
        strong: None,
        more: Vec::new(),
        find: None,
        dots: false,
        weights,
        scale: 1.0,
        thin: false,
…
```

### [PNT-06] Ajustement du texte

Taille réelle d’un texte : réduite si le texte dépasse la place prévue par la maquette.

`crates/shade-core/src/paint.rs` ligne 217

```rust
pub fn fit(&mut self, t: &str, size: f32, bold: bool) -> (f32, f32) {
    let w = self.raw_width(t, bold);
    let room = t.chars().count().max(2) as f32 * ADVANCE * size * 1.04;
    let s = size * self.scale;
    let s = if w * s > room && w > 0.0 { room / w } else { s };
    (s, w * s)
}
```

### [PNT-07] Alignement

Alignement horizontal du texte.

`crates/shade-core/src/paint.rs` ligne 227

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

`crates/shade-core/src/paint.rs` ligne 235

```rust
pub struct Canvas<'a> {
    pub pix: &'a mut Pixmap,
    pub font: &'a mut Font,
    pub t: Transform,
}
```

### [PNT-09] Arc

Arc de cercle tracé avec des courbes de Bézier, en degrés, 0 à droite et sens horaire.

`crates/shade-core/src/paint.rs` ligne 270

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

`crates/shade-core/src/paint.rs` ligne 308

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

`crates/shade-core/src/paint.rs` ligne 326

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

`crates/shade-core/src/paint.rs` ligne 357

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

`crates/shade-core/src/paint.rs` ligne 375

```rust
pub(crate) fn parse_icon(d: &str) -> Option<Path> {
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

### [PNT-14] Police de secours

Fonction appelée quand un caractère manque, pour ne charger une police de Windows que si elle est utile.

`crates/shade-core/src/paint.rs` ligne 166

```rust
pub fn with_fallback(mut self, find: Finder) -> Self {
    self.find = Some(find);
    self
}
```

### [PNT-15] Point

Deux-points et point de la police pixel dessinés avec des points ronds.

`crates/shade-core/src/paint.rs` ligne 172

```rust
fn dot(c: char) -> Option<Glyph> {
    let mut b = PathBuilder::new();
    for y in if c == ':' { &[-0.07f32, -0.42][..] } else { &[-0.07][..] } {
        b.push_circle(0.3, *y, 0.075);
    }
    Some(Glyph { path: b.finish(), advance: ADVANCE })
}
```

### [PNT-16] Famille de police

Police normale et sa version grasse dans deux fichiers.

`crates/shade-core/src/paint.rs` ligne 132

```rust
pub fn family(plain: Vec<u8>, strong: Option<Vec<u8>>) -> Result<Self, FontError> {
    let mut f = Self::from_bytes(plain, [400.0, 700.0])?;
    f.strong = strong.filter(|d| Face::parse(d, 0).is_ok());
    f.cache.clear();
    Ok(f)
}
```

### [PNT-17] Image posée au point

Dessine une image déjà à la bonne taille, sans la déformer.

`crates/shade-core/src/paint.rs` ligne 347

```rust
impl Canvas<'_> {
    pub fn sprite(&mut self, img: &Pixmap, x: f32, y: f32, off: (i8, i8), of: f32, glow: u8) {
        let (k, half, u) = (self.t.sx, img.height() as f32 / 2.0, img.height() as f32 / of);
        let at = |v: f32, o: i8| (v * k - half + o as f32 * u).round() as i32;
        let p = PixmapPaint { opacity: glow as f32 / 255.0, ..Default::default() };
        self.pix.draw_pixmap(at(x, off.0), at(y, off.1), img.as_ref(), &p, Transform::identity(), None);
    }
}
```

### [PNT-18] Source Sans 3

Troisième police fournie avec SHADE, sous licence libre OFL.

`crates/shade-core/src/paint.rs` ligne 151

```rust
pub fn source() -> Result<Self, FontError> {
    Self::from_bytes(SOURCE.to_vec(), [400.0, 700.0])
}
```


## GLS

Verre (shade-core)

### [GLS-01] Forme

Forme d’un module : dalle ou cercle.

`crates/shade-core/src/glass.rs` ligne 7

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Tile { x: f32, y: f32, w: f32, h: f32 },
    Disc { x: f32, y: f32, r: f32 },
}
```

### [GLS-02] Fond flouté

Fond d’écran d’un écran, réduit et flouté une seule fois puis partagé par tous les modules.

`crates/shade-core/src/glass.rs` ligne 23

```rust
pub struct Backdrop {
    pix: Pixmap,
    factor: f32,
}
```

### [GLS-03] Facteur de réduction

Un fond flouté est gardé au quart de sa taille, donc seize fois moins de mémoire. Sans flou, la taille réelle est conservée.

`crates/shade-core/src/glass.rs` ligne 30

```rust
pub fn factor_for(blur: f32) -> u32 {
    if blur >= 8.0 { 4 } else { 1 }
}
```

### [GLS-04] Flou

Trois passes de flou par moyenne, proches d’un flou gaussien.

`crates/shade-core/src/glass.rs` ligne 136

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

`crates/shade-core/src/glass.rs` ligne 149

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

`crates/shade-core/src/glass.rs` ligne 166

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

`crates/shade-core/src/glass.rs` ligne 194

```rust
pub fn text_is_dark(g: &Glass, back: Option<&Backdrop>) -> bool {
    let tint = Color::hex(&g.teinte).unwrap_or(Color::INK);
    let (Some(b), true) = (back, g.actif) else { return tint.luminance() > 0.3 };
    let (m, k) = (b.average(), g.durete / 100.0);
    let mix = |a: u8, c: u8| (a as f32 * k + c as f32 * (1.0 - k)) as u8;
    Color { r: mix(tint.r, m.r), g: mix(tint.g, m.g), b: mix(tint.b, m.b), a: 1.0 }.luminance() > 0.3
}
```

### [GLS-08] Fond d’une fenêtre

Agrandit le fond flouté et ajoute la teinte, pour une fenêtre entière.

`crates/shade-core/src/glass.rs` ligne 40

```rust
pub fn cover(&self, f: &mut Frame, origin: (i32, i32), tint: Color, hard: f32) {
    let k = self.factor as i32;
    let (w, h) = (self.pix.width() as i32, self.pix.height() as i32);
    let src: &[[u8; 4]] = self.pix.data().as_chunks::<4>().0;
    let a = (hard.clamp(0.0, 1.0) * 256.0) as u32;
    let add = [tint.r as u32 * a, tint.g as u32 * a, tint.b as u32 * a];
    let keep = 256 - a;
    let at = |v: i32, n: i32| {
        let q = (v * 256 + 128) / k - 128;
        let i = q.div_euclid(256);
        (i.clamp(0, n - 1), (i + 1).clamp(0, n - 1), q.rem_euclid(256) as u32)
    };
…
```

### [GLS-09] Couleur sous une zone

Moyenne de l’image derrière un rectangle de l’écran.

`crates/shade-core/src/glass.rs` ligne 75

```rust
pub fn under(&self, (x, y, w, h): (f32, f32, f32, f32)) -> Color {
    let at = |v: f32, n: u32| ((v / self.factor).max(0.0) as u32).min(n);
    let (pw, ph) = (self.pix.width(), self.pix.height());
    let (x0, y0) = (at(x, pw - 1), at(y, ph - 1));
    self.mean(x0, y0, at(x + w, pw).max(x0 + 1), at(y + h, ph).max(y0 + 1))
}
```

### [GLS-10] Halo d’un module sans fond

Ombre douce sous un texte clair, lueur sous un texte sombre, tirée du dessin lui-même.

`crates/shade-core/src/glass.rs` ligne 95

```rust
pub fn halo(pix: &mut Pixmap, ink: Color, scale: f32) {
    let (w, h) = (pix.width() as usize, pix.height() as usize);
    let (r, down) = ((1.6 * scale).round().max(1.0) as usize, scale.round().max(1.0) as usize);
    let light = ink.luminance() > 0.5;
    let (tone, force) = if light { (0.0, 1.5) } else { (255.0, 0.35) };
    let mut a: Vec<u8> = pix.pixels().iter().map(|p| p.alpha().saturating_sub(1)).collect();
    let mut tmp = vec![0u8; a.len()];
    for _ in 0..2 {
        thin_pass(&a, &mut tmp, w, h, 1, w, r);
        thin_pass(&tmp, &mut a, h, w, w, 1, r);
    }
    for (i, p) in pix.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
…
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
    #[serde(default)]
    pub timezone: String,
}
```

### [FLX-08] Lecture de la météo

Lit la réponse d’Open-Meteo.

`crates/shade-core/src/feeds.rs` ligne 251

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

`crates/shade-core/src/feeds.rs` ligne 267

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

`crates/shade-core/src/feeds.rs` ligne 277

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

`crates/shade-core/src/feeds.rs` ligne 326

```rust
pub fn parse_quote(json: &[u8]) -> Result<Quote, FeedError> {
    let c: Chart = serde_json::from_slice(json)?;
    let r = c.chart.result.and_then(|r| r.into_iter().next()).ok_or(FeedError::Empty)?;
    let base = r.meta.chart_previous_close.filter(|b| *b > 0.0).unwrap_or(r.meta.regular_market_price);
    Ok(Quote {
        change: if base > 0.0 { (r.meta.regular_market_price / base - 1.0) * 100.0 } else { 0.0 },
        symbol: crate::config::from_symbol(&r.meta.symbol),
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

`crates/shade-core/src/layout.rs` ligne 4

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub w: f32,
    pub h: f32,
}
```

### [LAY-02] Élément

Module à placer, avec son style et sa taille.

`crates/shade-core/src/layout.rs` ligne 11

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

`crates/shade-core/src/layout.rs` ligne 20

```rust
pub fn arrange(area: Area, items: &[Item]) -> Vec<(f32, f32)> {
    let mut out = vec![(0.0, 0.0); items.len()];
    let of = |s: Style| (0..items.len()).filter(|i| items[*i].style == s).collect::<Vec<usize>>();
    monolith(area, items, &of(Style::Monolith), &mut out);
    orbit(area, items, &of(Style::Orbit), &mut out);
    monolith(area, items, &of(Style::Pellicule), &mut out);
    let left = |i: &usize| matches!(items[*i].kind, Kind::Clock | Kind::System | Kind::Disk | Kind::Usage | Kind::Sites);
    let (a, b): (Vec<usize>, Vec<usize>) = of(Style::Filament).into_iter().partition(left);
    let icons = 102.0 * a.first().map_or(1.0, |i| (items[*i].w / size(items[*i].kind, Style::Filament, 1).0).max(1.0));
    columns(area, items, &a, (icons, 10.0, 4.0), false, &mut out);
    columns(area, items, &b, (26.0, 10.0, 4.0), true, &mut out);
    capsule(area, items, &of(Style::Capsule), &mut out);
…
```

### [LAY-04] Placement Monolith

Dalles jointives en bas de l’écran, sur plusieurs rangées si besoin ; micro à gauche et volume à droite.

`crates/shade-core/src/layout.rs` ligne 36

```rust
fn monolith(area: Area, items: &[Item], ids: &[usize], out: &mut [(f32, f32)]) {
    let film = ids.first().is_some_and(|i| items[*i].style == Style::Pellicule);
    let side = |k: Kind| !film && matches!(k, Kind::Mic | Kind::Volume);
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut used = f32::MAX;
    for &i in ids.iter().filter(|i| !side(items[**i].kind)) {
        if used + items[i].w > area.w + 1.0 {
            rows.push(Vec::new());
            used = 0.0;
        }
        if let Some(r) = rows.last_mut() {
            r.push(i);
…
```

### [LAY-05] Placement Orbit

Cercles le long des bords de l’écran.

`crates/shade-core/src/layout.rs` ligne 68

```rust
fn orbit(area: Area, items: &[Item], ids: &[usize], out: &mut [(f32, f32)]) {
    let gap = 6.0;
    let disc = ids.iter().map(|i| items[*i].w.min(items[*i].h)).fold(f32::MAX, f32::min);
    let disks = ids.iter().map(|i| items[*i]).find(|t| t.kind == Kind::Disk);
    let floor = |x: f32| disks.filter(|t| x < (area.w + t.w) / 2.0 + gap).map_or(area.h, |t| area.h - t.h - 2.0 * gap);
    let (mut right, mut down, mut left) = (area.w, None, gap);
    for &i in ids {
        let it = items[i];
        match it.kind {
            Kind::Clock => out[i] = (gap, gap),
            Kind::System => {
                left = gap + it.w + gap;
…
```

### [LAY-06] Aimant

Colle un module au bord de l’écran ou d’un autre module proche.

`crates/shade-core/src/layout.rs` ligne 137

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

### [LAY-07] Colonnes

Modules empilés depuis un bord, avec une nouvelle colonne quand la hauteur manque. Le style Filament laisse la place des icônes du bureau à gauche.

`crates/shade-core/src/layout.rs` ligne 98

```rust
fn columns(area: Area, items: &[Item], ids: &[usize], (margin, top, gap): (f32, f32, f32), right: bool, out: &mut [(f32, f32)]) {
    let (mut edge, mut y, mut wide) = (margin, top, 0.0f32);
    for &i in ids {
        let it = items[i];
        if y > top && y + it.h > area.h - 8.0 {
            (edge, y, wide) = (edge + wide + gap, top, 0.0);
        }
        out[i] = (if right { area.w - edge - it.w } else { edge }.clamp(0.0, (area.w - it.w).max(0.0)), y);
        (y, wide) = (y + it.h + gap, wide.max(it.w));
    }
}
```

### [LAY-08] Placement Capsule

Une rangée centrée en haut, le reste en colonne à droite.

`crates/shade-core/src/layout.rs` ligne 111

```rust
fn capsule(area: Area, items: &[Item], ids: &[usize], out: &mut [(f32, f32)]) {
    let gap = 10.0;
    let (head, rest): (Vec<usize>, Vec<usize>) = ids.iter().partition(|i| matches!(items[**i].kind, Kind::Clock | Kind::System | Kind::Media | Kind::Weather));
    let mut rows: Vec<(f32, Vec<usize>)> = Vec::new();
    for i in head {
        match rows.last_mut() {
            Some((w, r)) if *w + gap + items[i].w <= area.w - 2.0 * gap => {
                *w += gap + items[i].w;
                r.push(i);
            }
            _ => rows.push((items[i].w, vec![i])),
        }
…
```


## MOD

Modules (shade-core)

### [MOD-01] Disque

Nom, occupation et espace libre d’un disque.

`crates/shade-core/src/modules.rs` ligne 25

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

`crates/shade-core/src/modules.rs` ligne 33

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

`crates/shade-core/src/modules.rs` ligne 45

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub progress: f32,
    pub playing: bool,
    pub video: bool,
}
```

### [MOD-04] Donnée distante

Non configurée, en attente, en erreur ou disponible.

`crates/shade-core/src/modules.rs` ligne 55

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

`crates/shade-core/src/modules.rs` ligne 65

```rust
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub now: Moment,
    pub phase: f32,
    pub net_when: Option<Instant>,
    pub cpu: f32,
    pub cpu_name: String,
    pub ram: f32,
    pub ram_text: String,
    pub gpu: Option<f32>,
    pub gpu_name: String,
    pub drives: Vec<Drive>,
…
```

### [MOD-06] Apparence

Couleur du texte, accent et logo.

`crates/shade-core/src/modules.rs` ligne 104

```rust
pub struct Look {
    pub fg: Color,
    pub accent: Color,
    pub bare: bool,
    pub logos: Option<[Pixmap; 2]>,
    pub buddy: Option<Sprites>,
}
```

### [MOD-07] Nombre de cercles

Nombre de cercles d’un module en style Orbit.

`crates/shade-core/src/modules.rs` ligne 137

```rust
pub fn discs(k: Kind, drives: usize) -> usize {
    match k {
        Kind::Clock | Kind::System => 3,
        Kind::Disk => drives.clamp(1, 6),
        Kind::Stocks => drives.clamp(1, 20),
        Kind::Usage | Kind::Moon => 2,
        _ => 1,
    }
}
```

### [MOD-08] Taille

Taille d’un module en unités de maquette.

`crates/shade-core/src/modules.rs` ligne 166

```rust
pub fn size(k: Kind, s: Style, drives: usize) -> (f32, f32) {
    match s {
        Style::Monolith => (
            match k {
                Kind::Clock => 280.0,
                Kind::Disk => 360.0,
                Kind::Sites | Kind::Moon => 330.0,
                Kind::System => 440.0,
                Kind::Rss => 440.0,
                Kind::Stocks => 230.0 * columns(drives, 4),
                Kind::Ip | Kind::Usage | Kind::Buddy => 230.0,
                _ => 200.0,
…
```

### [MOD-09] Formes

Formes de verre d’un module, à l’échelle de l’écran.

`crates/shade-core/src/modules.rs` ligne 223

```rust
pub fn shapes(k: Kind, s: Style, drives: usize, scale: f32) -> Vec<Shape> {
    match s {
        Style::Monolith | Style::Filament => {
            let (w, h) = size(k, s, drives);
            vec![Shape::Tile { x: 0.0, y: 0.0, w: w * scale, h: h * scale }]
        }
        Style::Orbit => (0..discs(k, drives))
            .map(|i| {
                let ((x, y), r) = (orb(k, i), DISC / 2.0);
                Shape::Disc { x: (x + r) * scale, y: (y + r) * scale, r: r * scale }
            })
            .collect(),
…
```

### [MOD-10] Module animé

Modules redessinés en continu quand il y a du son.

`crates/shade-core/src/modules.rs` ligne 274

```rust
pub fn animated(k: Kind) -> bool {
    matches!(k, Kind::Media | Kind::Mic)
}
```

### [MOD-11] Dessin d’un module

Point d’entrée du dessin.

`crates/shade-core/src/modules.rs` ligne 300

```rust
pub fn draw(c: &mut Canvas, k: Kind, s: Style, variant: usize, d: &Snapshot, l: &Look) {
    let mut p = Pen { c, d, l, v: variant };
    match s {
        Style::Monolith => p.tile(k),
        Style::Orbit => p.orbit(k),
        Style::Filament => p.filament(k),
        Style::Capsule => p.capsule(k),
        Style::Pellicule => p.pellicule(k),
    }
    if l.bare {
        halo(p.c.pix, l.fg, p.c.t.sx);
    }
…
```

### [MOD-12] Traceur

Contexte de dessin d’un module.

`crates/shade-core/src/modules.rs` ligne 375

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

`crates/shade-core/src/modules.rs` ligne 387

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

`crates/shade-core/src/modules.rs` ligne 399

```rust
pub fn clip(t: &str, n: usize) -> String {
    if t.chars().count() <= n { t.to_string() } else { t.chars().take(n.saturating_sub(1)).collect::<String>().trim_end().to_string() + "…" }
}
```

### [MOD-15] Retour à la ligne

Répartit un texte sur quelques lignes.

`crates/shade-core/src/modules.rs` ligne 404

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

`crates/shade-core/src/modules.rs` ligne 460

```rust
fn title(&mut self, x: f32, y: f32, t: &str) {
    let c = self.l.fg.alpha(0.85);
    self.mid(x, y, 16.0, &t.to_uppercase(), false, c);
    self.c.rect(x - 15.0, y + 8.0, 30.0, 2.0, self.l.accent);
}
```

### [MOD-17] Jauge circulaire

Jauge en anneau.

`crates/shade-core/src/modules.rs` ligne 467

```rust
fn ring(&mut self, x: f32, y: f32, r: f32, v: f32, w: f32, col: Color) {
    self.c.arc(x, y, r, 0.0, 360.0, w, self.l.fg.alpha(0.1));
    self.c.arc(x, y, r, -90.0, v.clamp(0.0, 1.0) * 360.0, w, col);
}
```

### [MOD-18] Bullseye

Six anneaux qui s’ouvrent depuis le bas, ou depuis le haut en variante inversée.

`crates/shade-core/src/modules.rs` ligne 473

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

Cinq colonnes en miroir sur neuf niveaux (Vox Box).

`crates/shade-core/src/modules.rs` ligne 483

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

`crates/shade-core/src/modules.rs` ligne 501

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

`crates/shade-core/src/modules.rs` ligne 528

```rust
fn tile(&mut self, k: Kind) {
    let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
    let soft = fg.alpha(0.75);
    let (w, _) = size(k, Style::Monolith, count(k, d));
    let m = w / 2.0;
    match k {
        Kind::Moon => self.sky(Style::Monolith, 0),
        Kind::Clock if self.v == 1 => {
            let n = &d.now;
            self.mid(m, 92.0, 84.0, &format!("{:02}:{:02}", n.hour, n.minute), true, fg);
            self.mid(m, 166.0, 70.0, &n.year.to_string(), true, fg.alpha(0.45));
            self.mid(m, 206.0, 16.0, &format!("{} {} {}", day(n), n.day, month(n)).to_uppercase(), false, soft);
…
```

### [MOD-22] Cible média

Avancement, anneaux sonores et bouton de lecture.

`crates/shade-core/src/modules.rs` ligne 829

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

`crates/shade-core/src/modules.rs` ligne 842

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

`crates/shade-core/src/modules.rs` ligne 883

```rust
fn orbit(&mut self, k: Kind) {
    let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
    let soft = fg.alpha(0.75);
    let keep = self.c.t;
    for i in 0..discs(k, count(k, d)) {
        let (x, y) = orb(k, i);
        self.c.t = keep.pre_translate(x, y);
        match k {
            Kind::Moon => self.sky(Style::Orbit, i),
            Kind::Clock => {
                let (n, v) = [("Heures", d.now.hour), ("Minutes", d.now.minute), ("Secondes", d.now.second)][i];
                self.title(80.0, 40.0, n);
…
```

### [MOD-25] État sans donnée

État d’une donnée distante, sans son contenu.

`crates/shade-core/src/modules.rs` ligne 1100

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

`crates/shade-core/src/modules.rs` ligne 114

```rust
pub fn new(png: &[u8]) -> Self {
    let ink = |mut p: Pixmap| {
        for c in p.pixels_mut() {
            *c = ColorU8::from_rgba(20, 20, 22, c.alpha()).premultiply();
        }
        p
    };
    Self { fg: Color::WHITE, accent: Color::WHITE, bare: false, buddy: None, logos: Pixmap::decode_png(png).ok().map(|p| [p.clone(), ink(p)]) }
}
```

### [MOD-27] Module défilant

Modules dont une partie bouge en continu.

`crates/shade-core/src/modules.rs` ligne 295

```rust
pub fn gliding(k: Kind, s: Style, variant: usize) -> bool {
    s != Style::Orbit && k == Kind::Network || s == Style::Monolith && k == Kind::System && variant == 0
}
```

### [MOD-28] Courbe défilante

Courbe du réseau qui glisse entre deux mesures.

`crates/shade-core/src/modules.rs` ligne 854

```rust
fn flow(&mut self, x: f32, y: f32, w: f32, h: f32, v: &[f32], col: Color) {
    if v.len() < 4 {
        return;
    }
    let frac = self.d.net_when.map(|t| t.elapsed().as_secs_f32().min(1.0)).unwrap_or(0.0);
    let hi = v.iter().cloned().fold(f32::EPSILON, f32::max);
    let n = v.len() - 2;
    let step = w / n as f32;
    let at = |t: f32| {
        let i = (t as usize).min(v.len() - 2);
        let f = t - i as f32;
        (x + (t - frac) * step, y + h - (v[i] * (1.0 - f) + v[i + 1] * f) / hi * h)
…
```

### [MOD-29] Charge de la carte graphique

Additionne les programmes par moteur, puis garde le moteur le plus chargé, comme le Gestionnaire des tâches.

`crates/shade-core/src/modules.rs` ligne 279

```rust
pub fn busiest(engines: impl IntoIterator<Item = (String, f64)>) -> f32 {
    let mut sums = std::collections::HashMap::new();
    for (name, v) in engines {
        let engine = name.find("luid_").map(|i| name[i..].to_string()).unwrap_or(name);
        *sums.entry(engine).or_insert(0.0) += v.max(0.0);
    }
    sums.into_values().fold(0.0, f64::max).min(100.0) as f32
}
```

### [MOD-30] Cadence

Fréquence de l’écran divisée par un nombre entier, sans dépasser 75 images par seconde : l’animation reste régulière.

`crates/shade-core/src/modules.rs` ligne 289

```rust
pub fn beat(hz: u32) -> u32 {
    let hz = hz.clamp(24, 1000);
    1_000_000 * hz.div_ceil(75) / hz
}
```

### [MOD-31] Jauge d’usage

Pourcentage, ou un tiret si aucun relevé n’est valable.

`crates/shade-core/src/modules.rs` ligne 1090

```rust
fn gauge(&self, g: Option<Gauge>) -> (String, f32, Color) {
    match g.and_then(|g| g.live(self.d.clock)) {
        Some(p) => (pct(p), p / 100.0, level(p, self.l.accent)),
        None => ("—".into(), 0.0, self.l.fg.alpha(0.5)),
    }
}
```

### [MOD-32] Couleur selon le niveau

Accent, orange dès 75 %, rouge dès 90 %.

`crates/shade-core/src/modules.rs` ligne 1111

```rust
pub fn level(p: f32, accent: Color) -> Color {
    match p {
        90.0.. => Color::RED,
        75.0.. => Color::AMBER,
        _ => accent,
    }
}
```

### [MOD-33] Barre ou segments

Niveau d’un disque, plein ou découpé.

`crates/shade-core/src/modules.rs` ligne 1065

```rust
fn meter(&mut self, x: f32, y: f32, w: f32, v: f32, col: Color) {
    let (v, off) = (v.clamp(0.0, 1.0), self.l.fg.alpha(0.12));
    if self.v == 2 {
        let n = (w / 8.0) as usize;
        for i in 0..n {
            let on = (i as f32 + 0.5) < v * n as f32;
            self.c.rrect(x + i as f32 * 8.0, y - 1.0, 5.5, 10.0, 1.5, if on { col } else { off });
        }
    } else {
        self.c.rrect(x, y, w, 7.0, 3.5, off);
        self.c.rrect(x, y, (w * v).max(7.0), 7.0, 3.5, col);
    }
…
```

### [MOD-34] Couleur d’un état

Vert, ambre, rouge ou gris selon l’état d’un service.

`crates/shade-core/src/modules.rs` ligne 1080

```rust
fn health(&self, h: Health) -> Color {
    match h {
        Health::Up => Color::GREEN,
        Health::Warn => Color::AMBER,
        Health::Down => Color::RED,
        Health::Unknown => self.l.fg.alpha(0.35),
    }
}
```

### [MOD-35] Compagnon

Place le compagnon dans la dalle ou le cercle.

`crates/shade-core/src/modules.rs` ligne 1051

```rust
fn buddy(&mut self, x: f32, y: f32) {
    let l = self.l;
    let Some(s) = &l.buddy else { return };
    let w = sway(s.pose, if self.d.still { 0 } else { (self.d.phase * RATE) as u32 });
    s.draw(self.c, x, y, w);
    if let Remote::Ready(h) = &self.d.heaven
        && buddy::mood(self.d).1 == buddy::GAZE
    {
        let r = s.size as f32 / self.c.t.sx * 0.11;
        self.globe(x + 2.9 * r, y - 2.7 * r, r, h);
    }
}
```

### [MOD-36] Fond d’un module

Verre, film ou presque rien selon le style. Sans fond, un voile invisible garde le module saisissable à la souris.

`crates/shade-core/src/modules.rs` ligne 243

```rust
pub fn base(pix: &mut Pixmap, back: Option<&Backdrop>, origin: (f32, f32), k: Kind, s: Style, drives: usize, bare: bool, g: &Glass, scale: f32) {
    match s {
        _ if bare => pix.fill(tiny_skia::Color::from_rgba8(0, 0, 0, 1)),
        Style::Pellicule => pellicule::film(pix, back, origin, size(k, s, drives).0, g, scale),
        Style::Capsule => render(pix, back, origin, &shapes(k, s, drives, scale), &Glass { arrondi: capsule::PILL / 2.0, ..g.clone() }, scale),
        _ => render(pix, back, origin, &shapes(k, s, drives, scale), g, scale),
    }
}
```

### [MOD-37] Couleur du texte d’un module

Sans fond, elle suit l’image placée juste derrière le module.

`crates/shade-core/src/modules.rs` ligne 253

```rust
pub fn ink(bare: bool, back: Option<&Backdrop>, spot: (f32, f32, f32, f32), g: &Glass) -> Color {
    let dark = if bare { back.is_some_and(|b| b.under(spot).luminance() > 0.3) } else { text_is_dark(g, back) };
    if dark { Color::INK } else { Color::WHITE }
}
```

### [MOD-38] Ligne sous la souris

Article ou service visé, pour les styles en liste.

`crates/shade-core/src/modules.rs` ligne 259

```rust
pub fn row(k: Kind, s: Style, y: f32) -> Option<usize> {
    let (top, step) = match (k, s) {
        (Kind::Rss, Style::Monolith) => (52.0, 48.0),
        (Kind::Rss, Style::Filament) => (14.0, 54.0),
        (Kind::Rss, Style::Pellicule) => (60.0, 42.0),
        (Kind::Sites, Style::Monolith) => (44.0, 45.0),
        (Kind::Sites, Style::Filament) => (14.0, 50.0),
        (Kind::Sites, Style::Pellicule) => (58.0, 42.0),
        _ => return None,
    };
    let n = ((y - top) / step).floor();
    (0.0..4.0).contains(&n).then_some(n as usize)
…
```

### [MOD-39] Mesures de la machine

Processeur, mémoire, carte vidéo et adresses, communes aux styles.

`crates/shade-core/src/modules.rs` ligne 315

```rust
fn machine(d: &Snapshot) -> [(&'static str, Option<f32>, &str); 3] {
    [("CPU", Some(d.cpu), &d.cpu_name), ("RAM", Some(d.ram), &d.ram_text), ("GPU", d.gpu, &d.gpu_name)]
}
```

### [MOD-40] Niveaux étalés

Sept bandes de son réparties sur un nombre libre de barres.

`crates/shade-core/src/modules.rs` ligne 329

```rust
fn blend(lv: Levels, i: usize, n: usize) -> f32 {
    let last = lv.0.len() - 1;
    let t = i as f32 * last as f32 / (n.max(2) - 1) as f32;
    let a = (t as usize).min(last);
    let f = t - a as f32;
    (lv.0[a] * (1.0 - f) + lv.0[(a + 1).min(last)] * f).clamp(0.0, 1.0)
}
```

### [MOD-41] Service en attente

Texte court d’un service absent ou en cours de lecture.

`crates/shade-core/src/modules.rs` ligne 355

```rust
fn waiting(s: &Remote<()>) -> (&'static str, &'static str) {
    match s {
        Remote::Unset => ("À configurer :", "clic droit, Services"),
        Remote::Loading => ("Chargement…", ""),
        _ => ("Indisponible,", "nouvel essai bientôt"),
    }
}
```

### [MOD-42] État de l’assistant

Texte et couleur de l’état en cours.

`crates/shade-core/src/modules.rs` ligne 364

```rust
fn working(u: &Usage, now: u64, fg: Color, ac: Color) -> (&'static str, Color) {
    match u.state(now) {
        Some((State::Attend, _)) => ("Attend votre réponse", Color::AMBER),
        Some((State::Travaille, _)) => ("Travaille", ac),
        Some((State::Erreur, _)) => ("Arrêt sur erreur", Color::RED),
        Some(_) => ("Terminé", Color::GREEN),
        None => ("Au repos", fg.alpha(0.4)),
    }
}
```

### [MOD-43] Nombre d’éléments d’un module

Disques ou valeurs de bourse suivies : la taille du module en dépend.

`crates/shade-core/src/modules.rs` ligne 148

```rust
pub fn count(k: Kind, d: &Snapshot) -> usize {
    if k == Kind::Stocks { d.tickers } else { d.drives.len() }
}
```

### [MOD-44] Tableau des valeurs

Chaque valeur garde sa place, une colonne s’ajoute quand la hauteur manque.

`crates/shade-core/src/modules.rs` ligne 819

```rust
fn board(&mut self, v: &[Quote], rows: usize, (dx, dy): (f32, f32), row: impl Fn(&mut Self, &Quote, bool)) {
    let keep = self.c.t;
    for (i, q) in v.iter().enumerate().take(self.d.tickers.min(20)) {
        self.c.t = keep.pre_translate((i / rows) as f32 * dx, (i % rows) as f32 * dy);
        row(self, q, q.change >= 0.0);
    }
    self.c.t = keep;
}
```


## APP

Application Windows

### [APP-01] Démarrage *(retiré)*

Lance l’application et affiche l’erreur éventuelle.

### [APP-02] Fenêtre de module

Fenêtre d’un module, sa position et son verre déjà calculé.

`crates/shade-win/src/bureau/app.rs` ligne 38

```rust
struct Module {
    hwnd: HWND,
    index: usize,
    screen: usize,
    scale: f32,
    at: (i32, i32),
    glass: Pixmap,
    ink: Color,
    shown: Levels,
    sway: Sway,
    late: bool,
}
```

### [APP-03] Déplacement

Déplacement en cours à la souris.

`crates/shade-win/src/bureau/app.rs` ligne 52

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

`crates/shade-win/src/bureau/app.rs` ligne 60

```rust

```

### [APP-05] Accès à l’état

Accès protégé contre les appels imbriqués de Windows.

`crates/shade-win/src/bureau/app.rs` ligne 127

```rust
fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}
```

### [APP-06] Boucle principale

Instance unique, densité par écran, fenêtre de contrôle et boucle de messages.

`crates/shade-win/src/bureau/app.rs` ligne 132

```rust
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        tempo::ahead();
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            lpszClassName: w!("ShadeModule"),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
…
```

### [APP-07] Icône de notification *(retiré)*

Icône près de l’horloge, avec le même menu.

### [APP-08] Création de l’état

Charge les réglages. Un fichier illisible est renommé et conservé, jamais écrasé.

`crates/shade-win/src/bureau/app.rs` ligne 187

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

`crates/shade-win/src/bureau/app.rs` ligne 238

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

`crates/shade-win/src/bureau/app.rs` ligne 253

```rust
fn rebuild(&mut self) {
    let monitors = screen::monitors();
    let bare = self.cfg.modules.iter().any(|p| p.visible && self.cfg.bare(p));
    self.backs =
        monitors.iter().map(|m| (self.cfg.verre.actif || bare).then(|| screen::shared(m, &monitors, self.cfg.verre.flou)).flatten().map(|b| b.0)).collect();
    self.monitors = monitors;
    self.layout();
}
```

### [APP-11] Placement des fenêtres

Crée, place et affiche une fenêtre par module visible. Un écran absent renvoie le module sur l’écran principal sans modifier le réglage.

`crates/shade-win/src/bureau/app.rs` ligne 272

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

`crates/shade-win/src/bureau/app.rs` ligne 338

```rust
fn listen(&self) {
    let on = |k: Kind| self.cfg.modules.iter().any(|p| p.visible && p.module == k);
    self.output.active.store(on(Kind::Media), Ordering::Relaxed);
    self.input.active.store(on(Kind::Mic), Ordering::Relaxed);
}
```

### [APP-13] Calcul du verre

Prépare le verre d’un module à sa position.

`crates/shade-win/src/bureau/app.rs` ligne 345

```rust
fn glaze(&mut self, n: usize) {
    let many = self.many(self.cfg.modules[self.modules[n].index].module);
    let m = &mut self.modules[n];
    let p = &self.cfg.modules[m.index];
    let (style, bare) = (self.cfg.style_of(p), self.cfg.bare(p));
    let (w, h) = size(p.module, style, many);
    let Some(mut pix) = Pixmap::new((w * m.scale).ceil() as u32, (h * m.scale).ceil() as u32) else { return };
    let r = self.monitors.get(m.screen).map(|s| s.rect).unwrap_or_default();
    let origin = ((m.at.0 - r.left) as f32, (m.at.1 - r.top) as f32);
    let back = self.backs.get(m.screen).and_then(Option::as_deref);
    base(&mut pix, back, origin, p.module, style, many, bare, &self.cfg.verre, m.scale);
    m.ink = ink(bare, back, (origin.0, origin.1, pix.width() as f32, pix.height() as f32), &self.cfg.verre);
…
```

### [APP-14] Affichage

Dessine un module sur son verre et l’envoie à l’écran.

`crates/shade-win/src/bureau/app.rs` ligne 361

```rust
fn paint(&mut self, n: usize) {
    let m = &mut self.modules[n];
    m.late = false;
    let p = &self.cfg.modules[m.index];
    let mut pix = m.glass.clone();
    (self.look.fg, self.look.bare) = (m.ink, self.cfg.bare(p));
    let Ok(mut s) = self.snap.lock().map(|s| s.clone()) else { return };
    s.phase = self.born.elapsed().as_secs_f32() % 3600.0;
    s.drives.resize_with(self.drives, Default::default);
    s.tickers = self.cfg.bourse.valeurs.len();
    s.media = self.output.levels(Source::Output, p.variante);
    s.mic = self.input.levels(Source::Input, p.variante);
…
```

### [APP-15] Cadence

Trente fois par seconde : ne redessine que ce qui a changé, et suspend les animations pendant un jeu ou une vidéo en plein écran.

`crates/shade-win/src/bureau/app.rs` ligne 385

```rust
fn tick(&mut self) {
    self.frame += 1;
    let now = moment();
    let fresh = now.second != self.second;
    if fresh {
        self.second = now.second;
        self.each_second(now);
    }
    if self.frame.is_multiple_of(2) {
        self.sink();
    }
    if fresh {
…
```

### [APP-16] Chaque seconde

Heure, volume, nombre de disques, fichier de réglages et fond d’écran.

`crates/shade-win/src/bureau/app.rs` ligne 442

```rust
fn each_second(&mut self, now: Moment) {
    let secs = self.born.elapsed().as_secs();
    let out = Volume::read(Source::Output);
    let mic = Volume::read(Source::Input);
    let still = calm();
    self.still = still;
    let count = self.snap.lock().map(|mut s| {
        s.now = now;
        s.news_at = (secs / 8) as usize;
        s.clock = assist::now();
        s.copying = crate::fichiers::copie::busy();
        s.still = still;
…
```

### [APP-17] Rechargement

Applique un fichier de réglages modifié à la main.

`crates/shade-win/src/bureau/app.rs` ligne 493

```rust
fn reload(&mut self) {
    let s = stamp(&self.path);
    if let Ok(c) = Config::load(&self.path) {
        if c.police != self.cfg.police {
            self.font = font_of(&c.police);
        }
        self.cfg = c;
        self.share();
        self.rebuild();
    }
    self.stamp = s;
}
```

### [APP-18] Profondeur

Garde les modules au niveau du bureau, y compris avec « Afficher le bureau ».

`crates/shade-win/src/bureau/app.rs` ligne 536

```rust
fn sink(&mut self) {
    if session::alone() {
        return self.settle();
    }
    let raised = desktop_raised();
    if self.raised == raised.is_some() && self.frame > 0 && raised.is_none() {
        return;
    }
    self.raised = raised.is_some();
    if raised.is_some_and(|d| self.stacked(d)) {
        return;
    }
…
```

### [APP-19] Suivi de la souris

Déplace un module, avec l’aimant.

`crates/shade-win/src/bureau/app.rs` ligne 564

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

`crates/shade-win/src/bureau/app.rs` ligne 613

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

`crates/shade-win/src/bureau/app.rs` ligne 628

```rust
fn apply(&mut self, index: Option<usize>, a: Action) {
    let c = &mut self.cfg;
    let own = index.and_then(|i| c.modules.get_mut(i));
    match a {
        Action::Variant(v) => own.into_iter().for_each(|p| p.variante = v),
        Action::ModuleStyle(s) => index.into_iter().for_each(|i| c.dress(i, s)),
        Action::ModuleBack(b) => own.into_iter().for_each(|p| p.fond = b),
        Action::Back(b) => {
            c.fond = b;
            c.modules.iter_mut().for_each(|p| p.fond = None);
        }
        Action::Hide => own.into_iter().for_each(|p| p.visible = false),
…
```

### [APP-22] Clic

Coupe le son ou le micro, met en pause, ouvre un titre.

`crates/shade-win/src/bureau/app.rs` ligne 663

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

`crates/shade-win/src/bureau/app.rs` ligne 682

```rust
fn headline(&self, index: usize, y: f32) -> Option<Headline> {
    let p = self.cfg.modules.get(index)?;
    let at = row(p.module, self.cfg.style_of(p), y).filter(|_| p.module == Kind::Rss)?;
    let s = self.snap.lock().ok()?;
    match &s.news {
        Remote::Ready(v) if !v.is_empty() => v.get((s.news_at + at) % v.len()).cloned(),
        _ => None,
    }
}
```

### [APP-24] Création d’une fenêtre

Fenêtre transparente, sans bouton dans la barre des tâches et qui ne prend pas le focus.

`crates/shade-win/src/bureau/app.rs` ligne 723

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

`crates/shade-win/src/bureau/app.rs` ligne 732

```rust
fn covered(m: &Monitor) -> bool {
    unsafe {
        let h = GetForegroundWindow();
        let mut r = RECT::default();
        if h.is_invalid() || screen::ghost(h) || GetWindowRect(h, &mut r).is_err() || !screen::covers(m, &r, IsZoomed(h).as_bool()) {
            return false;
        }
        let mut b = [0u16; 32];
        let n = GetClassNameW(h, &mut b).max(0) as usize;
        !matches!(String::from_utf16_lossy(&b[..n]).as_str(), "Progman" | "WorkerW" | "ShadePlan")
    }
}
```

### [APP-26] Bureau affiché

Détecte que Windows a placé le bureau devant les autres fenêtres.

`crates/shade-win/src/bureau/app.rs` ligne 767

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

`crates/shade-win/src/bureau/app.rs` ligne 797

```rust
fn open_menu(h: HWND) {
    let data = with(|a| {
        let i = a.find(h);
        (a.cfg.clone(), i.map(|i| a.modules[i].index), a.monitors.clone(), i.and_then(|i| a.monitors.get(a.modules[i].screen)).map(|m| m.name.clone()))
    });
    let Some((cfg, index, monitors, at)) = data else { return };
    let Some(a) = menu::show(&cfg, index, &monitors, at.as_deref()) else { return };
    match a {
        Action::Quit => host::enable(host::Part::Modules, false),
        Action::Look(l) => look::apply(l),
        Action::Follow => {
            assist::toggle();
…
```

### [APP-28] Messages

Messages Windows reçus par les modules.

`crates/shade-win/src/bureau/app.rs` ligne 829

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let cursor = || {
        let mut p = POINT::default();
        let _ = unsafe { GetCursorPos(&mut p) };
        p
    };
    let root = with(|a| a.root == h).unwrap_or(false);
    match m {
        PULSE => {
            with(App::pulse);
        }
        WM_TIMER if w.0 == CLOCK => {
…
```

### [APP-29] Suivi continu

Suit la souris même hors de la fenêtre pendant un déplacement.

`crates/shade-win/src/bureau/app.rs` ligne 600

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

### [APP-30] Image suivante

Redessine les modules animés au rythme de l’écran, sauf s’ils sont cachés.

`crates/shade-win/src/bureau/app.rs` ligne 405

```rust
fn pulse(&mut self) {
    self.follow();
    let mut live = self.drag.is_some();
    let hidden: Vec<bool> = self.monitors.iter().map(covered).collect();
    let glide = self.last.elapsed().as_millis() >= 22;
    if glide {
        self.last = Instant::now();
    }
    for n in 0..self.modules.len() {
        let m = &self.modules[n];
        let p = &self.cfg.modules[m.index];
        let show = !hidden.get(m.screen).copied().unwrap_or(false);
…
```

### [APP-31] Rythme

Suit le rafraîchissement de l’écran pendant une animation, et ralentit sinon.

`crates/shade-win/src/bureau/app.rs` ligne 748

```rust
fn pace(root: HWND, want: Arc<AtomicBool>, idle: Arc<AtomicBool>) {
    let h = root.0 as isize;
    std::thread::spawn(move || {
        tempo::ahead();
        let t = Tempo::default();
        let mut next = Instant::now();
        loop {
            let beat = Duration::from_micros(if want.load(Ordering::Relaxed) { BEAT.load(Ordering::Relaxed) } else { 33_000 } as u64);
            let now = Instant::now();
            next = (next + beat).max(now).min(now + beat);
            t.wait(next - now);
            if idle.swap(false, Ordering::Acquire) && unsafe { PostMessageW(Some(HWND(h as *mut _)), PULSE, WPARAM(0), LPARAM(0)) }.is_err() {
…
```

### [APP-32] Durée de vie

Arrête les fils de mesure quand les modules sont masqués.

`crates/shade-win/src/bureau/mod.rs` ligne 11

```rust
#[derive(Clone, Copy)]
pub struct Life(u64);
```

### [APP-33] Place au-dessus du bureau

Pose les modules juste au-dessus du bureau de SHADE.

`crates/shade-win/src/bureau/app.rs` ligne 507

```rust
fn settle(&self) {
    let class = |h: HWND| {
        let mut b = [0u16; 32];
        let n = unsafe { GetClassNameW(h, &mut b) }.max(0) as usize;
        String::from_utf16_lossy(&b[..n])
    };
    let Ok(desk) = (unsafe { FindWindowW(w!("ShadePlan"), None) }) else { return };
    for m in &self.modules {
        let mut h = m.hwnd;
        let low = loop {
            let Ok(n) = (unsafe { GetWindow(h, GW_HWNDNEXT) }) else { break false };
            h = n;
…
```

### [APP-34] Service sous la souris

Adresse web à ouvrir au clic.

`crates/shade-win/src/bureau/app.rs` ligne 693

```rust
fn site(&self, index: usize, y: f32) -> Option<String> {
    let p = self.cfg.modules.get(index).filter(|p| p.module == Kind::Sites)?;
    let s = self.snap.lock().ok()?;
    let Remote::Ready(v) = &s.sites else { return None };
    let n = match self.cfg.style_of(p) {
        Style::Orbit | Style::Capsule => v.iter().position(|s| s.health == Health::Down).unwrap_or(0),
        style => {
            let at = row(Kind::Sites, style, y).filter(|n| *n < v.len())?;
            if v.len() > 4 { (s.news_at + at) % v.len() } else { at }
        }
    };
    match probe(&v.get(n)?.target)? {
…
```

### [APP-35] Animations de Windows

Respecte le réglage de Windows qui coupe les animations.

`crates/shade-win/src/bureau/app.rs` ligne 716

```rust
fn calm() -> bool {
    let mut on = BOOL(1);
    let r = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    r.is_ok() && !on.as_bool()
}
```

### [APP-36] Dessins échelonnés

Redessine deux modules à la fois, l’horloge d’abord, au lieu de tous d’un coup chaque seconde.

`crates/shade-win/src/bureau/app.rs` ligne 481

```rust
fn catch_up(&mut self) {
    let clock = |a: &Self, m: &Module| !matches!(a.cfg.modules[m.index].module, Kind::Clock | Kind::Date);
    for _ in 0..2 {
        let late = self.modules.iter().enumerate().filter(|(_, m)| m.late).min_by_key(|(_, m)| clock(self, m)).map(|(n, _)| n);
        match late {
            Some(n) => self.paint(n),
            None => return,
        }
    }
}
```

### [APP-37] Compagnon préparé à part

Charge la prochaine pose sur un autre fil et garde l’ancienne en attendant.

`crates/shade-win/src/bureau/app.rs` ligne 61

```rust
#[derive(Default)]
struct Robe {
    asked: Option<(Pose, u32)>,
    done: Option<Sprites>,
}
```

### [APP-38] Ordre déjà bon

Ne déplace pas les modules s’ils sont déjà posés sur le bureau.

`crates/shade-win/src/bureau/app.rs` ligne 472

```rust
fn stacked(&self, desk: HWND) -> bool {
    let mut h = desk;
    self.modules.iter().all(|_| {
        h = unsafe { GetWindow(h, GW_HWNDPREV) }.unwrap_or_default();
        self.modules.iter().any(|m| m.hwnd == h)
    })
}
```


## SYS

Outils Windows

### [SYS-01] Alerte

Message en verre. En dernier recours, message de Windows.

`crates/shade-win/src/sys.rs` ligne 35

```rust
pub fn alert(text: &str) {
    if !prompt::tell(text) {
        crisis(text);
    }
}
```

### [SYS-02] Ouverture

Ouvre une adresse ou un fichier avec l’application par défaut.

`crates/shade-win/src/sys.rs` ligne 53

```rust
pub fn open(target: &str) {
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL) };
}
```

### [SYS-03] Chemin des réglages

`%APPDATA%\SHADE\reglages.json`, ou la variable `SHADE_REGLAGES`.

`crates/shade-win/src/sys.rs` ligne 58

```rust
pub fn config_path() -> Option<PathBuf> {
    std::env::var_os("SHADE_REGLAGES").map(PathBuf::from).or_else(|| std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("SHADE").join("reglages.json")))
}
```

### [SYS-04] Lecture du registre

Lit un texte du registre.

`crates/shade-win/src/sys.rs` ligne 63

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

`crates/shade-win/src/sys.rs` ligne 71

```rust
pub fn autostart(name: &str) -> bool {
    reg_text(HKEY_CURRENT_USER, "Software\\Microsoft\\Windows\\CurrentVersion\\Run", name).is_some()
}
```

### [SYS-06] Texte Windows

Convertit un texte UTF-16.

`crates/shade-win/src/sys.rs` ligne 89

```rust
pub fn wide(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]).trim().to_string()
}
```

### [SYS-07] Menus sombres

Demande à Windows des menus sombres, par une fonction non documentée d’uxtheme (la même que celle de l’Explorateur). Si elle disparaît, les menus restent clairs. Le `unsafe` sert à appeler cette fonction par son numéro.

`crates/shade-win/src/sys.rs` ligne 104

```rust
pub fn dark_menus() {
    unsafe {
        let Ok(m) = LoadLibraryExW(w!("uxtheme.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else { return };
        if let Some(f) = GetProcAddress(m, PCSTR(135 as *const u8)) {
            let set: extern "system" fn(i32) -> i32 = std::mem::transmute(f);
            set(2);
        }
        if let Some(f) = GetProcAddress(m, PCSTR(136 as *const u8)) {
            let flush: extern "system" fn() = std::mem::transmute(f);
            flush();
        }
    }
…
```

### [SYS-08] Icône de l’application

Icône intégrée au programme, à la taille demandée par Windows. `scripts/icone.py` la prépare ; le trait rouge est épaissi dans les petites tailles pour rester lisible.

`crates/shade-win/src/sys.rs` ligne 94

```rust
pub fn icon(big: bool) -> HICON {
    unsafe {
        let (x, y) = if big { (SM_CXICON, SM_CYICON) } else { (SM_CXSMICON, SM_CYSMICON) };
        let m = GetModuleHandleW(None).map(Into::into).ok();
        let r = LoadImageW(m, PCWSTR(std::ptr::without_provenance(1)), IMAGE_ICON, GetSystemMetrics(x), GetSystemMetrics(y), LR_SHARED);
        HICON(r.map(|h| h.0).unwrap_or_default())
    }
}
```

### [SYS-09] Question

Oui ou non, non par défaut.

`crates/shade-win/src/sys.rs` ligne 46

```rust
pub fn confirm(title: &str, text: &str, yes: &str) -> bool {
    prompt::confirm(title, text, yes).unwrap_or_else(|| unsafe {
        MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(title), MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_SETFOREGROUND) == IDYES
    })
}
```


## SRF

Affichage des fenêtres

### [SRF-01] Surface

Image partagée par toutes les fenêtres.

`crates/shade-win/src/surface.rs` ligne 13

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

`crates/shade-win/src/surface.rs` ligne 28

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

`crates/shade-win/src/surface.rs` ligne 72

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
    self.push(hwnd, [at.0, at.1, w, h], (0, 0))
…
```

### [SRF-04] Affichage d’une fenêtre arrondie

Applique le contour lissé, puis affiche.

`crates/shade-win/src/surface.rs` ligne 89

```rust
pub fn show(&mut self, hwnd: HWND, f: &Frame, mask: &[u8], at: (i32, i32)) -> Result<()> {
    self.show_part(hwnd, f, mask, [at.0, at.1, f.w, f.h], (0, 0))
}
```

### [SRF-05] Afficher une partie

Envoie à l’écran une partie seulement du dessin.

`crates/shade-win/src/surface.rs` ligne 94

```rust
pub fn show_part(&mut self, hwnd: HWND, f: &Frame, mask: &[u8], to: [i32; 4], from: (i32, i32)) -> Result<()> {
    self.ensure(f.w, f.h)?;
    let dst = unsafe { std::slice::from_raw_parts_mut(self.bits.cast::<u32>(), (self.w * self.h) as usize) };
    let n = f.w as usize;
    for y in 0..f.h as usize {
        let row = &mut dst[y * self.w as usize..][..n];
        for ((d, s), m) in row.iter_mut().zip(&f.px[y * n..]).zip(&mask[y * n..]) {
            let a = *m as u32;
            *d = match a {
                255 => *s,
                0 => 0,
                _ => a << 24 | ((s >> 16 & 255) * a / 255) << 16 | ((s >> 8 & 255) * a / 255) << 8 | ((s & 255) * a / 255),
…
```


## SCR

Écrans et fond d’écran

### [SCR-01] Écran

Nom, zones et densité d’un écran.

`crates/shade-win/src/screen.rs` ligne 24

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

`crates/shade-win/src/screen.rs` ligne 48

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

### [SCR-03] Fond d’écran *(retiré)*

Fichier, position et couleur.

### [SCR-04] Fond d’un écran

Fond propre à chaque écran, avec repli sur le réglage général.

`crates/shade-win/src/screen.rs` ligne 92

```rust
pub fn wallpaper(m: &Monitor) -> Wallpaper {
    fond::kept(m)
}
```

### [SCR-05] Fond flouté d’un écran

Prépare le fond utilisé par le verre.

`crates/shade-win/src/screen.rs` ligne 97

```rust
pub fn backdrop(m: &Monitor, all: &[Monitor], wp: &Wallpaper, blur: f32) -> Option<Backdrop> {
    let k = Backdrop::factor_for(blur);
    let (w, h) = m.size();
    let mut pix = Pixmap::new((w as u32).div_ceil(k).max(1), (h as u32).div_ceil(k).max(1))?;
    let c = wp.color.to_le_bytes();
    pix.fill(Color::from_rgba8(c[0], c[1], c[2], 255));
    if !wp.path.is_empty() {
        draw(&mut pix, m, all, wp, k as f32);
    }
    Some(Backdrop::new(pix, k, blur))
}
```

### [SCR-06] Lecture de l’image

Décode l’image à la taille utile avec le composant de Windows, sans la charger en pleine résolution.

`crates/shade-win/src/screen.rs` ligne 150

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

### [SCR-07] Miniature

Décode une image à la taille demandée.

`crates/shade-win/src/screen.rs` ligne 202

```rust
pub fn picture(path: &str, w: u32, h: u32) -> Result<(Pixmap, u32, u32)> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let frame = f.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let (mut sw, mut sh) = (0, 0);
        frame.GetSize(&mut sw, &mut sh)?;
        let z = (w as f32 / sw.max(1) as f32).min(h as f32 / sh.max(1) as f32).min(1.0);
        let (tw, th) = (((sw as f32 * z) as u32).max(1), ((sh as f32 * z) as u32).max(1));
        let scaler = f.CreateBitmapScaler()?;
        scaler.Initialize(&frame, tw, th, WICBitmapInterpolationModeFant)?;
        let conv = f.CreateFormatConverter()?;
        conv.Initialize(&scaler, &GUID_WICPixelFormat32bppPRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
…
```

### [SCR-08] Fond partagé

Un seul fond flouté par écran pour toute l’application, libéré quand plus rien ne l’utilise.

`crates/shade-win/src/screen.rs` ligne 110

```rust
type Shared = (String, RECT, Wallpaper, u32, Weak<Backdrop>);
```

### [SCR-09] Fond d’écran entier

Image complète d’un écran, préparée seulement quand il faut la redessiner.

`crates/shade-win/src/screen.rs` ligne 126

```rust
pub fn picture_of(m: &Monitor, all: &[Monitor]) -> (Vec<u32>, bool) {
    let wp = wallpaper(m);
    let (w, h) = m.size();
    let Some(mut pix) = Pixmap::new(w.max(1) as u32, h.max(1) as u32) else { return (Vec::new(), false) };
    let c = wp.color.to_le_bytes();
    pix.fill(Color::from_rgba8(c[0], c[1], c[2], 255));
    let ok = wp.path.is_empty() || draw(&mut pix, m, all, &wp, 1.0);
    let v = pix.data().as_chunks::<4>().0.iter().map(|p| 0xFF00_0000 | (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32).collect();
    (v, ok)
}
```

### [SCR-10] Fréquence de l’écran

Images par seconde réglées dans Windows.

`crates/shade-win/src/screen.rs` ligne 72

```rust
pub fn refresh(m: &Monitor) -> u32 {
    let mut d = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    let ok = unsafe { EnumDisplaySettingsW(&HSTRING::from(&m.name), ENUM_CURRENT_SETTINGS, &mut d) }.as_bool();
    if ok && d.dmDisplayFrequency > 1 { d.dmDisplayFrequency } else { 60 }
}
```

### [SCR-11] Écran couvert

Une fenêtre en plein écran ou agrandie ne couvre que son écran : les modules des autres écrans continuent.

`crates/shade-win/src/screen.rs` ligne 79

```rust
pub fn covers(m: &Monitor, r: &RECT, zoomed: bool) -> bool {
    let a = &m.rect;
    let full = r.left <= a.left && r.top <= a.top && r.right >= a.right && r.bottom >= a.bottom;
    full || zoomed && m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)
}
```

### [SCR-12] Image de secours

Reprend la copie gardée par Windows si l’image est introuvable.

`crates/shade-win/src/screen.rs` ligne 138

```rust
fn draw(pix: &mut Pixmap, m: &Monitor, all: &[Monitor], wp: &Wallpaper, k: f32) -> bool {
    if paint(pix, m, all, wp, k).is_ok() {
        return true;
    }
    if let Some(d) = std::env::var_os("APPDATA") {
        let copy = std::path::Path::new(&d).join("Microsoft\\Windows\\Themes\\TranscodedWallpaper");
        return paint(pix, m, all, &Wallpaper { path: copy.to_string_lossy().into_owned(), ..wp.clone() }, k).is_ok();
    }
    false
}
```

### [SCR-13] Fenêtre traversée

Reconnaît une surcouche transparente qui laisse passer la souris. Elle ne compte pas comme un plein écran.

`crates/shade-win/src/screen.rs` ligne 86

```rust
pub fn ghost(h: HWND) -> bool {
    let x = unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32;
    x & WS_EX_TRANSPARENT.0 != 0 && x & WS_EX_LAYERED.0 != 0
}
```


## AUD

Son

### [AUD-01] Source

Son du PC ou micro.

`crates/shade-win/src/audio.rs` ligne 22

```rust
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Output,
    Input,
}
```

### [AUD-02] Mesure

Fil d’écoute d’une source, actif seulement si un module visible l’utilise.

`crates/shade-win/src/audio.rs` ligne 35

```rust
pub struct Meter {
    levels: Arc<Mutex<[Levels; 4]>>,
    pub active: Arc<AtomicBool>,
}
```

### [AUD-03] Niveaux d’une variante

Niveaux correspondant à la variante affichée.

`crates/shade-win/src/audio.rs` ligne 61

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

`crates/shade-win/src/audio.rs` ligne 79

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

`crates/shade-win/src/audio.rs` ligne 96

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

`crates/shade-win/src/audio.rs` ligne 117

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

`crates/shade-win/src/audio.rs` ligne 128

```rust
fn listen(src: Source, out: &Mutex<[Levels; 4]>, active: &AtomicBool, loud: &AtomicBool) -> Result<()> {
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

`crates/shade-win/src/audio.rs` ligne 184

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

`crates/shade-win/src/audio.rs` ligne 207

```rust
pub struct Volume;
```

### [AUD-10] Réglage venu de SHADE

À côté de l’Explorateur, évite d’afficher deux bulles.

`crates/shade-win/src/audio.rs` ligne 245

```rust
fn touch() {
    if let Ok(mut t) = TOUCHED.lock() {
        *t = Some(Instant::now());
    }
}
```

### [AUD-11] Écoute du volume

Windows prévient à chaque changement, sans interrogation répétée.

`crates/shade-win/src/audio.rs` ligne 256

```rust
#[implement(IAudioEndpointVolumeCallback)]
struct Ear {
    hwnd: isize,
    msg: u32,
}
```


## SEN

Capteurs

### [SEN-01] Démarrage des capteurs

Mesures sur des fils séparés, pour ne jamais bloquer l’affichage.

`crates/shade-win/src/bureau/sensors.rs` ligne 33

```rust
pub fn start(snap: Arc<Mutex<Snapshot>>, cfg: Arc<Mutex<Config>>, life: Life) {
    let s = snap.clone();
    thread::spawn(move || watch(&s, life));
    let (s, c) = (snap.clone(), cfg.clone());
    thread::spawn(move || disks(&s, &c, life));
    let s = snap.clone();
    thread::spawn(move || graphics(&s, life));
    thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        while life.on() {
            let t = now_playing();
            if let Ok(mut s) = snap.lock() {
…
```

### [SEN-02] Mesures

Relevé de chaque seconde ; disques et adresse toutes les quinze secondes.

`crates/shade-win/src/bureau/sensors.rs` ligne 53

```rust
fn watch(snap: &Mutex<Snapshot>, life: Life) {
    let (cpu_name, gpu_name, host) = (cpu_name(), gpu_name(), host());
    let mut prev = cpu_times();
    let (mut bytes, mut at) = (traffic(), Instant::now());
    let mut hist: VecDeque<(f32, f32)> = VecDeque::from(vec![(0.0, 0.0); 40]);
    for turn in 0u64.. {
        thread::sleep(Duration::from_millis(if turn == 0 { 250 } else { 1000 }));
        if !life.on() {
            return;
        }
        let t = cpu_times();
        let (idle, total) = (t.0.wrapping_sub(prev.0) as f32, t.1.wrapping_sub(prev.1) as f32);
…
```

### [SEN-03] Processeur

Temps d’activité.

`crates/shade-win/src/bureau/sensors.rs` ligne 132

```rust
fn cpu_times() -> (u64, u64) {
    let (mut i, mut k, mut u) = Default::default();
    let _ = unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)) };
    (ticks(i), ticks(k) + ticks(u))
}
```

### [SEN-04] Mémoire

Mémoire utilisée.

`crates/shade-win/src/bureau/sensors.rs` ligne 139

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

`crates/shade-win/src/bureau/sensors.rs` ligne 150

```rust
pub fn letters() -> Vec<String> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| format!("{}:", (b'A' + i) as char))
        .filter(|n| matches!(unsafe { GetDriveTypeW(&HSTRING::from(format!("{n}\\"))) }, DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_REMOTE))
        .collect()
}
```

### [SEN-06] Trafic

Octets reçus et émis par les cartes physiques.

`crates/shade-win/src/bureau/sensors.rs` ligne 178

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

`crates/shade-win/src/bureau/sensors.rs` ligne 193

```rust
struct Gpu {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
}
```

### [SEN-08] Noms du matériel

Noms raccourcis du processeur et de la carte graphique.

`crates/shade-win/src/bureau/sensors.rs` ligne 240

```rust
fn cpu_name() -> String {
    let n = reg_text(HKEY_LOCAL_MACHINE, "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0", "ProcessorNameString").unwrap_or_default();
    short(&n, &["AMD", "Intel(R)", "Intel", "Core(TM)", "CPU", "Processor", "(R)", "(TM)"])
}
```

### [SEN-09] Adresse locale

Adresse utilisée pour sortir, sans envoyer de paquet.

`crates/shade-win/src/bureau/sensors.rs` ligne 267

```rust
fn local_ip() -> String {
    let ip = UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect("192.0.2.1:9").and_then(|_| s.local_addr()));
    ip.map(|a| a.ip().to_string()).unwrap_or_else(|_| "hors ligne".into())
}
```

### [SEN-10] Lecture en cours

Titre fourni par Windows, quel que soit le lecteur.

`crates/shade-win/src/bureau/sensors.rs` ligne 282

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
        video: s.GetPlaybackInfo().and_then(|i| i.PlaybackType()?.Value()).is_ok_and(|v| v == MediaPlaybackType::Video),
    })
…
```

### [SEN-11] Lecture et pause

Commande du lecteur en cours.

`crates/shade-win/src/bureau/sensors.rs` ligne 297

```rust
pub fn toggle_play() {
    thread::spawn(|| {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let _ = session().and_then(|s| s.TryTogglePlayPauseAsync()?.join());
    });
}
```

### [SEN-12] Disques

Sur leur propre fil : un lecteur réseau lent ne retient plus les autres mesures.

`crates/shade-win/src/bureau/sensors.rs` ligne 92

```rust
fn disks(snap: &Mutex<Snapshot>, cfg: &Mutex<Config>, life: Life) {
    let mut hidden = Vec::new();
    for turn in 0u64.. {
        if !life.on() {
            return;
        }
        let hide = cfg.lock().map(|c| c.disques_masques.clone()).unwrap_or_default();
        if turn % 15 == 0 || hide != hidden {
            let d = drives(&hide);
            let Ok(mut s) = snap.lock() else { return };
            s.drives = d;
        }
…
```

### [SEN-13] Carte graphique

Lecture des compteurs de Windows sur son propre fil.

`crates/shade-win/src/bureau/sensors.rs` ligne 110

```rust
fn graphics(snap: &Mutex<Snapshot>, life: Life) {
    let mut gpu = Gpu::open();
    for turn in 1u64.. {
        thread::sleep(Duration::from_millis(1000));
        if !life.on() {
            return;
        }
        let g = gpu.as_ref().and_then(Gpu::read);
        if let Ok(mut s) = snap.lock() {
            s.gpu = g;
        }
        if turn % 15 == 0 {
…
```


## SVC

Services en ligne

### [SVC-01] Poignée

Poignée WinHTTP libérée automatiquement.

`crates/shade-win/src/bureau/services.rs` ligne 22

```rust
struct Handle(*mut std::ffi::c_void);
```

### [SVC-02] Requête

Requête GET limitée en durée et en taille, sans cookie ni identifiant.

`crates/shade-win/src/bureau/services.rs` ligne 35

```rust
struct Reply {
    code: u32,
    body: Handle,
    _link: Handle,
    _session: Handle,
}
```

### [SVC-03] Encodage

Encode un texte pour une adresse.

`crates/shade-win/src/bureau/services.rs` ligne 100

```rust
pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
```

### [SVC-04] Échéance

Prochaine requête d’un service ; nouvel essai après 90 secondes en cas d’échec.

`crates/shade-win/src/bureau/services.rs` ligne 105

```rust
struct Due {
    at: Option<Instant>,
}
```

### [SVC-05] Boucle des services

N’interroge que les services configurés.

`crates/shade-win/src/bureau/services.rs` ligne 119

```rust
pub fn start(snap: Arc<Mutex<Snapshot>>, cfg: Arc<Mutex<Config>>, life: Life) {
    let (s, c) = (snap.clone(), cfg.clone());
    thread::spawn(move || sites(&s, &c, life));
    thread::spawn(move || {
        let mut due = [const { Due { at: None } }; 4];
        let mut seen = Config::default();
        let mut place: Option<Place> = None;
        let mut sky = None;
        while life.on() {
            let Ok(c) = cfg.lock().map(|c| c.clone()) else { return };
            if c.meteo != seen.meteo {
                (due[0].at, place) = (None, None);
…
```

### [SVC-06] Service météo

Open-Meteo, toutes les quinze minutes.

`crates/shade-win/src/bureau/services.rs` ligne 221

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

`crates/shade-win/src/bureau/services.rs` ligne 247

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

`crates/shade-win/src/bureau/services.rs` ligne 265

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
        .map(|s| {
…
```

### [SVC-09] Service adresse externe

ipify, désactivé par défaut.

`crates/shade-win/src/bureau/services.rs` ligne 301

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

### [SVC-10] Suivi des services

Vérifie toutes les adresses en même temps, sur un fil à part, et garde leur historique.

`crates/shade-win/src/bureau/services.rs` ligne 315

```rust
fn sites(snap: &Mutex<Snapshot>, cfg: &Mutex<Config>, life: Life) {
    let mut due = Due { at: None };
    let mut seen = Watch::default();
    let mut all: Vec<Site> = Vec::new();
    while life.on() {
        thread::sleep(Duration::from_millis(500));
        let Ok(w) = cfg.lock().map(|c| c.sites.clone()) else { return };
        if w != seen {
            due.at = None;
            let site = |t: &Target| {
                let past = all.iter().find(|s| s.target == t.adresse).cloned().unwrap_or_default();
                Site { target: t.adresse.clone(), name: t.nom.clone(), ..past }
…
```

### [SVC-11] Vérification

Page web ou port : temps de réponse, ou raison de l’échec.

`crates/shade-win/src/bureau/services.rs` ligne 349

```rust
fn test(p: &Probe) -> (Health, String) {
    let from = Instant::now();
    let ms = || format!("{} ms", from.elapsed().as_millis());
    match p {
        Probe::Web(u) => match request(u) {
            Ok(r) if judge(r.code) == Health::Up => (Health::Up, ms()),
            Ok(r) => (judge(r.code), format!("erreur {}", r.code)),
            Err(e) => match e.code().0 as u32 & 0xFFFF {
                ERROR_WINHTTP_SECURE_FAILURE => (Health::Warn, "certificat".into()),
                ERROR_WINHTTP_TIMEOUT => (Health::Down, "trop lent".into()),
                ERROR_WINHTTP_NAME_NOT_RESOLVED => (Health::Down, "introuvable".into()),
                _ => (Health::Down, "hors ligne".into()),
…
```

### [SVC-12] Fuseau et pays du PC

Lus dans Windows.

`crates/shade-win/src/bureau/services.rs` ligne 174

```rust
fn zone() -> (String, String) {
    let (mut z, mut land) = (DYNAMIC_TIME_ZONE_INFORMATION::default(), [0u16; 16]);
    unsafe {
        GetDynamicTimeZoneInformation(&mut z);
        GetUserDefaultGeoName(&mut land);
    }
    let text = |v: &[u16]| String::from_utf16_lossy(v.split(|c| *c == 0).next().unwrap_or_default());
    (text(&z.TimeZoneKeyName), text(&land))
}
```

### [SVC-13] Décalage horaire

Écart avec l’heure universelle à une date donnée, selon les règles de Windows.

`crates/shade-win/src/bureau/services.rs` ligne 185

```rust
fn offset(t: i64) -> i64 {
    const EPOCH: i64 = 11_644_473_600;
    let ticks = ((t + EPOCH) * 10_000_000) as u64;
    let file = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let (mut utc, mut local, mut back) = (SYSTEMTIME::default(), SYSTEMTIME::default(), FILETIME::default());
    let ok = unsafe {
        FileTimeToSystemTime(&file, &mut utc).is_ok()
            && SystemTimeToTzSpecificLocalTimeEx(None, &utc, &mut local).is_ok()
            && SystemTimeToFileTime(&local, &mut back).is_ok()
    };
    let moved = (back.dwHighDateTime as u64) << 32 | back.dwLowDateTime as u64;
    if ok { (moved as i64 - ticks as i64) / 10_000_000 } else { 0 }
…
```

### [SVC-14] Lune et ciel

Calcul sur le PC, chaque minute, si le module ou le compagnon est affiché. Rien n’est envoyé.

`crates/shade-win/src/bureau/services.rs` ligne 200

```rust
fn heavens(snap: &Mutex<Snapshot>, c: &Config, place: Option<&Place>, last: &mut Option<(u64, Spot)>) {
    if !c.modules.iter().any(|p| p.visible && matches!(p.module, Kind::Moon | Kind::Buddy)) {
        *last = None;
        return;
    }
    let now = shade_win::assist::now();
    let (zone, land) = zone();
    let own = place.filter(|p| moon::shares(&p.timezone, &zone)).map(|p| Spot { city: p.name.clone(), latitude: p.latitude, longitude: p.longitude });
    let Some(spot) = own.or_else(|| moon::spot(&zone, &land)) else {
        *last = None;
        return put(snap, |s| s.heaven = Remote::Unset);
    };
…
```


## PRM

Saisie

### [PRM-01] Champ

Texte, liste de choix ou case à cocher.

`crates/shade-win/src/prompt.rs` ligne 27

```rust
pub enum Field {
    Text { label: String, hint: String, hide: bool, edit: Edit },
    Choice { label: String, list: Vec<String>, at: usize },
    Check { label: String, on: bool },
}
```

### [PRM-02] Formulaire

Titre, aide, champs et boutons d’une fenêtre en verre.

`crates/shade-win/src/prompt.rs` ligne 75

```rust
pub struct Form<'a> {
    pub title: &'a str,
    pub help: &'a str,
    pub icon: &'static str,
    pub fields: Vec<Field>,
    pub yes: &'a str,
    pub no: Option<&'a str>,
    pub careful: bool,
}
```

### [PRM-03] Saisie simple

Un seul champ, sur une ou plusieurs lignes, ou un secret masqué.

`crates/shade-win/src/prompt.rs` ligne 92

```rust
pub fn ask(title: &str, help: &str, value: &str, lines: bool) -> Option<String> {
    let edit = if lines { Edit::lines(value) } else { Edit::new(value) };
    single(title, help, icons::PENCIL, Field::Text { label: String::new(), hint: String::new(), hide: false, edit }, "Enregistrer")
}
```

### [PRM-04] Message et question

Dans une question risquée, le bouton choisi d’avance est « Annuler ».

`crates/shade-win/src/prompt.rs` ligne 109

```rust
pub fn tell(text: &str) -> bool {
    !matches!(form(Form { title: "SHADE", help: text, icon: icons::INFO, fields: Vec::new(), yes: "Fermer", no: None, careful: false }), Answer::Failed)
}
```

### [PRM-05] Ouverture

Affiche la fenêtre et attend la réponse.

`crates/shade-win/src/prompt.rs` ligne 178

```rust
pub fn form(f: Form) -> Answer {
    let Some(mut c) = Card::new(f) else { return Answer::Failed };
    let h = c.panel.hwnd;
    c.settle();
    c.draw();
    CARDS.with(|v| v.borrow_mut().push((h, c)));
    let mut m = MSG::default();
    unsafe {
        let _ = ShowWindow(h, SW_SHOW);
        let _ = SetForegroundWindow(h);
        let _ = SetFocus(Some(h));
        SetTimer(Some(h), 1, 530, None);
…
```

### [PRM-06] Messages de la saisie

Transmet clavier et souris, puis ouvre les menus hors de tout emprunt.

`crates/shade-win/src/prompt.rs` ligne 211

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = || (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let out = match m {
        WM_KEYDOWN => with(h, |c| c.key(h, VIRTUAL_KEY(w.0 as u16))),
        WM_CHAR => with(h, |c| c.letter(w.0 as u32)),
        WM_LBUTTONDOWN => with(h, |c| c.down(h, at(), false)),
        WM_LBUTTONDBLCLK => with(h, |c| c.down(h, at(), true)),
        WM_LBUTTONUP => with(h, |c| c.up(at())),
        WM_RBUTTONUP => with(h, |c| c.tools(at())),
        WM_MOUSEMOVE => with(h, |c| c.motion(at())),
        WM_MOUSEWHEEL => with(h, |c| c.wheel((w.0 >> 16) as i16 as f32 / 120.0)),
        WM_ACTIVATE => with(h, |c| {
…
```

### [PRM-07] Clavier

Tabulation, Entrée, Échap, sélection, presse-papiers et Ctrl+Z. Ctrl+Entrée valide un texte de plusieurs lignes.

`crates/shade-win/src/prompt.rs` ligne 391

```rust
fn key(&mut self, h: HWND, k: VIRTUAL_KEY) -> Out {
    let (ctrl, shift) = (held(VK_CONTROL) && !held(VK_MENU), held(VK_SHIFT));
    self.blink = true;
    let n = self.stops();
    let many = self.edit().is_some_and(|e| e.0.many());
    match k {
        VK_ESCAPE => self.done = Some(false),
        VK_TAB => {
            self.focus = (self.focus + if shift { n - 1 } else { 1 }) % n;
            if let Some((e, _)) = self.edit().filter(|e| !e.0.many()) {
                e.all();
            }
…
```

### [PRM-08] Souris

Place le curseur dans le texte et sélectionne en glissant.

`crates/shade-win/src/prompt.rs` ligne 484

```rust
fn point(&mut self, i: usize, p: (f32, f32), keep: bool) {
    let (k, (sx, sy)) = (self.k, self.scroll[i]);
    let Some(b) = self.boxes.iter().find(|b| b.1 == Hit::Field(i)).map(|b| b.0) else { return };
    let Some(Field::Text { edit, hide, .. }) = self.fields.get_mut(i) else { return };
    let row = if edit.many() { ((p.1 - b.y - 8.0 * k + sy) / (ROW * k)).max(0.0) as usize } else { 0 };
    let text = edit.text();
    let row = row.min(text.split('\n').count() - 1);
    let line = veil(text.split('\n').nth(row).unwrap_or_default(), *hide);
    let x = p.0 - b.x - 12.0 * k + sx;
    let (mut used, mut col) = (0.0, 0);
    for c in line.chars() {
        let w = self.brush.width(c.encode_utf8(&mut [0; 4]), TEXT * k, false);
…
```

### [PRM-09] Dessin

Même verre, même accent et mêmes arrondis que les menus.

`crates/shade-win/src/prompt.rs` ligne 587

```rust
fn draw(&mut self) {
    let k = self.k;
    let at = self.panel.at;
    let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: 0 };
    self.panel.begin(at, (self.glass.arrondi * k).min(28.0 * k), &skin);
    let (ink, accent) = (self.ink, self.accent);
    let (f, b) = (&mut self.panel.frame, &mut self.brush);
    let (wide, tall) = (at[2] as f32, at[3] as f32);
    let shade = Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 1.0 };
    f.fill(Box2::new(0.0, 0.0, wide, tall), shade.alpha(0.34));
    let (left, room) = (EDGE * k, wide - EDGE * 2.0 * k);
    f.icon(b, self.icon, left, 17.0 * k, 18.0 * k, accent, false);
…
```


## MNU

Menu

### [MNU-01] Action

Choix possibles du menu.

`crates/shade-win/src/bureau/menu.rs` ligne 7

```rust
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
…
```

### [MNU-02] Construction *(retiré)*

Construit les menus et associe chaque ligne à une action.

### [MNU-03] Menu

Menu d’un module ou de l’icône de notification.

`crates/shade-win/src/bureau/menu.rs` ligne 38

```rust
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
…
```

### [MNU-04] Paliers *(retiré)*

Liste de valeurs d’un réglage.


## UIX

Interface des fenêtres (shade-core)

### [UIX-01] Rectangle

Zone de l’interface.

`crates/shade-core/src/ui.rs` ligne 7

```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Box2 {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
```

### [UIX-02] Empreinte

Forme déjà dessinée (caractère, icône, angle), réutilisée ensuite.

`crates/shade-core/src/ui.rs` ligne 35

```rust
struct Stamp {
    w: i32,
    h: i32,
    left: i32,
    top: i32,
    cover: Vec<u8>,
}
```

### [UIX-03] Pinceau

Police et empreintes en mémoire.

`crates/shade-core/src/ui.rs` ligne 51

```rust
pub struct Brush {
    pub font: Font,
    stamps: HashMap<Key, Stamp>,
}
```

### [UIX-04] Caractère

Empreinte d’un caractère, au quart de pixel près.

`crates/shade-core/src/ui.rs` ligne 62

```rust
fn glyph(&mut self, c: char, bold: bool, size: f32, sub: u8) -> &Stamp {
    let key = Key::Glyph(c, bold, (size * 8.0) as u16, sub);
    if self.stamps.len() > 6000 {
        self.stamps.clear();
    }
    let font = &mut self.font;
    self.stamps.entry(key).or_insert_with(|| {
        let t = Transform::from_translate(sub as f32 / 4.0, 0.0).pre_scale(size, size);
        font.outline(c, bold).and_then(|p| p.transform(t)).and_then(|p| stamp(&p, None)).unwrap_or(Stamp { w: 0, h: 0, left: 0, top: 0, cover: Vec::new() })
    })
}
```

### [UIX-05] Coupe

Coupe un texte à la largeur disponible.

`crates/shade-core/src/ui.rs` ligne 79

```rust
pub fn elide(&mut self, t: &str, size: f32, bold: bool, room: f32) -> String {
    if self.width(t, size, bold) <= room {
        return t.to_string();
    }
    let dots = self.font.advance('…', bold) * size;
    let mut used = dots;
    let mut out = String::new();
    for c in t.chars() {
        used += self.font.advance(c, bold) * size;
        if used > room {
            break;
        }
…
```

### [UIX-06] Image

Image d’une fenêtre, au format attendu par Windows.

`crates/shade-core/src/ui.rs` ligne 176

```rust
pub struct Frame {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    clip: [i32; 4],
}
```

### [UIX-07] Découpe

Limite le dessin à une zone.

`crates/shade-core/src/ui.rs` ligne 190

```rust
pub fn clip(&mut self, b: Option<Box2>) {
    let b = b.unwrap_or(Box2::new(0.0, 0.0, self.w as f32, self.h as f32));
    let x = (b.x.round() as i32).clamp(0, self.w);
    let y = (b.y.round() as i32).clamp(0, self.h);
    self.clip = [x, y, ((b.x + b.w).round() as i32).clamp(x, self.w), ((b.y + b.h).round() as i32).clamp(y, self.h)];
}
```

### [UIX-08] Mélange

Mélange une couleur avec le fond.

`crates/shade-core/src/ui.rs` ligne 198

```rust
fn mix(p: &mut u32, c: Color, a: u32) {
    if a == 0 {
        return;
    }
    let i = 255 - a;
    let ch = |s: u32, v: u8| {
        let t = ((*p >> s) & 255) * i + v as u32 * a + 128;
        ((t + (t >> 8)) >> 8) << s
    };
    *p = 0xFF00_0000 | ch(16, c.r) | ch(8, c.g) | ch(0, c.b);
}
```

### [UIX-09] Rectangle arrondi

Rectangle à angles lissés.

`crates/shade-core/src/ui.rs` ligne 271

```rust
pub fn round(&mut self, brush: &mut Brush, b: Box2, r: f32, c: Color) {
    let (x, y) = (b.x.round(), b.y.round());
    let (w, h) = ((b.x + b.w).round() - x, (b.y + b.h).round() - y);
    let r = r.min(w / 2.0).min(h / 2.0).floor();
    if r < 1.0 {
        return self.fill(b, c);
    }
    self.fill(Box2::new(x + r, y, w - 2.0 * r, r), c);
    self.fill(Box2::new(x, y + r, w, h - 2.0 * r), c);
    self.fill(Box2::new(x + r, y + h - r, w - 2.0 * r, r), c);
    let n = r as i32;
    let st = brush.stamps.entry(Key::Corner(n as u16)).or_insert_with(|| {
…
```

### [UIX-10] Pose

Pose une empreinte.

`crates/shade-core/src/ui.rs` ligne 309

```rust
fn blit(&mut self, s: &Stamp, x: i32, y: i32, c: Color) {
    let [cx, cy, cr, cb] = self.clip;
    let (x, y) = (x + s.left, y + s.top);
    let a = (c.a.clamp(0.0, 1.0) * 256.0) as u32;
    let (i0, i1) = ((cx - x).max(0), (cr - x).min(s.w));
    if i1 <= i0 {
        return;
    }
    for j in (cy - y).max(0)..(cb - y).min(s.h) {
        let src = &s.cover[(j * s.w + i0) as usize..(j * s.w + i1) as usize];
        let o = ((y + j) * self.w + x + i0) as usize;
        for (p, k) in self.px[o..].iter_mut().zip(src) {
…
```

### [UIX-11] Texte

Écrit un texte aligné.

`crates/shade-core/src/ui.rs` ligne 327

```rust
pub fn text(&mut self, brush: &mut Brush, x: f32, base: f32, size: f32, t: &str, align: Align, bold: bool, c: Color) -> f32 {
    let w = brush.width(t, size, bold);
    let mut px = match align {
        Align::Left => x,
        Align::Center => x - w / 2.0,
        Align::Right => x - w,
    };
    let y = base.round() as i32;
    for ch in t.chars() {
        let q = (px * 4.0).round() as i32;
        let adv = brush.font.advance(ch, bold) * size;
        if ch != ' ' {
…
```

### [UIX-12] Icône

Dessine une icône, avec un fond léger en option.

`crates/shade-core/src/ui.rs` ligne 347

```rust
pub fn icon(&mut self, brush: &mut Brush, d: &'static str, x: f32, y: f32, size: f32, c: Color, filled: bool) {
    let mut one = |f: bool, c: Color| {
        let s = brush.stamps.entry(Key::Icon(d.as_ptr() as usize, (size * 4.0) as u16, f)).or_insert_with(|| {
            let k = size / 24.0;
            parse_icon(d)
                .and_then(|p| p.transform(Transform::from_scale(k, k)))
                .and_then(|p| stamp(&p, (!f).then_some((1.7 * k).max(1.1))))
                .unwrap_or(Stamp { w: 0, h: 0, left: 0, top: 0, cover: Vec::new() })
        });
        self.blit(s, x.round() as i32, y.round() as i32, c);
    };
    if filled {
…
```

### [UIX-13] Photo

Pose une image.

`crates/shade-core/src/ui.rs` ligne 365

```rust
pub fn image(&mut self, img: &Pixmap, x: f32, y: f32) {
    let [cx, cy, cr, cb] = self.clip;
    let (x, y, w, h) = (x.round() as i32, y.round() as i32, img.width() as i32, img.height() as i32);
    let (i0, i1) = ((cx - x).max(0), (cr - x).min(w));
    if i1 <= i0 {
        return;
    }
    for j in (cy - y).max(0)..(cb - y).min(h) {
        let src = &img.pixels()[(j * w + i0) as usize..(j * w + i1) as usize];
        let o = ((y + j) * self.w + x + i0) as usize;
        for (d, p) in self.px[o..].iter_mut().zip(src).filter(|(_, p)| p.alpha() != 0) {
            let i = 255 - p.alpha() as u32;
…
```

### [UIX-14] Champ de saisie

Texte, curseur et sélection.

`crates/shade-core/src/ui.rs` ligne 385

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Edit {
    text: Vec<char>,
    pub caret: usize,
    pub mark: usize,
    many: bool,
}
```

### [UIX-15] Insertion

Remplace la sélection par un texte.

`crates/shade-core/src/ui.rs` ligne 468

```rust
pub fn insert(&mut self, t: &str) {
    let (a, b) = self.span();
    let new: Vec<char> = t.chars().filter(|c| self.many && *c == '\n' || !c.is_control()).collect();
    self.caret = a + new.len();
    self.mark = self.caret;
    self.text.splice(a..b, new);
}
```

### [UIX-16] Déplacement

Déplace le curseur, par caractère ou par mot.

`crates/shade-core/src/ui.rs` ligne 498

```rust
pub fn step(&mut self, back: bool, word: bool, keep: bool) {
    let (a, b) = self.span();
    self.caret = match (a != b && !keep, word, back) {
        (true, _, true) => a,
        (true, _, false) => b,
        (_, true, _) => self.word(back),
        (_, _, true) => self.caret.saturating_sub(1),
        _ => (self.caret + 1).min(self.text.len()),
    };
    if !keep {
        self.mark = self.caret;
    }
…
```

### [UIX-17] Nom sur deux lignes

Coupe un nom à un endroit lisible.

`crates/shade-core/src/ui.rs` ligne 100

```rust
pub fn wrap(&mut self, t: &str, size: f32, room: f32) -> (String, String) {
    if self.width(t, size, false) <= room {
        return (t.to_string(), String::new());
    }
    let (mut used, mut cut, mut soft) = (0.0, 0, 0);
    for (i, c) in t.char_indices() {
        used += self.font.advance(c, false) * size;
        if used > room {
            break;
        }
        cut = i + c.len_utf8();
        if matches!(c, ' ' | '-' | '_' | '.') {
…
```

### [UIX-18] Contour de fenêtre

Coins transparents selon l’arrondi choisi et liseré qui suit la courbe. Le reste de l’image devient opaque.

`crates/shade-core/src/ui.rs` ligne 248

```rust
pub fn outline(&mut self, r: f32, line: f32, c: Color) {
    let (w, h) = (self.w, self.h);
    let r = r.min(w as f32 / 2.0).min(h as f32 / 2.0).max(0.0);
    self.px.iter_mut().for_each(|p| *p |= 0xFF00_0000);
    let n = r.max(line).ceil() as i32;
    for y in 0..h {
        let dy = y.min(h - 1 - y) as f32 + 0.5;
        let side = if dy < n as f32 { n } else { line.ceil() as i32 };
        let gap = if dy < line { 0 } else { (w - 2 * side).max(0) };
        let left = if gap > 0 { side } else { w };
        for x in (0..left).chain(left + gap..w) {
            let dx = x.min(w - 1 - x) as f32 + 0.5;
…
```

### [UIX-19] Anneau

Arc de cercle lissé qui part du haut.

`crates/shade-core/src/ui.rs` ligne 230

```rust
pub fn ring(&mut self, x: f32, y: f32, r: f32, line: f32, part: f32, c: Color) {
    let [cx, cy, cr, cb] = self.clip;
    let far = r + line;
    for py in ((y - far) as i32).max(cy)..((y + far) as i32 + 1).min(cb) {
        for px in ((x - far) as i32).max(cx)..((x + far) as i32 + 1).min(cr) {
            let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
            let edge = (line / 2.0 + 0.5 - (dx.hypot(dy) - r).abs()).clamp(0.0, 1.0);
            let turn = (dx.atan2(-dy) / std::f32::consts::TAU).rem_euclid(1.0);
            let tail = if part >= 1.0 { 1.0 } else { ((part - turn) * std::f32::consts::TAU * r + 0.5).clamp(0.0, 1.0) };
            let a = edge * tail * c.a.clamp(0.0, 1.0);
            if a > 0.0 {
                Self::mix(&mut self.px[(py * self.w + px) as usize], c, (a * 255.0) as u32);
…
```

### [UIX-20] Texte à plusieurs lignes

Champ qui garde les retours à la ligne.

`crates/shade-core/src/ui.rs` ligne 400

```rust
pub fn lines(t: &str) -> Self {
    let text: Vec<char> = t.chars().filter(|c| *c == '\n' || !c.is_control()).collect();
    Self { caret: text.len(), mark: text.len(), text, many: true }
}
```

### [UIX-21] Ligne et colonne

Repère le curseur et le déplace d’une ligne à l’autre.

`crates/shade-core/src/ui.rs` ligne 410

```rust
pub fn spot(&self, i: usize) -> (usize, usize) {
    let head = &self.text[..i.min(self.text.len())];
    let row = head.iter().filter(|c| **c == '\n').count();
    (row, head.iter().rev().take_while(|c| **c != '\n').count())
}
```

### [UIX-22] Texte en paragraphe

Coupe un texte aux mots, sans limite de lignes.

`crates/shade-core/src/ui.rs` ligne 123

```rust
pub fn flow(&mut self, t: &str, size: f32, room: f32) -> Vec<String> {
    let mut v = Vec::new();
    for p in t.split('\n') {
        let (mut line, mut used) = (String::new(), 0.0);
        for word in p.split_inclusive(' ') {
            let w = self.width(word.trim_end(), size, false);
            if used + w > room && !line.is_empty() {
                v.push(line.trim_end().to_string());
                (line, used) = (String::new(), 0.0);
            }
            if w <= room {
                line += word;
…
```


## FIC

Fichiers (shade-core)

### [FIC-01] Élément

Fichier ou dossier d’une liste.

`crates/shade-core/src/files.rs` ligne 11

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: Box<str>,
    key: Box<str>,
    pub size: u64,
    pub time: u64,
    pub dir: bool,
    pub hidden: bool,
    pub link: bool,
}
```

### [FIC-02] Extension

Extension d’un nom ; un nom qui commence par un point n’en a pas.

`crates/shade-core/src/files.rs` ligne 41

```rust
pub fn extension(n: &str) -> &str {
    let base = n.rsplit(['\\', '/']).next().unwrap_or(n);
    match base.rfind('.') {
        Some(i) if i > 0 => &base[i + 1..],
        _ => "",
    }
}
```

### [FIC-03] Forme de recherche

Minuscules sans accents, pour comparer et chercher.

`crates/shade-core/src/files.rs` ligne 50

```rust
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' | 'ì' => 'i',
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
…
```

### [FIC-04] Ordre naturel

Compare en lisant les nombres : 2 avant 10.

`crates/shade-core/src/files.rs` ligne 67

```rust
pub fn natural(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let run = |s: &[u8], mut k: usize| {
                while k + 1 < s.len() && s[k] == b'0' && s[k + 1].is_ascii_digit() {
                    k += 1;
                }
                let start = k;
                while k < s.len() && s[k].is_ascii_digit() {
                    k += 1;
…
```

### [FIC-05] Critère de tri

Colonnes de tri.

`crates/shade-core/src/files.rs` ligne 100

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    #[default]
    Nom,
    Date,
    Type,
    Taille,
}
```

### [FIC-06] Tri

Trie une liste, dossiers en tête.

`crates/shade-core/src/files.rs` ligne 118

```rust
pub fn sort(v: &mut [Entry], by: Sort, down: bool) {
    v.sort_unstable_by(|a, b| {
        let name = || natural(&a.key, &b.key).then_with(|| a.name.cmp(&b.name));
        let o = match by {
            Sort::Nom => name(),
            Sort::Date => a.time.cmp(&b.time).then_with(name),
            Sort::Type => fold(a.ext()).cmp(&fold(b.ext())).then_with(name),
            Sort::Taille => a.size.cmp(&b.size).then_with(name),
        };
        b.dir.cmp(&a.dir).then(if down { o.reverse() } else { o })
    });
}
```

### [FIC-07] Famille

Grandes familles de fichiers.

`crates/shade-core/src/files.rs` ligne 132

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Folder,
    Image,
    Audio,
    Video,
    Archive,
    Code,
    Text,
    Sheet,
    App,
    Disk,
…
```

### [FIC-08] Famille d’une extension

Famille d’après l’extension.

`crates/shade-core/src/files.rs` ligne 151

```rust
pub fn family(e: &str) -> Family {
    let e = e.to_ascii_lowercase();
    match e.as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "ico" | "heic" | "avif" | "tif" | "tiff" | "psd" | "raw" | "cr2" | "nef" | "arw" | "dng" => {
            Family::Image
        }
        "mp3" | "flac" | "wav" | "ogg" | "opus" | "m4a" | "aac" | "wma" | "aiff" | "mid" => Family::Audio,
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" | "flv" | "m4v" | "mpg" | "ts" => Family::Video,
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "bz2" | "zst" | "cab" | "jar" => Family::Archive,
        "rs" | "py" | "js" | "mjs" | "tsx" | "jsx" | "html" | "htm" | "css" | "php" | "c" | "h" | "cpp" | "hpp" | "cs" | "java" | "go" | "rb" | "lua"
        | "sh" | "bat" | "cmd" | "ps1" | "json" | "xml" | "yml" | "yaml" | "toml" | "sql" | "vue" | "svelte" | "wgsl" => Family::Code,
        "txt" | "md" | "pdf" | "doc" | "docx" | "odt" | "rtf" | "log" | "ini" | "cfg" | "conf" | "inc" | "epub" | "ppt" | "pptx" | "odp" => Family::Text,
…
```

### [FIC-09] Icône d’un élément

Icône et couleur de chaque famille, sans interroger Windows.

`crates/shade-core/src/files.rs` ligne 174

```rust
pub fn face(e: &Entry) -> (&'static str, Option<[u8; 3]>) {
    match if e.dir { Family::Folder } else { family(e.ext()) } {
        Family::Folder => (icons::FOLDER, None),
        Family::Image => (icons::IMAGE, Some([86, 180, 233])),
        Family::Audio => (icons::MUSIC, Some([214, 122, 220])),
        Family::Video => (icons::FILM, Some([150, 130, 245])),
        Family::Archive => (icons::ARCHIVE, Some([232, 178, 74])),
        Family::Code => (icons::FILE_CODE, Some([84, 200, 170])),
        Family::Text => (icons::FILE_TEXT, Some([200, 204, 212])),
        Family::Sheet => (icons::SHEET, Some([96, 200, 110])),
        Family::App => (icons::APP, Some([120, 170, 250])),
        Family::Disk => (icons::DISC, Some([190, 190, 200])),
…
```

### [FIC-10] Nom du type

Type lisible.

`crates/shade-core/src/files.rs` ligne 194

```rust
pub fn type_name(e: &Entry) -> String {
    if e.dir {
        return if e.link { "Dossier lié".into() } else { "Dossier".into() };
    }
    let x = e.ext();
    let n = match family(x) {
        Family::Image => "Image",
        Family::Audio => "Audio",
        Family::Video => "Vidéo",
        Family::Archive => "Archive",
        Family::Sheet => "Tableur",
        Family::App => "Application",
…
```

### [FIC-11] Taille lisible

Taille avec son unité.

`crates/shade-core/src/files.rs` ligne 215

```rust
pub fn weight(b: u64) -> String {
    const U: [&str; 6] = ["o", "Ko", "Mo", "Go", "To", "Po"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1023.5 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 || v >= 99.95 { format!("{v:.0} {}", U[i]) } else { format!("{v:.1} {}", U[i]).replace('.', ",") }
}
```

### [FIC-12] Nombre lisible

Nombre avec séparateurs et accord.

`crates/shade-core/src/files.rs` ligne 227

```rust
pub fn count(n: usize, one: &str, many: &str) -> String {
    let d = n.to_string();
    let mut s = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            s.push('\u{a0}');
        }
        s.push(c);
    }
    format!("{s} {}", if n < 2 { one } else { many })
}
```

### [FIC-13] Nom valide

Refuse les noms interdits par Windows.

`crates/shade-core/src/files.rs` ligne 240

```rust
pub fn valid_name(n: &str) -> Result<(), &'static str> {
    let t = n.trim();
    if t.is_empty() || t == "." || t == ".." {
        return Err("Indiquez un nom.");
    }
    if n.chars().any(|c| "\\/:*?\"<>|".contains(c) || c.is_control()) {
        return Err("Un nom ne peut pas contenir \\ / : * ? \" < > |");
    }
    if n.ends_with(['.', ' ']) {
        return Err("Un nom ne peut pas finir par un point ou une espace.");
    }
    let stem = n.split('.').next().unwrap_or("").to_ascii_uppercase();
…
```

### [FIC-14] Réglages de l’explorateur

Réglages propres à l’explorateur, dans `fichiers.json`.

`crates/shade-core/src/files.rs` ligne 278

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FilesConfig {
    pub caches: bool,
    pub apercu: bool,
    pub visionneuse: bool,
    pub archives: bool,
    pub lecteur: bool,
    pub double: bool,
    pub partage: f32,
    pub actions: bool,
    pub hauteur_ligne: f32,
…
```

### [FIC-15] Lecture des réglages

Lit et borne les réglages.

`crates/shade-core/src/files.rs` ligne 332

```rust
pub fn load(p: &Path) -> Self {
    let mut c: Self = std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    c.hauteur_ligne = if c.hauteur_ligne.is_finite() { c.hauteur_ligne.clamp(22.0, 64.0) } else { 32.0 };
    c.texte = if c.texte.is_finite() { c.texte.clamp(11.0, 24.0) } else { 14.0 };
    c.taille_icones = if c.taille_icones.is_finite() { c.taille_icones.clamp(40.0, 256.0) } else { 96.0 };
    c.partage = if c.partage.is_finite() { c.partage.clamp(0.2, 0.8) } else { 0.5 };
    c.favoris.truncate(60);
    c.machines.truncate(20);
    c
}
```

### [FIC-16] Vue par dossier

Retient l’affichage choisi pour chaque dossier (500 au plus).

`crates/shade-core/src/files.rs` ligne 344

```rust
pub fn view_of(&self, dir: &Path) -> View {
    let pc = dir.as_os_str().is_empty();
    self.vues.get(&fold(&dir.to_string_lossy())).copied().unwrap_or(if pc { View::Tuiles } else { self.vue })
}
```

### [FIC-18] Nom d’un favori

« partage (serveur) » pour un dossier réseau, nom du dossier sinon.

`crates/shade-core/src/files.rs` ligne 260

```rust
pub fn place_name(p: &str) -> String {
    let t = p.trim_end_matches(['\\', '/']);
    let mut v = t.rsplit(['\\', '/']).filter(|s| !s.is_empty());
    match (v.next(), v.next(), t.starts_with("\\\\")) {
        (Some(share), Some(host), true) => format!("{share} ({host})"),
        (Some(n), _, _) => n.into(),
        _ => p.into(),
    }
}
```

### [FIC-19] Ordre des favoris

Échange un favori avec son voisin.

`crates/shade-core/src/files.rs` ligne 271

```rust
pub fn shift(v: &mut [String], p: &str, up: bool) -> bool {
    let Some(i) = v.iter().position(|x| x == p) else { return false };
    let j = if up { i.checked_sub(1) } else { Some(i + 1).filter(|j| *j < v.len()) };
    j.inspect(|j| v.swap(i, *j)).is_some()
}
```

### [FIC-20] Sens habituel d’un tri

Récents et gros fichiers en premier ; noms et types de A à Z.

`crates/shade-core/src/files.rs` ligne 112

```rust
pub fn downward(self) -> bool {
    matches!(self, Sort::Date | Sort::Taille)
}
```

### [FIC-21] Vue partout

La vue devient celle de tous les dossiers. « Ce PC » garde la sienne, en tuiles au départ.

`crates/shade-core/src/files.rs` ligne 364

```rust
pub fn everywhere(&mut self, v: View) {
    let pc = self.view_of(Path::new(""));
    self.vue = v;
    self.vues.clear();
    self.vues.insert(String::new(), pc);
}
```

### [FIC-22] Tri de chaque dossier

Chaque dossier garde son tri. Les autres suivent le tri général.

`crates/shade-core/src/files.rs` ligne 372

```rust
pub fn sort_of(&self, dir: &Path) -> (Sort, bool) {
    self.tris.get(&fold(&dir.to_string_lossy())).copied().unwrap_or((self.tri, self.decroissant))
}
```


## RES

Adresses réseau (shade-core)

### [RES-01] Genre d’un chemin

« Ce PC », réseau, machine ou dossier. Une machine seule n’est pas un dossier pour Windows.

`crates/shade-core/src/net.rs` ligne 8

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Pc,
    Bin,
    Net,
    Host,
    Folder,
}
```

### [RES-02] Machine d’un chemin

Nom ou adresse après « \\ ».

`crates/shade-core/src/net.rs` ligne 28

```rust
pub fn host(p: &str) -> Option<&str> {
    p.strip_prefix(ROOT)?.split('\\').next().filter(|h| !matches!(*h, "" | "?" | "."))
}
```

### [RES-03] Chemin du dessus

D’un partage à sa machine, puis au réseau, puis à « Ce PC ».

`crates/shade-core/src/net.rs` ligne 33

```rust
pub fn parent(p: &str) -> Option<String> {
    match spot(p) {
        Spot::Pc => None,
        Spot::Net | Spot::Bin => Some(String::new()),
        Spot::Host => Some(ROOT.into()),
        Spot::Folder => {
            let t = p.trim_end_matches('\\');
            let up = t.rfind('\\').map_or("", |i| &t[..i]);
            Some(if up.len() == 2 && up.ends_with(':') { format!("{up}\\") } else { up.into() })
        }
    }
}
```

### [RES-04] Fil du chemin

Noms et adresses affichés dans la barre.

`crates/shade-core/src/net.rs` ligne 51

```rust
pub fn crumbs(p: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    let mut at = Some(p.to_string());
    while let Some(p) = at {
        let s = spot(&p);
        let name = match s {
            Spot::Pc => "Ce PC",
            Spot::Net => "Réseau",
            Spot::Bin => "Corbeille",
            _ => last(&p),
        };
        v.push((name.to_string(), p.clone()));
…
```

### [RES-05] Adresse saisie

Accepte « \\nas », « smb://nas », « //nas » et une adresse IP seule.

`crates/shade-core/src/net.rs` ligne 70

```rust
pub fn typed(t: &str) -> String {
    let t = t.trim().trim_matches('"').trim();
    let low = t.to_ascii_lowercase();
    if matches!(fold(t).as_str(), "reseau" | "réseau") {
        return ROOT.into();
    }
    if matches!(fold(t).as_str(), "corbeille" | "shell:recyclebinfolder") {
        return BIN.into();
    }
    let rest = ["smb://", "file://", "//", ROOT].iter().find(|s| low.starts_with(**s)).map(|s| &t[s.len()..]);
    if let Some(r) = rest {
        if r.starts_with(['?', '.']) {
…
```

### [RES-06] Machines connues

Ajoute une machine déjà ouverte, sans doublon, vingt au plus.

`crates/shade-core/src/net.rs` ligne 98

```rust
pub fn remember(v: &mut Vec<String>, name: &str) -> bool {
    if name.is_empty() || v.iter().any(|m| fold(m) == fold(name)) {
        return false;
    }
    v.push(name.into());
    if v.len() > 20 {
        v.remove(0);
    }
    true
}
```

### [RES-07] Nom annoncé

Nom utilisable tiré d’une annonce de partage.

`crates/shade-core/src/net.rs` ligne 110

```rust
pub fn announced(instance: &str) -> Option<String> {
    let n = instance.trim_end_matches('.');
    let n = n.split("._smb._tcp").next().unwrap_or(n);
    let n = n.strip_suffix(".local").unwrap_or(n);
    let ok = !n.is_empty() && n.len() < 64 && n.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'));
    ok.then(|| n.to_string())
}
```


## JET

Fiches de la corbeille (shade-core)

### [JET-01] Élément jeté

Taille, date de suppression et emplacement d’origine.

`crates/shade-core/src/bin.rs` ligne 5

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gone {
    pub size: u64,
    pub time: u64,
    pub from: String,
}
```

### [JET-02] Lire une fiche

Fichier « $I » de Windows, ancien et nouveau formats. Une fiche abîmée est ignorée.

`crates/shade-core/src/bin.rs` ligne 13

```rust
pub fn read(b: &[u8]) -> Option<Gone> {
    let long = |at: usize| b.get(at..at + 8).and_then(|v| v.try_into().ok()).map(u64::from_le_bytes);
    let (size, time) = (long(8)?, long(16)?);
    let raw = match long(0)? {
        1 => b.get(24..)?,
        2 => {
            let n = u32::from_le_bytes(b.get(24..28)?.try_into().ok()?) as usize;
            b.get(28..28 + n.checked_mul(2).filter(|n| *n < 1 << 17)?)?
        }
        _ => return None,
    };
    let v: Vec<u16> = raw.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
…
```

### [JET-03] Nom sans doublon

Deux éléments de même nom restent distincts dans la liste.

`crates/shade-core/src/bin.rs` ligne 31

```rust
pub fn label(name: &str, dir: bool, used: &mut HashSet<String>) -> String {
    let e = if dir { "" } else { extension(name) };
    let (stem, end) = if e.is_empty() { (name, String::new()) } else { (&name[..name.len() - e.len() - 1], format!(".{e}")) };
    let free = (1..).map(|i| if i == 1 { name.to_string() } else { format!("{stem} ({i}){end}") }).find(|n| used.insert(fold(n)));
    free.unwrap_or_default()
}
```


## COR

Corbeille de SHADE

### [COR-01] Élément

Fiche et données d’un élément jeté.

`crates/shade-win/src/fichiers/corbeille.rs` ligne 27

```rust
#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub dir: bool,
    pub gone: Gone,
    note: PathBuf,
    data: PathBuf,
}
```

### [COR-02] Utilisateur

Identifiant Windows qui désigne sa propre corbeille.

`crates/shade-win/src/fichiers/corbeille.rs` ligne 37

```rust
fn who() -> Option<String> {
    unsafe {
        let mut t = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t).ok()?;
        let mut b = [0u64; 32];
        let mut n = 0;
        let ok = GetTokenInformation(t, TokenUser, Some(b.as_mut_ptr().cast()), size_of_val(&b) as u32, &mut n).is_ok();
        let _ = CloseHandle(t);
        if !ok {
            return None;
        }
        let mut s = PWSTR::null();
…
```

### [COR-03] Contenu

Corbeilles de tous les disques, la plus récente suppression en premier.

`crates/shade-win/src/fichiers/corbeille.rs` ligne 57

```rust
pub fn list() -> Vec<Item> {
    let Some(sid) = who() else { return Vec::new() };
    let used = unsafe { GetLogicalDrives() };
    let mut v = Vec::new();
    for c in ('A'..='Z').filter(|c| used & (1 << (*c as u32 - 'A' as u32)) != 0) {
        let root = format!("{c}:\\");
        if !matches!(unsafe { GetDriveTypeW(&HSTRING::from(root.as_str())) }, 2 | 3) {
            continue;
        }
        let home = PathBuf::from(format!("{root}$Recycle.Bin\\{sid}"));
        for e in fs::read_dir(home).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
…
```

### [COR-04] Restaurer

Remet à l’emplacement d’origine, recrée le dossier si besoin et n’écrase jamais un fichier.

`crates/shade-win/src/fichiers/corbeille.rs` ligne 100

```rust
fn back(i: &Item) -> io::Result<()> {
    let to = PathBuf::from(long(Path::new(&i.gone.from)).to_os_string());
    if let Some(d) = to.parent() {
        fs::create_dir_all(d)?;
    }
    System.rename(&i.data, &transfer::vacant(&to, i.dir))?;
    let _ = fs::remove_file(&i.note);
    Ok(())
}
```

### [COR-05] Supprimer

Efface les éléments choisis, après confirmation.

`crates/shade-win/src/fichiers/corbeille.rs` ligne 142

```rust
fn wipe(i: &Item) -> io::Result<()> {
    if i.dir {
        fs::remove_dir_all(&i.data)?
    } else {
        System.remove(&i.data)?
    }
    let _ = fs::remove_file(&i.note);
    Ok(())
}
```

### [COR-06] Vider

Confirmation avec le nombre et la taille, puis vidage par Windows.

`crates/shade-win/src/fichiers/corbeille.rs` ligne 165

```rust
pub fn empty() {
    thread::spawn(|| {
        let v = list();
        if v.is_empty() {
            return sys::alert("La corbeille est déjà vide.");
        }
        let t = format!(
            "{} ({}) seront supprimés de tous les disques.\n\nCette action ne peut pas être annulée.",
            count(v.len(), "élément", "éléments"),
            weight(v.iter().map(|i| i.gone.size).sum())
        );
        if sys::confirm("Vider la corbeille", &t, "Vider") {
…
```

### [COR-07] Rendre une suppression

Restaure les éléments d’une suppression précise.

`crates/shade-win/src/fichiers/corbeille.rs` ligne 132

```rust
pub fn again(want: &[PathBuf], since: u64) -> (usize, Vec<String>) {
    let all = list();
    let (v, missing) = undo::lost(want, since, &all.iter().map(|i| i.gone.clone()).collect::<Vec<_>>());
    let v: Vec<Item> = v.into_iter().map(|i| all[i].clone()).collect();
    let failed = each(&v, back);
    unsafe { SHUpdateRecycleBinIcon() };
    (missing, failed)
}
```


## TRF

Transfert de fichiers (shade-core)

### [TRF-01] Avancement

Octets, fichiers, pause et arrêt, partagés entre les fils.

`crates/shade-core/src/transfer.rs` ligne 13

```rust
#[derive(Default)]
pub struct Gauge {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub files: AtomicU64,
    pub count: AtomicU64,
    pub stop: AtomicBool,
    pub pause: AtomicBool,
    pub name: Mutex<String>,
}
```

### [TRF-02] Disque

Ce que le système doit savoir faire. Remplacé par un faux disque dans les tests.

`crates/shade-core/src/transfer.rs` ligne 38

```rust
pub trait Disk: Sync {
    fn copy(&self, from: &Path, to: &Path, g: &Gauge) -> io::Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn replace(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn folder(&self, like: &Path, to: &Path) -> io::Result<()>;
    fn remove(&self, p: &Path) -> io::Result<()>;
    fn same(&self, a: &Path, b: &Path) -> bool;
    fn joined(&self, a: &Path, b: &Path) -> bool;
    fn room(&self, dir: &Path) -> u64;
    fn lanes(&self, from: &Path, to: &Path) -> usize;
}
```

### [TRF-03] Préparation

Dossiers à créer, fichiers à transférer et conflits, connus avant de toucher au disque.

`crates/shade-core/src/transfer.rs` ligne 75

```rust
#[derive(Debug, Default)]
pub struct Plan {
    pub dirs: Vec<(PathBuf, PathBuf)>,
    pub steps: Vec<Step>,
    pub links: usize,
    pub moving: bool,
    keep: HashSet<PathBuf>,
    used: HashSet<String>,
}
```

### [TRF-04] Nom libre

Nom qui n’existe ni sur le disque ni dans le transfert.

`crates/shade-core/src/transfer.rs` ligne 129

```rust
fn unused(to: &Path, dir: bool, used: &HashSet<String>, label: impl Fn(usize) -> String) -> PathBuf {
    let n = name(to);
    let e = if dir { "" } else { extension(&n) };
    let (stem, dot) = if e.is_empty() { (n.as_str(), "") } else { (&n[..n.len() - e.len() - 1], ".") };
    let base = to.parent().unwrap_or(to);
    (1..).map(|i| base.join(format!("{stem}{}{dot}{e}", label(i)))).find(|p| there(p).is_none() && !used.contains(&key(p))).unwrap_or_else(|| to.into())
}
```

### [TRF-05] Préparer

Refuse un dossier copié dans lui-même et un disque trop plein. Un déplacement sur le même disque est un simple changement de nom.

`crates/shade-core/src/transfer.rs` ligne 155

```rust
pub fn plan(items: &[PathBuf], to: &Path, moving: bool, d: &dyn Disk, g: &Gauge) -> Result<Plan, Refusal> {
    let mut p = Plan { moving, ..Default::default() };
    let into = real(to);
    let mut need = 0;
    for from in items {
        let Some(m) = there(from) else { return Err(Refusal::Unread(from.clone(), "Cet élément n’existe plus.".into())) };
        let dir = m.is_dir() && !m.is_symlink();
        let home = from.parent().is_some_and(|h| real(h) == into);
        if home && moving {
            continue;
        }
        if dir && into.starts_with(&real(from)) {
…
```

### [TRF-06] Parcourir

Un fichier et un dossier de même nom sont gardés tous les deux.

`crates/shade-core/src/transfer.rs` ligne 191

```rust
fn walk(p: &mut Plan, from: PathBuf, to: PathBuf, near: bool, g: &Gauge, need: &mut u64) -> Result<(), Refusal> {
    let mut todo = vec![(from, to)];
    while let Some((from, mut to)) = todo.pop() {
        if g.stopped() {
            return Err(Refusal::Stopped);
        }
        let unread = |e: io::Error| Refusal::Unread(from.clone(), e.to_string());
        let m = fs::symlink_metadata(&from).map_err(unread)?;
        if m.is_symlink() && !near {
            p.links += 1;
            continue;
        }
…
```

### [TRF-07] Erreur qui arrête

Disque plein, débranché ou réseau perdu : le reste n’est pas tenté.

`crates/shade-core/src/transfer.rs` ligne 241

```rust
pub fn fatal(code: i32) -> bool {
    matches!(code, 21 | 39 | 53 | 55 | 59 | 64 | 67 | 112 | 121 | 1167 | 1231 | 1232)
}
```

### [TRF-08] Transférer

Petits fichiers à plusieurs, gros fichiers à part. Un disque dur classique est ménagé.

`crates/shade-core/src/transfer.rs` ligne 275

```rust
pub fn run(p: &mut Plan, clash: Clash, d: &dyn Disk, g: &Gauge) -> Report {
    if clash == Clash::Both {
        for i in 0..p.steps.len() {
            if p.steps[i].taken {
                let to = unused(&p.steps[i].to, false, &p.used, numbered);
                p.used.insert(key(&to));
                (p.steps[i].to, p.steps[i].taken) = (to, false);
            }
        }
    }
    let steps = std::mem::take(&mut p.steps);
    let r = Run {
…
```

### [TRF-09] Un fichier

Le même fichier vu par deux chemins n’est jamais écrasé.

`crates/shade-core/src/transfer.rs` ligne 341

```rust
fn one(&self, s: &Step) {
    if !self.gauge.wait() {
        return;
    }
    if let Some(e) = self.halt.lock().ok().and_then(|h| h.clone()) {
        return self.fail(s, e);
    }
    if let Ok(mut n) = self.gauge.name.lock() {
        *n = name(&s.from);
    }
    if s.taken && (self.clash == Clash::Skip || self.disk.same(&s.from, &s.to)) {
        self.skipped.fetch_add(1, Relaxed);
…
```

### [TRF-10] Porter un fichier

Un remplacement passe par une copie complète à côté. L’original d’un déplacement part après vérification de la copie.

`crates/shade-core/src/transfer.rs` ligne 386

```rust
fn carry(&self, s: &Step) -> io::Result<()> {
    if s.whole {
        return if s.taken { self.disk.replace(&s.from, &s.to) } else { self.disk.rename(&s.from, &s.to) };
    }
    let before = fs::metadata(&s.from)?;
    if s.taken {
        let part = unused(&s.to.with_file_name(format!("{}.shade-copie", name(&s.to))), true, &HashSet::new(), |i| i.to_string());
        let r = self.disk.copy(&s.from, &part, self.gauge).and_then(|_| check(&before, &part)).and_then(|_| self.disk.replace(&part, &s.to));
        if r.is_err() {
            let _ = self.disk.remove(&part);
        }
        r?;
…
```

### [TRF-11] Vitesse

Débit lissé et temps restant.

`crates/shade-core/src/transfer.rs` ligne 421

```rust
#[derive(Debug, Default)]
pub struct Pace {
    last: Option<(f32, u64)>,
    pub speed: f32,
}
```

### [TRF-12] Raison d’un échec

Message court et clair.

`crates/shade-core/src/transfer.rs` ligne 258

```rust
pub fn reason(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(5) => "accès refusé".into(),
        Some(32 | 33) => "ouvert dans un autre programme".into(),
        Some(39 | 112) => "disque plein".into(),
        Some(223) => "trop gros pour ce type de disque".into(),
        Some(21 | 1167) => "disque débranché".into(),
        Some(53 | 55 | 59 | 64 | 67 | 121 | 1231 | 1232) => "connexion réseau perdue".into(),
        _ if e.kind() == io::ErrorKind::AlreadyExists => "un fichier du même nom vient d’arriver".into(),
        _ => {
            let t = e.to_string();
            t.split(" (os error").next().unwrap_or(&t).trim_end_matches('.').to_string()
…
```

### [TRF-13] Trajet inverse

Prépare le retour des fichiers, sans rien écraser ni retirer un dossier qui existait avant.

`crates/shade-core/src/transfer.rs` ligne 91

```rust
pub fn back(t: Trip, g: &Gauge) -> Self {
    let turn = |s: Step| {
        let taken = there(&s.from).is_some() && key(&s.from) != key(&s.to);
        Step { from: s.to, to: s.from, taken, ..s }
    };
    let fresh: HashSet<PathBuf> = t.fresh.into_iter().collect();
    let dirs: Vec<(PathBuf, PathBuf)> = t.dirs.into_iter().map(|(a, b)| (b, a)).collect();
    let keep = dirs.iter().map(|d| &d.0).filter(|d| !fresh.contains(*d)).cloned().collect();
    let steps: Vec<Step> = t.steps.into_iter().map(turn).collect();
    let own: HashSet<&Path> = dirs.iter().map(|d| d.1.as_path()).collect();
    let above: HashSet<&Path> =
        own.iter().copied().chain(steps.iter().map(|s| s.to.as_path())).filter_map(Path::parent).filter(|p| !own.contains(p)).collect();
…
```


## CPI

Copie sous Windows et sa fenêtre

### [CPI-01] Disque de Windows

Copie, déplacement et attributs par les fonctions de Windows.

`crates/shade-win/src/fichiers/copie.rs` ligne 44

```rust
pub struct System;
```

### [CPI-02] Suivi d’une copie

Compte les octets, attend pendant la pause, annule à l’arrêt.

`crates/shade-win/src/fichiers/copie.rs` ligne 61

```rust
unsafe extern "system" fn step(
    _: i64,
    sent: i64,
    _: i64,
    _: i64,
    _: u32,
    _: LPPROGRESS_ROUTINE_CALLBACK_REASON,
    _: HANDLE,
    _: HANDLE,
    data: *const c_void,
) -> COPYPROGRESSROUTINE_PROGRESS {
    let t = unsafe { &mut *(data as *mut Track) };
…
```

### [CPI-03] Disque dur classique

Demande au disque s’il a des plateaux, pour ne lire qu’un fichier à la fois.

`crates/shade-win/src/fichiers/copie.rs` ligne 98

```rust
fn spins(p: &Path) -> bool {
    let Some(r) = root(p).map(|r| r.trim_start_matches("\\\\?\\").to_string()).filter(|r| r.as_bytes().get(1) == Some(&b':') && r.len() == 3) else {
        return false;
    };
    let Ok(f) = fs::OpenOptions::new().access_mode(0).open(format!("\\\\.\\{}", &r[..2])) else { return false };
    let ask = STORAGE_PROPERTY_QUERY { PropertyId: StorageDeviceSeekPenaltyProperty, QueryType: PropertyStandardQuery, ..Default::default() };
    let mut out = DEVICE_SEEK_PENALTY_DESCRIPTOR::default();
    let mut n = 0;
    let r = unsafe {
        DeviceIoControl(
            HANDLE(f.as_raw_handle()),
            IOCTL_STORAGE_QUERY_PROPERTY,
…
```

### [CPI-04] Copier un fichier

Copie du noyau de Windows : dates, attributs et flux gardés, copie faite par le NAS lui-même quand il le peut.

`crates/shade-win/src/fichiers/copie.rs` ligne 123

```rust
fn copy(&self, from: &Path, to: &Path, g: &Gauge) -> io::Result<()> {
    let size = fs::metadata(from)?.len();
    let mut t = Track { gauge: g, last: 0 };
    let r = unsafe { CopyFileExW(&wide(from), &wide(to), Some(step), Some((&raw mut t).cast()), None, COPY_FILE_FAIL_IF_EXISTS) };
    match r {
        Ok(()) => g.done.fetch_add(size.saturating_sub(t.last), Relaxed),
        Err(_) => g.done.fetch_sub(t.last, Relaxed),
    };
    r.map_err(code)
}
```

### [CPI-05] Arrêt propre

Arrête les transferts et attend leur fin avant de quitter.

`crates/shade-win/src/fichiers/copie.rs` ligne 202

```rust
pub fn halt() {
    if let Ok(v) = GAUGES.lock() {
        v.iter().filter_map(Weak::upgrade).for_each(|g| g.stop.store(true, Relaxed));
    }
    let t = Instant::now();
    while busy() && t.elapsed() < Duration::from_secs(5) {
        thread::sleep(Duration::from_millis(20));
    }
}
```

### [CPI-06] Droits manquants

Essaie d’écrire dans un dossier de ce PC. Sinon Windows prend le relais et demande les droits. Jamais sur le réseau.

`crates/shade-win/src/fichiers/copie.rs` ligne 250

```rust
fn denied(to: &Path) -> bool {
    let far = root(to).is_none_or(|r| r.contains("unc\\") || unsafe { GetDriveTypeW(&HSTRING::from(r.trim_start_matches("\\\\?\\"))) } == DRIVE_REMOTE);
    if far {
        return false;
    }
    static N: AtomicUsize = AtomicUsize::new(0);
    let p = to.join(format!(".shade-{}-{}", std::process::id(), N.fetch_add(1, Relaxed)));
    let r = fs::OpenOptions::new().write(true).create_new(true).custom_flags(FILE_FLAG_DELETE_ON_CLOSE.0).open(&p);
    r.is_err_and(|e| e.kind() == io::ErrorKind::PermissionDenied)
}
```

### [CPI-07] Travail

Prépare, pose les questions, transfère, puis propose de réessayer.

`crates/shade-win/src/fichiers/copie.rs` ligne 267

```rust
fn labour(load: Load, name: &str, owner: isize, g: &Gauge, out: &Line, back: &Receiver<Reply>) -> bool {
    match load {
        Load::Items(items, to, moving) => {
            let mut t = Trip::default();
            forth(&items, &to, moving, (name, owner), g, out, back, &mut t);
            if !t.empty() {
                annuler::note(name.into(), if moving { Deed::Moved(t) } else { Deed::Made(t) });
            }
            true
        }
        Load::Back(t) => {
            let mut p = Plan::back(t, g);
…
```

### [CPI-08] Lancer

Chaque transfert a son fil et sa fenêtre, montrée après 0,4 seconde.

`crates/shade-win/src/fichiers/copie.rs` ligne 379

```rust
pub fn start(owner: HWND, items: Vec<PathBuf>, to: PathBuf, moving: bool) {
    let owner = owner.0 as isize;
    ACTIVE.fetch_add(1, Relaxed);
    thread::spawn(move || {
        let title = format!("{} de {}", if moving { "Déplacement" } else { "Copie" }, annuler::what(&items));
        let place = place_name(&to.to_string_lossy());
        window(owner, Load::Items(items, to, moving), title, place);
        bus::tell(bus::FILES);
        ACTIVE.fetch_sub(1, Relaxed);
        host::ended();
    });
}
```

### [CPI-09] Étapes

Travail, question, refus ou bilan.

`crates/shade-win/src/fichiers/copie.rs` ligne 555

```rust
fn hear(&mut self, s: Say) {
    self.phase = match s {
        Say::Ask(n) => Phase::Ask(n),
        Say::Refused(t) => Phase::Refused(t),
        Say::End { failed, links } => Phase::End(failed, links),
        Say::Going => Phase::Work,
        Say::Over => return,
    };
    self.pace = Pace::default();
    self.draw();
    self.panel.show(true);
}
```

### [CPI-10] Dessin

Avancement, débit, temps restant et boutons.

`crates/shade-win/src/fichiers/copie.rs` ligne 610

```rust
fn draw(&mut self) {
    let k = self.k;
    let [x, y, w, h] = self.panel.at;
    let need = match &self.phase {
        Phase::Work | Phase::Ask(_) | Phase::Refused(_) => 136.0,
        Phase::End(v, _) => 136.0 + 20.0 * v.len().min(4).saturating_sub(1) as f32,
    };
    let need = (need * k) as i32;
    let at = [x, y + h - need, w, need];
    let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: 0 };
    self.panel.begin(at, (self.glass.arrondi * k).min(28.0 * k), &skin);
    let (ink, accent, hot) = (self.ink, self.accent, self.hot);
…
```

### [CPI-11] Faire le travail

Boucle de transfert et nouvel essai des échecs ; note ce qui a réussi.

`crates/shade-win/src/fichiers/copie.rs` ligne 323

```rust
fn drive(p: &mut Plan, clash: Clash, links: usize, g: &Gauge, out: &Line, back: &Receiver<Reply>, log: &mut Trip) -> bool {
    loop {
        let mut r = run(p, clash, &System, g);
        log.add(&mut r);
        if r.stopped || r.failed.is_empty() && links == 0 {
            return !r.stopped;
        }
        let failed = r.failed.iter().map(|(s, e)| (net::last(&s.from.to_string_lossy()).to_string(), e.clone())).collect();
        out.say(Say::End { failed, links });
        if !matches!(back.recv(), Ok(Reply::Retry)) {
            return r.failed.is_empty();
        }
…
```

### [CPI-12] Retour

Annule un déplacement avec la même fenêtre de progression.

`crates/shade-win/src/fichiers/copie.rs` ligne 393

```rust
pub fn back(owner: isize, name: String, t: Trip) -> bool {
    ACTIVE.fetch_add(1, Relaxed);
    let place = t.steps.first().and_then(|s| s.from.parent()).map(|p| place_name(&p.to_string_lossy())).unwrap_or_default();
    let ok = window(owner, Load::Back(t), format!("Annulation : {name}"), place);
    ACTIVE.fetch_sub(1, Relaxed);
    ok
}
```


## PAR

Machines et partages du réseau

### [PAR-01] Machines du réseau

Machines connues, puis celles que Windows voit et celles qui annoncent un partage. Dix secondes au plus.

`crates/shade-win/src/fichiers/reseau.rs` ligne 36

```rust
pub fn machines(known: &[String], mut f: impl FnMut(Entry) -> bool) -> Result<()> {
    let mut seen = HashSet::new();
    for n in known {
        if seen.insert(fold(n)) && !f(machine(n)) {
            return Ok(());
        }
    }
    let (tx, rx) = channel::<String>();
    let far = tx.clone();
    thread::spawn(move || {
        let _ = neighbours(&far);
    });
…
```

### [PAR-02] Voisins de Windows

Contenu du dossier Réseau de Windows, limité aux ordinateurs.

`crates/shade-win/src/fichiers/reseau.rs` ligne 59

```rust
fn neighbours(tx: &Sender<String>) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let all: IShellItem = SHGetKnownFolderItem(&FOLDERID_NetworkFolder, KF_FLAG_DEFAULT, None)?;
        let all: IEnumShellItems = all.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut one = [None];
            let mut n = 0;
            all.Next(&mut one, Some(&mut n))?;
            let Some(i) = one[0].take().filter(|_| n == 1) else { return Ok(()) };
            let Ok(p) = i.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING) else { continue };
            let s = p.to_string().unwrap_or_default();
…
```

### [PAR-03] Annonce reçue

Lit une réponse mDNS et libère sa mémoire.

`crates/shade-win/src/fichiers/reseau.rs` ligne 85

```rust
unsafe extern "system" fn heard(_: u32, _: *const c_void, first: *const DNS_RECORDW) {
    let (mut hosts, mut names) = (Vec::new(), Vec::new());
    let mut r = first;
    while let Some(d) = unsafe { r.as_ref() } {
        let (p, v) = match DNS_TYPE(d.wType) {
            DNS_TYPE_SRV => (unsafe { d.Data.SRV.pNameTarget }, &mut hosts),
            DNS_TYPE_PTR => (unsafe { d.Data.PTR.pNameHost }, &mut names),
            _ => (PWSTR::null(), &mut names),
        };
        if !p.is_null() {
            v.extend(net::announced(&unsafe { p.to_string() }.unwrap_or_default()));
        }
…
```

### [PAR-04] Recherche des partages

Demande mDNS de quatre secondes sur le réseau local, à l’ouverture de la page Réseau seulement.

`crates/shade-win/src/fichiers/reseau.rs` ligne 108

```rust
fn services(tx: &Sender<String>) {
    let ask = DNS_SERVICE_BROWSE_REQUEST {
        Version: DNS_QUERY_REQUEST_VERSION1.0,
        InterfaceIndex: 0,
        QueryName: w!("_smb._tcp.local"),
        Anonymous: DNS_SERVICE_BROWSE_REQUEST_0 { pBrowseCallback: Some(heard) },
        pQueryContext: std::ptr::null_mut(),
    };
    let mut stop = DNS_SERVICE_CANCEL::default();
    if unsafe { DnsServiceBrowse(&ask, &mut stop) } != PENDING {
        return;
    }
…
```

### [PAR-05] Partages d’une machine

Dossiers partagés visibles, sans les partages d’administration.

`crates/shade-win/src/fichiers/reseau.rs` ligne 131

```rust
pub fn shares(host: &str, mut f: impl FnMut(Entry) -> bool) -> Result<()> {
    let server = HSTRING::from(format!("\\\\{host}"));
    let mut resume = 0u32;
    loop {
        let (mut b, mut n, mut all) = (std::ptr::null_mut::<u8>(), 0u32, 0u32);
        let r = WIN32_ERROR(unsafe { NetShareEnum(&server, 1, &mut b, u32::MAX, &mut n, &mut all, Some(&mut resume)) });
        let mut go = r == ERROR_MORE_DATA;
        if (r == ERROR_SUCCESS || go) && !b.is_null() {
            let v = unsafe { std::slice::from_raw_parts(b as *const SHARE_INFO_1, n as usize) };
            for s in v.iter().filter(|s| s.shi1_type.0 & 0x8000_00FF == 0) {
                let name = unsafe { s.shi1_netname.to_string() }.unwrap_or_default();
                if !name.is_empty() && !name.ends_with('$') && !f(machine(&name)) {
…
```

### [PAR-06] Identifiant demandé

Erreurs qui se règlent en se connectant.

`crates/shade-win/src/fichiers/reseau.rs` ligne 158

```rust
pub fn locked(dir: &Path, code: u32) -> bool {
    net::host(&dir.to_string_lossy()).is_some() && matches!(code, 5 | 65 | 86 | 1219 | 1244 | 1272 | 1311 | 1326..=1331 | 1385 | 1907 | 1909 | 2202)
}
```

### [PAR-07] Raison d’un échec réseau

Message clair selon l’erreur de Windows.

`crates/shade-win/src/fichiers/reseau.rs` ligne 163

```rust
pub fn reason(dir: &Path, code: u32) -> Option<String> {
    let p = dir.to_string_lossy();
    let host = net::host(&p)?;
    Some(match code {
        5 | 65 | 1244 => format!("« {host} » demande un identifiant."),
        86 | 1326 => "Identifiant ou mot de passe refusé.".into(),
        1219 => format!("Windows est déjà connecté à « {host} » avec un autre identifiant."),
        1272 => format!("« {host} » propose un accès invité, que Windows bloque. Connectez-vous avec un identifiant."),
        1327..=1331 | 1385 | 1907 | 1909 => "Ce compte ne peut pas ouvrir de session sur cette machine.".into(),
        53 | 64 | 121 | 1203 | 1231 | 1232 => format!("« {host} » ne répond pas. Vérifiez son nom et qu’elle est allumée."),
        67 => "Ce partage n’existe pas sur cette machine.".into(),
        50 | 1702..=1727 => format!("« {host} » ne donne pas la liste de ses partages. Tapez \\\\{host}\\ suivi du nom du partage."),
…
```

### [PAR-08] Connexion

Windows demande et garde l’identifiant. SHADE ne le voit pas.

`crates/shade-win/src/fichiers/reseau.rs` ligne 180

```rust
pub fn login(post: Post, hwnd: isize, dir: std::path::PathBuf) {
    thread::spawn(move || {
        let p = dir.to_string_lossy().into_owned();
        let Some(h) = net::host(&p) else { return };
        let root = match net::spot(&p) {
            Spot::Host => format!("\\\\{h}\\IPC$"),
            _ => p.split('\\').take(4).collect::<Vec<_>>().join("\\"),
        };
        let mut name: Vec<u16> = root.encode_utf16().chain([0]).collect();
        let n = NETRESOURCEW { dwType: RESOURCETYPE_ANY, lpRemoteName: PWSTR(name.as_mut_ptr()), ..Default::default() };
        let r = unsafe { WNetAddConnection3W(Some(HWND(hwnd as *mut _)), &n, PCWSTR::null(), PCWSTR::null(), CONNECT_INTERACTIVE | CONNECT_PROMPT) };
        match r {
…
```

### [PAR-09] Lettres libres

Lettres de lecteur disponibles, de Z à D.

`crates/shade-win/src/fichiers/reseau.rs` ligne 207

```rust
fn letters() -> Vec<String> {
    let used = unsafe { GetLogicalDrives() };
    ('D'..='Z').rev().filter(|c| used & (1 << (*c as u32 - 'A' as u32)) == 0).map(|c| format!("{c}:")).collect()
}
```

### [PAR-10] Connecter un lecteur

Fenêtre de choix de la lettre et du dossier partagé.

`crates/shade-win/src/fichiers/reseau.rs` ligne 213

```rust
pub fn plug(owner: HWND, from: &str) {
    let list = letters();
    if list.is_empty() {
        return sys::alert("Toutes les lettres de lecteur sont déjà prises.");
    }
    let mut fields = vec![
        Field::choice("Lecteur", list, 0),
        Field::text("Dossier partagé", from, "\\\\serveur\\partage"),
        Field::check("Se reconnecter à l’ouverture de session", true),
        Field::check("Utiliser un autre identifiant", false),
    ];
    loop {
…
```

### [PAR-11] Attacher

Windows connecte le lecteur et demande l’identifiant si besoin.

`crates/shade-win/src/fichiers/reseau.rs` ligne 248

```rust
fn attach(owner: isize, letter: &str, dir: &str, flags: NET_CONNECT_FLAGS) {
    let z = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (mut local, mut remote) = (z(letter), z(dir));
    let n = NETRESOURCEW { dwType: RESOURCETYPE_DISK, lpLocalName: PWSTR(local.as_mut_ptr()), lpRemoteName: PWSTR(remote.as_mut_ptr()), ..Default::default() };
    let e = unsafe { WNetAddConnection3W(Some(HWND(owner as *mut _)), &n, PCWSTR::null(), PCWSTR::null(), flags) };
    match e {
        ERROR_SUCCESS => bus::tell(bus::FILES),
        ERROR_CANCELLED => {}
        ERROR_ALREADY_ASSIGNED | ERROR_DEVICE_ALREADY_REMEMBERED => {
            sys::alert(&format!("La lettre {letter} est déjà réservée à un autre lecteur réseau. Choisissez-en une autre."))
        }
        e => sys::alert(&reason(Path::new(dir), e.0).unwrap_or_else(|| windows::core::Error::from(e.to_hresult()).message())),
…
```

### [PAR-12] Déconnecter un lecteur

Demande confirmation, une seconde fois si le lecteur est utilisé.

`crates/shade-win/src/fichiers/reseau.rs` ligne 264

```rust
pub fn unplug(root: &str) {
    let letter: String = root.chars().take(2).collect();
    let name = HSTRING::from(letter.as_str());
    if !sys::confirm(
        "Déconnecter le lecteur réseau",
        &format!("Le lecteur {letter} disparaîtra de ce PC. Les fichiers restent sur la machine distante."),
        "Déconnecter",
    ) {
        return;
    }
    thread::spawn(move || {
        let cut = |force| unsafe { WNetCancelConnection2W(&name, CONNECT_UPDATE_PROFILE, force) };
…
```


## EXP

Lecture des dossiers

### [EXP-01] Disque

Lettre, nom, espace libre et type d’un disque.

`crates/shade-win/src/fichiers/scan.rs` ligne 34

```rust
#[derive(Debug, Clone, Default)]
pub struct Volume {
    pub root: String,
    pub label: String,
    pub free: u64,
    pub total: u64,
    pub kind: u32,
}
```

### [EXP-02] Aperçu

Image, texte et informations d’un élément.

`crates/shade-win/src/fichiers/scan.rs` ligne 68

```rust
#[derive(Default)]
pub struct Preview {
    pub path: PathBuf,
    pub image: Option<Pixmap>,
    pub text: Vec<String>,
    pub facts: Vec<(&'static str, String)>,
}
```

### [EXP-03] Nouvelles

Résultats envoyés à la fenêtre par les fils de travail.

`crates/shade-win/src/fichiers/scan.rs` ligne 77

```rust
pub enum News {
    Batch(u64, Vec<Entry>),
    Gone(u64, Vec<corbeille::Item>),
    Done(u64, std::result::Result<(), (String, bool)>),
    Changed(PathBuf),
    Volumes(Vec<Volume>),
    Preview(u64, Preview),
    Glass(Box<Option<(Arc<Backdrop>, screen::Monitor)>>),
    Thumb(u64, Option<Pixmap>),
    Worked(std::result::Result<Vec<PathBuf>, ArchiveError>),
}
```

### [EXP-04] Envoi

Envoie un résultat et réveille la fenêtre.

`crates/shade-win/src/fichiers/scan.rs` ligne 90

```rust
#[derive(Clone)]
pub struct Post {
    tx: Sender<News>,
    hwnd: isize,
}
```

### [EXP-05] Chemin long

Chemin sans la limite de 260 caractères.

`crates/shade-win/src/fichiers/scan.rs` ligne 135

```rust
pub fn long(p: &Path) -> HSTRING {
    let s = p.to_string_lossy().replace('/', "\\");
    if s.starts_with("\\\\?\\") {
        HSTRING::from(&s)
    } else if let Some(r) = s.strip_prefix("\\\\") {
        HSTRING::from(format!("\\\\?\\UNC\\{r}"))
    } else {
        HSTRING::from(format!("\\\\?\\{s}"))
    }
}
```

### [EXP-06] Parcours

Lit un dossier par grands lots, avec toutes les informations en une fois.

`crates/shade-win/src/fichiers/scan.rs` ligne 147

```rust
fn each(dir: &Path, mut f: impl FnMut(Entry) -> bool) -> Result<()> {
    let mut d = WIN32_FIND_DATAW::default();
    let mask = long(&dir.join("*"));
    let h = unsafe { FindFirstFileExW(&mask, FindExInfoBasic, (&raw mut d).cast(), FindExSearchNameMatch, None, FIND_FIRST_EX_LARGE_FETCH) }?;
    let r = loop {
        let n = &d.cFileName[..d.cFileName.iter().position(|c| *c == 0).unwrap_or(d.cFileName.len())];
        let name = String::from_utf16_lossy(n);
        if name != "." && name != ".." {
            let a = d.dwFileAttributes;
            let e = Entry::new(
                &name,
                (d.nFileSizeHigh as u64) << 32 | d.nFileSizeLow as u64,
…
```

### [EXP-07] Liste

Lit un dossier sur un fil séparé et affiche au fur et à mesure.

`crates/shade-win/src/fichiers/scan.rs` ligne 177

```rust
pub fn list(post: Post, id: u64, live: Arc<AtomicU64>, dir: PathBuf, known: Vec<String>) {
    thread::spawn(move || {
        if let Some((zip, inner)) = work::inside(&dir) {
            return packed(&post, id, &zip, &inner, None);
        }
        let mut v = Vec::with_capacity(512);
        let mut at = Instant::now();
        let s = dir.to_string_lossy().into_owned();
        let slow = net::spot(&s) == Spot::Net;
        let mut add = |e| {
            v.push(e);
            if slow || v.len() >= 256 && at.elapsed() > Duration::from_millis(60) {
…
```

### [EXP-08] Cause d’une erreur

Message clair pour les erreurs courantes.

`crates/shade-win/src/fichiers/scan.rs` ligne 219

```rust
pub fn reason(e: &windows::core::Error) -> String {
    match e.code().0 as u32 & 0xFFFF {
        5 => "Accès refusé. Ce dossier demande des droits supplémentaires.".into(),
        2 | 3 => "Ce dossier n’existe plus.".into(),
        21 => "Le lecteur n’est pas prêt.".into(),
        53 | 64 | 67 | 1231 => "Emplacement réseau injoignable.".into(),
        _ => e.message(),
    }
}
```

### [EXP-09] Recherche

Parcourt les sous-dossiers sur plusieurs fils, sans suivre les liens.

`crates/shade-win/src/fichiers/scan.rs` ligne 230

```rust
pub fn search(post: Post, id: u64, live: Arc<AtomicU64>, dir: PathBuf, what: String) {
    let want = fold(what.trim());
    thread::spawn(move || {
        if let Some((zip, inner)) = work::inside(&dir) {
            return packed(&post, id, &zip, &inner, Some(&want));
        }
        let queue = Arc::new((Mutex::new((vec![PathBuf::new()], 0usize)), std::sync::Condvar::new()));
        let n = thread::available_parallelism().map(|n| n.get().clamp(2, 8)).unwrap_or(4);
        let total = Arc::new(AtomicU64::new(0));
        let hands: Vec<_> = (0..n)
            .map(|_| {
                let (queue, live, post, dir, want, total) = (queue.clone(), live.clone(), post.clone(), dir.clone(), want.clone(), total.clone());
…
```

### [EXP-10] Surveillance

Signale les changements du dossier affiché.

`crates/shade-win/src/fichiers/scan.rs` ligne 302

```rust
pub fn watch(post: Post) -> Sender<PathBuf> {
    let (tx, rx) = channel::<PathBuf>();
    thread::spawn(move || {
        let what = FILE_NOTIFY_CHANGE_FILE_NAME
            | FILE_NOTIFY_CHANGE_DIR_NAME
            | FILE_NOTIFY_CHANGE_SIZE
            | FILE_NOTIFY_CHANGE_LAST_WRITE
            | FILE_NOTIFY_CHANGE_ATTRIBUTES;
        let Ok(mut path) = rx.recv() else { return };
        loop {
            let h = if flat(&path) { None } else { unsafe { FindFirstChangeNotificationW(&long(&path), false, what) }.ok() };
            let next = loop {
…
```

### [EXP-11] Disques présents

Relève les disques toutes les quatre secondes.

`crates/shade-win/src/fichiers/scan.rs` ligne 337

```rust
pub fn volumes(post: Post) {
    thread::spawn(move || {
        let mut old: Vec<Volume> = Vec::new();
        loop {
            let mask = unsafe { GetLogicalDrives() };
            let mut v: Vec<Volume> = Vec::new();
            for r in (0..26u8).filter(|i| mask & (1 << i) != 0).map(|i| format!("{}:\\", (b'A' + i) as char)) {
                if unsafe { GetDriveTypeW(&HSTRING::from(&r)) } != DRIVE_REMOTE {
                    v.push(volume(&r));
                } else {
                    let known = old.iter().find(|o| o.root == r).cloned();
                    v.push(known.unwrap_or_else(|| Volume { label: share(&r), kind: DRIVE_REMOTE, root: r, ..Default::default() }));
…
```

### [EXP-12] Date

Date locale lisible.

`crates/shade-win/src/fichiers/scan.rs` ligne 389

```rust
pub fn date(t: u64) -> String {
    let f = FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
    let (mut u, mut l) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    if t == 0 || unsafe { FileTimeToSystemTime(&f, &mut u).and_then(|_| SystemTimeToTzSpecificLocalTime(None, &u, &mut l)) }.is_err() {
        return String::new();
    }
    format!("{:02}/{:02}/{} {:02}:{:02}", l.wDay, l.wMonth, l.wYear, l.wHour, l.wMinute)
}
```

### [EXP-13] Fil d’aperçu

Prépare l’aperçu du dernier élément choisi.

`crates/shade-win/src/fichiers/scan.rs` ligne 401

```rust
pub fn preview(post: Post) -> (Sender<Ask>, Arc<AtomicU64>) {
    let (tx, rx) = channel::<Ask>();
    let live = Arc::new(AtomicU64::new(0));
    let now = live.clone();
    thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        while let Ok(mut r) = rx.recv() {
            if let Some(n) = rx.try_iter().last() {
                r = n;
            }
            let (id, path, dir, side) = r;
            let mut p = Preview { path: path.clone(), ..Default::default() };
…
```

### [EXP-14] Début d’un texte

Lit les premières lignes, sauf pour un fichier binaire.

`crates/shade-win/src/fichiers/scan.rs` ligne 485

```rust
fn lines(p: &Path) -> Vec<String> {
    use std::io::Read;
    let mut b = Vec::new();
    let ok = std::fs::File::open(p).and_then(|f| f.take(12_288).read_to_end(&mut b)).is_ok();
    let b = b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&b);
    let t = if let Some(w) = b.strip_prefix(&[0xFF, 0xFE]) {
        String::from_utf16_lossy(&w.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>())
    } else if !ok || b.contains(&0) {
        return Vec::new();
    } else {
        String::from_utf8_lossy(b).into_owned()
    };
…
```

### [EXP-15] Taille d’un dossier

Mesure un dossier, annulée si le choix change.

`crates/shade-win/src/fichiers/scan.rs` ligne 501

```rust
fn measure(post: &Post, id: u64, live: &AtomicU64, root: &Path) {
    let (mut size, mut files, mut dirs) = (0u64, 0usize, 0usize);
    let mut todo = vec![root.to_path_buf()];
    let mut at = Instant::now();
    let send = |size, files, dirs, end| {
        let more = if end { "" } else { " …" };
        let facts = vec![
            ("Contenu", format!("{}, {}{more}", count(files, "fichier", "fichiers"), count(dirs, "dossier", "dossiers"))),
            ("Taille", format!("{}{more}", weight(size))),
        ];
        post.send(News::Preview(id, Preview { path: root.to_path_buf(), facts, ..Default::default() }));
    };
…
```

### [EXP-16] Fond de la fenêtre

Prépare le verre sur un fil séparé.

`crates/shade-win/src/fichiers/scan.rs` ligne 538

```rust
pub fn glass(post: Post, blur: f32, at: (i32, i32), busy: Arc<AtomicBool>) -> bool {
    if busy.swap(true, Ordering::Relaxed) {
        return false;
    }
    thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let all = screen::monitors();
        let m = all.iter().find(|m| m.contains(at.0, at.1)).or(all.first()).cloned();
        let b = m.and_then(|m| Some((screen::shared(&m, &all, blur)?.0, m)));
        busy.store(false, Ordering::Relaxed);
        post.send(News::Glass(Box::new(b)));
    });
…
```

### [EXP-17] Partage d’un lecteur réseau

Nom du dossier partagé et du serveur. Un serveur lent ne bloque pas l’affichage des autres disques.

`crates/shade-win/src/fichiers/scan.rs` ligne 368

```rust
fn share(root: &str) -> String {
    let mut b = [0u16; 512];
    let mut n = b.len() as u32;
    let r = unsafe { WNetGetConnectionW(&HSTRING::from(root.trim_end_matches('\\')), Some(PWSTR(b.as_mut_ptr())), &mut n) };
    if r == ERROR_SUCCESS { place_name(&sys::wide(&b)) } else { String::new() }
}
```

### [EXP-19] Genre d’un disque

Nom et icône : local, amovible, réseau ou optique.

`crates/shade-win/src/fichiers/scan.rs` ligne 53

```rust
pub fn sort(&self) -> (&'static str, &'static str) {
    match self.kind {
        DRIVE_REMOTE => ("Lecteur réseau", icons::SERVER),
        DRIVE_REMOVABLE => ("Disque amovible", icons::USB),
        DRIVE_CDROM => ("Lecteur optique", icons::DISC),
        _ => ("Disque local", icons::DRIVE),
    }
}
```

### [EXP-20] Page sans dossier

« Ce PC », le réseau et une machine ne reçoivent ni fichier ni collage.

`crates/shade-win/src/fichiers/scan.rs` ligne 112

```rust
pub fn flat(p: &Path) -> bool {
    net::spot(&p.to_string_lossy()) != Spot::Folder || work::inside(p).is_some()
}
```

### [EXP-21] Lecture d’une archive

Un niveau ou une recherche, envoyés comme un dossier ordinaire.

`crates/shade-win/src/fichiers/scan.rs` ligne 117

```rust
fn packed(post: &Post, id: u64, zip: &Path, inner: &str, find: Option<&str>) {
    let gone = || ("Ce dossier n’est plus dans l’archive.".to_string(), false);
    let r = match work::catalogue(zip) {
        Ok(c) => match find {
            Some(w) => Ok(c.search(inner, w, 100_000)),
            None => c.level(inner).ok_or_else(gone),
        },
        Err(e) => Err((e.to_string(), false)),
    };
    let (v, r) = match r {
        Ok(v) => (v, Ok(())),
        Err(e) => (Vec::new(), Err(e)),
…
```

### [EXP-22] Fiche d’une vidéo ou d’un son

Dimensions, définition, cadence et durée, lues dans les propriétés de Windows.

`crates/shade-win/src/fichiers/scan.rs` ligne 460

```rust
fn film(p: &Path) -> Vec<(&'static str, String)> {
    let Ok(s) = (unsafe { SHGetPropertyStoreFromParsingName::<_, _, IPropertyStore>(&HSTRING::from(p.as_os_str()), None, GPS_DEFAULT) }) else {
        return Vec::new();
    };
    let get = |fmtid, pid| {
        let v = unsafe { s.GetValue(&PROPERTYKEY { fmtid, pid }) }.map(|v| v.to_string()).unwrap_or_default();
        v.trim().parse::<u64>().unwrap_or(0)
    };
    let (mut w, mut h) = (get(FILM, 3) as u32, get(FILM, 4) as u32);
    if matches!(get(FILM, 42), 90 | 270) && w > h {
        (w, h) = (h, w);
    }
…
```


## BIB

Archives lues par Windows

### [BIB-01] Fonctions de la bibliothèque

Lecture par archiveint.dll, la bibliothèque livrée avec Windows.

`crates/shade-win/src/fichiers/biblio.rs` ligne 14

```rust
struct Lib {
    new: unsafe extern "C" fn() -> Ptr,
    free: unsafe extern "C" fn(Ptr) -> i32,
    filters: unsafe extern "C" fn(Ptr) -> i32,
    formats: unsafe extern "C" fn(Ptr) -> i32,
    open: unsafe extern "C" fn(Ptr, PCWSTR, usize) -> i32,
    next: unsafe extern "C" fn(Ptr, *mut Ptr) -> i32,
    data: unsafe extern "C" fn(Ptr, *mut u8, usize) -> isize,
    bytes: unsafe extern "C" fn(Ptr, i32) -> i64,
    error: unsafe extern "C" fn(Ptr) -> *const c_char,
    wide: unsafe extern "C" fn(Ptr) -> *const u16,
    utf8: unsafe extern "C" fn(Ptr) -> *const c_char,
…
```

### [BIB-02] Chargement de la bibliothèque

Prise seulement dans le dossier système, à la première archive ouverte.

`crates/shade-win/src/fichiers/biblio.rs` ligne 37

```rust
#[allow(clippy::missing_transmute_annotations)]
fn lib() -> Option<&'static Lib> {
    static LIB: OnceLock<Option<Lib>> = OnceLock::new();
    LIB.get_or_init(|| unsafe {
        let m = LoadLibraryExW(w!("archiveint.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        macro_rules! get {
            ($n:literal) => {
                std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(m, PCSTR(concat!($n, "\0").as_ptr()))?)
            };
        }
        Some(Lib {
            new: get!("archive_read_new"),
…
```

### [BIB-03] Contenu d’un élément

Lecture suivie, avec avancement et arrêt.

`crates/shade-win/src/fichiers/biblio.rs` ligne 94

```rust
struct Body<'a>(&'a Open, bool, &'a Meter);
```

### [BIB-04] En-tête d’un élément

Nom, taille et date. Les liens symboliques et les périphériques sont ignorés.

`crates/shade-win/src/fichiers/biblio.rs` ligne 113

```rust
pub struct Head {
    pub at: Vec<String>,
    pub dir: bool,
    pub link: Option<Vec<String>>,
    pub size: u64,
    pub time: Option<SystemTime>,
}
```

### [BIB-05] Parcours d’une archive

7z, RAR, tar et cab, un élément après l’autre.

`crates/shade-win/src/fichiers/biblio.rs` ligne 151

```rust
pub fn walk(p: &Path, m: &Meter, mut each: impl FnMut(Head, &mut dyn Read) -> Result<(), ArchiveError>) -> Result<(), ArchiveError> {
    let l = lib().ok_or_else(|| ArchiveError::Broken("ce Windows ne sait pas lire ce format".into()))?;
    m.total.store(std::fs::metadata(p).map(|d| d.len()).unwrap_or(0), Ordering::Relaxed);
    let a = Open(l, unsafe { (l.new)() });
    if a.1.is_null() {
        return Err(ArchiveError::Broken("mémoire insuffisante".into()));
    }
    unsafe {
        (l.filters)(a.1);
        (l.formats)(a.1);
        if (l.open)(a.1, PCWSTR(HSTRING::from(p.as_os_str()).as_ptr()), 1 << 17) != 0 {
            return Err(a.fault());
…
```

### [BIB-06] Noms bruts d’un tar

Les tar écrits en UTF-8 sans le dire gardent leurs accents.

`crates/shade-win/src/fichiers/biblio.rs` ligne 126

```rust
fn plain(p: *const c_char) -> Option<String> {
    let s = (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) })?.to_str().ok()?;
    (!s.is_ascii()).then(|| s.into())
}
```


## OPE

Opérations de Windows

### [OPE-01] Opération

Copie, déplacement, corbeille, suppression définitive ou renommage.

`crates/shade-win/src/fichiers/ops.rs` ligne 26

```rust
pub enum Job {
    Copy(Vec<PathBuf>, PathBuf),
    Move(Vec<PathBuf>, PathBuf),
    Trash(Vec<PathBuf>),
    Erase(Vec<PathBuf>),
    Rename(PathBuf, String),
}
```

### [OPE-02] Exécution

Confie l’opération à Windows, avec sa fenêtre de progression, ses questions et la corbeille.

`crates/shade-win/src/fichiers/ops.rs` ligne 39

```rust
pub fn run(owner: HWND, job: Job) {
    let h = owner.0 as isize;
    match job {
        Job::Copy(v, to) => copie::start(owner, v, to, false),
        Job::Move(v, to) => copie::start(owner, v, to, true),
        job => {
            thread::spawn(move || {
                if let Job::Erase(v) = &job
                    && !sure(v)
                {
                    return;
                }
…
```

### [OPE-03] Bloc partagé

Mémoire confiée au presse-papiers.

`crates/shade-win/src/clip.rs` ligne 9

```rust
pub fn global(bytes: &[u8]) -> Result<HGLOBAL> {
    unsafe {
        let g = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
        let p = GlobalLock(g).cast::<u8>();
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
            let _ = GlobalUnlock(g);
        }
        Ok(g)
    }
}
```

### [OPE-04] Copier des fichiers

Presse-papiers compatible avec les autres applications.

`crates/shade-win/src/fichiers/ops.rs` ligne 150

```rust
pub fn copy(owner: HWND, v: &[PathBuf], cut: bool) -> Result<()> {
    let mut b: Vec<u8> = Vec::new();
    for n in [size_of::<DROPFILES>() as u32, 0, 0, 0, 1] {
        b.extend(n.to_le_bytes());
    }
    for p in v {
        b.extend(p.to_string_lossy().encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    }
    b.extend([0, 0]);
    let e = if cut { DROPEFFECT_MOVE.0 } else { DROPEFFECT_COPY.0 | DROPEFFECT_LINK.0 };
    unsafe {
        OpenClipboard(Some(owner))?;
…
```

### [OPE-05] Copier un texte

Texte dans le presse-papiers.

`crates/shade-win/src/clip.rs` ligne 22

```rust
pub fn copy_text(owner: HWND, t: &str) -> Result<()> {
    let b: Vec<u8> = t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    unsafe {
        OpenClipboard(Some(owner))?;
        let _ = EmptyClipboard();
        let r = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(global(&b)?.0)));
        let _ = CloseClipboard();
        r.map(|_| ())
    }
}
```

### [OPE-06] Fichiers déposés

Lit une liste de fichiers reçue.

`crates/shade-win/src/fichiers/ops.rs` ligne 171

```rust
pub fn dropped(h: HDROP) -> Vec<PathBuf> {
    unsafe {
        (0..DragQueryFileW(h, u32::MAX, None))
            .map(|i| {
                let mut b = vec![0u16; DragQueryFileW(h, i, None) as usize + 1];
                DragQueryFileW(h, i, Some(&mut b));
                PathBuf::from(String::from_utf16_lossy(&b[..b.len() - 1]))
            })
            .collect()
    }
}
```

### [OPE-07] Coller

Copie ou déplace les fichiers du presse-papiers.

`crates/shade-win/src/fichiers/ops.rs` ligne 184

```rust
pub fn can_paste() -> bool {
    unsafe { IsClipboardFormatAvailable(CF_HDROP.0 as u32) }.is_ok()
}
```

### [OPE-08] Identifiants

Identifiants Windows des éléments, libérés automatiquement.

`crates/shade-win/src/fichiers/ops.rs` ligne 213

```rust
fn idlists(v: &[PathBuf]) -> Vec<*mut ITEMIDLIST> {
    v.iter().map(|p| unsafe { ILCreateFromPathW(&HSTRING::from(p.as_os_str())) }).filter(|p| !p.is_null()).collect()
}
```

### [OPE-09] Glisser

Glisse des éléments vers une autre application.

`crates/shade-win/src/fichiers/ops.rs` ligne 237

```rust
pub fn drag(owner: HWND, v: &[PathBuf]) -> Result<()> {
    unsafe {
        let d: IDataObject = Lists::new(v).array()?.BindToHandler(None, &BHID_DataObject)?;
        SHDoDragDrop(Some(owner), &d, None, DROPEFFECT_COPY | DROPEFFECT_MOVE | DROPEFFECT_LINK).map(|_| ())
    }
}
```

### [OPE-10] Menu Windows

Menu complet de Windows, chargé seulement à la demande.

`crates/shade-win/src/fichiers/ops.rs` ligne 245

```rust
pub fn shell_menu(owner: HWND, v: &[PathBuf]) -> Result<()> {
    unsafe {
        let m: IContextMenu = Lists::new(v).array()?.BindToHandler(None, &BHID_SFUIObject)?;
        let h = CreatePopupMenu()?;
        m.QueryContextMenu(h, 0, 1, 0x7FFF, CMF_NORMAL | CMF_EXPLORE).ok()?;
        let id = menu::show(rows_of(h, m.cast::<IContextMenu2>().ok().as_ref(), 0), Place::Cursor);
        let verb = id.map(|id| {
            let mut b = [0u16; 64];
            let _ = m.GetCommandString(id as usize - 1, GCS_VERBW, None, PSTR(b.as_mut_ptr().cast()), b.len() as u32);
            sys::wide(&b).to_lowercase()
        });
        let r = match id {
…
```

### [OPE-11] Lancement

Ouvre un élément avec l’application par défaut.

`crates/shade-win/src/shell.rs` ligne 11

```rust
pub fn launch(owner: HWND, p: &Path, verb: PCWSTR, args: Option<&str>, dir: Option<&Path>) {
    let (f, a) = (HSTRING::from(p.as_os_str()), args.map(HSTRING::from));
    let d = dir.or(p.parent()).map(|d| HSTRING::from(d.as_os_str()));
    let mut i = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_INVOKEIDLIST | SEE_MASK_ASYNCOK,
        hwnd: owner,
        lpVerb: verb,
        lpFile: PCWSTR(f.as_ptr()),
        lpParameters: a.as_ref().map(|a| PCWSTR(a.as_ptr())).unwrap_or(PCWSTR::null()),
        lpDirectory: d.as_ref().map(|a| PCWSTR(a.as_ptr())).unwrap_or(PCWSTR::null()),
        nShow: SW_SHOWNORMAL.0,
…
```

### [OPE-12] Cible d’un raccourci

Dossier ou fichier visé par un raccourci.

`crates/shade-win/src/shell.rs` ligne 29

```rust
pub fn target(lnk: &Path) -> Option<PathBuf> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk.as_os_str()), STGM_READ).ok()?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?;
        let s = sys::wide(&b);
        (!s.is_empty()).then(|| PathBuf::from(s))
    }
}
```

### [OPE-13] Dossier connu

Bureau, Documents, etc.

`crates/shade-win/src/fichiers/ops.rs` ligne 315

```rust
pub fn known(id: &windows::core::GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}
```

### [OPE-14] Explorateur par défaut

Indique si SHADE ouvre les dossiers.

`crates/shade-win/src/fichiers/ops.rs` ligne 328

```rust
pub fn is_default() -> bool {
    CLASSES.iter().all(|c| sys::reg_text(HKEY_CURRENT_USER, c, "").is_some_and(|v| v == "shade"))
}
```

### [OPE-15] Remplacement

Associe les dossiers, les disques et Win+E à SHADE, pour l’utilisateur seulement. Le réglage précédent est gardé et rendu.

`crates/shade-win/src/fichiers/ops.rs` ligne 340

```rust
pub fn set_default(on: bool) -> Result<()> {
    let set = |k: &str, n: &str, v: &str| {
        let b: Vec<u16> = v.encode_utf16().chain([0]).collect();
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k), &HSTRING::from(n), REG_SZ.0, Some(b.as_ptr().cast()), (b.len() * 2) as u32) }.ok()
    };
    let exe = std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_default();
    for c in CLASSES {
        let own = format!("{c}\\shade");
        if on {
            if let Some(old) = sys::reg_text(HKEY_CURRENT_USER, c, "").filter(|v| v != "shade") {
                set(c, "ShadePrecedent", &old)?;
            }
…
```

### [OPE-16] Polices de secours

Polices de Windows pour les caractères absents.

`crates/shade-win/src/shell.rs` ligne 41

```rust
pub fn fallback(c: char) -> Option<Vec<u8>> {
    let dir = std::env::var_os("WINDIR").map(PathBuf::from)?.join("Fonts");
    let n = match c as u32 {
        0x3000..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF => "msyh.ttc",
        0xAC00..=0xD7AF => "malgun.ttf",
        0x2190..=0x2BFF | 0x1F000..=0x1FFFF => "seguisym.ttf",
        _ => "segoeui.ttf",
    };
    std::fs::read(dir.join(n)).ok()
}
```

### [OPE-17] Ancien chemin

Reconnaît une association qui vise un ancien exécutable.

`crates/shade-win/src/fichiers/ops.rs` ligne 333

```rust
pub fn is_stale() -> bool {
    let exe = std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_default();
    let has = |k: &str| sys::reg_text(HKEY_CURRENT_USER, k, "").is_some_and(|c| c.starts_with(&format!("\"{exe}\" ")));
    is_default() && !(has(&format!("{}\\shade\\command", CLASSES[0])) && has(&format!("{WIN_E}\\shell\\opennewwindow\\command")))
}
```

### [OPE-18] Menu des applications

Lit le menu ajouté par les autres applications pour l’afficher en verre.

`crates/shade-win/src/fichiers/ops.rs` ligne 276

```rust
fn rows_of(h: HMENU, m: Option<&IContextMenu2>, depth: u32) -> Vec<Row<u32>> {
    let mut v = Vec::new();
    for i in 0..unsafe { GetMenuItemCount(Some(h)) }.max(0) as u32 {
        let mut b = [0u16; 260];
        let mut f = MENUITEMINFOW {
            cbSize: size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_FTYPE | MIIM_STATE | MIIM_ID | MIIM_SUBMENU | MIIM_STRING | MIIM_BITMAP,
            dwTypeData: PWSTR(b.as_mut_ptr()),
            cch: b.len() as u32,
            ..Default::default()
        };
        if unsafe { GetMenuItemInfoW(h, i, true, &mut f) }.is_err() {
…
```

### [OPE-19] Opération de Windows

Corbeille, suppression et renommage. Sert aussi à copier là où il faut les droits d’administrateur.

`crates/shade-win/src/fichiers/ops.rs` ligne 91

```rust
pub fn classic(owner: HWND, job: &Job) {
    let r = perform(owner, job);
    if let Err(e) = r
        && e.code().0 as u32 != 0x8027_0000
        && e.code().0 as u32 != 0x8000_4004
    {
        sys::alert(&e.message());
    }
}
```

### [OPE-20] Suppression définitive

Question posée par SHADE avant d’effacer sans corbeille.

`crates/shade-win/src/fichiers/ops.rs` ligne 60

```rust
fn sure(v: &[PathBuf]) -> bool {
    let what = match v {
        [p] => format!("« {} »", place_name(&p.to_string_lossy())),
        v => count(v.len(), "élément", "éléments"),
    };
    sys::confirm("Supprimer définitivement", &format!("Supprimer {what} sans passer par la corbeille ?\n\nCette action ne peut pas être annulée."), "Supprimer")
}
```

### [OPE-21] Opération notée

Lance l’opération puis note seulement ce qui a vraiment eu lieu.

`crates/shade-win/src/fichiers/ops.rs` ligne 69

```rust
pub fn act(owner: HWND, job: &Job) {
    let since = annuler::now().saturating_sub(10_000_000);
    classic(owner, job);
    let gone = |v: &[PathBuf]| v.iter().filter(|p| std::fs::symlink_metadata(p).is_err()).cloned().collect::<Vec<_>>();
    match job {
        Job::Rename(p, n) if p.with_file_name(n).exists() && (!p.exists() || fold(&p.file_name().unwrap_or_default().to_string_lossy()) == fold(n)) => {
            annuler::renamed(p, n);
        }
        Job::Trash(v) => {
            let v = gone(v);
            if !v.is_empty() {
                annuler::note(format!("Suppression de {}", annuler::what(&v)), Deed::Thrown(v, since));
…
```


## ONG

Onglets

### [ONG-01] État

Lecture en cours, terminée ou en échec.

`crates/shade-win/src/fichiers/tab.rs` ligne 12

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Loading,
    Ready,
    Failed(String, bool),
}
```

### [ONG-02] Onglet

Dossier affiché, historique, sélection et défilement.

`crates/shade-win/src/fichiers/tab.rs` ligne 20

```rust
pub struct Tab {
    pub path: PathBuf,
    pub back: Vec<PathBuf>,
    pub next: Vec<PathBuf>,
    pub all: Vec<Entry>,
    pub view: Vec<u32>,
    pub picked: HashSet<Box<str>>,
    pub focus: usize,
    pub anchor: usize,
    pub scroll: f32,
    pub aim: f32,
    pub filter: Edit,
…
```

### [ONG-03] Titre

Nom affiché sur l’onglet.

`crates/shade-win/src/fichiers/tab.rs` ligne 72

```rust
pub fn title(&self) -> String {
    if let Some(s) = &self.search {
        return format!("« {s} »");
    }
    if self.path.as_os_str().is_empty() {
        return "Ce PC".into();
    }
    let p = self.path.to_string_lossy();
    match net::spot(&p) {
        Spot::Net => "Réseau".into(),
        Spot::Bin => "Corbeille".into(),
        _ => self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| place_name(&p)),
…
```

### [ONG-04] Remise à zéro

Vide la liste avant un nouveau dossier.

`crates/shade-win/src/fichiers/tab.rs` ligne 118

```rust
pub fn clear(&mut self) {
    self.all.clear();
    self.view.clear();
    self.picked.clear();
    (self.focus, self.anchor, self.scroll, self.aim) = (0, 0, 0.0, 0.0);
    self.fresh = None;
    self.state = State::Loading;
}
```

### [ONG-05] Rangement

Trie et filtre en gardant l’élément courant.

`crates/shade-win/src/fichiers/tab.rs` ligne 137

```rust
pub fn arrange(&mut self, by: Sort, down: bool, hidden: bool) {
    let keep = self.kept.take().or_else(|| self.current().map(|e| e.name.clone()));
    sort(&mut self.all, by, down);
    let want = if self.search.is_some() { String::new() } else { fold(&self.filter.text()) };
    self.view.clear();
    self.view.extend((0..self.all.len() as u32).filter(|i| {
        let e = &self.all[*i as usize];
        (hidden || !e.hidden) && e.matches(&want)
    }));
    let target = self.wanted.as_deref().map(Into::into).or(keep);
    if let Some(i) = target.and_then(|n: Box<str>| self.find(&n)) {
        self.focus = i;
…
```

### [ONG-06] Sélection

Chemins des éléments sélectionnés.

`crates/shade-win/src/fichiers/tab.rs` ligne 174

```rust
pub fn chosen(&self) -> Vec<PathBuf> {
    self.view.iter().map(|i| &self.all[*i as usize]).filter(|e| self.picked.contains(&e.name)).map(|e| self.full(e)).collect()
}
```

### [ONG-07] Choix

Clic simple, avec Ctrl ou avec Maj.

`crates/shade-win/src/fichiers/tab.rs` ligne 192

```rust
pub fn pick(&mut self, i: usize, ctrl: bool, shift: bool) {
    if i >= self.view.len() {
        return;
    }
    if shift {
        if !ctrl {
            self.picked.clear();
        }
        for k in self.anchor.min(i)..=self.anchor.max(i) {
            if let Some(n) = self.at(k).map(|e| e.name.clone()) {
                self.picked.insert(n);
            }
…
```

### [ONG-08] Dossier parent

Dossier au-dessus, jusqu’à « Ce PC ».

`crates/shade-win/src/fichiers/tab.rs` ligne 223

```rust
pub fn parent(&self) -> Option<PathBuf> {
    if self.search.is_some() {
        return Some(self.path.clone());
    }
    net::parent(&self.path.to_string_lossy()).map(PathBuf::from)
}
```

### [ONG-09] Liste remplacée

Garde le choix quand le dossier change, même si l’élément choisi a disparu.

`crates/shade-win/src/fichiers/tab.rs` ligne 128

```rust
pub fn replace(&mut self, v: Vec<Entry>) {
    self.kept = self.current().map(|e| e.name.clone());
    self.view.clear();
    self.all = v;
    let names: HashSet<Box<str>> = self.all.iter().map(|e| e.name.clone()).filter(|n| self.picked.contains(n)).collect();
    self.picked = names;
}
```

### [ONG-10] Page sans dossier

Même test pour l’onglet.

`crates/shade-win/src/fichiers/tab.rs` ligne 231

```rust
pub fn flat(&self) -> bool {
    self.zip.is_some() || flat(&self.path)
}
```

### [ONG-11] Titre d’un onglet

Les deux dossiers, de gauche à droite, en double volet.

`crates/shade-win/src/fichiers/tab.rs` ligne 88

```rust
pub fn label(&self) -> String {
    match &self.twin {
        Some(t) if self.right => format!("{}  |  {}", t.title(), self.title()),
        Some(t) => format!("{}  |  {}", self.title(), t.title()),
        None => self.title(),
    }
}
```

### [ONG-12] Échange des volets

Le volet actif est toujours celui de l’onglet, l’autre est rangé à côté.

`crates/shade-win/src/fichiers/tab.rs` ligne 97

```rust
pub fn flip(&mut self) -> bool {
    let Some(mut t) = self.twin.take() else { return false };
    t.right = !self.right;
    std::mem::swap(self, &mut t);
    self.twin = Some(t);
    true
}
```

### [ONG-13] Choix dans une archive

Archive et chemins choisis. Rien de choisi : tout ce qui est affiché.

`crates/shade-win/src/fichiers/tab.rs` ligne 106

```rust
pub fn picks(&self) -> Option<(PathBuf, Vec<Vec<String>>)> {
    let (zip, inner) = self.zip.as_ref()?;
    let base = steps(inner);
    let some = !self.picked.is_empty();
    if !some && base.is_empty() && self.filter.is_empty() && self.search.is_none() {
        return Some((zip.clone(), Vec::new()));
    }
    let v = self.view.iter().map(|i| &self.all[*i as usize]).filter(|e| !some || self.picked.contains(&e.name));
    Some((zip.clone(), v.map(|e| base.iter().cloned().chain(steps(&e.name)).collect()).collect()))
}
```


## VUE

Dessin de l’explorateur

### [VUE-01] Zone active

Ce qui se trouve sous la souris.

`crates/shade-win/src/fichiers/view.rs` ligne 33

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    Deed(Deed),
    Keep,
    Connect,
    Tab(usize),
    TabClose(usize),
    NewTab,
    Back,
    Next,
    Up,
    Refresh,
…
```

### [VUE-02] Zone de la liste

Place de la liste selon la largeur de la fenêtre.

`crates/shade-win/src/fichiers/view.rs` ligne 88

```rust
pub fn ground(&self) -> Box2 {
    let (w, h) = (self.frame.w as f32 / self.k, self.frame.h as f32 / self.k);
    let left = if w > 660.0 { 206.0 } else { 0.0 };
    let right = if self.cfg.apercu && w > if self.double() { 1400.0 } else { 900.0 } { 290.0 } else { 0.0 };
    let top = self.roof() + HEAD;
    Box2::new(left, top, (w - left - right).max(50.0), (h - top - FOOT).max(20.0))
}
```

### [VUE-03] Bouton

Bouton à icône.

`crates/shade-win/src/fichiers/view.rs` ligne 164

```rust
fn button(&mut self, r: Box2, d: &'static str, h: Hit, on: bool, ink: &Ink) {
    let hot = self.zone(r, h.clone());
    if hot && on {
        let c = if h == Hit::Close { Color { r: 232, g: 17, b: 35, a: 0.9 } } else { ink.hover };
        self.round(r, 8.0, c);
    }
    let s = if matches!(h, Hit::Min | Hit::Max | Hit::Close) { 14.0 } else { 17.0 };
    let c = if on { ink.fg } else { ink.faint };
    self.icon(d, r.x + (r.w - s) / 2.0, r.y + (r.h - s) / 2.0, s, c, false);
}
```

### [VUE-04] Champ

Champ de saisie.

`crates/shade-win/src/fichiers/view.rs` ligne 176

```rust
fn field(&mut self, r: Box2, e: &Edit, s: f32, hint: &str, live: bool, ink: &Ink) {
    self.clip(Some(r));
    let base = r.y + r.h / 2.0 + s * 0.35;
    let at = self.brush.width(&e.head(e.caret), s, false);
    let shift = if live { (at - r.w + 8.0).max(0.0) } else { 0.0 };
    let x = r.x - shift;
    if e.is_empty() {
        self.cut(x, base, s, hint, r.w, false, ink.faint);
    }
    if live {
        let (a, b) = e.span();
        if a != b {
…
```

### [VUE-05] Fenêtre

Dessine toute la fenêtre.

`crates/shade-win/src/fichiers/view.rs` ligne 198

```rust
pub fn draw(&mut self) {
    self.backdrop();
    self.hits.clear();
    let fg = if self.dark_text { Color::INK } else { Color::WHITE };
    let accent = Color::hex(&self.glass.accent).unwrap_or(Color::GREEN);
    let ink = Ink { fg, soft: fg.alpha(0.72), faint: fg.alpha(0.4), hover: fg.alpha(0.09), accent };
    let l = self.ground();
    let tint = Color::hex(&self.glass.teinte).unwrap_or(Color::INK);
    self.fill(Box2::new(l.x, l.y - HEAD, l.w, l.h + HEAD), tint.alpha(0.42));
    self.draw_tabs(&ink);
    self.draw_tools(&ink);
    if self.cfg.actions {
…
```

### [VUE-06] Onglets

Onglets et boutons de la fenêtre.

`crates/shade-win/src/fichiers/view.rs` ligne 269

```rust
fn draw_tabs(&mut self, ink: &Ink) {
    let w = self.frame.w as f32 / self.k;
    let tw = self.tab_width();
    for i in 0..self.tabs.len() {
        let r = Box2::new(8.0 + i as f32 * tw, 7.0, tw - 4.0, 32.0);
        let on = i == self.tab;
        let hot = self.zone(r, Hit::Tab(i));
        if on || hot {
            self.round(r, 9.0, ink.fg.alpha(if on { 0.14 } else { 0.07 }));
        }
        let t = self.tabs[i].label();
        let d = if self.tabs[i].search.is_some() {
…
```

### [VUE-07] Barre d’outils

Navigation, chemin et filtre.

`crates/shade-win/src/fichiers/view.rs` ligne 311

```rust
fn draw_tools(&mut self, ink: &Ink) {
    let w = self.frame.w as f32 / self.k;
    let y = TABS + 6.0;
    let t = &self.tabs[self.tab];
    let (b, n, u) = (!t.back.is_empty(), !t.next.is_empty(), t.parent().is_some());
    for (i, (d, h, on)) in
        [(icons::LEFT, Hit::Back, b), (icons::RIGHT, Hit::Next, n), (icons::UP, Hit::Up, u), (icons::REFRESH, Hit::Refresh, true)].into_iter().enumerate()
    {
        self.button(Box2::new(8.0 + i as f32 * 36.0, y, 34.0, 34.0), d, h, on, ink);
    }
    let fw = (w * 0.24).clamp(120.0, 260.0);
    let p = Box2::new(158.0, y, (w - 158.0 - fw - 172.0).max(60.0), 34.0);
…
```

### [VUE-08] Chemin cliquable

Dossiers du chemin, le début masqué si la place manque.

`crates/shade-win/src/fichiers/view.rs` ligne 354

```rust
fn crumbs(&mut self, p: Box2, ink: &Ink) {
    let path = self.tabs[self.tab].path.to_string_lossy().into_owned();
    let v: Vec<(String, PathBuf)> = net::crumbs(&path).into_iter().map(|(n, p)| (n, p.into())).collect();
    let size = 14.0;
    let widths: Vec<f32> = v.iter().map(|(t, _)| self.brush.width(t, size, false).min(220.0) + 16.0).collect();
    let mut from = 0;
    while from + 1 < v.len() && widths[from..].iter().sum::<f32>() + (v.len() - from) as f32 * 14.0 > p.w - 16.0 {
        from += 1;
    }
    self.clip(Some(p));
    let mut x = p.x + 6.0;
    for i in from..v.len() {
…
```

### [VUE-09] Volet gauche

Dossiers courants, favoris et disques.

`crates/shade-win/src/fichiers/view.rs` ligne 383

```rust
fn draw_side(&mut self, ink: &Ink, w: f32) {
    let h = self.frame.h as f32 / self.k;
    let here = self.tabs[self.tab].path.clone();
    let area = Box2::new(0.0, self.roof(), w, h - self.roof());
    self.clip(Some(area));
    let mut y = area.y + 2.0 - self.side;
    let mut rows: Vec<(String, &'static str, PathBuf, Option<f32>)> = vec![("Ce PC".into(), icons::MONITOR, PathBuf::new(), None)];
    rows.extend(self.places.iter().map(|(n, d, p)| (n.clone(), *d, p.clone(), None)));
    y = self.side_rows(ink, y, w, rows, &here);
    y = self.side_title(ink, y, w, "Favoris", Some(Hit::Keep));
    let fav = self.cfg.favoris.clone();
    let rows: Vec<_> =
…
```

### [VUE-10] Colonnes

Colonnes affichées selon la largeur.

`crates/shade-win/src/fichiers/view.rs` ligne 519

```rust
pub fn columns(&self, w: f32) -> [f32; 3] {
    let k = (self.cfg.texte / 14.0).max(1.0);
    [(420.0, 146.0), (640.0, 150.0), (300.0, 92.0)].map(|(room, c)| if w > room * k { c * k } else { 0.0 })
}
```

### [VUE-11] Liste

Ne dessine que les lignes visibles.

`crates/shade-win/src/fichiers/view.rs` ligne 525

```rust
fn draw_list(&mut self, ink: &Ink, l: Box2) {
    let cols = self.columns(l.w);
    let first = l.w - cols.iter().sum::<f32>() - 14.0;
    let mut x = l.x;
    let home = self.tabs[self.tab].path.as_os_str().is_empty();
    if home {
        self.text(l.x + 14.0, l.y - 10.0, 13.0, "Disques et lecteurs", Align::Left, true, ink.fg);
        if self.plan().view == View::Details && cols[2] > 0.0 {
            if cols[0] > 0.0 {
                self.text(l.x + first + 14.0, l.y - 10.0, 13.0, "Espace utilisé", Align::Left, false, ink.soft);
            }
            self.text(l.x + l.w - 24.0, l.y - 10.0, 13.0, "Libre", Align::Right, false, ink.soft);
…
```

### [VUE-12] Message

Dossier vide, erreur ou recherche.

`crates/shade-win/src/fichiers/view.rs` ligne 899

```rust
fn notice(&mut self, ink: &Ink, l: Box2, total: usize) {
    let t = &self.tabs[self.tab];
    let spot = net::spot(&t.path.to_string_lossy());
    let login = matches!(&t.state, State::Failed(_, true)) || spot == Spot::Host && t.state == State::Ready && t.all.is_empty();
    let m = match &t.state {
        State::Failed(e, _) => e.clone(),
        _ if total > 0 => return,
        State::Loading if t.search.is_some() => "Recherche en cours…".into(),
        State::Loading if spot == Spot::Net => "Recherche des machines du réseau…".into(),
        State::Loading if spot == Spot::Host => "Connexion…".into(),
        State::Loading if t.zip.is_some() => "Lecture de l’archive…".into(),
        State::Loading => return,
…
```

### [VUE-13] Aperçu

Volet d’aperçu.

`crates/shade-win/src/fichiers/view.rs` ligne 932

```rust
fn draw_panel(&mut self, ink: &Ink, r: Box2) {
    self.clip(Some(r));
    let t = &self.tabs[self.tab];
    let (n, size) = t.weigh();
    let cur = t.current().cloned().filter(|e| n == 1 && t.picked.contains(&e.name));
    let (x, w) = (r.x + 18.0, r.w - 36.0);
    let Some(e) = cur else {
        let m = if n > 1 { count(n, "élément sélectionné", "éléments sélectionnés") } else { "Aperçu".into() };
        self.text(r.x + r.w / 2.0, r.y + 60.0, 15.0, &m, Align::Center, n > 1, if n > 1 { ink.fg } else { ink.faint });
        if n > 1 && size > 0 {
            self.text(r.x + r.w / 2.0, r.y + 82.0, 14.0, &weight(size), Align::Center, false, ink.soft);
        }
…
```

### [VUE-14] Pied

Nombre, sélection et espace libre.

`crates/shade-win/src/fichiers/view.rs` ligne 1000

```rust
fn draw_foot(&mut self, ink: &Ink) {
    let (w, h) = (self.frame.w as f32 / self.k, self.frame.h as f32 / self.k);
    let left = self.ground().x + 14.0;
    if let Some((label, part)) = self.work.as_ref().map(|(l, m)| (l.clone(), m.part())) {
        let t = part.map(|p| format!("{label}  ·  {:.0} %", p * 100.0)).unwrap_or(format!("{label}…"));
        let t = self.brush.elide(&t, 13.0, false, (w - left - 230.0).max(60.0));
        self.text(left, h - 9.0, 13.0, &t, Align::Left, false, ink.fg);
        let x = left + self.brush.width(&t, 13.0, false) + 14.0;
        self.round(Box2::new(x, h - 16.0, 140.0, 5.0), 2.5, ink.fg.alpha(0.16));
        if let Some(p) = part.filter(|p| *p > 0.0) {
            self.round(Box2::new(x, h - 16.0, (140.0 * p).max(5.0), 5.0), 2.5, ink.accent);
        }
…
```

### [VUE-15] Vue courante

Vue du dossier affiché, « Ce PC » compris. Les résultats de recherche restent en détails.

`crates/shade-win/src/fichiers/view.rs` ligne 512

```rust
pub fn plan(&self) -> Plan {
    let t = &self.tabs[self.tab];
    let v = if t.search.is_some() { View::Details } else { t.show.unwrap_or_else(|| self.cfg.view_of(&t.path)) };
    Plan::new(v, self.list_box().w - 18.0, t.view.len(), self.cfg.hauteur_ligne, self.cfg.taille_icones, self.cfg.texte)
}
```

### [VUE-16] Ligne

Ligne de la vue Détails.

`crates/shade-win/src/fichiers/view.rs` ligne 597

```rust
fn draw_row(&mut self, ink: &Ink, l: Box2, r: Box2, i: usize, e: &Entry, hot: bool, first: f32, cols: [f32; 3]) {
    let (rh, size) = (r.h, self.cfg.texte);
    let home = self.tabs[self.tab].path.as_os_str().is_empty();
    let t = &self.tabs[self.tab];
    let on = t.picked.contains(&e.name);
    let aim = t.focus == i && self.focus == Focus::List && self.active;
    if on || hot {
        let c = if on { ink.accent.alpha(if hot { 0.36 } else { 0.28 }) } else { ink.hover };
        self.round(Box2::new(r.x, r.y + 1.0, r.w, rh - 2.0), 7.0, c);
    }
    if aim && !on {
        self.fill(Box2::new(r.x + 3.0, r.y + 8.0, 2.0, rh - 16.0), ink.accent);
…
```

### [VUE-17] Icône du programme

Vraie icône des programmes et des raccourcis.

`crates/shade-win/src/fichiers/view.rs` ligne 669

```rust
fn own_icon(&mut self, e: &Entry, x: f32, y: f32, s: f32) -> bool {
    let t = &self.tabs[self.tab];
    let Some(kind) = kind_of(e, false, false).filter(|_| !t.flat()) else { return false };
    let Some(p) = self.thumbs.get(&t.path, e, (s * self.k).round() as u32, kind) else { return false };
    self.frame.image(p, x * self.k, y * self.k);
    true
}
```

### [VUE-18] Case

Case des vues Liste, Icônes, Tuiles et Galerie.

`crates/shade-win/src/fichiers/view.rs` ligne 678

```rust
fn draw_cell(&mut self, ink: &Ink, l: Box2, r: Box2, i: usize, e: &Entry, hot: bool, v: View) {
    let t = &self.tabs[self.tab];
    let on = t.picked.contains(&e.name);
    let aim = t.focus == i && self.focus == Focus::List && self.active;
    let edit = t.focus == i && self.focus == Focus::Rename;
    let dim = if e.hidden || self.cut_paths.contains(&t.path.join(&*e.name)) { 0.5 } else { 1.0 };
    let z = r.inset(2.0);
    let back = if on { ink.accent.alpha(if hot { 0.36 } else { 0.28 }) } else { ink.hover };
    if on || hot {
        self.round(z, 9.0, back);
    } else if aim {
        self.round(z, 9.0, ink.fg.alpha(0.05));
…
```

### [VUE-19] Actions

Boutons de la barre d’actions de l’explorateur.

`crates/shade-win/src/fichiers/view.rs` ligne 16

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Deed {
    New,
    Extract,
    Cut,
    Copy,
    Paste,
    Rename,
    Trash,
    Restore,
    Empty,
    Sort,
…
```

### [VUE-20] Volet de gauche

Dossiers personnels, favoris, disques et réseau, chacun sous son titre. Le volet défile s’il est trop haut.

`crates/shade-win/src/fichiers/view.rs` ligne 426

```rust
fn side_title(&mut self, ink: &Ink, y: f32, w: f32, t: &str, add: Option<Hit>) -> f32 {
    let y = y + 6.0;
    self.fill(Box2::new(16.0, y, w - 32.0, 1.0), ink.fg.alpha(0.12));
    self.text(18.0, y + 21.0, 12.0, t, Align::Left, true, ink.soft);
    if let Some(h) = add {
        self.button(Box2::new(w - 38.0, y + 5.0, 24.0, 24.0), icons::PLUS, h, true, ink);
    }
    y + 31.0
}
```

### [VUE-21] Barre d’actions

Texte et icônes si la fenêtre est assez large, icônes seules sinon. Une action impossible est grisée.

`crates/shade-win/src/fichiers/view.rs` ligne 456

```rust
fn draw_deeds(&mut self, ink: &Ink) {
    let w = self.frame.w as f32 / self.k;
    let t = &self.tabs[self.tab];
    let (home, pc) = (t.flat(), t.path.as_os_str().is_empty());
    let n = if home { 0 } else { t.picked.len() };
    let here = !home && t.search.is_none();
    let mut list: Vec<(Deed, &str, &'static str, bool)> = vec![
        (Deed::New, "Nouveau", icons::PLUS, here),
        (Deed::Cut, "Couper", icons::CUT, n > 0),
        (Deed::Copy, "Copier", icons::COPY, n > 0),
        (Deed::Paste, "Coller", icons::PASTE, here && ops::can_paste()),
        (Deed::Rename, "Renommer", icons::PENCIL, n == 1),
…
```

### [VUE-22] Disque visé

Disque qui correspond à une ligne de « Ce PC ».

`crates/shade-win/src/fichiers/view.rs` ligne 773

```rust
fn drive(&self, e: &Entry) -> Option<Volume> {
    let home = self.tabs[self.tab].path.as_os_str().is_empty();
    self.volumes.iter().find(|v| home && *v.root == *e.name).cloned()
}
```

### [VUE-23] Occupation

Barre ou anneau de l’espace utilisé.

`crates/shade-win/src/fichiers/view.rs` ligne 779

```rust
fn gauge(&mut self, ink: &Ink, r: Box2, used: f32) {
    self.round(r, r.h / 2.0, ink.fg.alpha(0.14));
    self.round(Box2::new(r.x, r.y, (r.w * used).max(r.h), r.h), r.h / 2.0, if used > 0.9 { ink.accent } else { ink.fg.alpha(0.6) });
}
```

### [VUE-24] Disque en grille

Disque dans les vues Liste, Icônes, Tuiles et Galerie.

`crates/shade-win/src/fichiers/view.rs` ligne 794

```rust
#[allow(clippy::too_many_arguments)]
fn draw_drive(&mut self, ink: &Ink, r: Box2, i: usize, e: &Entry, d: &Volume, hot: bool, v: View) {
    let t = &self.tabs[self.tab];
    let on = t.picked.contains(&e.name);
    let aim = t.focus == i && self.focus == Focus::List && self.active;
    let z = r.inset(2.0);
    if on || hot {
        self.round(z, 9.0, if on { ink.accent.alpha(if hot { 0.36 } else { 0.28 }) } else { ink.hover });
    } else if aim {
        self.round(z, 9.0, ink.fg.alpha(0.05));
    }
    let (size, face, mid) = (self.cfg.texte, d.sort().1, r.x + r.w / 2.0);
…
```

### [VUE-25] Aperçu d’un disque

Anneau, type, espace utilisé, libre et capacité.

`crates/shade-win/src/fichiers/view.rs` ligne 860

```rust
fn drive_panel(&mut self, ink: &Ink, r: Box2, d: &Volume) {
    self.wheel_of(ink, r.x + r.w / 2.0, r.y + 86.0, 58.0, d);
    let (x, w) = (r.x + 18.0, r.w - 36.0);
    self.cut(x, r.y + 184.0, 15.0, &d.title(), w, true, ink.fg);
    let mut facts = vec![("Type", d.sort().0.to_string())];
    if d.total > 0 {
        facts.push(("Utilisé", format!("{}  ·  {:.0} %", weight(d.total.saturating_sub(d.free)), d.used() * 100.0)));
        facts.push(("Libre", weight(d.free)));
        facts.push(("Capacité", weight(d.total)));
    }
    for (i, (a, b)) in facts.into_iter().enumerate() {
        let y = r.y + 210.0 + i as f32 * 22.0;
…
```

### [VUE-26] Icône et type

Machines et partages ont leur propre nom de type.

`crates/shade-win/src/fichiers/view.rs` ligne 756

```rust
fn face(&self, e: &Entry) -> (&'static str, Option<[u8; 3]>) {
    match net::spot(&self.tabs[self.tab].path.to_string_lossy()) {
        Spot::Net => (icons::SERVER, None),
        _ => face(e),
    }
}
```

### [VUE-27] Aperçu d’un élément jeté

Type, date, taille et emplacement d’origine.

`crates/shade-win/src/fichiers/view.rs` ligne 878

```rust
fn bin_panel(&mut self, ink: &Ink, r: Box2, e: &Entry) {
    let (d, col) = face(e);
    let c = col.map_or(if self.dark_text { ink.fg } else { ink.accent }, |c| Color { r: c[0], g: c[1], b: c[2], a: 1.0 });
    self.icon(d, r.x + r.w / 2.0 - 36.0, r.y + 40.0, 72.0, c, true);
    let (x, w) = (r.x + 18.0, r.w - 36.0);
    self.cut(x, r.y + 150.0, 15.0, &e.name, w, true, ink.fg);
    let mut y = r.y + 178.0;
    for (a, b) in [("Type", type_name(e)), ("Supprimé", date(e.time)), ("Taille", weight(e.size))] {
        self.text(x, y, 13.0, a, Align::Left, false, ink.faint);
        self.cut(x + 78.0, y, 13.0, &b, w - 78.0, false, ink.soft);
        y += 22.0;
    }
…
```

### [VUE-28] Place des volets

Place des volets.

`crates/shade-win/src/fichiers/view.rs` ligne 97

```rust
pub fn list_box(&self) -> Box2 {
    if self.double() { self.half(self.tabs[self.tab].right) } else { self.ground() }
}
```

### [VUE-29] Dessin des deux volets

L’autre volet est dessiné sans sélection au clavier ni zone de clic.

`crates/shade-win/src/fichiers/view.rs` ligne 239

```rust
fn draw_far(&mut self, ink: &Ink) {
    let own = std::mem::take(&mut self.hits);
    let (band, bar, active) = (self.band.take(), self.bar.take(), std::mem::replace(&mut self.active, false));
    self.across(|a| {
        let l = a.list_box();
        a.draw_head(ink, l, false);
        a.draw_list(ink, l);
    });
    (self.band, self.bar, self.active, self.hits) = (band, bar, active, own);
}
```

### [VUE-30] En-tête d’un volet

Chemin cliquable, trait d’accent sur le volet actif, fermeture.

`crates/shade-win/src/fichiers/view.rs` ligne 260

```rust
fn draw_head(&mut self, ink: &Ink, l: Box2, live: bool) {
    let r = Box2::new(l.x, l.y - HEAD - PATH, l.w, PATH);
    self.fill(r, ink.fg.alpha(if live { 0.07 } else { 0.02 }));
    self.fill(Box2::new(r.x, r.y, r.w, 2.0), if live { ink.accent } else { ink.fg.alpha(0.08) });
    self.crumbs(Box2::new(r.x + 4.0, r.y + 1.0, r.w - 40.0, 34.0), ink);
    self.button(Box2::new(r.x + r.w - 32.0, r.y + 6.0, 24.0, 24.0), icons::CLOSE, Hit::Shut, true, ink);
}
```


## FEN

Fenêtre de l’explorateur

### [FEN-01] Démarrage *(retiré)*

Lance l’explorateur.

### [FEN-02] Zone de saisie active

Liste, chemin, filtre ou renommage.

`crates/shade-win/src/fichiers/win.rs` ligne 51

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    List,
    Path,
    Filter,
    Rename,
}
```

### [FEN-03] Suite

Action modale à faire une fois l’état libéré.

`crates/shade-win/src/fichiers/win.rs` ligne 60

```rust
enum Then {
    Nothing,
    Drag(Vec<PathBuf>),
    Lift,
    Context(Option<usize>),
    Settings,
    Views,
    Deed(Deed),
    Side(PathBuf),
    Keep,
    Connect,
    Shell(Vec<PathBuf>),
…
```

### [FEN-04] État

État complet de la fenêtre.

`crates/shade-win/src/fichiers/win.rs` ligne 111

```rust
pub struct App {
    pub hwnd: HWND,
    pub frame: Frame,
    pub brush: Brush,
    pub k: f32,
    pub glass: Glass,
    blurred: f32,
    pub dark_text: bool,
    pub cfg: FilesConfig,
    pub tabs: Vec<Tab>,
    pub tab: usize,
    pub focus: Focus,
…
```

### [FEN-05] Dossier demandé

Dossier reçu au lancement.

`crates/shade-win/src/fichiers/win.rs` ligne 186

```rust
pub fn open(p: PathBuf, new: bool) {
    let h = LAST.load(Ordering::Relaxed);
    if !new && h != 0 && count() > 0 {
        let b = Box::into_raw(Box::new(p.clone()));
        if bus::post(h, bus::VISIT, 0, b as isize) {
            return;
        }
        drop(unsafe { Box::from_raw(b) });
    }
    COUNT.fetch_add(1, Ordering::Relaxed);
    std::thread::spawn(move || {
        if let Err(e) = run(p) {
…
```

### [FEN-06] Fenêtre unique

Un second lancement ouvre un onglet dans la fenêtre existante.

`crates/shade-win/src/fichiers/win.rs` ligne 228

```rust
fn run(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let shift = count() > 1 && IsWindow(Some(HWND(LAST.load(Ordering::Relaxed) as *mut _))).as_bool();
        OleInitialize(None)?;
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            hIcon: sys::icon(true),
            hIconSm: sys::icon(false),
…
```

### [FEN-07] Dossiers courants

Dossiers de l’utilisateur.

`crates/shade-win/src/fichiers/win.rs` ligne 300

```rust
fn places() -> Vec<(String, &'static str, PathBuf)> {
    [
        ("Bureau", icons::DESKTOP, FOLDERID_Desktop),
        ("Téléchargements", icons::DOWNLOAD, FOLDERID_Downloads),
        ("Documents", icons::FILE_TEXT, FOLDERID_Documents),
        ("Images", icons::IMAGE, FOLDERID_Pictures),
        ("Musique", icons::MUSIC, FOLDERID_Music),
        ("Vidéos", icons::FILM, FOLDERID_Videos),
    ]
    .into_iter()
    .filter_map(|(n, d, id)| ops::known(&id).map(|p| (n.to_string(), d, p)))
    .chain([("Corbeille".to_string(), icons::TRASH, PathBuf::from(net::BIN))])
…
```

### [FEN-08] Verre

Demande le fond flouté.

`crates/shade-win/src/fichiers/win.rs` ligne 403

```rust
fn reglass(&mut self) {
    if self.glass.actif {
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(self.hwnd, &mut r) };
        let blur = self.glass.flou;
        if scan::glass(self.post.clone(), blur, ((r.left + r.right) / 2, (r.top + r.bottom) / 2), self.busy.clone()) {
            self.blurred = blur;
        }
    }
}
```

### [FEN-09] Fond

Recalcule le fond seulement si la fenêtre a bougé ou changé de taille.

`crates/shade-win/src/fichiers/win.rs` ligne 430

```rust
pub fn backdrop(&mut self) {
    let mut p = POINT::default();
    let _ = unsafe { ClientToScreen(self.hwnd, &mut p) };
    let key = (p.x, p.y, self.frame.w, self.frame.h);
    if self.based != Some(key) {
        let tint = Color::hex(&self.glass.teinte).unwrap_or(Color::INK);
        match &self.back {
            Some((b, m)) if self.glass.actif => b.cover(&mut self.frame, (p.x - m.rect.left, p.y - m.rect.top), tint, self.glass.durete / 100.0),
            _ => self.frame.px.fill(0xFF00_0000 | (tint.r as u32) << 16 | (tint.g as u32) << 8 | tint.b as u32),
        }
        self.base.clone_from(&self.frame.px);
        self.based = Some(key);
…
```

### [FEN-10] Taille

Suit la taille de la fenêtre.

`crates/shade-win/src/fichiers/win.rs` ligne 448

```rust
fn resize(&mut self) {
    let mut r = RECT::default();
    let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
    self.maxed = unsafe { IsZoomed(self.hwnd) }.as_bool();
    if r.right > 0 && (r.right != self.frame.w || r.bottom != self.frame.h) {
        self.frame = Frame::new(r.right, r.bottom);
        self.clamp();
        self.across(Self::clamp);
    }
    self.dirty();
}
```

### [FEN-11] Affichage

Dessine, puis suit le rythme de l’écran pendant un défilement.

`crates/shade-win/src/fichiers/win.rs` ligne 590

```rust
fn paint(&mut self) {
    fn ease(t: &mut Tab) -> bool {
        let gap = t.aim - t.scroll;
        let moving = gap.abs() > 0.4;
        t.scroll = if moving { t.scroll + gap * 0.28 } else { t.aim };
        moving
    }
    let t = &mut self.tabs[self.tab];
    let moving = ease(t) | t.twin.as_mut().is_some_and(|t| ease(t));
    let mut ps = PAINTSTRUCT::default();
    unsafe {
        let dc = BeginPaint(self.hwnd, &mut ps);
…
```

### [FEN-12] Onglets

Ouvre, montre et ferme les onglets.

`crates/shade-win/src/fichiers/win.rs` ligne 638

```rust
fn open_tab(&mut self, p: PathBuf) {
    let at = if self.tabs.is_empty() { 0 } else { self.tab + 1 };
    self.tabs.insert(at, Tab::new(PathBuf::new()));
    self.tab = at;
    self.go(p, false);
}
```

### [FEN-13] Aller

Ouvre un dossier, ou le dossier d’un fichier.

`crates/shade-win/src/fichiers/win.rs` ligne 664

```rust
fn go(&mut self, p: PathBuf, keep: bool) {
    let (dir, want) = if !p.as_os_str().is_empty() && !p.to_string_lossy().starts_with(net::ROOT) && p.is_file() && !self.enters(&p) {
        (p.parent().map(Path::to_path_buf).unwrap_or_default(), p.file_name().map(|n| n.to_string_lossy().into_owned()))
    } else {
        (p, None)
    };
    let t = &mut self.tabs[self.tab];
    let old = std::mem::replace(&mut t.path, dir);
    if keep && (old != t.path || t.search.is_some()) {
        let from = old.to_string_lossy();
        t.wanted = match net::parent(&from) {
            Some(up) if up == t.path.to_string_lossy() => Some(net::last(&from).to_string()),
…
```

### [FEN-14] Chargement

Vide la liste et lit le dossier.

`crates/shade-win/src/fichiers/win.rs` ligne 692

```rust
fn load(&mut self) {
    let w = self.tabs[self.tab].wanted.take();
    self.tabs[self.tab].clear();
    self.tabs[self.tab].wanted = w;
    self.ask();
}
```

### [FEN-15] Actualisation

Relit le dossier sans vider la liste ni perdre la sélection.

`crates/shade-win/src/fichiers/win.rs` ligne 700

```rust
fn reload(&mut self) {
    if self.tabs[self.tab].search.is_none() {
        self.tabs[self.tab].fresh = Some(Vec::new());
        self.ask();
    }
    self.dirty();
}
```

### [FEN-16] Réception

Traite les résultats des fils de travail.

`crates/shade-win/src/fichiers/win.rs` ligne 779

```rust
fn news(&mut self) {
    let mut sort = [false; 2];
    while let Ok(n) = self.rx.try_recv() {
        let far = match &n {
            News::Batch(id, _) | News::Gone(id, _) | News::Done(id, _) => self.tabs[self.tab].twin.as_ref().is_some_and(|t| t.id == *id),
            _ => false,
        };
        if far {
            self.across(|a| sort[1] |= a.receive(n));
        } else {
            sort[0] |= self.receive(n);
        }
…
```

### [FEN-17] Demande d’aperçu

Demande l’aperçu si le choix a changé.

`crates/shade-win/src/fichiers/win.rs` ligne 886

```rust
fn peek(&mut self) {
    if !self.cfg.apercu {
        return;
    }
    let t = &self.tabs[self.tab];
    let cur = t.current().filter(|e| t.picked.len() == 1 && t.picked.contains(&e.name));
    let want = cur.map(|e| t.full(e)).filter(|_| !t.flat());
    if want == self.peeked {
        return;
    }
    let id = self.peek.1.fetch_add(1, Ordering::Relaxed) + 1;
    if let (Some(p), Some(e)) = (&want, cur) {
…
```

### [FEN-18] Ouvrir

Ouvre la sélection.

`crates/shade-win/src/fichiers/win.rs` ligne 917

```rust
fn open(&mut self, new_tab: bool) {
    if self.bin() {
        return corbeille::restore(self.thrown(), true);
    }
    let t = &self.tabs[self.tab];
    let v: Vec<(PathBuf, bool)> = t.view.iter().map(|i| &t.all[*i as usize]).filter(|e| t.picked.contains(&e.name)).map(|e| (t.full(e), e.dir)).collect();
    let many = v.len() > 1 || new_tab;
    for (p, dir) in v.into_iter().take(20) {
        let p = if dir {
            Some(p)
        } else if self.tabs[self.tab].zip.is_some() {
            self.lend(After::Start);
…
```

### [FEN-19] Chercher

Lance la recherche dans les sous-dossiers.

`crates/shade-win/src/fichiers/win.rs` ligne 1007

```rust
fn search(&mut self) {
    let t = &mut self.tabs[self.tab];
    let q = t.filter.text();
    if q.trim().is_empty() || t.flat() && t.zip.is_none() {
        return;
    }
    t.clear();
    t.search = Some(q.trim().to_string());
    self.count += 1;
    t.id = self.count;
    self.live.store(self.count, Ordering::Relaxed);
    scan::search(self.post.clone(), self.count, self.live.clone(), t.path.clone(), q);
…
```

### [FEN-20] Renommer

Renomme sur place, sans sélectionner l’extension.

`crates/shade-win/src/fichiers/win.rs` ligne 1031

```rust
fn rename(&mut self) {
    let t = &self.tabs[self.tab];
    let Some(e) = t.current().filter(|_| !t.flat()) else { return };
    let name = e.name.rsplit('\\').next().unwrap_or(&e.name).to_string();
    let mut ed = Edit::new(&name);
    let x = if e.dir { 0 } else { extension(&name).chars().count() };
    ed.jump(0, false);
    ed.jump(name.chars().count() - if x > 0 { x + 1 } else { 0 }, true);
    self.name_edit = ed;
    self.focus = Focus::Rename;
    self.reveal();
}
```

### [FEN-21] Créer

Crée un dossier ou un fichier, puis propose de le renommer.

`crates/shade-win/src/fichiers/win.rs` ligne 1061

```rust
fn create(&mut self, dir: bool) {
    let t = &mut self.tabs[self.tab];
    if t.flat() || t.search.is_some() {
        return;
    }
    let (stem, ext) = if dir { ("Nouveau dossier", "") } else { ("Nouveau fichier", ".txt") };
    for i in 1..1000 {
        let n = if i == 1 { format!("{stem}{ext}") } else { format!("{stem} ({i}){ext}") };
        let p = t.path.join(&n);
        let r = if dir { std::fs::create_dir(&p) } else { std::fs::File::create_new(&p).map(|_| ()) };
        match r {
            Ok(()) => {
…
```

### [FEN-22] Chemin saisi

Accepte les variables comme %APPDATA% et les chemins relatifs.

`crates/shade-win/src/fichiers/win.rs` ligne 1123

```rust
fn typed_path(&mut self) {
    let t = self.path_edit.text();
    let t = net::typed(&t);
    self.focus = Focus::List;
    let mut full = String::new();
    let mut rest = t.as_str();
    while let Some(a) = rest.find('%') {
        let Some(b) = rest[a + 1..].find('%') else { break };
        full += &rest[..a];
        full += &std::env::var(&rest[a + 1..a + 1 + b]).unwrap_or_default();
        rest = &rest[a + b + 2..];
    }
…
```

### [FEN-23] Cible du clic

Zone sous la souris.

`crates/shade-win/src/fichiers/win.rs` ligne 1151

```rust
fn hit(&self) -> Option<(Box2, Hit)> {
    self.hits.iter().rev().find(|(r, _)| r.has(self.mouse.0, self.mouse.1)).cloned()
}
```

### [FEN-24] Clic

Traite un clic.

`crates/shade-win/src/fichiers/win.rs` ligne 1164

```rust
fn press(&mut self, double: bool) -> Then {
    let Some((r, h)) = self.hit() else { return Then::Nothing };
    if h != Hit::Field && !(h == Hit::Filter && self.focus == Focus::Filter) {
        self.leave_edit();
    }
    self.dirty();
    let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
    match h {
        Hit::Tab(i) if i != self.tab => self.show_tab(i),
        Hit::TabClose(i) => return self.close_tab(i),
        Hit::NewTab => self.open_tab(PathBuf::new()),
        Hit::Twin => self.split(),
…
```

### [FEN-25] Barre de défilement

Déplace la liste avec la barre.

`crates/shade-win/src/fichiers/win.rs` ligne 1373

```rust
fn slide(&mut self) {
    let l = self.list_box();
    let full = self.plan().height();
    let h = (l.h * l.h / full.max(1.0)).max(34.0);
    let f = ((self.mouse.1 - l.y - h / 2.0) / (l.h - h).max(1.0)).clamp(0.0, 1.0);
    let m = self.limit();
    let t = &mut self.tabs[self.tab];
    t.aim = f * m;
    t.scroll = t.aim;
    self.dirty();
}
```

### [FEN-26] Molette

Défile, ou change la taille des lignes avec Ctrl.

`crates/shade-win/src/fichiers/win.rs` ligne 1469

```rust
fn wheel(&mut self, notches: f32) {
    let step = self.plan().ch.clamp(96.0, 180.0);
    if down(VK_CONTROL) {
        if matches!(self.plan().view, View::Icones | View::Galerie) {
            self.cfg.taille_icones = (self.cfg.taille_icones * 1.15f32.powf(notches.signum())).round().clamp(40.0, 256.0);
        } else {
            self.cfg.hauteur_ligne = (self.cfg.hauteur_ligne + notches.signum() * 2.0).clamp(22.0, 64.0);
            self.cfg.texte = (self.cfg.hauteur_ligne * 0.44).clamp(11.0, 20.0);
        }
        self.save();
    } else {
        self.tabs[self.tab].aim -= notches * step;
…
```

### [FEN-27] Clavier en saisie

Touches d’un champ de saisie.

`crates/shade-win/src/fichiers/win.rs` ligne 1506

```rust
fn key_edit(&mut self, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
    let hwnd = self.hwnd;
    let focus = self.focus;
    let Some(e) = self.editor() else { return false };
    let before = e.text();
    match k {
        VK_LEFT => e.step(true, ctrl, shift),
        VK_RIGHT => e.step(false, ctrl, shift),
        VK_HOME => e.jump(0, shift),
        VK_END => e.jump(usize::MAX, shift),
        VK_BACK => e.erase(true, ctrl),
        VK_DELETE => e.erase(false, ctrl),
…
```

### [FEN-28] Clavier de la liste

Raccourcis de la liste.

`crates/shade-win/src/fichiers/win.rs` ligne 1556

```rust
fn key(&mut self, k: VIRTUAL_KEY, alt: bool) -> Then {
    let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
    if self.key_edit(k, ctrl, shift) {
        return Then::Nothing;
    }
    self.dirty();
    let plan = self.plan();
    let n = plan.n;
    let f = self.tabs[self.tab].focus;
    let flat = plan.cols == 1;
    let to = match k {
        VK_DOWN if !alt && self.tabs[self.tab].picked.is_empty() && f == 0 => Some(Step::Home),
…
```

### [FEN-29] Lettre

Saisie, ou accès rapide au nom tapé.

`crates/shade-win/src/fichiers/win.rs` ligne 1664

```rust
fn letter(&mut self, c: char) {
    if c.is_control() || down(VK_CONTROL) && !down(VK_MENU) {
        return;
    }
    if let Some(e) = self.editor() {
        e.insert(&c.to_string());
        return self.edited();
    }
    if self.typed.1.elapsed().as_millis() > 900 {
        self.typed.0.clear();
    }
    self.typed.0.push_str(&fold(&c.to_string()));
…
```

### [FEN-30] Dépôt

Copie ou déplace les éléments déposés.

`crates/shade-win/src/fichiers/win.rs` ligne 1689

```rust
fn dropped(&mut self, v: Vec<PathBuf>) {
    let mut to = self.tabs[self.tab].path.clone();
    match self.hit().map(|h| h.1) {
        Some(Hit::Row(i)) => {
            if let Some(e) = self.tabs[self.tab].at(i).filter(|e| e.dir) {
                to = self.tabs[self.tab].full(e);
            }
        }
        Some(Hit::Go(p)) if self.cfg.favoris.contains(&p.display().to_string()) && v.iter().all(|f| f.is_dir()) => return self.keep(v),
        Some(Hit::Go(p)) => to = p,
        _ if self.beside() => return self.keep(v),
        _ => {}
…
```

### [FEN-31] Menu simple

Affiche un menu.

`crates/shade-win/src/fichiers/win.rs` ligne 2000

```rust
fn ask(hwnd: HWND, rows: Option<Vec<Row<Act>>>, at: Place) {
    if let Some(a) = rows.and_then(|r| menu::show(r, at)) {
        act(hwnd, a);
    }
}
```

### [FEN-32] Menu contextuel

Menu d’un élément ou du dossier.

`crates/shade-win/src/fichiers/win.rs` ligne 1799

```rust
#[derive(Clone, Copy, PartialEq)]
enum Act {
    Open,
    Tab,
    Window,
    With,
    Cut,
    Copy,
    CopyPath,
    Paste,
    PasteIn,
    Plug,
…
```

### [FEN-33] Menu des réglages

Affichage, favoris, couleurs et remplacement de l’Explorateur.

`crates/shade-win/src/fichiers/win.rs` ligne 2389

```rust
fn settings(a: &App) -> Vec<Row<Act>> {
    let t = &a.tabs[a.tab];
    let p = t.path.display().to_string();
    let fav = a.cfg.favoris.contains(&p);
    vec![
        Row::sub("Affichage", views(a)).icon(icons::EYE).when(t.search.is_none()),
        sorts(a).icon(icons::ROWS).when(!p.is_empty()),
        Row::new("Fichiers cachés\tCtrl+H", Act::Hidden).check(a.cfg.caches),
        Row::new("Panneau d’aperçu", Act::Preview).check(a.cfg.apercu),
        Row::new("Barre d’actions", Act::Deeds).check(a.cfg.actions),
        Row::new(if fav { "Retirer des favoris" } else { "Ajouter aux favoris" }, Act::Favourite).icon(icons::STAR).when(!p.is_empty() && t.picked.is_empty()),
        Row::Line,
…
```

### [FEN-34] Actions modales

Glisser, menus et fermeture, hors de l’état.

`crates/shade-win/src/fichiers/win.rs` ligne 2409

```rust
fn then(hwnd: HWND, t: Option<Then>) {
    match t.unwrap_or(Then::Nothing) {
        Then::Nothing => {}
        Then::Drag(v) => {
            let _ = unsafe { ReleaseCapture() };
            let _ = ops::drag(hwnd, &v);
            with(App::release);
        }
        Then::Lift => {
            let Some((zip, picks)) = with(|a| a.tabs[a.tab].picks()).flatten() else { return };
            let small = work::catalogue(&zip).is_ok_and(|c| c.weigh(&Want::new(&picks)) < 64 << 20);
            let got = if small { work::now(&zip, &picks).ok() } else { None };
…
```

### [FEN-35] Bords de la fenêtre

Redimensionnement et déplacement sans barre de titre Windows.

`crates/shade-win/src/fichiers/win.rs` ligne 2450

```rust
fn zone(hwnd: HWND, l: LPARAM) -> LRESULT {
    let mut p = POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 };
    let mut r = RECT::default();
    unsafe {
        let _ = ScreenToClient(hwnd, &mut p);
        let _ = GetClientRect(hwnd, &mut r);
    }
    let v = with(|a| {
        let e = (6.0 * a.k) as i32;
        if !a.maxed {
            let (l, t, rr, b) = (p.x < e, p.y < e, p.x >= r.right - e, p.y >= r.bottom - e);
            let c = match (l, t, rr, b) {
…
```

### [FEN-36] Messages

Messages de la fenêtre.

`crates/shade-win/src/fichiers/win.rs` ligne 2483

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = || with(|a| (l.0 as i16 as f32 / a.k, (l.0 >> 16) as i16 as f32 / a.k));
    match m {
        WM_NCCALCSIZE if w.0 != 0 => {
            if unsafe { IsZoomed(h) }.as_bool() {
                let p = unsafe { &mut *(l.0 as *mut NCCALCSIZE_PARAMS) };
                let d = unsafe { GetDpiForWindow(h) };
                let e = unsafe { GetSystemMetricsForDpi(SM_CXFRAME, d) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, d) };
                p.rgrc[0].left += e;
                p.rgrc[0].right -= e;
                p.rgrc[0].top += e;
                p.rgrc[0].bottom -= e;
…
```

### [FEN-37] Cadre de sélection

Sélection à la souris.

`crates/shade-win/src/fichiers/win.rs` ligne 86

```rust
pub struct Band {
    from: (f32, f32),
    to: (f32, f32),
    kept: HashSet<Box<str>>,
}
```

### [FEN-38] Sélection au cadre

Choisit les éléments touchés et fait défiler au bord.

`crates/shade-win/src/fichiers/win.rs` ligne 1259

```rust
fn inner(&self) -> (f32, f32) {
    let l = self.list_box();
    (self.mouse.0 - l.x - 4.0, self.mouse.1 - l.y + self.tabs[self.tab].scroll)
}
```

### [FEN-39] Choix d’une vue

Change la vue du dossier.

`crates/shade-win/src/fichiers/win.rs` ligne 1365

```rust
pub fn set_view(&mut self, v: View) {
    let p = self.tabs[self.tab].path.clone();
    self.cfg.set_view(&p, v);
    self.save();
    self.reveal();
}
```

### [FEN-40] Actions des menus

Exécute l’action choisie.

`crates/shade-win/src/fichiers/win.rs` ligne 2016

```rust
fn act(hwnd: HWND, x: Act) {
    match x {
        Act::Look(l) => return look::apply(l),
        Act::Undo => return annuler::undo(hwnd),
        Act::Connect => return connect(hwnd, None),
        Act::Plug => return connect(hwnd, with(|a| a.tabs[a.tab].chosen().first().cloned()).flatten()),
        Act::AddFavourite => return add(hwnd),
        Act::Elsewhere => return elsewhere(hwnd),
        Act::Tool(t) => {
            if let Some(v) = with(|a| a.tabs[a.tab].chosen()) {
                outils::run(hwnd, &v, t);
            }
…
```

### [FEN-41] Nouvelle apparence

Applique aussitôt un changement de couleur ou de verre.

`crates/shade-win/src/fichiers/win.rs` ligne 415

```rust
fn relook(&mut self) {
    self.recall();
    self.dirty();
    police::refresh(&mut self.brush);
    self.glass = look::config().verre;
    self.dark_text = text_is_dark(&self.glass, self.back.as_ref().map(|b| &*b.0));
    self.based = None;
    if !self.glass.actif {
        self.back = None;
    }
    self.reglass();
    self.dirty();
…
```

### [FEN-42] Archive en cours

Lance le travail, puis choisit le résultat.

`crates/shade-win/src/fichiers/win.rs` ligne 1290

```rust
fn work(&mut self, t: Task) -> bool {
    if self.work.is_some() {
        sys::alert("Une archive est déjà en cours dans cette fenêtre.");
        return false;
    }
    (self.after, self.said) = (After::Stay, None);
    let m = Arc::new(Meter::default());
    self.work = Some((t.label(), m.clone()));
    let post = self.post.clone();
    work::start(t, m, move |r| {
        post.send(News::Worked(r));
    });
…
```

### [FEN-43] Coins libres

Windows ne propose que deux arrondis fixes. SHADE les désactive sur ses fenêtres et rend les coins transparents lui-même, pour suivre le réglage.

`crates/shade-win/src/fichiers/win.rs` ligne 287

```rust
pub fn clear(hwnd: HWND) {
    unsafe {
        let (square, none) = (DWMWCP_DONOTROUND, DWMWA_COLOR_NONE);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const square).cast(), 4);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, (&raw const none).cast(), 4);
        let nothing = CreateRectRgn(0, 0, -1, -1);
        let b = DWM_BLURBEHIND { dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION, fEnable: true.into(), hRgnBlur: nothing, ..Default::default() };
        let _ = DwmEnableBlurBehindWindow(hwnd, &b);
        let _ = DeleteObject(nothing.into());
    }
}
```

### [FEN-44] Souris sur le volet

Vrai si la souris est au-dessus du volet de gauche.

`crates/shade-win/src/fichiers/win.rs` ligne 1715

```rust
fn beside(&self) -> bool {
    let l = self.ground();
    l.x > 0.0 && self.mouse.0 < l.x && self.mouse.1 > self.roof()
}
```

### [FEN-45] Ajout de favoris

Dossiers déposés sur le volet, ou adresse saisie. Les fichiers sont ignorés.

`crates/shade-win/src/fichiers/win.rs` ligne 1721

```rust
fn keep(&mut self, v: Vec<PathBuf>) {
    let v: Vec<String> = v.into_iter().filter(|p| p.to_string_lossy().starts_with("\\\\") || p.is_dir()).map(|p| p.display().to_string()).collect();
    self.favourites(|f| {
        for p in v {
            if !f.contains(&p) && f.len() < 60 {
                f.push(p);
            }
        }
    });
}
```

### [FEN-46] Action de la barre

Même effet que le raccourci clavier correspondant.

`crates/shade-win/src/fichiers/win.rs` ligne 2225

```rust
fn deed(hwnd: HWND, d: Deed) {
    let at = || under(hwnd, Hit::Deed(d));
    match d {
        Deed::Extract => ask(hwnd, with(|a| extracts(a)), at()),
        Deed::Cut => act(hwnd, Act::Cut),
        Deed::Copy => act(hwnd, Act::Copy),
        Deed::Paste => act(hwnd, Act::Paste),
        Deed::Rename => act(hwnd, Act::Rename),
        Deed::Trash => act(hwnd, Act::Trash),
        Deed::Restore => act(hwnd, Act::Restore),
        Deed::Empty => act(hwnd, Act::Empty),
        Deed::New => {
…
```

### [FEN-47] Menu du volet

Clic droit sur un favori, un dossier ou un lecteur.

`crates/shade-win/src/fichiers/win.rs` ligne 2284

```rust
#[derive(Clone, Copy)]
enum Side {
    Forget,
    Paste,
    Empty,
    Open,
    Tab,
    Window,
    Keep,
    Up,
    Down,
    Drop,
…
```

### [FEN-48] Saisie d’un favori

Dossier de ce PC ou adresse réseau. La connexion d’un lecteur utilise la fenêtre de Windows.

`crates/shade-win/src/fichiers/win.rs` ligne 2368

```rust
fn add(hwnd: HWND) {
    let now = with(|a| a.tabs[a.tab].path.display().to_string()).unwrap_or_default();
    let help = "Dossier de ce PC, ou dossier partagé : \\\\serveur\\partage";
    let Some(t) = prompt::ask("Ajouter un favori", help, &now, false).map(|t| t.trim().trim_matches('"').to_string()) else { return };
    let p = PathBuf::from(&t);
    if t.starts_with("\\\\") || p.is_absolute() && p.is_dir() {
        with(|a| a.keep(vec![p]));
    } else if !t.is_empty() {
        sys::alert("Ce dossier est introuvable.");
    }
    let _ = unsafe { SetForegroundWindow(hwnd) };
}
```

### [FEN-49] Favoris partagés

Relus avant chaque changement et envoyés aux autres fenêtres.

`crates/shade-win/src/fichiers/win.rs` ligne 1756

```rust
fn favourites(&mut self, f: impl FnOnce(&mut Vec<String>)) {
    self.recall();
    f(&mut self.cfg.favoris);
    self.save();
    self.dirty();
    bus::tell(bus::LOOK);
}
```

### [FEN-50] Favori déplacé

Favori tenu par la souris et place visée. Sans mouvement, le relâchement ouvre le dossier.

`crates/shade-win/src/fichiers/win.rs` ligne 93

```rust
pub struct Hold {
    pub path: PathBuf,
    pub from: f32,
    pub to: Option<usize>,
}
```

### [FEN-51] Lignes des favoris

Position des favoris à l’écran, dans l’ordre.

`crates/shade-win/src/fichiers/win.rs` ligne 1429

```rust
pub fn fav_rows(&self) -> Vec<Box2> {
    let after = self.hits.iter().position(|h| h.1 == Hit::Keep).map_or(self.hits.len(), |i| i + 1);
    self.hits[after..].iter().take(self.cfg.favoris.len()).map(|h| h.0).collect()
}
```

### [FEN-52] Machine ouverte

Retient une machine dès que ses partages s’affichent.

`crates/shade-win/src/fichiers/win.rs` ligne 1743

```rust
fn meet(&mut self, h: &str) {
    self.recall();
    if net::remember(&mut self.cfg.machines, h) {
        self.save();
        bus::tell(bus::LOOK);
    }
}
```

### [FEN-53] Lecteur réseau

Reprend l’adresse du partage affiché ou choisi.

`crates/shade-win/src/fichiers/win.rs` ligne 2382

```rust
fn connect(hwnd: HWND, from: Option<PathBuf>) {
    let p = from.or_else(|| with(|a| a.tabs[a.tab].path.clone())).map(|p| p.display().to_string()).unwrap_or_default();
    reseau::plug(hwnd, if net::spot(&p) == Spot::Folder && net::host(&p).is_some() { &p } else { "" });
    let _ = unsafe { SetForegroundWindow(hwnd) };
}
```

### [FEN-54] Corbeille affichée

Reconnaît la page et retrouve les éléments choisis.

`crates/shade-win/src/fichiers/win.rs` ligne 1733

```rust
pub fn bin(&self) -> bool {
    self.tabs[self.tab].path.as_os_str() == net::BIN
}
```

### [FEN-55] Réglages relus

Applique aux fenêtres ouvertes les réglages changés dans le centre de commande.

`crates/shade-win/src/fichiers/win.rs` ligne 1772

```rust
fn prefer(&mut self) {
    let Some(c) = self.config.as_deref().filter(|p| p.exists()).map(FilesConfig::load) else { return };
    let mine = FilesConfig { fenetre: self.cfg.fenetre, agrandie: self.cfg.agrandie, ..c };
    if mine != self.cfg {
        self.cfg = mine;
        self.arrange_all();
        self.dirty();
    }
}
```

### [FEN-56] Suite d’une extraction

Rien, entrer, presse-papiers, ouvrir ou « Ouvrir avec ».

`crates/shade-win/src/fichiers/win.rs` ligne 100

```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum After {
    #[default]
    Stay,
    Enter,
    Clip,
    Start,
    With,
}
```

### [FEN-57] Échange des volets de la fenêtre

Échange aussi la lecture en cours et la surveillance de chaque dossier.

`crates/shade-win/src/fichiers/win.rs` ligne 472

```rust
fn flip(&mut self) -> bool {
    if !self.tabs[self.tab].flip() {
        return false;
    }
    std::mem::swap(&mut self.live, &mut self.live2);
    std::mem::swap(&mut self.watch, &mut self.watch2);
    std::mem::swap(&mut self.gone, &mut self.gone2);
    true
}
```

### [FEN-58] Action dans l’autre volet

Fait le travail dans l’autre volet, puis rend la main au volet actif.

`crates/shade-win/src/fichiers/win.rs` ligne 483

```rust
pub fn across(&mut self, f: impl FnOnce(&mut Self)) {
    if self.flip() {
        let (focus, quiet) = (std::mem::replace(&mut self.focus, Focus::List), std::mem::replace(&mut self.quiet, true));
        f(self);
        (self.focus, self.quiet) = (focus, quiet);
        self.flip();
    }
}
```

### [FEN-59] Changer de volet

Changer de volet.

`crates/shade-win/src/fichiers/win.rs` ligne 501

```rust
fn switch(&mut self) {
    self.leave_edit();
    if self.flip() {
        (self.press, self.band, self.bar, self.peeked) = (None, None, None, None);
        self.focus = Focus::List;
        self.after();
    }
}
```

### [FEN-60] Volet sous la souris

Un clic, un dépôt ou un clic droit active d’abord le volet visé.

`crates/shade-win/src/fichiers/win.rs` ligne 511

```rust
fn aim(&mut self) -> bool {
    let Some(right) = self.tabs[self.tab].twin.as_ref().map(|t| t.right) else { return false };
    let on = self.far_box(right).has(self.mouse.0, self.mouse.1);
    if on {
        self.switch();
        self.draw();
    }
    on
}
```

### [FEN-61] Double volet

Ouvre le même dossier à droite, ou ne garde que le volet actif.

`crates/shade-win/src/fichiers/win.rs` ligne 522

```rust
fn split(&mut self) {
    let on = !self.double();
    let path = self.tabs[self.tab].path.clone();
    if on {
        let mut t = Tab::new(PathBuf::new());
        t.right = true;
        self.tabs[self.tab].right = false;
        self.tabs[self.tab].twin = Some(Box::new(t));
        self.across(|a| a.go(path, false));
    } else {
        self.unsplit();
    }
…
```

### [FEN-62] Envoi dans l’autre volet

Copie, déplacement, ou extraction depuis une archive.

`crates/shade-win/src/fichiers/win.rs` ligne 548

```rust
fn send(&mut self, mv: bool) {
    let Some(to) = self.other().filter(|p| !scan::flat(p)) else { return };
    if let Some((zip, picks)) = self.tabs[self.tab].picks() {
        return self.pull(zip, picks, to, After::Stay);
    }
    let t = &self.tabs[self.tab];
    let v = t.chosen();
    if v.is_empty() || t.flat() || mv && t.path == to {
        return;
    }
    ops::run(self.hwnd, if mv { Job::Move(v, to) } else { Job::Copy(v, to) });
}
```

### [FEN-63] Extraction demandée

Extraction demandée.

`crates/shade-win/src/fichiers/win.rs` ligne 562

```rust
fn pull(&mut self, zip: PathBuf, picks: Vec<Vec<String>>, to: PathBuf, then: After) {
    if self.work(Task::Pull(zip, picks, to)) {
        self.after = then;
    }
}
```

### [FEN-64] Extraction à côté de l’archive

Toute l’archive va dans un nouveau dossier, une sélection va directement à côté.

`crates/shade-win/src/fichiers/win.rs` ligne 569

```rust
fn beside_zip(&mut self) {
    let t = &self.tabs[self.tab];
    let (Some((zip, picks)), all) = (t.picks(), t.picked.is_empty()) else { return };
    let dir = zip.parent().map(Path::to_path_buf).unwrap_or_default();
    let to = if all { free(&dir, stem(&zip.file_name().unwrap_or_default().to_string_lossy())) } else { dir };
    self.pull(zip, picks, to, After::Stay);
}
```

### [FEN-65] Cible d’un glisser d’archive

Cible d’un glisser d’archive.

`crates/shade-win/src/fichiers/win.rs` ligne 578

```rust
fn over(&mut self) -> Option<PathBuf> {
    if !self.aim() {
        return self.hit().and_then(|h| if let Hit::Go(p) = h.1 { Some(p) } else { None });
    }
    let row = self.hit().and_then(|h| if let Hit::Row(i) = h.1 { Some(i) } else { None });
    let t = &self.tabs[self.tab];
    let to = row.and_then(|i| t.at(i)).filter(|e| e.dir).map_or(t.path.clone(), |e| t.full(e));
    self.switch();
    Some(to)
}
```

### [FEN-66] Arrivée sur un chemin

Un fichier ouvre son dossier et y est choisi.

`crates/shade-win/src/fichiers/win.rs` ligne 625

```rust
fn land(&mut self, p: PathBuf) {
    if p.to_string_lossy().starts_with(net::ROOT) || !p.is_file() {
        return self.open_tab(p);
    }
    self.open_tab(p.parent().map(Path::to_path_buf).unwrap_or_default());
    self.tabs[self.tab].wanted = p.file_name().map(|n| n.to_string_lossy().into_owned());
}
```

### [FEN-67] Une nouvelle reçue

Vrai si la liste doit être triée.

`crates/shade-win/src/fichiers/win.rs` ligne 801

```rust
fn receive(&mut self, n: News) -> bool {
    let mut sort = false;
    match n {
        News::Batch(id, mut v) => {
            if let Some(t) = self.tabs.get_mut(self.tab).filter(|t| t.id == id) {
                match &mut t.fresh {
                    Some(f) => f.append(&mut v),
                    None => {
                        t.all.append(&mut v);
                        sort |= t.all.len() < 4000 || self.sorted.elapsed().as_millis() > 250;
                    }
                }
…
```

### [FEN-68] Prêt d’un fichier d’archive

Extrait la sélection dans une copie temporaire.

`crates/shade-win/src/fichiers/win.rs` ligne 948

```rust
fn lend(&mut self, then: After) {
    if let Some((zip, picks)) = self.tabs[self.tab].picks() {
        self.pull(zip, picks, work::scratch(), then);
    }
}
```

### [FEN-69] Message en bas de fenêtre

Six secondes.

`crates/shade-win/src/fichiers/win.rs` ligne 1358

```rust
fn say(&mut self, t: String) {
    self.said = Some(t);
    unsafe { SetTimer(Some(self.hwnd), 4, 6000, None) };
    self.dirty();
}
```

### [FEN-70] Extraction vers un dossier choisi

Extraction vers un dossier choisi.

`crates/shade-win/src/fichiers/win.rs` ligne 2164

```rust
fn elsewhere(hwnd: HWND) {
    let Some((zip, picks)) = with(|a| a.tabs[a.tab].picks()).flatten() else { return };
    if let Some(to) = forms::choose(true, zip.parent().unwrap_or(&zip)) {
        with(|a| a.pull(zip, picks, to.into(), After::Stay));
    }
    let _ = unsafe { SetForegroundWindow(hwnd) };
}
```

### [FEN-71] Menus d’une archive

Menus d’une archive.

`crates/shade-win/src/fichiers/win.rs` ligne 2173

```rust
fn extracts(a: &App) -> Vec<Row<Act>> {
    let n = a.tabs[a.tab].picked.len();
    let what = if n == 0 { "tout" } else { "la sélection" };
    let there = a.other().is_some_and(|p| !scan::flat(&p));
    let mut v = vec![Row::new(&format!("Extraire {what} à côté de l’archive"), Act::Beside).icon(icons::ARCHIVE)];
    if a.double() {
        v.push(Row::new(&format!("Extraire {what} dans l’autre volet\tF7"), Act::CopyThere).icon(icons::SPLIT).when(there));
    }
    v.push(Row::new(&format!("Extraire {what} vers…"), Act::Elsewhere).icon(icons::FOLDER));
    v
}
```

### [FEN-72] Ouvrir une archive depuis le bureau

Ouvrir une archive depuis le bureau.

`crates/shade-win/src/fichiers/win.rs` ligne 206

```rust
pub fn enter(p: &Path) -> bool {
    let c = sys::config_path().map(|c| FilesConfig::load(&c.with_file_name("fichiers.json"))).unwrap_or_default();
    if c.archives {
        ENTER.store(true, Ordering::Relaxed);
        open(p.to_path_buf(), true);
    }
    c.archives
}
```

### [FEN-73] Tri du dossier affiché

Applique et enregistre le tri du dossier ouvert, ou l’étend à tous.

`crates/shade-win/src/fichiers/win.rs` ligne 747

```rust
pub fn sorting(&self) -> (Sort, bool) {
    self.cfg.sort_of(&self.tabs[self.tab].path)
}
```


## DCK

Barre des tâches (shade-core)

### [DCK-01] Raccourci

Nom, cible à lancer et identité de l’application, pour la relier à ses fenêtres.

`crates/shade-core/src/dock.rs` ligne 9

```rust
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pin {
    pub nom: String,
    pub cible: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub programme: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub appid: String,
}
```

### [DCK-02] Réglages de la barre

Contenu de `dock.json`.

`crates/shade-core/src/dock.rs` ligne 79

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DockConfig {
    pub remplacer_barre: bool,
    pub corbeille: bool,
    pub bulle_son: bool,
    pub touche_windows: bool,
    pub taille: f32,
    pub cote: Side,
    pub cacher: bool,
    pub menu: MenuSize,
    pub epingles: Option<Vec<Pin>>,
…
```

### [DCK-03] Lecture

Lit et borne les réglages.

`crates/shade-core/src/dock.rs` ligne 142

```rust
pub fn load(p: &Path) -> Result<Self, ConfigError> {
    match std::fs::read_to_string(p) {
        Ok(t) => Ok(serde_json::from_str::<Self>(t.trim_start_matches('\u{feff}'))?.sanitize()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
        Err(e) => Err(e.into()),
    }
}
```

### [DCK-04] Usage

Compte les lancements, sur ce PC seulement, pour classer le menu.

`crates/shade-core/src/dock.rs` ligne 166

```rust
pub fn used(&mut self, id: &str) {
    let n = self.utilises.entry(id.to_string()).or_insert(0);
    *n = n.saturating_add(1);
}
```

### [DCK-05] Liste modifiable

Une ligne par raccourci : nom = cible.

`crates/shade-core/src/dock.rs` ligne 173

```rust
pub fn pins_to_text(v: &[Pin]) -> String {
    v.iter().map(|p| format!("{} = {}", p.nom, p.cible)).collect::<Vec<_>>().join("\n")
}
```

### [DCK-06] Fenêtre ouverte

Fenêtre et application. Les applications du Store partagent un même programme : leur identifiant sert à les distinguer.

`crates/shade-core/src/dock.rs` ligne 186

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Task {
    pub hwnd: isize,
    pub title: String,
    pub exe: String,
    pub appid: String,
}
```

### [DCK-07] Élément de la barre

Application épinglée, ouverte, ou les deux.

`crates/shade-core/src/dock.rs` ligne 205

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Item {
    pub key: String,
    pub pin: Pin,
    pub pinned: Option<usize>,
    pub windows: Vec<(isize, String)>,
}
```

### [DCK-08] Rangement

Range les fenêtres par application, dans un ordre stable.

`crates/shade-core/src/dock.rs` ligne 219

```rust
pub fn merge(pins: &[Pin], tasks: &[Task], order: &mut Vec<String>) -> Vec<Item> {
    let mut v: Vec<Item> =
        pins.iter().enumerate().map(|(i, p)| Item { key: format!("pin:{}", fold(&p.cible)), pin: p.clone(), pinned: Some(i), windows: Vec::new() }).collect();
    let n = v.len();
    let mut free: Vec<Item> = Vec::new();
    for t in tasks {
        let win = (t.hwnd, t.title.clone());
        if let Some(i) = v[..n].iter_mut().find(|i| same(&i.pin, t)) {
            i.windows.push(win);
            continue;
        }
        let key = t.key();
…
```

### [DCK-09] Clic

Lance, montre, réduit ou propose la liste des fenêtres.

`crates/shade-core/src/dock.rs` ligne 261

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Click {
    Launch,
    Show(isize),
    Minimize(isize),
    Choose,
}
```

### [DCK-10] Déplacement

Calcule la nouvelle place d’une icône.

`crates/shade-core/src/dock.rs` ligne 280

```rust
pub fn slot(centers: &[f32], x: f32) -> usize {
    centers.iter().filter(|c| **c < x).count()
}
```

### [DCK-11] Application installée

Nom et identifiant.

`crates/shade-core/src/dock.rs` ligne 292

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct App {
    pub name: String,
    pub id: String,
    folded: String,
}
```

### [DCK-12] Recherche

Début du nom, début d’un mot, contenu, puis initiales. À égalité, la plus utilisée d’abord.

`crates/shade-core/src/dock.rs` ligne 306

```rust
pub fn rank(apps: &[App], query: &str, used: &HashMap<String, u32>) -> Vec<usize> {
    let q = fold(query.trim());
    let score = |a: &App| -> Option<u8> {
        let f = &a.folded;
        let mut words = f.split(|c: char| !c.is_alphanumeric());
        if q.is_empty() || f.starts_with(&q) {
            Some(0)
        } else if words.any(|w| w.starts_with(&q)) {
            Some(1)
        } else if f.contains(&q) || q.split_whitespace().all(|w| f.contains(w)) {
            Some(2)
        } else {
…
```

### [DCK-13] Entrées inutiles

Écarte les désinstallateurs et les notices.

`crates/shade-core/src/dock.rs` ligne 328

```rust
pub fn is_noise(name: &str) -> bool {
    let f = fold(name);
    ["desinstall", "uninstall", "lisez-moi", "readme", "release notes"].iter().any(|n| f.contains(n))
}
```

### [DCK-14] Touche Windows seule

Reconnaît un appui sans autre touche. Ne retient que deux états, jamais les touches tapées.

`crates/shade-core/src/dock.rs` ligne 334

```rust
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct WinTap {
    down: bool,
    other: bool,
}
```

### [DCK-20] Favoris du menu

Ajoute, retire ou déplace une application, dix-huit au plus.

`crates/shade-core/src/dock.rs` ligne 124

```rust
pub fn favourite(&mut self, nom: &str, cible: &str) {
    match self.favoris.iter().position(|p| p.cible == cible) {
        Some(i) => {
            self.favoris.remove(i);
        }
        None if self.favoris.len() < FAVOURITES => self.favoris.push(Pin::new(nom, cible)),
        None => {}
    }
}
```

### [DCK-21] Sous un plein écran

Lit les fenêtres de l’écran de la barre, de la plus haute à la plus basse : la barre se cache si la première est en plein écran.

`crates/shade-core/src/dock.rs` ligne 460

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Desktop,
    Full,
    Above,
    Window,
}
```

### [DCK-22] Bord de la barre

En bas, en haut, à gauche ou à droite.

`crates/shade-core/src/dock.rs` ligne 34

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    #[default]
    Bas,
    Haut,
    Gauche,
    Droite,
}
```

### [DCK-23] Hauteur du menu

Compacte, normale ou grande, limitée à la place de l’écran.

`crates/shade-core/src/dock.rs` ligne 57

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MenuSize {
    Compact,
    #[default]
    Normal,
    Grand,
}
```

### [DCK-24] À côté de la barre

Place un menu ou un panneau contre la barre, quel que soit son bord.

`crates/shade-core/src/dock.rs` ligne 361

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Along {
    Start,
    Mid(i32),
    End,
}
```

### [DCK-25] Place de la barre

Centrée le long de son bord.

`crates/shade-core/src/dock.rs` ligne 387

```rust
pub fn seat(side: Side, area: [i32; 4], m: [i32; 4], (w, h): (i32, i32), gap: i32) -> (i32, i32) {
    let (x, y) = (m[0] + (m[2] - m[0] - w) / 2, area[1] + (area[3] - area[1] - h) / 2);
    match side {
        Side::Bas => (x, area[3] - gap - h),
        Side::Haut => (x, area[1] + gap),
        Side::Gauche => (area[0] + gap, y),
        Side::Droite => (area[2] - gap - w, y),
    }
}
```

### [DCK-26] Place restante

Zone laissée aux fenêtres agrandies.

`crates/shade-core/src/dock.rs` ligne 398

```rust
pub fn left_free(side: Side, mut area: [i32; 4], bar: [i32; 4], gap: i32) -> [i32; 4] {
    match side {
        Side::Bas => area[3] = bar[1] - gap,
        Side::Haut => area[1] = bar[1] + bar[3] + gap,
        Side::Gauche => area[0] = bar[0] + bar[2] + gap,
        Side::Droite => area[2] = bar[0] - gap,
    }
    area
}
```

### [DCK-27] Glissement de la barre

Décalage vers son bord pendant qu’elle se cache.

`crates/shade-core/src/dock.rs` ligne 409

```rust
pub fn tuck(side: Side, bar: [i32; 4], m: [i32; 4], part: f32) -> (i32, i32) {
    let go = |d: i32| (d as f32 * part).round() as i32;
    match side {
        Side::Bas => (0, go(m[3] - bar[1])),
        Side::Haut => (0, go(m[1] - bar[1] - bar[3])),
        Side::Gauche => (go(m[0] - bar[0] - bar[2]), 0),
        Side::Droite => (go(m[2] - bar[0]), 0),
    }
}
```

### [DCK-28] Partie visible

Coupe la barre au bord de l’écran, pour qu’elle ne passe pas sur l’écran voisin.

`crates/shade-core/src/dock.rs` ligne 420

```rust
pub fn cut(at: [i32; 4], off: (i32, i32), m: Option<[i32; 4]>) -> Option<([i32; 4], (i32, i32))> {
    let (x, y) = (at[0] + off.0, at[1] + off.1);
    let m = m.filter(|_| off != (0, 0)).unwrap_or([i32::MIN, i32::MIN, i32::MAX, i32::MAX]);
    let (l, t) = (x.max(m[0]), y.max(m[1]));
    let (w, h) = ((x + at[2]).min(m[2]) - l, (y + at[3]).min(m[3]) - t);
    (w > 0 && h > 0).then_some(([l, t, w, h], (l - x, t - y)))
}
```

### [DCK-29] Souris contre le bord

Vrai quand la souris touche le bord, en face de la barre.

`crates/shade-core/src/dock.rs` ligne 429

```rust
pub fn at_edge(side: Side, m: [i32; 4], bar: [i32; 4], (x, y): (i32, i32), band: i32) -> bool {
    if x < m[0] || y < m[1] || x >= m[2] || y >= m[3] {
        return false;
    }
    let near = match side {
        Side::Bas => m[3] - 1 - y,
        Side::Haut => y - m[1],
        Side::Gauche => x - m[0],
        Side::Droite => m[2] - 1 - x,
    };
    let (p, at, len) = if side.flat() { (x, bar[0], bar[2]) } else { (y, bar[1], bar[3]) };
    near < band && p >= at && p < at + len
…
```

### [DCK-30] Fenêtre agrandie à replacer

Nouvelle taille d’une fenêtre agrandie quand la place a changé. Les fenêtres à taille limitée sont laissées.

`crates/shade-core/src/dock.rs` ligne 444

```rust
pub fn fit(want: [i32; 4], r: [i32; 4]) -> Option<[i32; 4]> {
    let over = [want[0] - r[0], want[1] - r[1], r[2] - want[2], r[3] - want[3]];
    let count = |d: i32| over.iter().filter(|o| **o == d).count();
    let d = over.into_iter().filter(|d| (0..=32).contains(d)).max_by_key(|d| (count(*d), -d)).filter(|d| count(*d) >= 2)?;
    let to = [want[0] - d, want[1] - d, want[2] + d, want[3] + d];
    (to != r).then_some(to)
}
```

### [DCK-31] Case sous la souris

Case d’un favori pendant le glissement.

`crates/shade-core/src/dock.rs` ligne 453

```rust
pub fn cell_at((x, y): (f32, f32), (w, h): (f32, f32), across: usize, n: usize) -> usize {
    let col = ((x / w).floor().max(0.0) as usize).min(across - 1);
    let row = (y / h).floor().max(0.0) as usize;
    (row * across + col).min(n.saturating_sub(1))
}
```


## DAP

Barre : application

### [DAP-01] Démarrage *(retiré)*

Lance la barre, le gardien (`--gardien`) ou la remise en état (`--rendre`).

### [DAP-02] Icône déplacée

Déplacement en cours.

`crates/shade-win/src/dock/app.rs` ligne 65

```rust
#[derive(Debug, Clone, Copy)]
pub struct Drag {
    pub item: usize,
    pub from: f32,
    pub x: f32,
    pub moved: bool,
}
```

### [DAP-03] Suite

Action à faire une fois l’état libéré, et contenu des menus.

`crates/shade-win/src/dock/app.rs` ligne 74

```rust
pub enum Then {
    Nothing,
    Menu(Vec<Row<Act>>, i32),
    Launch(String),
    Command(String),
    Show(isize),
    Toggle,
    CloseStart,
    Key(String),
    Sum(String),
}
```

### [DAP-04] État

État complet de la barre.

`crates/shade-win/src/dock/app.rs` ligne 134

```rust
pub struct Dock {
    pub k: f32,
    pub monitor: Monitor,
    pub area: [i32; 4],
    pub tuck: f32,
    hidden: bool,
    left: Option<Instant>,
    pub back: Option<Arc<Backdrop>>,
    pub glass: Glass,
    pub dark_text: bool,
    pub turn: u32,
    pub cfg: DockConfig,
…
```

### [DAP-05] Lancement

Démarre le gardien avant toute modification de Windows.

`crates/shade-win/src/dock/app.rs` ligne 205

```rust
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None)?.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        RegisterClassW(&class);
        let dock = Dock::new()?;
…
```

### [DAP-06] Changements de fenêtres

Note qu’une fenêtre a changé ; la liste est relue ensuite, une seule fois.

`crates/shade-win/src/dock/app.rs` ligne 265

```rust
unsafe extern "system" fn event(_: HWINEVENTHOOK, _: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == 0 && !h.is_invalid() && !matches!(taskbar::class(h).as_str(), "ShadeDock" | "ShadeMenu" | "ShadeModule" | "ShadePlan") {
        DIRTY.store(true, Ordering::Relaxed);
    }
}
```

### [DAP-07] Écoute de la touche Windows

Ouvre le menu SHADE sur un appui seul. Les autres touches passent sans être lues ni gardées.

`crates/shade-win/src/dock/app.rs` ligne 272

```rust
unsafe extern "system" fn keyboard(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    thread_local! {
        static TAP: RefCell<WinTap> = RefCell::default();
    }
    let i = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
    if n == HC_ACTION as i32 && KEY.load(Ordering::Relaxed) && i.dwExtraInfo != OURS {
        let menu = MENU.load(Ordering::Relaxed);
        if menu != 0 && i.vkCode == VK_ESCAPE.0 as u32 && w.0 as u32 == WM_KEYDOWN && unsafe { GetForegroundWindow() }.0 as isize != menu {
            bus::post(menu, bus::SHUT, 0, 0);
            return LRESULT(1);
        }
        let win = matches!(VIRTUAL_KEY(i.vkCode as u16), VK_LWIN | VK_RWIN);
…
```

### [DAP-08] Fil du clavier

Fil réservé, pour ne jamais ralentir la frappe.

`crates/shade-win/src/dock/app.rs` ligne 315

```rust
fn watch_key(on: bool) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    KEY.store(on, Ordering::Relaxed);
    if on && !STARTED.swap(true, Ordering::Relaxed) {
        std::thread::spawn(|| unsafe {
            let inst = GetModuleHandleW(None).map(Into::into).ok();
            if SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), inst, 0).is_err() {
                return;
            }
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {
                DispatchMessageW(&m);
…
```

### [DAP-09] Touches simulées

Envoie une combinaison de touches.

`crates/shade-win/src/sys.rs` ligne 16

```rust
pub fn tap(keys: &[(u16, bool)]) {
    let v: Vec<INPUT> = keys
        .iter()
        .map(|(k, press)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(*k),
                    dwFlags: if *press { KEYBD_EVENT_FLAGS(0) } else { KEYEVENTF_KEYUP },
                    dwExtraInfo: OURS,
                    ..Default::default()
                },
…
```

### [DAP-10] Création

Prépare l’état et reprend les épingles de Windows au premier lancement.

`crates/shade-win/src/dock/app.rs` ligne 348

```rust
fn new() -> Result<Self, Box<dyn std::error::Error>> {
    let look = sys::config_path().ok_or("dossier des réglages introuvable")?;
    let path = look.with_file_name("dock.json");
    let cfg = match DockConfig::load(&path) {
        Ok(c) => c,
        Err(e) => {
            let old = path.with_extension("json.illisible");
            std::fs::rename(&path, &old)?;
            sys::alert(&format!("{e}\n\nVos anciens réglages sont conservés dans :\n{}", old.display()));
            DockConfig::default()
        }
    };
…
```

### [DAP-11] Mise en place

Écran, fond, taille.

`crates/shade-win/src/dock/app.rs` ligne 442

```rust
fn place(&mut self) {
    let all = screen::monitors();
    let Some(m) = all.first().cloned() else { return };
    self.back = self.glass.actif.then(|| screen::shared(&m, &all, self.glass.flou)).flatten().map(|b| b.0);
    self.dark_text = text_is_dark(&self.glass, self.back.as_deref());
    self.turn += 1;
    self.k = m.dpi;
    self.monitor = m;
    self.tries.clear();
    LONE.store(self.replacing() && self.cfg.touche_windows, Ordering::Relaxed);
    self.keys();
    self.notify();
…
```

### [DAP-12] Maintien

Garde la barre de Windows masquée et la place réservée. Abandonne après quatre refus.

`crates/shade-win/src/dock/app.rs` ligne 469

```rust
fn keep(&mut self) {
    let bars = taskbar::bars();
    let replace = self.replacing();
    taskbar::show(!replace);
    for m in screen::monitors() {
        let mut want = if replace { m.rect } else { taskbar::room(&m, &bars) };
        if m.name == self.monitor.name {
            let area = [want.left, want.top, want.right, want.bottom];
            if area != self.area {
                self.area = area;
                self.paint_bar();
            }
…
```

### [DAP-13] Relecture

Relit les fenêtres ouvertes.

`crates/shade-win/src/dock/app.rs` ligne 501

```rust
fn refresh(&mut self) {
    let t = self.tasks.list();
    self.flash.retain(|h| t.iter().any(|t| t.hwnd == *h));
    self.windows = t.iter().map(|t| t.hwnd).collect();
    let pins = self.cfg.epingles.as_deref().unwrap_or_default();
    let v = dock::merge(pins, &t, &mut self.order);
    if v.len() != self.items.len() {
        self.close_previews();
        (self.over, self.drag) = (None, None);
    }
    self.items = v;
    self.ease();
…
```

### [DAP-14] Applications installées

Relit la liste sur un fil séparé.

`crates/shade-win/src/dock/app.rs` ligne 520

```rust
fn refresh_apps(&mut self) {
    let (tx, rx) = channel();
    let h = self.bar.hwnd.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if let Ok(v) = apps::all() {
            let _ = tx.send(v);
            let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
        }
    });
    self.apps_rx = Some(rx);
}
```

### [DAP-15] Réception

Traite les icônes, l’état du PC et les applications reçus.

`crates/shade-win/src/dock/app.rs` ligne 534

```rust
fn wake(&mut self) {
    let mut any = self.icons.receive();
    any |= self.notify();
    let (news, note) = self.center.receive();
    if news {
        any = true;
        if self.center.page.is_some() {
            self.paint_center();
        }
    }
    if let Some(n) = note.filter(|_| session::alone() && self.center.page != Some(Page::Notes)) {
        self.bubble = Some((Bubble { hwnd: 0, uid: 0, title: n.title, text: n.body }, Instant::now()));
…
```

### [DAP-16] Rythme

Contrôles périodiques.

`crates/shade-win/src/dock/app.rs` ligne 573

```rust
fn tick(&mut self) {
    self.ticks = self.ticks.wrapping_add(1);
    self.keep_start();
    if let Some(t) = &mut self.trace {
        t.tick(&self.windows);
    }
    let f = unsafe { GetForegroundWindow() };
    let mine = unsafe { GetWindowThreadProcessId(f, None) == GetCurrentThreadId() } || taskbar::class(f) == "ShadeMenu";
    if !mine && f.0 as isize != self.front {
        self.front = f.0 as isize;
        self.flash.remove(&self.front);
        DIRTY.store(true, Ordering::Relaxed);
…
```

### [DAP-17] Plein écran

Reconnaît un jeu ou une vidéo en plein écran.

`crates/shade-win/src/dock/app.rs` ligne 624

```rust
fn fullscreen(&self, f: HWND) -> bool {
    let mut r = RECT::default();
    let m = self.monitor.rect;
    let full = !f.is_invalid()
        && !screen::ghost(f)
        && unsafe { GetWindowRect(f, &mut r) }.is_ok()
        && r.left <= m.left
        && r.top <= m.top
        && r.right >= m.right
        && r.bottom >= m.bottom
        && !(r.left < m.left && r.top < m.top && framed(f));
    full && !matches!(
…
```

### [DAP-18] Survol prolongé

Ouvre et ferme les aperçus, les autres icônes et les messages.

`crates/shade-win/src/dock/app.rs` ligne 768

```rust
fn hovering(&mut self) {
    let p = cursor();
    let within = |a: [i32; 4], e: i32| p.x >= a[0] - e && p.y >= a[1] - e && p.x < a[0] + a[2] + e && p.y < a[1] + a[3] + e;
    let pressed = [VK_LBUTTON, VK_RBUTTON].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0);
    if self.center.page.is_some() && self.center.slide.is_none() && pressed && !within(self.center.panel.at, 0) && !within(self.bar.at, 0) {
        self.show_center(None);
    }
    if self.rest_open && pressed && !within(self.rest.at, 0) && !within(self.bar.at, 0) {
        self.rest_open = false;
        self.paint_rest();
    }
    if self.bubble.as_ref().is_some_and(|b| b.1.elapsed().as_secs() >= 6) {
…
```

### [DAP-19] Souris

Survol et déplacement.

`crates/shade-win/src/dock/app.rs` ligne 813

```rust
fn motion(&mut self, x: f32, y: f32) {
    let main = if self.cfg.cote.flat() { x } else { y };
    if let Some(d) = &mut self.drag {
        d.x = main;
        d.moved |= (main - d.from).abs() > 7.0 * self.k;
        if d.moved {
            self.paint_bar();
            self.paint_tip();
            return;
        }
    }
    let s = self.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1);
…
```

### [DAP-20] Image suivante

Anime le survol au rythme de l’écran.

`crates/shade-win/src/dock/app.rs` ligne 834

```rust
fn next(&mut self) {
    let on = self.slide() | self.ease();
    self.paint_bar();
    if on {
        let _ = unsafe { PostMessageW(Some(self.bar.hwnd), NEXT, WPARAM(0), LPARAM(0)) };
    }
}
```

### [DAP-21] Appui

Début d’un clic.

`crates/shade-win/src/dock/app.rs` ligne 843

```rust
fn press(&mut self, x: f32, y: f32) {
    self.pressed = self.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1);
    if let Some(Spot::App(i)) = self.pressed
        && self.items.get(i).is_some_and(|i| i.pinned.is_some())
    {
        let x = if self.cfg.cote.flat() { x } else { y };
        self.drag = Some(Drag { item: i, from: x, x, moved: false });
    }
}
```

### [DAP-22] Relâchement

Fin d’un clic ou d’un déplacement.

`crates/shade-win/src/dock/app.rs` ligne 854

```rust
fn release(&mut self, x: f32, y: f32) -> Then {
    if let Some(d) = self.drag.take().filter(|d| d.moved) {
        if let (Some(p), Some(v)) = (self.items.get(d.item).and_then(|i| i.pinned), &mut self.cfg.epingles) {
            dock::reorder(v, p, self.target);
            self.save();
        }
        self.pressed = None;
        self.refresh();
        return Then::Nothing;
    }
    let s = self.hits.iter().find(|h| h.0.has(x, y)).map(|h| h.1);
    if s.is_none() || s != self.pressed.take() {
…
```

### [DAP-23] Clic sur une application

Applique la règle de clic.

`crates/shade-win/src/dock/app.rs` ligne 908

```rust
fn click(&mut self, i: usize, mid: i32) -> Then {
    let Some(it) = self.items.get(i) else { return Then::Nothing };
    if down(0x10) {
        return Then::Launch(it.pin.cible.clone());
    }
    let h = |n: isize| HWND(n as *mut _);
    match dock::click(&it.windows, self.front, unsafe { IsIconic(h(self.front)) }.as_bool()) {
        Click::Launch => Then::Launch(it.pin.cible.clone()),
        Click::Show(w) => Then::Show(w),
        Click::Minimize(w) => {
            let _ = unsafe { ShowWindowAsync(h(w), SW_MINIMIZE) };
            Then::Nothing
…
```

### [DAP-24] Menu contextuel

Menu d’une icône.

`crates/shade-win/src/dock/app.rs` ligne 931

```rust
fn context(&self, s: Option<Spot>) -> Vec<Row<Act>> {
    let Some(Spot::App(i)) = s.filter(|s| matches!(s, Spot::App(i) if *i < self.items.len())) else {
        return match s {
            Some(Spot::Ai) => self.ai(),
            Some(Spot::Drawer) => self.drawer(),
            Some(Spot::Bin) => vec![
                Row::new("Ouvrir la corbeille", Act::Launch(TRASH.into())).icon(icons::EXTERNAL),
                Row::new("Vider la corbeille…", Act::Empty).icon(icons::TRASH),
                Row::Line,
                Row::new("Afficher dans la barre", Act::Bin).check(true),
            ],
            _ => self.settings(),
…
```

### [DAP-25] Menu IA

Assistants choisis par l’utilisateur.

`crates/shade-win/src/dock/app.rs` ligne 963

```rust
fn ai(&self) -> Vec<Row<Act>> {
    let mut v: Vec<Row<Act>> = self.cfg.ia.iter().map(|p| Row::new(&p.nom, Act::Launch(p.cible.clone())).icon(icons::SPARK)).collect();
    let (t, u) = (assist::now(), &self.watch.usage);
    let mut top: Vec<Row<Act>> = Vec::new();
    if self.watch.on {
        top.extend(u.phrase(t).map(|p| Row::new(&p, Act::Follow).when(false)));
        for (n, g) in [("5 heures", u.cinq_heures), ("7 jours", u.sept_jours)] {
            let s = match g.and_then(|g| Some((g.live(t)?, g.fin - t))) {
                Some((p, left)) => format!("{n} : {p:.0} %\tencore {}", span(left)),
                None => format!("{n} : pas de relevé"),
            };
            top.push(Row::new(&s, Act::Follow).when(false));
…
```

### [DAP-26] Tiroir à modules

Affiche ou range les modules de bureau.

`crates/shade-win/src/dock/app.rs` ligne 991

```rust
fn drawer(&self) -> Vec<Row<Act>> {
    let on = host::running(host::Part::Modules);
    let c = look::config();
    let mut v = vec![Row::new("Modules de bureau", Act::Modules).check(on), Row::Line];
    v.extend(Kind::ALL.iter().map(|k| Row::new(k.label(), Act::Module(*k)).check(on && c.modules.iter().any(|m| m.module == *k && m.visible))));
    v
}
```

### [DAP-27] Menu des réglages

Réglages de la barre.

`crates/shade-win/src/dock/app.rs` ligne 1000

```rust
pub fn settings(&self) -> Vec<Row<Act>> {
    let mut v = vec![Row::new("Centre de commande…", Act::Center).icon(icons::SETTINGS), Row::Line];
    if !session::alone() {
        v.push(Row::new("Remplacer la barre de Windows", Act::Replace).check(self.cfg.remplacer_barre));
        v.push(Row::new("Essayer sans l’Explorateur de Windows…", Act::Trial).icon(icons::DESKTOP));
    }
    if trace::path().is_some_and(|p| p.is_file()) {
        v.push(Row::new("Journal de l’essai sans l’Explorateur", Act::Journal).icon(icons::FILE_TEXT));
    }
    if self.replacing() {
        v.push(Row::new("Touche Windows : menu SHADE", Act::WinKey).check(self.cfg.touche_windows));
    }
…
```

### [DAP-28] Menu SHADE

Ouvre ou ferme le menu.

`crates/shade-win/src/dock/app.rs` ligne 1058

```rust
fn toggle(&mut self) {
    if self.open || self.closed.elapsed() < Duration::from_millis(200) {
        return self.close_start();
    }
    self.open = true;
    self.launcher.query = Edit::default();
    self.launcher.over = None;
    self.refresh_apps();
    self.search();
    self.start.show(true);
    guard(self.start.hwnd);
    self.held = 0;
…
```

### [DAP-29] Actions sur l’état

Épingles et réglages.

`crates/shade-win/src/dock/app.rs` ligne 1147

```rust
fn act(&mut self, a: Act) {
    match a {
        Act::Pin(i) => {
            if let (Some(it), Some(v)) = (self.items.get(i), &mut self.cfg.epingles) {
                let mut p = it.pin.clone();
                if let Some(n) = self.icons.names.get(&it.key) {
                    p.nom = n.clone();
                }
                v.push(p);
            }
        }
        Act::Unpin(p) => {
…
```

### [DAP-30] Menu

Affiche un menu Windows.

`crates/shade-win/src/dock/app.rs` ligne 1247

```rust
fn popup(rows: Vec<Row<Act>>, at: Option<i32>) -> Option<Act> {
    let place = with(|d| {
        d.tip.show(false);
        let [x, y, w, h] = d.bar.at;
        at.map(|p| match d.cfg.cote {
            Side::Bas => Place::Above(p, y),
            Side::Haut => Place::Drop(p, y + h),
            Side::Gauche => Place::Right(x + w, p),
            Side::Droite => Place::Left(x, p),
        })
    })?;
    with(Dock::close_previews);
…
```

### [DAP-31] Lancer

Lance une cible.

`crates/shade-win/src/dock/app.rs` ligne 1268

```rust
fn launch(t: &str) {
    if t == TRASH {
        return fichiers::win::open(PathBuf::from(net::BIN), true);
    }
    if t == SUMS || t.ends_with("\\shade:calculatrice") {
        return calcul::open(None);
    }
    if t == HERE {
        return fichiers::win::open(PathBuf::new(), true);
    }
    if let Some(id) = t.strip_prefix("shell:AppsFolder\\").filter(|_| session::alone()) {
        return apps::start(id);
…
```

### [DAP-32] Exécuter

Lance une commande tapée.

`crates/shade-win/src/dock/app.rs` ligne 1310

```rust
fn command(t: &str) {
    if Path::new(t).exists() || t.contains("://") || t.starts_with("ms-") || t.starts_with("shell:") {
        return launch(t);
    }
    let (p, a) = match t.strip_prefix('"').and_then(|r| r.split_once('"')) {
        Some((p, a)) => (p, a.trim()),
        None => t.split_once(' ').unwrap_or((t, "")),
    };
    shell::launch(HWND::default(), Path::new(p), PCWSTR::null(), Some(a), std::env::var_os("USERPROFILE").as_deref().map(Path::new));
}
```

### [DAP-33] Montrer

Met une fenêtre au premier plan.

`crates/shade-win/src/dock/app.rs` ligne 1322

```rust
pub fn reveal(h: isize) {
    let h = HWND(h as *mut _);
    unsafe {
        if IsIconic(h).as_bool() {
            let _ = ShowWindowAsync(h, SW_RESTORE);
        }
        let _ = SetForegroundWindow(h);
    }
}
```

### [DAP-34] Alimentation

Verrouiller, veille, session, redémarrage, arrêt.

`crates/shade-win/src/dock/app.rs` ligne 1333

```rust
fn power(p: Power) {
    let run = |f: &str, a: &[&str]| {
        let _ = Command::new(f).args(a).spawn();
    };
    match p {
        Power::Lock => run("rundll32.exe", &["user32.dll,LockWorkStation"]),
        Power::Sleep => {
            unsafe { SetSuspendState(false, false, false) };
        }
        Power::LogOut => run("shutdown.exe", &["/l"]),
        Power::Restart => run("shutdown.exe", &["/r", "/t", "0"]),
        Power::Off => run("shutdown.exe", &["/s", "/hybrid", "/t", "0"]),
…
```

### [DAP-35] Actions

Exécute l’action choisie, hors de l’état.

`crates/shade-win/src/dock/app.rs` ligne 1349

```rust
fn perform(a: Act) {
    match a {
        Act::Show(h) => reveal(h),
        Act::Launch(t) => launch(&t),
        Act::Close(v) => v.into_iter().for_each(|h| {
            let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }),
        Act::EditAi => {
            if let Some(t) = with(|d| d.cfg.clone()).and_then(|c| ask_ai(&c)) {
                with(|d| {
                    d.cfg.ia = dock::pins_from_text(&t);
                    d.save();
…
```

### [DAP-36] Actions modales

Exécute la suite d’un clic.

`crates/shade-win/src/dock/app.rs` ligne 1472

```rust
fn then(t: Option<Then>) {
    match t.unwrap_or(Then::Nothing) {
        Then::Nothing => {}
        Then::Menu(v, x) => {
            if let Some(a) = popup(v, Some(x)) {
                perform(a);
            }
        }
        Then::Launch(t) => {
            with(Dock::close_start);
            launch(&t);
        }
…
```

### [DAP-37] Messages du menu SHADE

Clavier et souris du menu.

`crates/shade-win/src/dock/app.rs` ligne 1516

```rust
fn start_message(m: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let (x, y) = point(l);
    match m {
        WM_ACTIVATE if w.0 & 0xFFFF == 0 && taskbar::class(HWND(l.0 as *mut _)) != "ShadeMenu" => {
            with(Dock::close_start);
        }
        bus::SHUT => {
            with(Dock::close_start);
        }
        WM_KEYDOWN => then(with(|d| d.launcher_key(VIRTUAL_KEY(w.0 as u16)))),
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32).filter(|c| !c.is_control()) {
…
```

### [DAP-38] Messages de la barre

Messages de la fenêtre.

`crates/shade-win/src/dock/app.rs` ligne 1774

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if h.0 as isize != ROOT.load(Ordering::Relaxed) {
        let which = with(|d| [d.start.hwnd, d.view.hwnd, d.rest.hwnd, d.toast.hwnd, d.center.panel.hwnd].iter().position(|p| *p == h)).flatten();
        let r = match which {
            Some(0) => start_message(m, w, l),
            Some(4) => center_message(h, m, w, l),
            Some(n) => side_message(n, m, l),
            None => None,
        };
        if let Some(r) = r {
            return r;
        }
…
```

### [DAP-39] Nouvelle apparence

Applique aussitôt un changement de couleur ou de verre.

`crates/shade-win/src/dock/app.rs` ligne 606

```rust
fn relook(&mut self) {
    let s = stamp(&self.look);
    if s != self.stamp {
        self.stamp = s;
        self.keys();
        let g = look::config().verre;
        if police::refresh(&mut self.brush) | (g != self.glass) {
            self.glass = g;
            self.place();
        }
    }
}
```

### [DAP-40] Remplacement

Indique si SHADE tient lieu de barre.

`crates/shade-win/src/dock/app.rs` ligne 728

```rust
pub fn replacing(&self) -> bool {
    self.cfg.remplacer_barre || session::alone()
}
```

### [DAP-41] Zone de notification

Lance ou arrête l’hôte et relit les icônes.

`crates/shade-win/src/dock/app.rs` ligne 733

```rust
fn notify(&mut self) -> bool {
    let on = self.replacing();
    if on && self.host.is_none() {
        self.host = Zone::start(self.bar.hwnd);
    } else if !on {
        self.host = None;
        self.rest_open = false;
    }
    if on && self.cfg.zone.is_none() {
        self.cfg.zone = Some(tray::promoted());
        self.save();
    }
…
```

### [DAP-42] Clic sur une icône

Distingue le double clic.

`crates/shade-win/src/dock/app.rs` ligne 899

```rust
fn notice(&mut self, i: usize, t: Touch) {
    let twice = t == Touch::Left && self.tapped.is_some_and(|p| p.0 == i && p.1.elapsed().as_millis() < unsafe { GetDoubleClickTime() } as u128);
    self.tapped = (t == Touch::Left && !twice).then(|| (i, Instant::now()));
    if let Some(z) = self.zone.get(i) {
        tray::touch(z, if twice { Touch::Double } else { t });
    }
}
```

### [DAP-43] Fenêtres de la barre

Souris sur les aperçus, les icônes et les messages.

`crates/shade-win/src/dock/app.rs` ligne 1610

```rust
fn side_message(n: usize, m: u32, l: LPARAM) -> Option<LRESULT> {
    let (x, y) = point(l);
    match (n, m) {
        (1, WM_MOUSEMOVE) => {
            with(|d| {
                let o = d.previews.cards.iter().position(|c| c.0.has(x, y));
                if o != d.previews.over {
                    d.previews.over = o;
                    if let Some(i) = d.previews.item {
                        d.paint_previews(i);
                    }
                }
…
```

### [DAP-44] Raccourcis

Win+E, R, S, I, X, D et flèches, sans l’Explorateur.

`crates/shade-win/src/dock/app.rs` ligne 1699

```rust
fn shortcut(k: VIRTUAL_KEY) {
    match k {
        VK_E => fichiers::win::open(PathBuf::new(), true),
        VK_R | VK_S => {
            with(Dock::toggle);
        }
        VK_I => sys::open("ms-settings:"),
        VK_X => {
            if let Some(a) = with(|d| d.settings()).and_then(|v| popup(v, None)) {
                perform(a);
            }
        }
…
```

### [DAP-45] Fenêtre au bord

Moitié d’écran, agrandir, rétablir ou réduire.

`crates/shade-win/src/dock/app.rs` ligne 1727

```rust
fn snap(k: VIRTUAL_KEY) {
    unsafe {
        let h = GetForegroundWindow();
        let mut r = RECT::default();
        let style = GetWindowLongW(h, GWL_STYLE) as u32;
        if GetWindowRect(h, &mut r).is_err() || style & WS_THICKFRAME.0 == 0 {
            return;
        }
        let full = IsZoomed(h).as_bool();
        let to = match k {
            VK_UP => Some(SW_MAXIMIZE),
            VK_DOWN if full => Some(SW_RESTORE),
…
```

### [DAP-46] Touches de son

Volume et lecture, sans l’Explorateur.

`crates/shade-win/src/dock/app.rs` ligne 1762

```rust
fn command_key(l: LPARAM) {
    match l.0 >> 16 & 0xFFF {
        8 => Volume::toggle(Source::Output),
        9 => Volume::step(Source::Output, -0.02),
        10 => Volume::step(Source::Output, 0.02),
        14 | 46 | 47 => crate::bureau::sensors::toggle_play(),
        _ => return,
    }
    with(Dock::volume);
}
```

### [DAP-47] Afficher le bureau

Réduit toutes les fenêtres, puis les rétablit.

`crates/shade-win/src/dock/app.rs` ligne 1103

```rust
fn desktop(&mut self) {
    let h = |n: isize| HWND(n as *mut _);
    let up: Vec<isize> = self.windows.iter().copied().filter(|n| !unsafe { IsIconic(h(*n)) }.as_bool()).collect();
    if up.is_empty() {
        self.laid.drain(..).rev().for_each(|n| {
            let _ = unsafe { ShowWindowAsync(h(n), SW_SHOWNOACTIVATE) };
        });
    } else {
        for n in &up {
            let _ = unsafe { ShowWindowAsync(h(*n), SW_SHOWMINNOACTIVE) };
        }
        self.laid = up;
…
```

### [DAP-48] Messages des panneaux

Souris et molette.

`crates/shade-win/src/dock/app.rs` ligne 1676

```rust
fn center_message(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let (x, y) = point(l);
    match m {
        WM_MOUSEMOVE => {
            with(|d| d.center_move(x, y));
        }
        WM_LBUTTONDOWN => {
            unsafe { SetCapture(h) };
            with(|d| d.center_down(x, y));
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
…
```

### [DAP-49] Outils de Windows

Accès direct aux outils d’administration.

`crates/shade-win/src/dock/app.rs` ligne 1290

```rust
fn windows_tools() -> Row<Act> {
    let v = [
        ("Terminal", "cmd.exe"),
        ("Applications installées", "ms-settings:appsfeatures"),
        ("Capture d’écran", "ms-screenclip:"),
        ("", ""),
        ("Gestion des disques", "diskmgmt.msc"),
        ("Gestionnaire de périphériques", "devmgmt.msc"),
        ("Services", "services.msc"),
        ("Observateur d’événements", "eventvwr.msc"),
        ("Gestionnaire des tâches de Windows", "taskmgr.exe"),
        ("Moniteur de ressources", "resmon.exe"),
…
```

### [DAP-50] Commande venue d’ailleurs

Transmet une action à la barre, ou l’écrit dans son fichier si elle est fermée.

`crates/shade-win/src/dock/app.rs` ligne 1433

```rust
pub fn send(a: Act) {
    if host::running(host::Part::Bar) {
        let b = Box::into_raw(Box::new(a));
        if !bus::post(ROOT.load(Ordering::Relaxed), bus::ACT, 0, b as isize) {
            drop(unsafe { Box::from_raw(b) });
        }
        return;
    }
    let Some(p) = sys::config_path().map(|p| p.with_file_name("dock.json")) else { return };
    let r = DockConfig::load(&p).and_then(|mut c| {
        match a {
            Act::Replace => c.remplacer_barre = !c.remplacer_barre,
…
```

### [DAP-51] Changement de volume

Met la barre à jour et montre la bulle.

`crates/shade-win/src/dock/app.rs` ligne 1136

```rust
fn hear(&mut self, level: u32, muted: bool) {
    self.status.volume = Some((level, muted));
    self.paint_bar();
    if self.cfg.bulle_son && self.center.page != Some(Page::Sound) && (session::alone() || audio::ours()) {
        self.heard = Some(Instant::now());
        self.paint_gauge(level, muted);
    }
    self.paint_tip();
}
```

### [DAP-52] Menu SHADE toujours refermable

Redemande le clavier à Windows. Ferme le menu au clic à côté ou au changement de fenêtre, même si Windows a refusé.

`crates/shade-win/src/dock/app.rs` ligne 1081

```rust
fn keep_start(&mut self) {
    if !self.open || self.launcher.grab.is_some() {
        return;
    }
    let front = unsafe { GetForegroundWindow() };
    let ours = |h: HWND| h == self.start.hwnd || h == self.bar.hwnd || taskbar::class(h) == "ShadeMenu";
    let tapped = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } != 0;
    let pressed = tapped(VK_LBUTTON) | tapped(VK_RBUTTON);
    let away = pressed && !ours(unsafe { GetAncestor(WindowFromPoint(cursor()), GA_ROOT) });
    if away || self.held == u32::MAX && !ours(front) && !front.is_invalid() {
        return self.close_start();
    }
…
```

### [DAP-53] Plein écran sans le clavier

La barre reste cachée sous un jeu ou une vidéo en plein écran, même si une fenêtre d’un autre écran est active.

`crates/shade-win/src/dock/app.rs` ligne 687

```rust
fn buried(&self, f: HWND) -> bool {
    if matches!(taskbar::class(f).as_str(), "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "ForegroundStaging" | "Windows.UI.Core.CoreWindow") {
        return false;
    }
    let mut next = unsafe { GetTopWindow(None) }.ok();
    let stack = std::iter::from_fn(|| {
        let h = next?;
        next = unsafe { GetWindow(h, GW_HWNDNEXT) }.ok();
        Some(h)
    });
    dock::buried(stack.take(2000).filter_map(|h| self.layer(h)))
}
```

### [DAP-54] Rang d’une fenêtre

Classe une fenêtre : bureau, plein écran, toujours au-dessus ou ordinaire. Les surcouches transparentes ne comptent pas.

`crates/shade-win/src/dock/app.rs` ligne 701

```rust
fn layer(&self, h: HWND) -> Option<Layer> {
    if !unsafe { IsWindowVisible(h) }.as_bool() || unsafe { IsIconic(h) }.as_bool() {
        return None;
    }
    let class = taskbar::class(h);
    if matches!(class.as_str(), "Progman" | "WorkerW" | "ShadePlan") {
        return Some(Layer::Desktop);
    }
    if class == "Windows.UI.Core.CoreWindow" || !tasks::shown(h) || screen::ghost(h) {
        return None;
    }
    let mut r = RECT::default();
…
```

### [DAP-55] Cacher et montrer la barre

Elle reste visible sous la souris, avec un menu ou un panneau ouvert, et se cache une demi-seconde après.

`crates/shade-win/src/dock/app.rs` ligne 642

```rust
fn conceal(&mut self, mine: bool) {
    let p = cursor();
    let side = self.cfg.cote;
    let m = self.monitor.sides();
    let edge = || dock::at_edge(side, m, self.bar.at, (p.x, p.y), (3.0 * self.k) as i32);
    let [x, y, w, h] = self.bar.at;
    let e = (10.0 * self.k) as i32;
    let near = p.x >= x - e && p.y >= y - e && p.x < x + w + e && p.y < y + h + e;
    let pressed = [VK_LBUTTON, VK_RBUTTON].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) } < 0);
    let busy =
        mine || self.open || self.rest_open || self.center.page.is_some() || self.previews.item.is_some() || self.drag.is_some() || menu::roof().is_some();
    let want = !self.cfg.cacher || busy || edge() && !(self.hidden && pressed) || !self.hidden && near;
…
```

### [DAP-56] Animer le glissement

Avance la barre vers son bord, ou la ramène.

`crates/shade-win/src/dock/app.rs` ligne 669

```rust
fn slide(&mut self) -> bool {
    let to = if self.hidden { 1.0 } else { 0.0 };
    if self.tuck == to {
        return false;
    }
    let d = to - self.tuck;
    self.tuck = if d.abs() < 0.02 { to } else { self.tuck + d * 0.22 };
    if self.tuck == 1.0 {
        self.bar.show(false);
        self.paint_tip();
    } else if !self.hidden && !self.bar.visible() {
        let f = unsafe { GetForegroundWindow() };
…
```


## BAR

Barre de Windows

### [BAR-01] Barres présentes

Barres de tous les écrans, cherchées par leur nom : quand un menu de Windows est ouvert, elles n’apparaissent plus dans la liste ordinaire des fenêtres.

`crates/shade-win/src/dock/taskbar.rs` ligne 24

```rust
pub fn bars() -> Vec<(HWND, RECT)> {
    let mut v = Vec::new();
    for c in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut last = None;
        while let Ok(h) = unsafe { FindWindowExW(None, last, c, None) } {
            last = Some(h);
            let (mut pid, mut r) = (0, RECT::default());
            unsafe {
                GetWindowThreadProcessId(h, Some(&mut pid));
                let _ = GetWindowRect(h, &mut r);
            }
            if pid != 0 && pid != std::process::id() {
…
```

### [BAR-02] Masquer ou montrer

Masque la fenêtre de la barre, sans modifier de réglage de Windows.

`crates/shade-win/src/dock/taskbar.rs` ligne 47

```rust
pub fn show(on: bool) {
    for (h, _) in bars() {
        unsafe {
            if IsWindowVisible(h).as_bool() != on {
                let f = if on { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW };
                let _ = SetWindowPos(h, None, 0, 0, 0, 0, f | SWP_ASYNCWINDOWPOS | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
    }
}
```

### [BAR-03] Place disponible

Place laissée par la barre de Windows.

`crates/shade-win/src/dock/taskbar.rs` ligne 59

```rust
pub fn room(m: &Monitor, bars: &[(HWND, RECT)]) -> RECT {
    let mut a = m.rect;
    let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() };
    if unsafe { SHAppBarMessage(ABM_GETSTATE, &mut d) } as u32 & ABS_AUTOHIDE != 0 {
        return a;
    }
    for (_, r) in bars.iter().filter(|(_, r)| m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2)) {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w >= h && r.top > m.rect.top {
            a.bottom = a.bottom.min(r.top);
        } else if w >= h {
            a.top = a.top.max(r.bottom);
…
```

### [BAR-04] Place réservée

Change la zone de travail, pour cette session seulement.

`crates/shade-win/src/dock/taskbar.rs` ligne 81

```rust
pub fn reserve(m: &Monitor, want: RECT, tell: bool) {
    if m.work == want {
        return;
    }
    let mut r = want;
    let f = if tell { SPIF_SENDCHANGE } else { SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0) };
    let _ = unsafe { SystemParametersInfoW(SPI_SETWORKAREA, 0, Some((&raw mut r).cast()), f) };
}
```

### [BAR-05] Remise en état

Montre la barre de Windows et rend la place.

`crates/shade-win/src/dock/taskbar.rs` ligne 106

```rust
pub fn give_back() {
    if session::alone() {
        return;
    }
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    for _ in 0..40 {
        show(true);
        std::thread::sleep(Duration::from_millis(150));
        let b = bars();
        let left: Vec<_> = monitors().into_iter().map(|m| (room(&m, &b), m)).filter(|(r, m)| m.work != *r).collect();
        if !b.is_empty() && left.is_empty() && b.iter().all(|(h, _)| unsafe { IsWindowVisible(*h) }.as_bool()) {
            return;
…
```

### [BAR-06] Départ du gardien

Lance le gardien hors du groupe de la barre, pour qu’il lui survive.

`crates/shade-win/src/host.rs` ligne 431

```rust
pub fn start_guard() -> bool {
    if session::alone() {
        return true;
    }
    use std::sync::atomic::AtomicBool;
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.load(Ordering::Relaxed) {
        return true;
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let id = std::process::id().to_string();
    let ok = [CREATE_NO_WINDOW | CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW].iter().any(|f| spawn(&exe, &[GUARD, &id], f.0));
…
```

### [BAR-07] Gardien

Attend la fin de la barre, même en cas de plantage, puis remet Windows en état.

`crates/shade-win/src/host.rs` ligne 452

```rust
pub fn guard(pid: Option<u32>) {
    let Some(pid) = pid else { return };
    let born = Instant::now();
    let mut code = 0;
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            WaitForSingleObject(p, INFINITE);
            let _ = GetExitCodeProcess(p, &mut code);
            let _ = CloseHandle(p);
        }
    }
    dock::taskbar::give_back();
…
```

### [BAR-08] Fenêtres agrandies

Ajuste les fenêtres agrandies à la place disponible. Le changement de zone de travail n’est pas annoncé aux applications, car l’Explorateur l’annulerait aussitôt.

`crates/shade-win/src/dock/taskbar.rs` ligne 91

```rust
pub fn refit(windows: &[isize], m: &Monitor, want: RECT) {
    for h in windows.iter().map(|h| HWND(*h as *mut _)) {
        let mut r = RECT::default();
        unsafe {
            if !IsZoomed(h).as_bool() || GetWindowRect(h, &mut r).is_err() || !m.contains((r.left + r.right) / 2, (r.top + r.bottom) / 2) {
                continue;
            }
            if let Some([x, y, right, bottom]) = fit([want.left, want.top, want.right, want.bottom], [r.left, r.top, r.right, r.bottom]) {
                let _ = SetWindowPos(h, None, x, y, right - x, bottom - y, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
            }
        }
    }
…
```


## TSK

Fenêtres ouvertes

### [TSK-01] Fenêtre à montrer

Écarte les fenêtres cachées, secondaires ou techniques.

`crates/shade-win/src/dock/tasks.rs` ligne 20

```rust
pub fn shown(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() {
            return false;
        }
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        let app = ex & WS_EX_APPWINDOW.0 != 0;
        if !app && (ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 || GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid())) {
            return false;
        }
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4).is_err() || cloaked == 0
…
```

### [TSK-02] Identité

Programme et identifiant de l’application.

`crates/shade-win/src/dock/tasks.rs` ligne 59

```rust
fn identity(h: HWND) -> (String, String) {
    unsafe {
        let exe = program(h);
        let id = SHGetPropertyStoreForWindow::<IPropertyStore>(h).and_then(|s| s.GetValue(&APP_ID)).map(|v| v.to_string()).unwrap_or_default();
        (exe, id)
    }
}
```

### [TSK-03] Liste

Fenêtres ouvertes, de la plus récente à la plus ancienne.

`crates/shade-win/src/dock/tasks.rs` ligne 68

```rust
#[derive(Default)]
pub struct Tasks {
    known: HashMap<isize, (String, String)>,
}
```

### [TSK-04] Programme

Programme d’une fenêtre.

`crates/shade-win/src/dock/tasks.rs` ligne 42

```rust
pub fn program(h: HWND) -> String {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let mut exe = String::new();
        if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let (mut b, mut n) = ([0u16; 1024], 1024);
            if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok() {
                exe = String::from_utf16_lossy(&b[..n as usize]);
            }
            let _ = CloseHandle(p);
        }
…
```


## ETA

État du PC

### [ETA-01] État

Volume, réseau et batterie.

`crates/shade-win/src/dock/status.rs` ligne 13

```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Net {
    #[default]
    Off,
    Wired,
    Wifi,
}
```

### [ETA-02] Lecture

Lit l’état sans rien envoyer sur le réseau.

`crates/shade-win/src/dock/status.rs` ligne 29

```rust
fn read() -> Status {
    let mut p = SYSTEM_POWER_STATUS::default();
    let battery = unsafe { GetSystemPowerStatus(&mut p) }
        .ok()
        .and_then(|_| (p.BatteryFlag & 128 == 0 && p.BatteryLifePercent <= 100).then_some((p.BatteryLifePercent, p.ACLineStatus == 1)));
    let mut i = 0;
    let mut row = MIB_IF_ROW2::default();
    let net = unsafe {
        if GetBestInterface(0x0101_0101, &mut i) != 0 {
            Net::Off
        } else {
            row.InterfaceIndex = i;
…
```

### [ETA-03] Fil d’état

Vérifie chaque seconde et prévient seulement d’un changement.

`crates/shade-win/src/dock/status.rs` ligne 49

```rust
pub fn start(h: HWND) -> Receiver<Status> {
    let (tx, rx) = channel();
    let h = h.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let mut last = None;
        while unsafe { IsWindow(Some(HWND(h as *mut _))) }.as_bool() {
            let s = read();
            if last != Some(s) {
                last = Some(s);
                if tx.send(s).is_err() {
                    return;
…
```


## APL

Applications et icônes

### [APL-01] Applications installées

Même liste que le menu Démarrer, Store compris.

`crates/shade-win/src/dock/apps.rs` ligne 31

```rust
pub fn all() -> Result<Vec<App>> {
    unsafe {
        let f: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(FOLDER), None)?;
        let e: IEnumShellItems = f.BindToHandler(None, &BHID_EnumItems)?;
        let mut v = Vec::new();
        loop {
            let mut one = [None];
            let mut n = 0;
            if e.Next(&mut one, Some(&mut n)).is_err() || n == 0 {
                break;
            }
            let Some(i) = one[0].take() else { break };
…
```

### [APL-02] Épingler depuis le menu

Prépare le raccourci d’une application.

`crates/shade-win/src/dock/apps.rs` ligne 54

```rust
pub fn pin_of(a: &App) -> Pin {
    let cible = path_of(&a.id);
    let programme = unsafe {
        SHCreateItemFromParsingName::<_, _, IShellItem2>(&HSTRING::from(&cible), None).and_then(|i| i.GetString(&TARGET)).map(text).unwrap_or_default()
    };
    Pin { nom: a.name.clone(), cible, programme, appid: a.id.clone() }
}
```

### [APL-03] Épingles de Windows

Reprend les raccourcis de la barre de Windows, sans les modifier.

`crates/shade-win/src/dock/apps.rs` ligne 95

```rust
pub fn windows_pins() -> Vec<Pin> {
    let mut v = vec![own_pin()];
    let Some(dir) = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar")) else {
        return v;
    };
    let mut links: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    links.retain(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")));
    links.sort();
    for l in links {
        let Some(t) = target(&l).filter(|t| t.exists()) else { continue };
        let nom = l.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        v.push(Pin { programme: t.to_string_lossy().into_owned(), ..Pin::new(&nom, &l.to_string_lossy()) });
…
```

### [APL-04] Icône reçue

Icône et nom du programme.

`crates/shade-win/src/dock/apps.rs` ligne 112

```rust
pub struct Picture {
    pub key: String,
    pub size: u32,
    pub icon: Option<Pixmap>,
    pub name: Option<String>,
}
```

### [APL-05] Fil des icônes

Charge les icônes sur un fil séparé.

`crates/shade-win/src/dock/apps.rs` ligne 122

```rust
pub fn painter(h: HWND) -> (Sender<Order>, Receiver<Picture>) {
    let (tx, jobs) = channel::<Order>();
    let (out, rx) = channel();
    let h = h.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        while let Ok((key, path, size)) = jobs.recv() {
            let name = Path::new(&path).extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")).then(|| described(&path)).flatten();
            if out.send(Picture { icon: icon(&path, size).ok(), key, size, name }).is_err() {
                return;
            }
            let _ = unsafe { PostMessageW(Some(HWND(h as *mut _)), WAKE, WPARAM(0), LPARAM(0)) };
…
```

### [APL-06] Nom du programme

Description lue dans le programme.

`crates/shade-win/src/dock/apps.rs` ligne 140

```rust
fn described(path: &str) -> Option<String> {
    let i: IShellItem2 = unsafe { SHCreateItemFromParsingName(&HSTRING::from(path), None) }.ok()?;
    unsafe { i.GetString(&DESCRIPTION) }.map(text).ok().filter(|s| !s.trim().is_empty())
}
```

### [APL-07] Icône

Icône à la taille exacte.

`crates/shade-win/src/image.rs` ligne 78

```rust
pub fn icon(path: &str, size: u32) -> Result<Pixmap> {
    fit(shell(path, size, SIIGBF_ICONONLY)?, size, size, false).ok_or_else(Error::from_thread)
}
```

### [APL-08] Pixels

Convertit une image Windows.

`crates/shade-win/src/image.rs` ligne 83

```rust
pub fn pixels(b: HBITMAP) -> Option<Pixmap> {
    unsafe {
        let mut m = BITMAP::default();
        GetObjectW(b.into(), size_of::<BITMAP>() as i32, Some((&raw mut m).cast()));
        let (w, h) = (m.bmWidth, m.bmHeight.abs());
        let mut p = Pixmap::new(w as u32, h as u32)?;
        let mut i = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
…
```

### [APL-09] Lancement sans l’Explorateur

Lance le programme lui-même, ou l’application du Store par son service d’activation.

`crates/shade-win/src/dock/apps.rs` ligne 71

```rust
pub fn start(id: &str) {
    let id = id.to_string();
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if id.contains('!') {
            let r = CoCreateInstance::<_, IApplicationActivationManager>(&ApplicationActivationManager, None, CLSCTX_ALL)
                .and_then(|m| m.ActivateApplication(&HSTRING::from(&id), None, AO_NONE));
            if let Err(e) = r {
                sys::alert(&format!("Cette application n’a pas pu démarrer sans l’Explorateur de Windows.\n\n{}", e.message()));
            }
            return;
        }
…
```


## PAN

Fenêtres de verre

### [PAN-01] Fenêtre

Fenêtre de verre arrondie.

`crates/shade-win/src/panel.rs` ligne 18

```rust
pub struct Panel {
    pub hwnd: HWND,
    pub frame: Frame,
    pub at: [i32; 4],
    pub off: (i32, i32),
    pub bounds: Option<[i32; 4]>,
    base: Vec<u32>,
    mask: Vec<u8>,
    key: Option<([i32; 4], u32, u32)>,
    surface: Surface,
}
```

### [PAN-02] Apparence

Fond, écran et réglages du verre.

`crates/shade-win/src/panel.rs` ligne 31

```rust
pub struct Skin<'a> {
    pub back: Option<&'a Backdrop>,
    pub monitor: &'a Monitor,
    pub glass: &'a Glass,
    pub k: f32,
    pub turn: u32,
}
```

### [PAN-03] Fond

Recalcule le verre seulement si la place ou l’apparence change.

`crates/shade-win/src/panel.rs` ligne 60

```rust
pub fn begin(&mut self, at: [i32; 4], radius: f32, s: &Skin) {
    self.at = at;
    let key = Some((at, s.turn, radius.to_bits()));
    if self.key == key {
        self.frame.px.copy_from_slice(&self.base);
        return;
    }
    self.key = key;
    let [x, y, w, h] = at;
    self.frame = Frame::new(w, h);
    let g = s.glass;
    let tint = Color::hex(&g.teinte).unwrap_or(Color::INK);
…
```

### [PAN-04] Affichage

Envoie l’image à l’écran.

`crates/shade-win/src/panel.rs` ligne 92

```rust
pub fn present(&mut self) {
    if let Some((to, from)) = cut(self.at, self.off, self.bounds) {
        let _ = self.surface.show_part(self.hwnd, &self.frame, &self.mask, to, from);
    }
}
```


## LAN

Menu SHADE

### [LAN-01] Zone active

Ce qui se trouve sous la souris.

`crates/shade-win/src/dock/launcher.rs` ligne 22

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spot {
    App(usize),
    Run,
    Sum,
    Power,
    Settings,
    Fav(usize),
}
```

### [LAN-02] État

Applications, recherche et choix.

`crates/shade-win/src/dock/launcher.rs` ligne 33

```rust
#[derive(Default)]
pub struct Launcher {
    pub apps: Vec<App>,
    pub query: Edit,
    pub found: Vec<usize>,
    pub at: usize,
    pub top: usize,
    pub hits: Vec<(Box2, Spot)>,
    pub over: Option<Spot>,
    pub rows: usize,
    pub sum: Option<String>,
    pub grab: Option<Grab>,
…
```

### [LAN-03] Recherche

Met à jour les résultats.

`crates/shade-win/src/dock/launcher.rs` ligne 84

```rust
pub fn search(&mut self) {
    let l = &mut self.launcher;
    l.found = rank(&l.apps, &l.query.text(), &self.cfg.utilises);
    l.sum = calc::quick(&l.query.text()).filter(|_| l.found.is_empty());
    (l.at, l.top) = (0, 0);
    self.paint_launcher();
}
```

### [LAN-04] Dessin

Dessine le menu.

`crates/shade-win/src/dock/launcher.rs` ligne 93

```rust
pub fn paint_launcher(&mut self) {
    let k = self.k;
    let m = self.monitor.clone();
    let favs = if self.launcher.query.is_empty() { self.cfg.favoris.as_slice() } else { &[] };
    let lines = favs.len().div_ceil(ACROSS);
    let taken = if self.cfg.cote.flat() { self.bar.at[3] as f32 / k + 26.0 } else { 16.0 };
    let room = ((m.rect.bottom - m.rect.top) as f32 / k - taken - TOP - FOOT) / ROW;
    let rows = self.cfg.menu.rows(self.cfg.favoris.len().div_ceil(ACROSS), room.max(1.0) as usize);
    let (w, h) = ((W * k) as i32, ((TOP + rows as f32 * ROW + FOOT) * k) as i32);
    let (x, y) = self.beside((w, h), Along::Start, (10.0 * k) as i32);
    let r = self.radius();
    let (ink, accent) = (self.ink(), self.accent());
…
```

### [LAN-05] Clavier

Touches du menu.

`crates/shade-win/src/dock/launcher.rs` ligne 253

```rust
pub fn launcher_key(&mut self, k: VIRTUAL_KEY) -> Then {
    let (ctrl, shift) = (down(0x11), down(0x10));
    let l = &mut self.launcher;
    if let Some(g) = l.grab.as_mut().filter(|g| g.moved && !g.off && k == VK_ESCAPE) {
        g.off = true;
        self.paint_launcher();
        return Then::Nothing;
    }
    let last = l.found.len().saturating_sub(1);
    let mut moved = true;
    match k {
        VK_ESCAPE if l.query.is_empty() => return Then::CloseStart,
…
```

### [LAN-06] Validation

Lance le choix.

`crates/shade-win/src/dock/launcher.rs` ligne 298

```rust
pub fn launcher_open(&mut self) -> Then {
    if self.launcher.sum.is_some() {
        return Then::Sum(self.launcher.query.text());
    }
    if let Some(c) = self.launcher.command() {
        return Then::Command(c);
    }
    let Some(a) = self.launcher.found.get(self.launcher.at).map(|i| self.launcher.apps[*i].clone()) else { return Then::Nothing };
    self.cfg.used(&a.id);
    self.save();
    Then::Launch(path_of(&a.id))
}
```

### [LAN-07] Ouvrir un favori

Lance l’application et compte son usage.

`crates/shade-win/src/dock/launcher.rs` ligne 312

```rust
pub fn favourite_open(&mut self, i: usize) -> Then {
    let Some(id) = self.cfg.favoris.get(i).map(|p| p.cible.clone()) else { return Then::Nothing };
    self.cfg.used(&id);
    self.save();
    Then::Launch(path_of(&id))
}
```

### [LAN-08] Favori tenu à la souris

Favori en cours de déplacement et case visée.

`crates/shade-win/src/dock/launcher.rs` ligne 48

```rust
#[derive(Debug, Clone, Copy)]
pub struct Grab {
    pub item: usize,
    pub from: (f32, f32),
    pub at: (f32, f32),
    pub to: usize,
    pub moved: bool,
    pub off: bool,
}
```

### [LAN-09] Dessin d’un favori

Icône et nom.

`crates/shade-win/src/dock/launcher.rs` ligne 70

```rust
fn favourite(f: &mut Frame, b: &mut Brush, pics: &mut Icons, p: &Pin, c: Box2, k: f32, ink: Color) {
    let s = 34.0 * k;
    let (x, y) = (c.x + (c.w - s) / 2.0, c.y + 11.0 * k);
    let pic = if p.cible == SUMS { None } else { pics.get(&p.cible, s as u32, || path_of(&p.cible)) };
    match pic {
        Some(p) => f.image(p, x, y),
        None => f.icon(b, if p.cible == SUMS { icons::CALC } else { icons::APP }, x + 3.0 * k, y + 3.0 * k, 28.0 * k, ink.alpha(0.6), false),
    }
    let t = b.elide(&p.nom, 11.5 * k, false, c.w - 8.0 * k);
    f.text(b, c.x + c.w / 2.0, c.y + 65.0 * k, 11.5 * k, &t, Align::Center, false, ink.alpha(0.85));
}
```

### [LAN-10] Glisser un favori

Les autres favoris s’écartent ; Échap annule.

`crates/shade-win/src/dock/launcher.rs` ligne 215

```rust
pub fn grab(&mut self, x: f32, y: f32) -> Option<HWND> {
    let Some(Spot::Fav(i)) = self.launcher.hit(x, y) else { return None };
    self.launcher.grab = Some(Grab { item: i, from: (x, y), at: (x, y), to: i, moved: false, off: false });
    Some(self.start.hwnd)
}
```


## CLC

Calcul (shade-core)

### [CLC-01] Erreurs de calcul

Messages affichés quand un calcul est incomplet ou impossible.

`crates/shade-core/src/calc.rs` ligne 3

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CalcError {
    #[error("Calcul incomplet")]
    Unfinished,
    #[error("Division par zéro")]
    Zero,
    #[error("Racine d’un nombre négatif")]
    Root,
    #[error("Résultat hors limites")]
    Range,
}
```

### [CLC-02] Touches acceptées

Traduit les touches du clavier en signes de calcul ; les autres sont ignorées.

`crates/shade-core/src/calc.rs` ligne 20

```rust
pub fn key(c: char) -> Option<char> {
    Some(match c {
        '0'..='9' | ',' | '(' | ')' | '%' | '^' | '√' | 'π' | '²' | '+' | '×' | '÷' | '−' => c,
        '.' => ',',
        '*' | 'x' | 'X' => '×',
        '/' | ':' => '÷',
        '-' | '–' => '−',
        'p' | 'P' => 'π',
        'r' | 'R' => '√',
        'e' | 'E' => 'e',
        _ => return None,
    })
…
```

### [CLC-03] Lecture d’un calcul

Position dans le texte et profondeur, limitée pour refuser les calculs démesurés.

`crates/shade-core/src/calc.rs` ligne 39

```rust
struct Parser {
    t: Vec<char>,
    at: usize,
    deep: usize,
}
```

### [CLC-04] Additions et soustractions

« 200 + 10 % » ajoute dix pour cent de 200.

`crates/shade-core/src/calc.rs` ligne 57

```rust
fn sum(&mut self) -> Result<f64, CalcError> {
    self.deep += 1;
    if self.deep > DEEP {
        return Err(CalcError::Range);
    }
    let mut v = self.product()?.0;
    loop {
        let sign = if self.take('+') {
            1.0
        } else if self.take('−') {
            -1.0
        } else {
…
```

### [CLC-05] Produits et divisions

Le signe × peut être omis devant une parenthèse, une racine ou π.

`crates/shade-core/src/calc.rs` ligne 79

```rust
fn product(&mut self) -> Result<(f64, bool), CalcError> {
    let (mut v, mut percent) = self.signed()?;
    loop {
        if self.take('÷') {
            let d = self.signed()?.0;
            if d == 0.0 {
                return Err(CalcError::Zero);
            }
            v /= d;
        } else if self.take('×') || self.peek().is_some_and(|c| matches!(c, '(' | '√' | 'π' | '0'..='9' | ',')) {
            v *= self.signed()?.0;
        } else {
…
```

### [CLC-06] Signe et puissance

« −2^2 » vaut −4 ; les puissances se lisent de droite à gauche.

`crates/shade-core/src/calc.rs` ligne 98

```rust
fn signed(&mut self) -> Result<(f64, bool), CalcError> {
    let mut less = false;
    while let Some(c) = self.peek().filter(|c| matches!(c, '−' | '+')) {
        less ^= c == '−';
        self.at += 1;
    }
    let (v, percent) = self.power()?;
    Ok((if less { -v } else { v }, percent))
}
```

### [CLC-07] Nombre, racine ou parenthèse

La dernière parenthèse peut rester ouverte.

`crates/shade-core/src/calc.rs` ligne 141

```rust
fn atom(&mut self) -> Result<f64, CalcError> {
    if self.take('π') {
        return Ok(std::f64::consts::PI);
    }
    if self.take('√') {
        self.deep += 1;
        if self.deep > DEEP {
            return Err(CalcError::Range);
        }
        let v = self.atom()?;
        self.deep -= 1;
        return if v < 0.0 { Err(CalcError::Root) } else { Ok(v.sqrt()) };
…
```

### [CLC-08] Résoudre

Calcule un texte entier, ou dit pourquoi c’est impossible.

`crates/shade-core/src/calc.rs` ligne 177

```rust
pub fn solve(t: &str) -> Result<f64, CalcError> {
    let mut p = Parser { t: clean(t).chars().collect(), at: 0, deep: 0 };
    let v = p.sum()?;
    if p.peek().is_some() {
        return Err(CalcError::Unfinished);
    }
    if v.is_finite() { Ok(v) } else { Err(CalcError::Range) }
}
```

### [CLC-09] Résultat en texte

Douze chiffres significatifs, virgule française, puissance de dix pour les très grands et très petits nombres.

`crates/shade-core/src/calc.rs` ligne 187

```rust
pub fn plain(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let size: i32 = format!("{v:e}").split_once('e').and_then(|e| e.1.parse().ok()).unwrap_or(0);
    let trim = |t: String| if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    let t = if (-9..15).contains(&size) {
        trim(format!("{v:.*}", (11 - size).clamp(0, 15) as usize))
    } else {
        let t = format!("{v:.9e}");
        let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
        format!("{}e{e}", trim(m.to_string()))
…
```

### [CLC-10] Nombre lisible

Sépare les milliers par une espace.

`crates/shade-core/src/calc.rs` ligne 204

```rust
pub fn pretty(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let mut out = String::new();
    let (mut i, mut decimals) = (0, false);
    while i < c.len() {
        if !c[i].is_ascii_digit() || decimals {
            decimals = c[i] == ',' || decimals && c[i].is_ascii_digit();
            out.push(c[i]);
            i += 1;
            continue;
        }
        let n = c[i..].iter().take_while(|c| c.is_ascii_digit()).count();
…
```

### [CLC-11] Calcul à la volée

Résultat d’un texte qui ressemble vraiment à un calcul, sinon rien.

`crates/shade-core/src/calc.rs` ligne 228

```rust
pub fn quick(t: &str) -> Option<String> {
    let t = t.trim();
    if t.chars().any(|c| !c.is_whitespace() && (key(c).is_none() || c.is_alphabetic() && !matches!(c, 'x' | 'X' | 'π'))) {
        return None;
    }
    let c = clean(t);
    let asks = c.chars().skip(1).any(|c| matches!(c, '+' | '−' | '×' | '÷' | '^' | '%' | '²')) || c.contains('√');
    (asks && c.contains(|c: char| c.is_ascii_digit() || c == 'π')).then(|| solve(&c).ok()).flatten().map(|v| pretty(&plain(v)))
}
```

### [CLC-12] État de la calculatrice

Saisie, dernier calcul, erreur et historique de cinquante lignes.

`crates/shade-core/src/calc.rs` ligne 248

```rust
#[derive(Debug, Clone, Default)]
pub struct Calc {
    pub edit: Edit,
    pub done: Option<String>,
    pub error: Option<CalcError>,
    pub past: Vec<(String, String)>,
}
```

### [CLC-13] Touche de la calculatrice

Après un résultat, un chiffre commence un nouveau calcul et un signe continue le précédent.

`crates/shade-core/src/calc.rs` ligne 263

```rust
pub fn press(&mut self, p: Press) {
    self.error = None;
    match p {
        Press::Put(c) => {
            let Some(c) = key(c).filter(|_| self.edit.len() < LONG) else { return };
            if self.done.take().is_some() && !matches!(c, '+' | '−' | '×' | '÷' | '^' | '%' | '²') {
                self.edit = Edit::default();
            }
            self.edit.insert(&c.to_string());
        }
        Press::Clear => self.set(""),
        Press::Back if self.done.is_some() => self.set(""),
…
```

### [CLC-14] Changer de signe

Ajoute ou retire le signe moins du dernier nombre.

`crates/shade-core/src/calc.rs` ligne 282

```rust
fn sign(&mut self) {
    self.done = None;
    let t: Vec<char> = self.edit.text().chars().collect();
    let n = t.iter().rev().take_while(|c| c.is_ascii_digit() || **c == ',').count();
    let at = t.len() - n;
    let alone = |i: usize| i == 0 || matches!(t[i - 1], '+' | '−' | '×' | '÷' | '^' | '(');
    let mut t = t.clone();
    if at > 0 && t[at - 1] == '−' && alone(at - 1) {
        t.remove(at - 1);
    } else {
        t.insert(at, '−');
    }
…
```

### [CLC-15] Égal

Garde le calcul dans l’historique et affiche son résultat.

`crates/shade-core/src/calc.rs` ligne 299

```rust
fn equals(&mut self) {
    if self.done.is_some() || self.edit.is_empty() {
        return;
    }
    let t = self.edit.text();
    match solve(&t) {
        Ok(v) => {
            let r = plain(v);
            self.past.insert(0, (t.clone(), r.clone()));
            self.past.truncate(50);
            self.set(&r);
            self.done = Some(t);
…
```


## LUN

Lune et soleil (shade-core)

### [LUN-01] Lieu d’observation

Ville, latitude et longitude.

`crates/shade-core/src/moon.rs` ligne 11

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spot {
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
}
```

### [LUN-02] Ville du fuseau

Table Unicode des fuseaux de Windows : la ville du pays réglé, sinon la première du fuseau.

`crates/shade-core/src/moon.rs` ligne 19

```rust
fn rows() -> impl Iterator<Item = (&'static str, [&'static str; 5])> {
    let mut zone = "";
    ZONES.lines().filter_map(move |l| {
        if let Some(z) = l.strip_prefix('=') {
            zone = z;
            return None;
        }
        let mut p = l.split('|');
        Some((zone, [p.next()?, p.next()?, p.next()?, p.next()?, p.next()?]))
    })
}
```

### [LUN-03] Même fuseau

La ville de la météo ne sert que si elle partage le fuseau du PC. Un fuseau inconnu est accepté.

`crates/shade-core/src/moon.rs` ligne 38

```rust
pub fn shares(iana: &str, zone: &str) -> bool {
    rows().find(|(_, r)| r[1] == iana).is_none_or(|(z, _)| z == zone)
}
```

### [LUN-04] Termes du calcul lunaire

Principaux termes des séries de Jean Meeus : longitude, distance et latitude.

`crates/shade-core/src/moon.rs` ligne 43

```rust
const LONG: [[f64; 6]; 27] = [
    [0., 0., 1., 0., 6288774., -20905355.],
    [2., 0., -1., 0., 1274027., -3699111.],
    [2., 0., 0., 0., 658314., -2955968.],
    [0., 0., 2., 0., 213618., -569925.],
    [0., 1., 0., 0., -185116., 48888.],
    [0., 0., 0., 2., -114332., -3149.],
    [2., 0., -2., 0., 58793., 246158.],
    [2., -1., -1., 0., 57066., -152138.],
    [2., 0., 1., 0., 53322., -170733.],
    [2., -1., 0., 0., 45758., -204586.],
    [0., 1., -1., 0., -40923., -129620.],
…
```

### [LUN-05] Position du soleil

Ascension droite, déclinaison et distance.

`crates/shade-core/src/moon.rs` ligne 107

```rust
fn sun(t: i64) -> Body {
    let c = century(t);
    let m = (357.529_11 + 35_999.050_29 * c).to_radians();
    let eq = (1.914_602 - 0.004_817 * c) * m.sin() + (0.019_993 - 0.000_101 * c) * (2.0 * m).sin() + 0.000_289 * (3.0 * m).sin();
    equator(280.466_46 + 36_000.769_83 * c + eq - 0.005_69, 0.0, 149_597_870.0 * (1.000_140 - 0.016_708 * m.cos()), c)
}
```

### [LUN-06] Position de la lune

Même résultat pour la lune, à quelques centièmes de degré.

`crates/shade-core/src/moon.rs` ligne 115

```rust
fn moon(t: i64) -> Body {
    let c = century(t);
    let l = 218.316_447_7 + 481_267.881_234_21 * c - 0.001_578_6 * c * c;
    let args = [
        297.850_192_1 + 445_267.111_403_4 * c - 0.001_881_9 * c * c,
        357.529_109_2 + 35_999.050_290_9 * c,
        134.963_396_4 + 477_198.867_505_5 * c + 0.008_741_4 * c * c,
        93.272_095_0 + 483_202.017_523_3 * c - 0.003_653_9 * c * c,
    ];
    let angle = |k: &[f64]| k.iter().zip(args).map(|(k, a)| k * a).sum::<f64>().to_radians();
    let (mut lon, mut far) = (0.0, 385_000.56);
    for k in &LONG {
…
```

### [LUN-07] Hauteur sur l’horizon

Corrigée de la réfraction, du rayon du disque et, pour la lune, de la parallaxe.

`crates/shade-core/src/moon.rs` ligne 141

```rust
fn height(t: i64, lunar: bool, s: &Spot) -> f64 {
    let b = if lunar { moon(t) } else { sun(t) };
    let (phi, h) = (s.latitude.to_radians(), hour_angle(t, b, s));
    let up = (phi.sin() * b.dec.sin() + phi.cos() * b.dec.cos() * h.cos()).asin().to_degrees();
    up - if lunar { 0.7275 * (6_378.14 / b.far).asin().to_degrees() - 0.5667 } else { -0.8333 }
}
```

### [LUN-08] Lever et coucher

Cherche les passages de l’horizon toutes les dix minutes, puis les précise à la seconde.

`crates/shade-core/src/moon.rs` ligne 149

```rust
fn crossings(from: i64, to: i64, lunar: bool, s: &Spot) -> (Option<i64>, Option<i64>) {
    let (mut rise, mut set) = (None, None);
    let (mut t, mut low) = (from, height(from, lunar, s));
    while t < to {
        let next = (t + STEP).min(to);
        let high = height(next, lunar, s);
        if (low < 0.0) != (high < 0.0) {
            let (mut a, mut b) = (t, next);
            while b - a > 1 {
                let m = (a + b) / 2;
                if (height(m, lunar, s) < 0.0) == (low < 0.0) { a = m } else { b = m }
            }
…
```

### [LUN-09] Nom de la phase

Nouvelle lune, quartiers et pleine lune le jour exact, sinon croissant ou gibbeuse.

`crates/shade-core/src/moon.rs` ligne 174

```rust
fn name(from: i64, to: i64, now: i64) -> &'static str {
    let (a, b) = (elongation(from), elongation(to));
    let passes = |q: f64| (q - a).rem_euclid(360.0) < (b - a).rem_euclid(360.0);
    for (q, n) in [(0.0, "Nouvelle lune"), (90.0, "Premier quartier"), (180.0, "Pleine lune"), (270.0, "Dernier quartier")] {
        if passes(q) {
            return n;
        }
    }
    ["Premier croissant", "Gibbeuse croissante", "Gibbeuse décroissante", "Dernier croissant"][(elongation(now) / 90.0) as usize % 4]
}
```

### [LUN-10] Visage de la lune

Part éclairée et inclinaison, vues depuis le lieu d’observation.

`crates/shade-core/src/moon.rs` ligne 186

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Face {
    pub lit: f32,
    pub glow: f32,
    pub north: f32,
}
```

### [LUN-11] État du ciel

Tout ce que le module affiche.

`crates/shade-core/src/moon.rs` ligne 207

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Heaven {
    pub city: String,
    pub name: &'static str,
    pub face: Face,
    pub sun: [Option<u32>; 2],
    pub moon: [Option<u32>; 2],
    pub day: Option<f32>,
    pub sun_up: bool,
    pub moon_up: bool,
}
```

### [LUN-12] Calculer la journée

De minuit à minuit, à l’heure du PC, changement d’heure compris.

`crates/shade-core/src/moon.rs` ligne 220

```rust
pub fn heaven(now: i64, s: &Spot, offset: impl Fn(i64) -> i64) -> Heaven {
    let midnight = |t: i64| {
        let local = t + offset(t);
        let guess = t - local.rem_euclid(DAY);
        guess + offset(t) - offset(guess)
    };
    let from = midnight(now);
    let to = midnight(from + DAY + DAY / 8);
    let (o, m) = (crossings(from, to, false, s), crossings(from, to, true, s));
    let clock = |t: Option<i64>| t.map(|t| ((t + offset(t) + 30).rem_euclid(DAY) / 60) as u32);
    Heaven {
        city: s.city.clone(),
…
```

### [LUN-13] Portrait de la lune

Image de la lune avec ses mers, éclairée et tournée comme dans le ciel.

`crates/shade-core/src/moon.rs` ligne 261

```rust
pub fn portrait(size: u32, f: Face, fg: Color) -> Option<Pixmap> {
    let mut out = Pixmap::new(size, size)?;
    let r = size as f32 / 2.0;
    let turn = (2.0 * f.lit - 1.0).clamp(-1.0, 1.0);
    let side = (1.0 - turn * turn).sqrt();
    let light = (-f.glow.sin() * side, -f.glow.cos() * side, turn);
    let (sin, cos) = f.north.sin_cos();
    let dark = fg.luminance() < 0.5;
    for (i, p) in out.pixels_mut().iter_mut().enumerate() {
        let (x, y) = ((i as u32 % size) as f32 + 0.5 - r, (i as u32 / size) as f32 + 0.5 - r);
        let far = (x * x + y * y).sqrt();
        let cover = (r - far).clamp(0.0, 1.0);
…
```


## CIE

Module Lune et ciel (shade-core)

### [CIE-01] Lune dessinée

Portrait à la taille demandée.

`crates/shade-core/src/modules/sky.rs` ligne 21

```rust
pub(super) fn globe(&mut self, x: f32, y: f32, r: f32, h: &Heaven) {
    let size = (2.0 * r * self.c.t.sx).round().clamp(8.0, 2048.0) as u32;
    if let Some(p) = portrait(size, h.face, self.l.fg) {
        self.c.image(&p, x, y, 2.0 * r);
    }
}
```

### [CIE-02] Course du soleil

Arc du lever au coucher, avec un point à l’heure actuelle.

`crates/shade-core/src/modules/sky.rs` ligne 29

```rust
fn course(&mut self, x: f32, y: f32, w: f32, tall: f32, h: &Heaven) {
    let (fg, ac) = (self.l.fg, self.l.accent);
    let at = |t: f32| (x + w * t, y - (t * std::f32::consts::PI).sin() * tall);
    let line = |to: f32| (0..=32).map(|i| at(i as f32 / 32.0 * to)).collect::<Vec<_>>();
    self.c.rect(x - 8.0, y, w + 16.0, 1.0, fg.alpha(0.3));
    self.c.polyline(&line(1.0), 2.0, fg.alpha(0.22));
    if let Some(t) = h.day {
        self.c.polyline(&line(t.max(0.01)), 2.6, ac);
        let (a, b) = at(t);
        self.c.disc(a, b, 9.0, ac.alpha(0.25));
        self.c.disc(a, b, 5.0, ac);
    }
…
```

### [CIE-03] Module Lune et ciel

Dessin dans les cinq styles.

`crates/shade-core/src/modules/sky.rs` ligne 44

```rust
pub(super) fn sky(&mut self, s: Style, i: usize) {
    use Align::{Center, Left, Right};
    let (d, fg, ac) = (self.d, self.l.fg, self.l.accent);
    let soft = fg.alpha(0.75);
    let h = match &d.heaven {
        Remote::Ready(h) => h,
        o => return self.blank(s, i, &o.kind()),
    };
    match s {
        Style::Monolith | Style::Pellicule => {
            let (film, w) = (s == Style::Pellicule, size(Kind::Moon, s, 1).0);
            let (x, top) = if film { (90.0, 114.0) } else { (92.0, 124.0) };
…
```

### [CIE-04] Texte ajusté

Réduit un texte trop large pour sa place, selon la police choisie.

`crates/shade-core/src/modules/sky.rs` ligne 13

```rust
fn snug(&mut self, x: f32, y: f32, (s, max): (f32, f32), t: &str, a: Align, bold: bool, c: Color) {
    self.c.font.thin = s >= 26.0;
    let wide = self.c.font.fit(t, s, bold).1.max(1.0);
    self.c.text(x, y, s * (max / wide).min(1.0), t, a, bold, c);
    self.c.font.thin = false;
}
```


## CLW

Calculatrice

### [CLW-01] Pavé de touches

Les vingt-quatre touches de la calculatrice.

`crates/shade-win/src/calcul.rs` ligne 48

```rust
const PAD_KEYS: [(&str, Press, Tone); 24] = [
    ("C", Press::Clear, Tone::Soft),
    ("", Press::Back, Tone::Soft),
    ("%", Press::Put('%'), Tone::Soft),
    ("÷", Press::Put('÷'), Tone::Soft),
    ("√", Press::Put('√'), Tone::Soft),
    ("(", Press::Put('('), Tone::Soft),
    (")", Press::Put(')'), Tone::Soft),
    ("×", Press::Put('×'), Tone::Soft),
    ("7", Press::Put('7'), Tone::Plain),
    ("8", Press::Put('8'), Tone::Plain),
    ("9", Press::Put('9'), Tone::Plain),
…
```

### [CLW-02] Ouvrir la calculatrice

Une seule fenêtre ; un calcul peut être fourni à l’ouverture.

`crates/shade-win/src/calcul.rs` ligne 76

```rust
pub fn open(t: Option<String>) {
    match WINDOW.compare_exchange(0, ALONE, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => {
            std::thread::spawn(move || {
                if let Err(e) = run(t) {
                    sys::alert(&format!("La calculatrice n’a pas pu s’ouvrir.\n\n{e}"));
                }
                WINDOW.store(0, Ordering::SeqCst);
                host::ended();
            });
        }
        Err(h) if h != ALONE => {
…
```

### [CLW-03] Fenêtre de la calculatrice

Créée au centre de l’écran de la souris. L’historique reste en mémoire jusqu’à la fermeture de SHADE.

`crates/shade-win/src/calcul.rs` ligne 146

```rust
fn run(t: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            hIcon: sys::icon(true),
            hIconSm: sys::icon(false),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: CLASS,
            ..Default::default()
…
```

### [CLW-04] Messages de la calculatrice

Souris, clavier, écran et apparence.

`crates/shade-win/src/calcul.rs` ligne 197

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    match m {
        WM_NCCALCSIZE if w.0 != 0 => {}
        WM_NCHITTEST => {
            let mut p = POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 };
            let _ = unsafe { ScreenToClient(h, &mut p) };
            let (x, y) = (p.x as f32, p.y as f32);
            let bar = with(|a| y < TOP * a.k && a.under((x, y)).is_none()).unwrap_or(false);
            return LRESULT(if bar { HTCAPTION } else { HTCLIENT } as isize);
        }
        WM_NCACTIVATE | WM_ERASEBKGND => return LRESULT(1),
…
```

### [CLW-05] Boutons de la fenêtre

Fermer, réduire et garder au premier plan.

`crates/shade-win/src/calcul.rs` ligne 305

```rust
fn press(h: HWND, x: Hit) {
    match x {
        Hit::Close => {
            let _ = unsafe { DestroyWindow(h) };
        }
        Hit::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Hit::Pin => {
            let on = !PINNED.fetch_xor(true, Ordering::Relaxed);
            let _ = unsafe { SetWindowPos(h, Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE) };
            with(|a| a.dirty());
…
```

### [CLW-06] Clavier de la calculatrice

Entrée, Échap, Ctrl+C, Ctrl+V, Ctrl+H et F9.

`crates/shade-win/src/calcul.rs` ligne 408

```rust
fn key(&mut self, v: VIRTUAL_KEY) -> bool {
    let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
    let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
    match v {
        VK_ESCAPE if self.list => self.list = false,
        VK_ESCAPE if self.calc.edit.is_empty() => return true,
        VK_ESCAPE => self.calc.press(Press::Clear),
        VK_RETURN => self.calc.press(Press::Equals),
        VK_BACK if ctrl => self.calc.press(Press::Clear),
        VK_BACK => self.calc.press(Press::Back),
        VK_DELETE if self.calc.done.is_some() => self.calc.press(Press::Clear),
        VK_DELETE => self.calc.edit.erase(false, false),
…
```

### [CLW-07] Dessin de la calculatrice

Saisie, résultat en direct et texte ajusté à la place.

`crates/shade-win/src/calcul.rs` ligne 491

```rust
fn draw(&mut self) {
    let k = self.k;
    let (wide, tall) = (self.frame.w as f32, self.frame.h as f32);
    let tint = Color::hex(&self.glass.teinte).unwrap_or(Color::INK);
    self.frame.clip(None);
    match &self.back {
        Some((b, m)) => {
            let mut p = POINT::default();
            let _ = unsafe { ClientToScreen(self.hwnd, &mut p) };
            b.cover(&mut self.frame, (p.x - m.rect.left, p.y - m.rect.top), tint, self.glass.durete / 100.0);
        }
        None => self.frame.fill(Box2::new(0.0, 0.0, wide, tall), tint),
…
```

### [CLW-08] Dessin du pavé

Touches ordinaires, signes et égal à la couleur d’accent.

`crates/shade-win/src/calcul.rs` ligne 584

```rust
fn pad(&mut self) {
    let k = self.k;
    let (ink, accent) = (self.ink, self.accent);
    let (f, b) = (&mut self.frame, &mut self.brush);
    let gap = 7.0 * k;
    let cw = (f.w as f32 - 2.0 * PAD * k - 3.0 * gap) / 4.0;
    for (i, (t, _, tone)) in PAD_KEYS.iter().enumerate() {
        let r = Box2::new(PAD * k + (i % 4) as f32 * (cw + gap), (KEYS + (i / 4) as f32 * CELL) * k, cw, (CELL - 7.0) * k);
        let x = Hit::Key(i);
        let on = if self.down == Some(x) {
            0.14
        } else if self.hot == Some(x) {
…
```

### [CLW-09] Historique des calculs

Un clic reprend un résultat.

`crates/shade-win/src/calcul.rs` ligne 618

```rust
fn past(&mut self) {
    let k = self.k;
    let (ink, accent) = (self.ink, self.accent);
    let (f, b) = (&mut self.frame, &mut self.brush);
    let wide = f.w as f32;
    let n = self.calc.past.len();
    let rows = 6;
    self.top = self.top.min(n.saturating_sub(rows));
    if n == 0 {
        f.text(b, wide / 2.0, (KEYS + 150.0) * k, 14.0 * k, "Aucun calcul pour l’instant", Align::Center, false, ink.alpha(0.6));
        return;
    }
…
```


## DOC

Barre : dessin

### [DOC-01] Zone active

Ce qui se trouve sous la souris.

`crates/shade-win/src/dock/bar.rs` ligne 25

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spot {
    Start,
    App(usize),
    Ai,
    Drawer,
    Bin,
    Tray,
    Notice(usize),
    Net,
    Blue,
    Battery,
…
```

### [DOC-02] Icônes

Icônes en mémoire.

`crates/shade-win/src/dock/bar.rs` ligne 42

```rust
pub struct Icons {
    pub tx: Sender<Order>,
    pub rx: Receiver<Picture>,
    pub names: HashMap<String, String>,
    done: HashMap<(String, u32), Option<Pixmap>>,
}
```

### [DOC-03] Horloge

Heure et date.

`crates/shade-win/src/dock/bar.rs` ligne 83

```rust
pub fn clock() -> (String, String) {
    let t = unsafe { GetLocalTime() };
    let month = MONTHS[(t.wMonth as usize).clamp(1, 12) - 1];
    (format!("{:02}:{:02}", t.wHour, t.wMinute), format!("{} {} {month}", DAYS[t.wDayOfWeek as usize % 7], t.wDay))
}
```

### [DOC-04] Outils

Icônes de droite selon l’état du PC.

`crates/shade-win/src/dock/bar.rs` ligne 106

```rust
fn tools(&self) -> Vec<(Spot, &'static str)> {
    let mut v = vec![(Spot::Ai, icons::SPARK), (Spot::Drawer, icons::BLOCKS)];
    if self.cfg.corbeille {
        v.push((Spot::Bin, icons::TRASH));
    }
    if self.replacing() && self.notices(false).next().is_some() {
        v.push((Spot::Tray, icons::CARET));
    }
    v.extend(self.notices(true).map(|(i, _)| (Spot::Notice(i), icons::APP)));
    v.push((
        Spot::Net,
        match self.status.net {
…
```

### [DOC-05] Dessin

Dessine la barre. Les icônes rétrécissent si la place manque.

`crates/shade-win/src/dock/bar.rs` ligne 144

```rust
pub fn paint_bar(&mut self) {
    let k = self.k;
    let side = self.cfg.cote;
    let flat = side.flat();
    let tools = self.tools();
    let (hour, date) = clock();
    let date = if flat { date } else { date.split_once(' ').map(|d| d.1.to_string()).unwrap_or(date) };
    let size = self.brush.width(&hour, 14.0 * k, true).max(self.brush.width(&date, 11.0 * k, false));
    let clock_w = if flat { size + 24.0 * k } else { 46.0 * k };
    let (pad, gap) = (8.0 * k, 4.0 * k);
    let tool = 34.0 * k;
    let fixed = 2.0 * pad + tools.len() as f32 * tool + clock_w + 40.0 * k;
…
```

### [DOC-06] Bulle

Texte de l’élément survolé.

`crates/shade-win/src/dock/bar.rs` ligne 298

```rust
pub fn label(&self) -> Option<String> {
    let s = self.over?;
    Some(match s {
        Spot::Start => "Applications".into(),
        Spot::App(i) => {
            let it = self.items.get(i)?;
            match it.windows.as_slice() {
                [(_, t)] => t.clone(),
                [] => self.name_of(it),
                v => format!("{} : {} fenêtres", self.name_of(it), v.len()),
            }
        }
…
```

### [DOC-07] Dessin de la bulle

Affiche la bulle au-dessus de l’élément.

`crates/shade-win/src/dock/bar.rs` ligne 409

```rust
pub fn paint_tip(&mut self) {
    let text = if self.tuck > 0.0
        || self.open
        || self.previews.item.is_some()
        || self.heard.is_some() && self.over == Some(Spot::Volume)
        || self.drag.is_some_and(|d| d.moved)
    {
        None
    } else {
        self.label()
    };
    let Some(t) = text else { return self.tip.show(false) };
…
```

### [DOC-08] Survol

Anime le survol.

`crates/shade-win/src/dock/bar.rs` ligne 462

```rust
pub fn ease(&mut self) -> bool {
    self.lift.resize(self.items.len(), 0.0);
    let mut moving = false;
    for (i, l) in self.lift.iter_mut().enumerate() {
        let to = if self.over == Some(Spot::App(i)) { 1.0 } else { 0.0 };
        let d = to - *l;
        if d.abs() < 0.02 {
            *l = to;
        } else {
            *l += d * 0.28;
            moving = true;
        }
…
```

### [DOC-09] Icônes de notification

Icônes choisies pour la barre, ou les autres.

`crates/shade-win/src/dock/bar.rs` ligne 343

```rust
pub fn notices(&self, chosen: bool) -> impl Iterator<Item = (usize, &Icon)> {
    let list = self.cfg.zone.as_deref().unwrap_or_default();
    self.zone.iter().enumerate().filter(move |(_, z)| {
        !(self.center.blue && z.program.to_lowercase().ends_with("explorer.exe") && z.tip.to_lowercase().contains("bluetooth"))
            && !z.hidden
            && z.picture.is_some()
            && list.contains(&z.program) == chosen
    })
}
```

### [DOC-10] Autres icônes

Grille ouverte par la flèche.

`crates/shade-win/src/dock/bar.rs` ligne 354

```rust
pub fn paint_rest(&mut self) {
    let v: Vec<(usize, Option<Pixmap>)> = self.notices(false).map(|(i, z)| (i, z.picture.clone())).collect();
    if v.is_empty() || !self.rest_open {
        self.rest_open = false;
        return self.rest.show(false);
    }
    let k = self.k;
    let (cell, pad) = (40.0 * k, 8.0 * k);
    let cols = v.len().min(5);
    let (w, h) = ((cols as f32 * cell + 2.0 * pad) as i32, (v.len().div_ceil(cols) as f32 * cell + 2.0 * pad) as i32);
    let m = self.monitor.clone();
    let mid = self.hits.iter().find(|h| h.1 == Spot::Tray).map(|h| self.middle(h.0)).unwrap_or(0);
…
```

### [DOC-11] Message

Bulle d’une application, seulement si Windows ne l’affiche pas.

`crates/shade-win/src/dock/bar.rs` ligne 387

```rust
pub fn paint_bubble(&mut self) {
    let Some((b, _)) = self.bubble.clone() else { return self.toast.show(false) };
    let k = self.k;
    let size = 13.0 * k;
    let (w, h) = ((340.0 * k) as i32, (84.0 * k) as i32);
    let m = self.monitor.clone();
    let (x, y) = self.beside((w, h), Along::End, (8.0 * k) as i32);
    let (ink, r) = (self.ink(), self.radius().min(16.0 * k));
    let skin = Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
    self.toast.begin([x, y, w, h], r, &skin);
    let room = w as f32 - 32.0 * k;
    let t = self.brush.elide(&b.title, 14.0 * k, true, room);
…
```

### [DOC-12] Bulle du volume

Icône, niveau et pourcentage au-dessus de la barre.

`crates/shade-win/src/dock/bar.rs` ligne 437

```rust
pub fn paint_gauge(&mut self, level: u32, muted: bool) {
    let k = self.k;
    let (w, h) = ((236.0 * k) as i32, (44.0 * k) as i32);
    let m = self.monitor.clone();
    let c = if self.cfg.cote.flat() { m.rect.left + m.rect.right } else { m.rect.top + m.rect.bottom } / 2;
    let (x, y) = self.beside((w, h), Along::Mid(c), (12.0 * k) as i32);
    let (ink, accent, r) = (self.ink(), self.accent(), self.radius().min(h as f32 / 2.0));
    let skin = Skin { back: self.back.as_deref(), monitor: &m, glass: &self.glass, k, turn: self.turn };
    self.gauge.begin([x, y, w, h], r, &skin);
    let (f, b) = (&mut self.gauge.frame, &mut self.brush);
    let tone = if muted { ink.alpha(0.4) } else { accent };
    f.icon(b, if muted || level == 0 { icons::VOLUME_OFF } else { icons::VOLUME }, 16.0 * k, 13.0 * k, 18.0 * k, tone, false);
…
```

### [DOC-13] Milieu d’un bouton

Point de la barre en face duquel s’ouvrent bulles et menus.

`crates/shade-win/src/dock/bar.rs` ligne 139

```rust
pub fn middle(&self, z: Box2) -> i32 {
    if self.cfg.cote.flat() { self.bar.at[0] + (z.x + z.w / 2.0) as i32 } else { self.bar.at[1] + (z.y + z.h / 2.0) as i32 }
}
```


## HOT

Application

### [HOT-01] Démarrage

Une seule application : barre, fenêtres, menus et modules.

`crates/shade-win/src/main.rs` ligne 40

```rust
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
…
```

### [HOT-02] Parties

Barre et modules, chacun sur son fil.

`crates/shade-win/src/host.rs` ligne 44

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    Bar = 0,
    Modules = 1,
    Desk = 2,
}
```

### [HOT-03] Départ et arrêt d’une partie

Une partie se lance ou s’arrête sans toucher aux autres.

`crates/shade-win/src/host.rs` ligne 68

```rust
fn start(p: Part) {
    if ROOTS[p as usize].swap(-1, Ordering::Relaxed) != 0 {
        return;
    }
    std::thread::spawn(move || {
        let r = match p {
            Part::Bar => dock::app::run(),
            Part::Modules => bureau::app::run(),
            Part::Desk => plan::run(),
        };
        ROOTS[p as usize].store(0, Ordering::Relaxed);
        if let Err(e) = r {
…
```

### [HOT-04] Activer

Garde le choix dans les réglages.

`crates/shade-win/src/host.rs` ligne 95

```rust
pub fn enable(p: Part, on: bool) {
    let r = look::edit(|c| *(if p == Part::Bar { &mut c.barre_active } else { &mut c.modules_actifs }) = on);
    if let Err(e) = r {
        sys::alert(&e.to_string());
    }
    if on { start(p) } else { stop(p) }
}
```

### [HOT-05] Dossier demandé

Dossier reçu au lancement.

`crates/shade-win/src/host.rs` ligne 144

```rust
fn target(args: &[String]) -> Option<PathBuf> {
    let a = args.first()?.trim_matches('"').trim();
    if a == "--fichiers" {
        return Some(args.get(1).map(PathBuf::from).unwrap_or_default());
    }
    Some(PathBuf::from(if a.ends_with(':') { format!("{a}\\") } else { a.to_string() }))
}
```

### [HOT-06] Lancement

Un second lancement passe sa demande à l’application déjà ouverte. Avec un dossier et sans SHADE ouvert, seule la fenêtre s’ouvre.

`crates/shade-win/src/host.rs` ligne 162

```rust
pub fn run(args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let desk = args.first().is_some_and(|a| a == session::DESK);
    if desk {
        session::enter();
    }
    let center = args.first().is_some_and(|a| a == SETTINGS);
    let snip = args.first().is_some_and(|a| a == CAPTURE);
    let tasks = args.first().is_some_and(|a| a == taches::OPEN);
    let sums = args.first().is_some_and(|a| a == calcul::OPEN);
    let path = target(&args).filter(|_| !desk && !center && !snip && !tasks && !sums);
    if let Ok(h) = unsafe { FindWindowW(CLASS, None) } {
…
```

### [HOT-07] Résident

Lit les réglages, puis lance les parties choisies.

`crates/shade-win/src/host.rs` ligne 260

```rust
fn resident() -> Result<(), Box<dyn std::error::Error>> {
    let p = sys::config_path().ok_or("dossier des réglages introuvable")?;
    let c = match Config::load(&p) {
        Ok(c) => c,
        Err(e) => {
            let old = p.with_extension("json.illisible");
            std::fs::rename(&p, &old)?;
            sys::alert(&format!("{e}\n\nVos anciens réglages sont conservés dans :\n{}", old.display()));
            Config::default()
        }
    };
    if !p.exists() {
…
```

### [HOT-08] Reprise

Remplace les réglages laissés par les anciens programmes séparés.

`crates/shade-win/src/host.rs` ligne 287

```rust
fn adopt() {
    if sys::autostart("SHADE Barre") {
        sys::set_autostart("SHADE Barre", false);
        sys::set_autostart("SHADE", true);
    }
    if fichiers::ops::is_stale() {
        let _ = fichiers::ops::set_default(true);
    }
    depart::refresh();
    lecteur::defaut::repair();
    taches::repair();
}
```

### [HOT-09] Icône

Icône près de l’horloge de Windows.

`crates/shade-win/src/host.rs` ligne 301

```rust
fn tray(h: HWND, on: bool) {
    let mut d = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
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

### [HOT-10] Menu de l’icône

Parties, apparence et démarrage.

`crates/shade-win/src/host.rs` ligne 340

```rust
fn open_menu() {
    let c = look::config();
    let mut rows = vec![
        Row::new("Explorateur de fichiers", Act::Files).icon(icons::FOLDER),
        Row::new("Capturer l’écran\tImpr. écran", Act::Snip).icon(icons::CAMERA),
        Row::new("Gestionnaire des tâches", Act::Tasks).icon(icons::TREND),
        Row::new("Calculatrice", Act::Sums).icon(icons::CALC),
        Row::new("Centre de commande…", Act::Center).icon(icons::SETTINGS),
        Row::Line,
        Row::new("Barre des tâches", Act::Part(Part::Bar)).check(running(Part::Bar)).when(!session::alone()),
        Row::new("Modules de bureau", Act::Part(Part::Modules)).check(running(Part::Modules)),
        look::rows(&c.verre, Act::Look),
…
```

### [HOT-11] Messages

Messages de l’hôte.

`crates/shade-win/src/host.rs` ligne 376

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    static AGAIN: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    match m {
        TRAY => match l.0 as u32 & 0xFFFF {
            WM_RBUTTONUP => open_menu(),
            WM_LBUTTONUP => fichiers::win::open(PathBuf::new(), false),
            _ => {}
        },
        ENDED => {
            if !PARTS.into_iter().any(running)
                && fichiers::win::count() == 0
                && !reglages::shown()
…
```

### [HOT-12] Journal des plantages

Écrit la ligne en cause dans `plantage.txt`, sur ce PC seulement.

`crates/shade-win/src/main.rs` ligne 70

```rust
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
```

### [HOT-13] Fichier reçu

Une image va à la visionneuse, le reste à l’explorateur.

`crates/shade-win/src/host.rs` ligne 153

```rust
fn visit(p: PathBuf, new: bool) {
    if images::accepts(&p) && p.is_file() {
        images::open(p, Vec::new());
    } else {
        fichiers::win::open(p, new);
    }
}
```

### [HOT-14] Prêt à fermer

Demande quoi faire si un transfert est en cours.

`crates/shade-win/src/host.rs` ligne 104

```rust
pub fn free() -> bool {
    if fichiers::copie::busy() {
        if !sys::confirm(
            "Un transfert est en cours",
            "Quitter SHADE l’arrête : les fichiers déjà copiés restent, les autres gardent leur original. ",
            "Quitter quand même",
        ) {
            return false;
        }
        fichiers::copie::halt();
    }
    true
…
```


## BUS

Échanges internes

### [BUS-01] Inscription

Fenêtres à prévenir.

`crates/shade-win/src/bus.rs` ligne 17

```rust
pub fn join(h: HWND) {
    if let Ok(mut m) = MEMBERS.lock() {
        m.push(h.0 as isize);
    }
}
```

### [BUS-02] Envoi

Prévient une fenêtre, ou toutes.

`crates/shade-win/src/bus.rs` ligne 30

```rust
pub fn post(h: isize, m: u32, w: usize, l: isize) -> bool {
    h != 0 && unsafe { PostMessageW(Some(HWND(h as *mut _)), m, WPARAM(w), LPARAM(l)) }.is_ok()
}
```


## ASP

Apparence commune

### [ASP-01] Réglage

Couleurs et verre, communs à toutes les parties.

`crates/shade-win/src/look.rs` ligne 9

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Look {
    Accent(&'static str),
    Tint(&'static str),
    Hardness(f32),
    Blur(f32),
    Radius(f32),
    Glass,
}
```

### [ASP-02] Écriture

Modifie les réglages puis prévient toutes les parties.

`crates/shade-win/src/look.rs` ligne 33

```rust
pub fn edit(f: impl FnOnce(&mut Config)) -> Result<(), ConfigError> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock();
    let Some(p) = sys::config_path() else { return Ok(()) };
    let mut c = Config::load(&p)?;
    f(&mut c);
    c.sanitize().save(&p)?;
    bus::tell(bus::LOOK);
    Ok(())
}
```

### [ASP-03] Menu Apparence

Même menu partout.

`crates/shade-win/src/look.rs` ligne 45

```rust
pub fn rows<A>(g: &Glass, f: impl Fn(Look) -> A) -> Row<A> {
    let steps = |v: &[f32], now: f32, k: fn(f32) -> Look| v.iter().map(|s| Row::new(&format!("{s:.0} px"), f(k(*s))).check((now - s).abs() < 0.5)).collect();
    Row::sub(
        "Apparence",
        vec![
            Row::sub("Accent", ACCENTS.iter().map(|(n, c)| Row::new(n, f(Look::Accent(c))).check(g.accent.eq_ignore_ascii_case(c)).dot(c)).collect()),
            Row::sub("Teinte", TINTS.iter().map(|(n, c)| Row::new(n, f(Look::Tint(c))).check(g.teinte.eq_ignore_ascii_case(c)).dot(c)).collect()),
            Row::sub("Dureté du verre", HARD.iter().map(|(n, h)| Row::new(n, f(Look::Hardness(*h))).check((g.durete - h).abs() < 3.0)).collect()),
            Row::sub("Flou", steps(&[0.0, 10.0, 22.0, 35.0, 50.0], g.flou, Look::Blur)),
            Row::sub("Arrondi", steps(&[0.0, 8.0, 14.0, 20.0, 32.0, 48.0], g.arrondi, Look::Radius)),
            Row::Line,
            Row::new("Effet de verre", f(Look::Glass)).check(g.actif),
…
```

### [ASP-04] Application

Applique le choix.

`crates/shade-win/src/look.rs` ligne 63

```rust
pub fn apply(l: Look) {
    let r = edit(|c| match l {
        Look::Accent(v) => c.verre.accent = v.into(),
        Look::Tint(v) => c.verre.teinte = v.into(),
        Look::Hardness(v) => c.verre.durete = v,
        Look::Blur(v) => c.verre.flou = v,
        Look::Radius(v) => c.verre.arrondi = v,
        Look::Glass => c.verre.actif = !c.verre.actif,
    });
    if let Err(e) = r {
        sys::alert(&e.to_string());
    }
…
```

### [ASP-05] Changement avec message

Modifie les réglages et affiche l’erreur éventuelle.

`crates/shade-win/src/look.rs` ligne 22

```rust
pub fn change(f: impl FnOnce(&mut Config)) {
    if let Err(e) = edit(f) {
        sys::alert(&e.to_string());
    }
}
```


## MEN

Menus en verre

### [MEN-01] Ligne

Texte, raccourci, icône, pastille de couleur ou coche.

`crates/shade-win/src/menu.rs` ligne 27

```rust
#[derive(Clone, Default)]
pub struct Item {
    pub text: String,
    pub hint: String,
    pub icon: Option<&'static str>,
    pub image: Option<Pixmap>,
    pub dot: Option<&'static str>,
    pub off: bool,
    pub check: bool,
}
```

### [MEN-02] Place

À la souris, au-dessus ou au-dessous d’un point.

`crates/shade-win/src/menu.rs` ligne 83

```rust
#[derive(Debug, Clone, Copy)]
pub enum Place {
    Cursor,
    Above(i32, i32),
    Below(i32, i32),
    Under(i32, i32),
    Drop(i32, i32),
    Right(i32, i32),
    Left(i32, i32),
}
```

### [MEN-03] Niveau

Menu ou sous-menu ouvert.

`crates/shade-win/src/menu.rs` ligne 127

```rust
struct Level {
    panel: Panel,
    cells: Vec<Cell>,
    zones: Vec<Box2>,
    at: Option<usize>,
    top: f32,
    full: f32,
}
```

### [MEN-04] Ouverture

Affiche un menu et attend le choix.

`crates/shade-win/src/menu.rs` ligne 225

```rust
pub fn show<A>(rows: Vec<Row<A>>, place: Place) -> Option<A> {
    let mut acts = Vec::new();
    let cells = flatten(rows, &mut acts);
    if cells.is_empty() {
        return None;
    }
    let i = run(cells, place)?;
    acts.into_iter().nth(i)
}
```

### [MEN-05] Nouveau niveau

Calcule la taille et la place, sans sortir de l’écran.

`crates/shade-win/src/menu.rs` ligne 303

```rust
fn push(&mut self, cells: Vec<Cell>, place: impl Fn(i32, i32, f32) -> (i32, i32, i32)) {
    let k = self.k;
    let mut w: f32 = 150.0 * k;
    let mut full = 2.0 * PAD * k;
    for c in &cells {
        let i = &c.item;
        let hint = if i.hint.is_empty() { 0.0 } else { self.brush.width(&i.hint, 12.0 * k, false) + 26.0 * k };
        w = w.max(self.brush.width(&i.text, 13.5 * k, false).min(420.0 * k) + hint + 80.0 * k);
        full += if matches!(c.go, Go::Line) { LINE } else { ROW } * k;
    }
    let m = self.monitor.rect;
    let edge = (6.0 * k) as i32;
…
```

### [MEN-06] Dessin

Dessine un niveau.

`crates/shade-win/src/menu.rs` ligne 367

```rust
fn paint(&mut self, n: usize) {
    let k = self.k;
    let (ink, accent) = (self.ink, self.accent);
    let deep = n + 1 == self.levels.len();
    let l = &mut self.levels[n];
    let [.., w, h] = l.panel.at;
    l.top = l.top.clamp(0.0, (l.full - h as f32).max(0.0));
    let lift = self.lift(n);
    let l = &mut self.levels[n];
    let side = if lift.is_some() { 12.0 * k } else { 0.0 };
    let r = (self.glass.arrondi * k).min(22.0 * k);
    let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: 0 };
…
```

### [MEN-07] Survol

Choisit une ligne et ouvre son sous-menu.

`crates/shade-win/src/menu.rs` ligne 436

```rust
fn aim(&mut self, n: usize, at: Option<usize>, open: bool) {
    if self.levels[n].at == at && (self.levels.len() > n + 1 || !open) {
        return;
    }
    if at.is_none() && self.levels.len() > n + 1 {
        return;
    }
    for l in self.levels.drain(n + 1..) {
        let _ = unsafe { DestroyWindow(l.panel.hwnd) };
    }
    self.levels[n].at = at;
    self.paint(n);
…
```

### [MEN-08] Clavier

Flèches, Entrée, Échap et première lettre.

`crates/shade-win/src/menu.rs` ligne 477

```rust
fn step(&mut self, n: usize, d: isize) {
    let l = &self.levels[n];
    let len = l.cells.len() as isize;
    let mut i = l.at.map(|a| a as isize).unwrap_or(if d > 0 { -1 } else { len });
    for _ in 0..len {
        i = (i + d).rem_euclid(len);
        let c = &l.cells[i as usize];
        if !matches!(c.go, Go::Line) && !c.item.off {
            break;
        }
    }
    self.reach(n, i as usize, false);
…
```

### [MEN-09] Attente

Traite les messages du menu. Un clic ailleurs ou un changement de fenêtre le ferme.

`crates/shade-win/src/menu.rs` ligne 524

```rust
fn pump(&mut self) -> Option<usize> {
    let root = self.levels.first()?.panel.hwnd;
    unsafe { SetTimer(Some(root), 1, 15, None) };
    let mut grip = Grip::new();
    let (mut free, mut last) = (false, cursor());
    let mut wait: Option<(usize, Option<usize>, Instant)> = None;
    let mut drag: Option<(usize, f32)> = None;
    let mut key = Instant::now();
    let mut m = MSG::default();
    loop {
        if !unsafe { GetMessageW(&mut m, None, 0, 0) }.as_bool() {
            unsafe { PostQuitMessage(0) };
…
```

### [MEN-10] Trajet vers un sous-menu

Le sous-menu reste ouvert tant que la souris se dirige vers lui, même en passant sur d’autres lignes.

`crates/shade-win/src/menu.rs` ligne 469

```rust
fn heading(&self, n: usize, from: POINT, to: POINT) -> bool {
    let Some(next) = self.levels.get(n + 1) else { return false };
    let [x, y, w, h] = next.panel.at;
    let edge = if x > self.levels[n].panel.at[0] { x } else { x + w };
    toward((from.x, from.y), (to.x, to.y), edge, (y, y + h))
}
```

### [MEN-11] Direction de la souris

Prolonge le mouvement jusqu’au bord du sous-menu et vérifie qu’il l’atteint.

`crates/shade-win/src/menu.rs` ligne 153

```rust
fn toward(from: (i32, i32), to: (i32, i32), edge: i32, side: (i32, i32)) -> bool {
    let (dx, dy, left) = ((to.0 - from.0) as f32, (to.1 - from.1) as f32, (edge - to.0) as f32);
    if dx * left <= 0.0 {
        return false;
    }
    let y = to.1 as f32 + dy / dx * left;
    y > side.0 as f32 - 60.0 && y < side.1 as f32 + 60.0
}
```

### [MEN-12] Clic sans activation

Un clic dans un menu ne change pas la fenêtre active.

`crates/shade-win/src/menu.rs` ligne 211

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}
```

### [MEN-13] Menu au premier plan

Le menu reste ouvert tant que l’un de ses niveaux est actif, bouton enfoncé compris.

`crates/shade-win/src/menu.rs` ligne 463

```rust
fn front(&self) -> bool {
    let f = unsafe { GetForegroundWindow() };
    self.levels.iter().any(|l| l.panel.hwnd == f)
}
```

### [MEN-14] Haut du menu ouvert

Permet à l’aperçu des fenêtres de se placer au-dessus.

`crates/shade-win/src/menu.rs` ligne 240

```rust
pub fn roof() -> Option<i32> {
    ROOF.get()
}
```

### [MEN-15] Premier plan d’un menu

Windows peut refuser le clavier à un menu : il reste alors ouvert et le redemande. Échap, un clic à côté, un changement de fenêtre ou huit secondes sans la souris le ferment.

`crates/shade-win/src/menu.rs` ligne 163

```rust
struct Grip {
    born: Instant,
    before: HWND,
    near: Instant,
    next: Instant,
    tries: u32,
    held: bool,
}
```

### [MEN-16] Ligne amenée à l’écran

Une longue liste s’ouvre sur le choix actuel, et suit les flèches et la recherche.

`crates/shade-win/src/menu.rs` ligne 338

```rust
fn reach(&mut self, n: usize, i: usize, middle: bool) {
    let k = self.k;
    let l = &mut self.levels[n];
    let y = PAD * k + l.cells[..i].iter().map(|c| if matches!(c.go, Go::Line) { LINE } else { ROW } * k).sum::<f32>();
    let (h, row) = (l.panel.at[3] as f32, ROW * k);
    if middle {
        l.top = y - (h - row) / 2.0;
    } else if y < l.top + PAD * k {
        l.top = y - PAD * k;
    } else if y + row > l.top + h - PAD * k {
        l.top = y + row + PAD * k - h;
    }
…
```

### [MEN-17] Ascenseur d’un menu

Position et taille du curseur, et défilement par pixel.

`crates/shade-win/src/menu.rs` ligne 354

```rust
fn lift(&self, n: usize) -> Option<(Box2, f32)> {
    let (l, k) = (&self.levels[n], self.k);
    let (w, h) = (l.panel.at[2] as f32, l.panel.at[3] as f32);
    if l.full - h < 1.0 {
        return None;
    }
    let room = h - 2.0 * PAD * k;
    let tall = (room * h / l.full).max(36.0 * k);
    let free = room - tall;
    Some((Box2::new(w - 13.0 * k, PAD * k + free * l.top / (l.full - h), 7.0 * k, tall), (l.full - h) / free.max(1.0)))
}
```

### [MEN-18] Recherche en tapant

Début du nom d’abord, puis n’importe où dans le nom. La même lettre passe au suivant.

`crates/shade-win/src/menu.rs` ligne 513

```rust
fn seek(&mut self, n: usize) {
    let l = &self.levels[n];
    let names: Vec<String> = l.cells.iter().map(|c| if c.item.off { String::new() } else { fold(&c.item.text) }).collect();
    if let Some(i) = sought(&names, &fold(&self.typed), l.at) {
        self.reach(n, i, true);
        self.aim(n, Some(i), false);
    }
    self.paint(n);
}
```


## IMG

Images de Windows

### [IMG-01] Image d’un fichier

Icône ou miniature fournie par Windows.

`crates/shade-win/src/image.rs` ligne 11

```rust
pub fn shell(path: &str, size: u32, f: SIIGBF) -> Result<Pixmap> {
    unsafe {
        let i: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        let b = i.cast::<IShellItemImageFactory>()?.GetImage(SIZE { cx: size as i32, cy: size as i32 }, f)?;
        let p = pixels(b);
        let _ = DeleteObject(b.into());
        p.ok_or_else(Error::from_thread)
    }
}
```

### [IMG-02] Mise à la taille

Contient ou remplit la place demandée.

`crates/shade-win/src/image.rs` ligne 22

```rust
pub fn fit(p: Pixmap, w: u32, h: u32, cover: bool) -> Option<Pixmap> {
    if p.width() == w && p.height() == h {
        return Some(p);
    }
    let mut o = Pixmap::new(w, h)?;
    let (a, b) = (w as f32 / p.width() as f32, h as f32 / p.height() as f32);
    let k = if cover { a.max(b) } else { a.min(b) };
    let (x, y) = ((w as f32 - p.width() as f32 * k) / 2.0, (h as f32 - p.height() as f32 * k) / 2.0);
    let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
    o.draw_pixmap(0, 0, p.as_ref(), &paint, Transform::from_row(k, 0.0, 0.0, k, x, y), None);
    Some(o)
}
```

### [IMG-03] Icône reçue

Convertit une icône, avec sa transparence.

`crates/shade-win/src/image.rs` ligne 36

```rust
pub fn of_icon(icon: HICON, size: i32) -> Option<Pixmap> {
    unsafe {
        let draw = |white: bool| {
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: size,
                    biHeight: -size,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
…
```


## MIN

Miniatures

### [MIN-01] Genre

Icône, image entière ou image recadrée.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 18

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Icon,
    Fit,
    Cover,
}
```

### [MIN-02] Réserve

Miniatures en mémoire, 64 Mo au plus.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 40

```rust
pub struct Thumbs {
    desk: Arc<(Mutex<Desk>, Condvar)>,
    done: HashMap<u64, (Option<Pixmap>, u64)>,
    want: Vec<Job>,
    turn: u64,
}
```

### [MIN-03] Choix

Miniature selon la famille du fichier.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 48

```rust
pub fn kind_of(e: &Entry, big: bool, cover: bool) -> Option<Kind> {
    if e.dir {
        return None;
    }
    match family(e.ext()) {
        Family::Image | Family::Video if big => Some(if cover { Kind::Cover } else { Kind::Fit }),
        Family::App | Family::Link => Some(Kind::Icon),
        _ if big && e.ext().eq_ignore_ascii_case("pdf") => Some(if cover { Kind::Cover } else { Kind::Fit }),
        _ => None,
    }
}
```

### [MIN-04] En ligne seulement

Reconnaît un fichier absent du disque, pour ne jamais le télécharger par l’aperçu.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 61

```rust
pub fn online_only(p: &Path) -> bool {
    let a = unsafe { GetFileAttributesW(&HSTRING::from(p.as_os_str())) };
    a != INVALID_FILE_ATTRIBUTES && a & 0x0044_1000 != 0
}
```

### [MIN-05] Fabrication

Demande la miniature à Windows.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 67

```rust
fn make(j: &Job) -> Option<Pixmap> {
    let p = j.path.to_string_lossy();
    let far = online_only(&j.path);
    if j.kind == Kind::Icon {
        return if far { None } else { icon(&p, j.size).ok() };
    }
    let f = if far { SIIGBF_THUMBNAILONLY | SIIGBF_INCACHEONLY } else { SIIGBF_THUMBNAILONLY };
    let t = shell(&p, if j.kind == Kind::Cover { j.size * 3 / 2 } else { j.size }, f).ok()?;
    if j.kind == Kind::Cover {
        return fit(t, j.size, j.size, true);
    }
    let k = (j.size as f32 / t.width().max(t.height()) as f32).min(1.0);
…
```

### [MIN-06] Fils

Trois fils, les éléments visibles d’abord.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 90

```rust
pub fn new(post: &Post) -> Self {
    let desk: Arc<(Mutex<Desk>, Condvar)> = Arc::default();
    for _ in 0..3 {
        let (desk, post) = (desk.clone(), post.clone());
        std::thread::spawn(move || {
            let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            loop {
                let Ok(mut d) = desk.0.lock() else { return };
                let j = loop {
                    if d.over {
                        return;
                    }
…
```

### [MIN-07] Demande

Rend la miniature ou la demande.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 121

```rust
pub fn get(&mut self, dir: &Path, e: &Entry, size: u32, kind: Kind) -> Option<&Pixmap> {
    let mut h = DefaultHasher::new();
    (dir, &e.name, e.time, e.size, size, kind).hash(&mut h);
    let key = h.finish();
    if let Some(d) = self.done.get_mut(&key) {
        d.1 = self.turn;
        return self.done.get(&key).and_then(|d| d.0.as_ref());
    }
    self.want.push(Job { key, path: dir.join(&*e.name), size, kind });
    None
}
```

### [MIN-08] Fin d’image

Oublie les demandes qui ne sont plus à l’écran.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 134

```rust
pub fn flush(&mut self) {
    self.turn += 1;
    let mut v = std::mem::take(&mut self.want);
    v.reverse();
    if let Ok(mut d) = self.desk.0.lock() {
        v.retain(|j| !d.busy.contains(&j.key));
        let any = !v.is_empty();
        d.jobs = v;
        if any {
            self.desk.1.notify_all();
        }
    }
…
```

### [MIN-09] Réception

Range la miniature et libère les plus anciennes.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 149

```rust
pub fn receive(&mut self, key: u64, p: Option<Pixmap>) {
    if let Ok(mut d) = self.desk.0.lock() {
        d.busy.remove(&key);
    }
    self.done.insert(key, (p, self.turn));
    let weight = |m: &HashMap<u64, (Option<Pixmap>, u64)>| m.values().filter_map(|d| d.0.as_ref()).map(|p| p.data().len()).sum::<usize>();
    if weight(&self.done) > LIMIT || self.done.len() > 20_000 {
        let last = self.turn;
        self.done.retain(|_, d| d.1 + 2 >= last);
    }
}
```

### [MIN-10] Image d’une vidéo

Miniature de Windows, pour le volet d’aperçu.

`crates/shade-win/src/fichiers/thumbs.rs` ligne 84

```rust
pub fn poster(p: &Path, side: u32) -> Option<Pixmap> {
    make(&Job { key: 0, path: p.to_path_buf(), size: side, kind: Kind::Fit })
}
```


## AFF

Vues de l’explorateur (shade-core)

### [AFF-01] Vue

Détails, Liste, Icônes, Tuiles et Galerie.

`crates/shade-core/src/views.rs` ligne 6

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    #[default]
    Details,
    Liste,
    Icones,
    Tuiles,
    Galerie,
}
```

### [AFF-02] Plan

Grille d’une vue.

`crates/shade-core/src/views.rs` ligne 42

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    pub view: View,
    pub cols: usize,
    pub cw: f32,
    pub ch: f32,
    pub n: usize,
}
```

### [AFF-03] Calcul

Colonnes et cases selon la largeur.

`crates/shade-core/src/views.rs` ligne 70

```rust
pub fn new(view: View, width: f32, n: usize, row: f32, icon: f32, text: f32) -> Self {
    let (want, ch) = match view {
        View::Details => (f32::MAX, row),
        View::Liste => (row * 7.5, row),
        View::Icones => ((icon + 40.0).max(104.0), icon + 26.0 + 2.0 * line(text)),
        View::Tuiles => (260.0, 68.0),
        View::Galerie => ((icon * 1.6).max(110.0), 0.0),
    };
    let cols = ((width / want) as usize).max(1);
    let cw = width / cols as f32;
    Self { view, cols, cw, ch: if view == View::Galerie { cw } else { ch }, n }
}
```

### [AFF-04] Éléments visibles

Seuls ces éléments sont dessinés.

`crates/shade-core/src/views.rs` ligne 92

```rust
pub fn shown(&self, scroll: f32, h: f32) -> std::ops::Range<usize> {
    let a = (scroll.max(0.0) / self.ch) as usize * self.cols;
    let b = ((scroll + h).max(0.0) / self.ch).ceil() as usize * self.cols;
    a.min(self.n)..b.min(self.n)
}
```

### [AFF-05] Pas

Déplacement au clavier dans la grille.

`crates/shade-core/src/views.rs` ligne 99

```rust
pub fn step(&self, at: usize, s: Step, h: f32) -> usize {
    let page = ((h / self.ch) as usize).max(1) * self.cols;
    let last = self.n.saturating_sub(1);
    let to = match s {
        Step::Left => at.saturating_sub(1),
        Step::Right => at + 1,
        Step::Up => at.checked_sub(self.cols).unwrap_or(at),
        Step::Down if at / self.cols == last / self.cols => at,
        Step::Down => at + self.cols,
        Step::PageUp => at.saturating_sub(page),
        Step::PageDown => at + page,
        Step::Home => 0,
…
```

### [AFF-06] Cadre

Éléments touchés par le cadre de sélection.

`crates/shade-core/src/views.rs` ligne 117

```rust
pub fn within(&self, b: Box2) -> Vec<usize> {
    let r = self.shown(b.y, b.h);
    r.filter(|i| {
        let c = self.cell(*i).inset(3.0).meet(b);
        c.w > 0.0 && c.h > 0.0
    })
    .collect()
}
```

### [AFF-07] Hauteur d’une ligne de nom

Suit la taille du texte : les noms sur deux lignes ne se chevauchent pas.

`crates/shade-core/src/views.rs` ligne 64

```rust
pub fn line(text: f32) -> f32 {
    (text * 1.22).max(16.0)
}
```


## ZNE

Zone de notification (shade-core)

### [ZNE-01] Demande

Ajout, changement ou retrait d’une icône.

`crates/shade-core/src/tray.rs` ligne 11

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Notice {
    pub op: u32,
    pub hwnd: u32,
    pub uid: u32,
    pub flags: u32,
    pub callback: u32,
    pub icon: u32,
    pub tip: String,
    pub hidden: Option<bool>,
    pub text: String,
    pub title: String,
…
```

### [ZNE-02] Lecture

Lit le bloc envoyé par une application, sans jamais lire hors du bloc.

`crates/shade-core/src/tray.rs` ligne 37

```rust
pub fn parse(block: &[u8]) -> Option<Notice> {
    if word(block, 0)? != SIGN {
        return None;
    }
    let op = word(block, 4).filter(|o| *o <= 4)?;
    let b = &block[8..];
    let mut n = Notice { op, hwnd: word(b, 4)?, uid: word(b, 8)?, flags: word(b, 12)?, callback: word(b, 16)?, icon: word(b, 20)?, ..Default::default() };
    if n.flags & TIP != 0 {
        n.tip = text(b, 0x18, 128).or_else(|| text(b, 0x18, 64)).unwrap_or_default();
    }
    if n.flags & STATE != 0 {
        n.hidden = word(b, 0x118).zip(word(b, 0x11C)).filter(|s| s.1 & 1 != 0).map(|s| s.0 & 1 != 0);
…
```

### [ZNE-03] Icône

Icône reçue et fenêtre à prévenir.

`crates/shade-core/src/tray.rs` ligne 62

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Icon {
    pub hwnd: u32,
    pub uid: u32,
    pub guid: [u8; 16],
    pub callback: u32,
    pub version: u32,
    pub tip: String,
    pub hidden: bool,
    pub picture: Option<Pixmap>,
    pub program: String,
}
```

### [ZNE-04] Application

Met à jour la liste.

`crates/shade-core/src/tray.rs` ligne 96

```rust
pub fn apply(&mut self, n: &Notice, picture: Option<Pixmap>, program: impl FnOnce() -> String) -> bool {
    let at = self.find(n);
    let i = match (n.op, at) {
        (0, Some(_)) => return false,
        (0, None) if self.icons.len() >= 256 => return false,
        (0, None) => {
            self.icons.push(Icon { hwnd: n.hwnd, uid: n.uid, guid: n.guid, program: program(), ..Default::default() });
            self.icons.len() - 1
        }
        (2, Some(i)) => {
            self.icons.remove(i);
            return true;
…
```

### [ZNE-05] Clic

Messages attendus par l’application selon sa version.

`crates/shade-core/src/tray.rs` ligne 141

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Touch {
    Left,
    Double,
    Right,
    Middle,
    Over,
}
```


## ZNT

Zone de notification

### [ZNT-01] Hôte

Fenêtre qui reçoit les icônes à la place de la barre de Windows.

`crates/shade-win/src/dock/tray.rs` ligne 28

```rust
pub struct Zone(Arc<()>);
```

### [ZNT-02] Fil

Demande aux applications d’ajouter leurs icônes, au début et à la fin.

`crates/shade-win/src/dock/tray.rs` ligne 65

```rust
fn run() -> windows::core::Result<()> {
    unsafe {
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst.into(), lpszClassName: CLASS, ..Default::default() };
        RegisterClassW(&class);
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT;
        let h = CreateWindowExW(ex, CLASS, PCWSTR::null(), WS_POPUP, 0, 0, 1, 1, None, None, Some(inst.into()), None)?;
        SHARED.hwnd.store(h.0 as isize, Ordering::Relaxed);
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        SetTimer(Some(h), 1, 250, None);
        let _ = SendNotifyMessageW(HWND_BROADCAST, created(), WPARAM(0), LPARAM(0));
        let mut m = MSG::default();
…
```

### [ZNT-03] Relais

Transmet tout à l’Explorateur, s’il tourne, pour qu’il garde une liste complète.

`crates/shade-win/src/dock/tray.rs` ligne 94

```rust
fn relay(m: u32, w: WPARAM, l: LPARAM) -> Option<isize> {
    let h = explorer()?;
    let mut r = 0usize;
    let ok = unsafe { SendMessageTimeoutW(h, m, w, l, SMTO_ABORTIFHUNG, 4000, Some(&mut r)) };
    (ok.0 != 0).then_some(r as isize)
}
```

### [ZNT-04] Messages

Reçoit les demandes et retire les icônes des programmes fermés.

`crates/shade-win/src/dock/tray.rs` ligne 119

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_COPYDATA => {
            let far = relay(m, w, l);
            let d = unsafe { &*(l.0 as *const COPYDATASTRUCT) };
            if d.dwData != 1 || d.lpData.is_null() {
                return LRESULT(far.unwrap_or(0));
            }
            let b = unsafe { std::slice::from_raw_parts(d.lpData.cast::<u8>(), d.cbData as usize) };
            let ours = parse(b).is_some_and(|n| handle(&n));
            LRESULT((ours || far.unwrap_or(0) != 0) as isize)
        }
…
```

### [ZNT-05] Envoi d’un clic

Prévient l’application.

`crates/shade-win/src/dock/tray.rs` ligne 163

```rust
pub fn touch(i: &Icon, t: Touch) {
    let mut p = Default::default();
    let _ = unsafe { GetCursorPos(&mut p) };
    let h = owner(i);
    unsafe {
        if t != Touch::Over {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
        }
        for (w, l) in i.calls(t, p.x, p.y) {
            let _ = SendNotifyMessageW(h, i.callback, WPARAM(w), LPARAM(l));
…
```

### [ZNT-06] Icônes choisies dans Windows

Reprend le choix « toujours visible » de Windows.

`crates/shade-win/src/dock/tray.rs` ligne 187

```rust
pub fn promoted() -> Vec<String> {
    let mut v = Vec::new();
    let root = "Control Panel\\NotifyIconSettings";
    let mut k = HKEY::default();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(root), None, KEY_READ, &mut k).is_err() {
            return v;
        }
        for i in 0.. {
            let mut b = [0u16; 256];
            if RegEnumKeyW(k, i, Some(&mut b)).is_err() {
                break;
…
```


## APV

Aperçus des fenêtres

### [APV-01] État

Cartes affichées.

`crates/shade-win/src/dock/previews.rs` ligne 16

```rust
#[derive(Default)]
pub struct Previews {
    pub item: Option<usize>,
    pub cards: Vec<(Box2, Box2, isize)>,
    pub over: Option<usize>,
    pub away: u32,
    live: Vec<isize>,
    shown: Vec<(isize, String)>,
}
```

### [APV-02] Dessin

Une carte par fenêtre, au-dessus de l’icône.

`crates/shade-win/src/dock/previews.rs` ligne 42

```rust
pub fn paint_previews(&mut self, i: usize) {
    let Some((windows, key)) = self.items.get(i).map(|t| (t.windows.clone(), t.key.clone())).filter(|t| !t.0.is_empty()) else {
        return self.close_previews();
    };
    let k = self.k;
    let m = self.monitor.clone();
    let (cw, ch, pad) = (212.0 * k, 158.0 * k, 8.0 * k);
    let n = windows.len().min((((m.rect.right - m.rect.left) as f32 - 4.0 * pad) / (cw + pad)) as usize).max(1);
    let (w, h) = ((n as f32 * (cw + pad) + pad) as i32, (ch + 2.0 * pad) as i32);
    let z = self.hits.iter().find(|h| h.1 == super::bar::Spot::App(i)).map(|h| self.middle(h.0)).unwrap_or(0);
    let edge = (8.0 * k) as i32;
    let (x, mut y) = self.beside((w, h), Along::Mid(z), edge);
…
```

### [APV-03] Images en direct

Fournies par Windows, sans copie en mémoire.

`crates/shade-win/src/dock/previews.rs` ligne 98

```rust
fn live_pictures(&mut self) {
    self.previews.clear();
    let k = self.k;
    for (c, _, hwnd) in self.previews.cards.clone() {
        let h = HWND(hwnd as *mut _);
        if unsafe { IsIconic(h) }.as_bool() {
            continue;
        }
        let room = Box2::new(c.x + 8.0 * k, c.y + 30.0 * k, c.w - 16.0 * k, c.h - 38.0 * k);
        unsafe {
            let Ok(t) = DwmRegisterThumbnail(self.view.hwnd, h) else { continue };
            self.previews.live.push(t);
…
```


## SES

Session sans l’Explorateur

### [SES-01] Mode

Indique que SHADE tient lieu de bureau et masque les fenêtres réduites.

`crates/shade-win/src/session.rs` ligne 31

```rust
pub fn alone() -> bool {
    ALONE.load(Ordering::Relaxed)
}
```

### [SES-02] Prêt et départ

Signale que le bureau est prêt ; si le gardien manque, SHADE relance lui-même l’Explorateur.

`crates/shade-win/src/session.rs` ligne 48

```rust
pub fn ready() {
    if let Ok(n) = std::env::var(READY)
        && let Ok(e) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, &HSTRING::from(n)) }
    {
        let _ = unsafe { SetEvent(e) };
        let _ = unsafe { CloseHandle(e) };
    }
}
```

### [SES-03] Bureau tenu par

Programme qui tient le bureau de Windows.

`crates/shade-win/src/session.rs` ligne 90

```rust
pub fn holder() -> Option<(HWND, u32, String)> {
    unsafe {
        let h = GetShellWindow();
        if h.is_invalid() {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let n = tasks::program(h).rsplit('\\').next().unwrap_or("").to_lowercase();
        Some((h, pid, n))
    }
}
```

### [SES-04] Fermeture de l’Explorateur

Lui demande de se fermer, comme sa propre commande « Quitter ». Rien n’est forcé.

`crates/shade-win/src/session.rs` ligne 129

```rust
fn close_explorer() -> bool {
    if held_by("explorer.exe") && taskbar::bars().is_empty() {
        until(8000, || !taskbar::bars().is_empty());
        std::thread::sleep(Duration::from_millis(1500));
    }
    fold_menus();
    let Some((h, ..)) = taskbar::bars().into_iter().find(|b| taskbar::class(b.0) == "Shell_TrayWnd") else { return !held_by("explorer.exe") };
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return false };
        let mut r = false;
…
```

### [SES-05] Service des applications du Store

Lance le composant de Windows nécessaire aux Paramètres et aux applications du Store.

`crates/shade-win/src/session.rs` ligne 155

```rust
fn start_runtime() {
    let p = windir().join("System32\\ShellAppRuntime.exe");
    if holder().is_some() || !p.is_file() || Command::new(p).spawn().is_err() {
        return;
    }
    until(5000, || held_by("shellappruntime.exe"));
    hide_runtime();
}
```

### [SES-06] Retour

Relance l’Explorateur et vérifie qu’il a repris sa place, trois essais au plus.

`crates/shade-win/src/session.rs` ligne 283

```rust
pub fn back() -> bool {
    end_intruder();
    for _ in 0..3 {
        if held_by("explorer.exe") {
            return true;
        }
        end_runtime();
        let _ = Command::new(windir().join("explorer.exe")).spawn();
        if until(15_000, || held_by("explorer.exe") && !taskbar::bars().is_empty()) {
            return true;
        }
    }
…
```

### [SES-07] Gardien de session

Relance SHADE après un plantage. Après trois plantages en une minute, rend la place à l’Explorateur.

`crates/shade-win/src/session.rs` ligne 304

```rust
pub fn running() -> bool {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, MUTEX) }.is_ok_and(|h| unsafe { CloseHandle(h) }.is_ok())
}
```

### [SES-08] Surveillance

Attend la fin de SHADE, un démarrage trop long ou Ctrl+Alt+Maj+E.

`crates/shade-win/src/session.rs` ligne 373

```rust
fn watch(exe: &Path, first: bool) -> Option<i32> {
    let me = std::process::id();
    let name = format!("Local\\ShadePret-{me}-{}", Instant::now().elapsed().as_nanos() ^ rand());
    let event = unsafe { CreateEventW(None, true, false, &HSTRING::from(&name)) }.ok()?;
    let child = Command::new(exe).arg(DESK).env(READY, &name).env(KEEPER, me.to_string()).spawn();
    let r = child.map(|mut c| wait(&mut c, event, first)).unwrap_or(Some(1));
    let _ = unsafe { CloseHandle(event) };
    r
}
```

### [SES-09] Proposition

Explique l’essai et demande l’accord.

`crates/shade-win/src/session.rs` ligne 454

```rust
pub fn propose() {
    let t = "SHADE va fermer l’Explorateur de Windows et prendre toute sa place, jusqu’au prochain redémarrage.\n\n\
        Rien n’est modifié dans Windows. Enregistrez votre travail : les fenêtres de dossiers de Windows seront fermées, vos applications restent ouvertes.\n\n\
        Pour revenir :\n\
        •  menu de la barre, « Revenir à l’Explorateur de Windows » ;\n\
        •  en cas de blocage, Ctrl+Alt+Maj+E ;\n\
        •  en dernier recours, redémarrer le PC.";
    if sys::confirm("SHADE sans l’Explorateur", t, "Commencer l’essai")
        && let Ok(e) = std::env::current_exe()
    {
        let _ = Command::new(e).arg(RUN).spawn();
    }
…
```

### [SES-10] Menus de Windows ouverts

Recherche ou menu Démarrer ouverts empêchent l’Explorateur de se fermer : ils sont refermés d’abord.

`crates/shade-win/src/session.rs` ligne 119

```rust
fn fold_menus() {
    let f = unsafe { GetForegroundWindow() };
    let n = tasks::program(f).rsplit('\\').next().unwrap_or("").to_lowercase();
    if matches!(n.as_str(), "searchhost.exe" | "startmenuexperiencehost.exe" | "shellexperiencehost.exe" | "shellhost.exe") {
        shade_win::sys::tap(&[(0x1B, true), (0x1B, false)]);
        std::thread::sleep(Duration::from_millis(700));
    }
}
```

### [SES-11] Retour de l’Explorateur

Windows relance parfois l’Explorateur juste après sa fermeture. Pendant les 90 premières secondes, le gardien le referme. Il relance aussi la brique `ShellAppRuntime` si elle s’arrête. Plus tard, c’est sans doute un choix de l’utilisateur : SHADE lui rend la place et continue à côté.

`crates/shade-win/src/session.rs` ligne 440

```rust
fn again(born: Instant) -> bool {
    if born.elapsed().as_secs() < 90 {
        if close_explorer() {
            start_runtime();
        }
        return true;
    }
    if let Ok(h) = unsafe { FindWindowW(w!("ShadeHote"), None) } {
        let _ = unsafe { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
    false
}
```

### [SES-12] Explorateur revenu

Repère un bureau de l’Explorateur, même s’il n’est pas le bureau officiel.

`crates/shade-win/src/session.rs` ligne 174

```rust
fn intruder() -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let v = unsafe { &mut *(l.0 as *mut Vec<(HWND, u32, String)>) };
        let c = taskbar::class(h);
        if matches!(c.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Button") {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
            v.push((h, pid, c));
        }
        true.into()
    }
    let mut v: Vec<(HWND, u32, String)> = Vec::new();
…
```

### [SES-13] Bureau dégagé

Cache ce qui recouvre le bureau de SHADE.

`crates/shade-win/src/session.rs` ligne 211

```rust
pub fn uncover() {
    static LAST: AtomicU32 = AtomicU32::new(0);
    hide_runtime();
    if held_by("explorer.exe") {
        return;
    }
    let found = intruder();
    if let Some(h) = found.first() {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(*h, Some(&mut pid)) };
        if LAST.swap(pid, Ordering::Relaxed) != pid {
            let s = format!("l’Explorateur de Windows est revenu, lancé par {}", origin(pid));
…
```

### [SES-14] Explorateur écarté

Demande sa fermeture, quatre fois au plus.

`crates/shade-win/src/session.rs` ligne 243

```rust
fn expel(tries: &mut u32) {
    if *tries < 4 && !intruder().is_empty() {
        *tries += 1;
        close_explorer();
    }
}
```

### [SES-15] Relance pour mise à jour

Demande au gardien de relancer SHADE sans rendre la place à l’Explorateur.

`crates/shade-win/src/session.rs` ligne 70

```rust
pub fn renew() -> bool {
    let ok = kept();
    FRESH.store(ok, Ordering::Relaxed);
    ok
}
```

### [SES-16] Origine de l’Explorateur

Retrouve le programme qui a relancé l’Explorateur.

`crates/shade-win/src/session.rs` ligne 193

```rust
fn origin(pid: u32) -> String {
    let mut v: Vec<(u32, u32, String)> = Vec::new();
    unsafe {
        if let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut ok = Process32FirstW(s, &mut e).is_ok();
            while ok {
                v.push((e.th32ProcessID, e.th32ParentProcessID, sys::wide(&e.szExeFile)));
                ok = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
…
```

### [SES-17] Explorateur caché aussitôt

Réagit dès que son bureau ou sa barre s’affiche, sans attendre le prochain contrôle.

`crates/shade-win/src/session.rs` ligne 236

```rust
pub unsafe extern "system" fn shown(_: HWINEVENTHOOK, _: u32, h: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object == 0 && !h.is_invalid() && matches!(taskbar::class(h).as_str(), "Progman" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
        uncover();
    }
}
```


## PLN

Bureau (shade-core)

### [PLN-01] Réglages

Places des icônes, dans `bureau.json`.

`crates/shade-core/src/desk.rs` ligne 8

```rust
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DeskConfig {
    pub places: BTreeMap<String, (u16, u16)>,
    pub masquees: Option<bool>,
}
```

### [PLN-02] Placement

Remet chaque icône à sa place, et les nouvelles à la première place libre.

`crates/shade-core/src/desk.rs` ligne 26

```rust
pub fn place(names: &[String], saved: &BTreeMap<String, (u16, u16)>, cols: u16, rows: u16) -> Vec<(u16, u16)> {
    let (cols, rows) = (cols.max(1), rows.max(1));
    let mut used = HashSet::new();
    let mut v: Vec<Option<(u16, u16)>> = names.iter().map(|n| saved.get(n).copied().filter(|p| p.0 < cols && p.1 < rows && used.insert(*p))).collect();
    let mut free = (0..u16::MAX).flat_map(|c| (0..rows).map(move |r| (c, r)));
    for p in v.iter_mut().filter(|p| p.is_none()) {
        *p = free.by_ref().find(|s| !used.contains(s));
    }
    v.into_iter().flatten().collect()
}
```

### [PLN-03] Plantages

Trois plantages en une minute arrêtent la session.

`crates/shade-core/src/desk.rs` ligne 38

```rust
#[derive(Debug, Default)]
pub struct Falls(Vec<u64>);
```


## PLA

Bureau

### [PLA-01] Icône

Élément du bureau.

`crates/shade-win/src/plan/mod.rs` ligne 43

```rust
#[derive(Debug, Clone, PartialEq)]
struct Item {
    name: String,
    path: PathBuf,
    dir: bool,
}
```

### [PLA-02] État

Écrans, icônes et sélection.

`crates/shade-win/src/plan/mod.rs` ligne 58

```rust
struct Plan {
    screens: Vec<Screen>,
    items: Vec<Item>,
    spots: Vec<(u16, u16)>,
    cfg: DeskConfig,
    path: Option<PathBuf>,
    icons: Icons,
    brush: Brush,
    accent: Color,
    round: f32,
    picked: HashSet<PathBuf>,
    over: Option<usize>,
…
```

### [PLA-03] Icônes de Windows

Affiche Ce PC et la Corbeille selon le choix fait dans Windows.

`crates/shade-win/src/plan/mod.rs` ligne 88

```rust
fn number(key: &str, name: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_REG_DWORD, None, Some((&raw mut v).cast()), Some(&mut n)) };
    r.is_ok().then_some(v)
}
```

### [PLA-04] Démarrage

Une fenêtre par écran, toujours derrière les autres.

`crates/shade-win/src/plan/mod.rs` ligne 123

```rust
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        OleInitialize(None)?;
        let class = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None)?.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        RegisterClassW(&class);
…
```

### [PLA-05] Relecture

Relit les deux dossiers du bureau.

`crates/shade-win/src/plan/mod.rs` ligne 216

```rust
fn reload(&mut self) {
    let v = if self.hidden() { Vec::new() } else { list() };
    if v != self.items || self.spots.is_empty() {
        self.items = v;
        self.arrange();
    }
}
```

### [PLA-06] Affichage

Le fond n’est gardé en mémoire que cinq secondes.

`crates/shade-win/src/plan/mod.rs` ligne 264

```rust
fn paint(&mut self, h: HWND) {
    let all: Vec<Monitor> = self.screens.iter().map(|s| s.monitor.clone()).collect();
    let Some(n) = self.screens.iter().position(|s| s.hwnd == h) else { return };
    let (w, hh) = all[n].size();
    self.used = Instant::now();
    let base = self.screens[n].base.take().unwrap_or_else(|| self.picture(n, &all));
    let mut f = Frame::new(w, hh);
    if base.len() == f.px.len() {
        f.px.copy_from_slice(&base);
    }
    self.screens[n].base = Some(base);
    if n == 0 {
…
```

### [PLA-07] Dessin

Icônes et noms.

`crates/shade-win/src/plan/mod.rs` ligne 298

```rust
fn draw(&mut self, f: &mut Frame) {
    let k = self.k();
    let (white, shade) = (Color::WHITE, Color { r: 0, g: 0, b: 0, a: 0.55 });
    for i in 0..self.items.len() {
        let c = self.cell(i).inset(3.0 * k);
        let it = self.items[i].clone();
        let on = self.picked.contains(&it.path);
        if on || self.over == Some(i) {
            f.round(&mut self.brush, c, 0.5 * self.round * k, if on { self.accent.alpha(0.34) } else { white.alpha(0.1) });
        }
        let s = (48.0 * k).round();
        let (x, y) = (c.x + (c.w - s) / 2.0, c.y + 6.0 * k);
…
```

### [PLA-08] Déplacement

Garde la nouvelle place d’une icône.

`crates/shade-win/src/plan/mod.rs` ligne 338

```rust
fn moved(&mut self, x: f32, y: f32, v: &[PathBuf]) {
    let (cols, rows, w, h) = self.grid();
    let base = ((x / w) as u16, (y / h) as u16);
    for (n, p) in v.iter().enumerate() {
        let to = (base.0 + (base.1 + n as u16) / rows.max(1), (base.1 + n as u16) % rows.max(1));
        if to.0 < cols {
            self.cfg.places.retain(|_, q| *q != to);
            self.cfg.places.insert(p.to_string_lossy().into_owned(), to);
        }
    }
    self.save();
    self.arrange();
…
```

### [PLA-09] Ouvrir

Ouvre les éléments choisis.

`crates/shade-win/src/plan/mod.rs` ligne 382

```rust
fn open(h: HWND, v: Vec<Item>) {
    for i in v.into_iter().take(20) {
        let p = i.path.to_string_lossy();
        if p == PC {
            fichiers::win::open(PathBuf::new(), false);
        } else if p == BIN {
            fichiers::win::open(PathBuf::from(BIN), false);
        } else if i.dir {
            fichiers::win::open(i.path.clone(), false);
        } else {
            if work::archives(std::slice::from_ref(&i.path)) {
                if fichiers::win::enter(&i.path) {
…
```

### [PLA-10] Menu

Menu d’une icône ou du bureau.

`crates/shade-win/src/plan/mod.rs` ligne 451

```rust
fn context(h: HWND) {
    let v = picked();
    let arch = work::archives(&v.iter().map(|i| i.path.clone()).collect::<Vec<_>>());
    let real = v.iter().all(|i| !virtual_(&i.path));
    let shown = !with(|p| p.hidden()).unwrap_or(false);
    let rows = if v.is_empty() {
        let mut v = vec![
            Row::new("Actualiser\tF5", Act::Reload).icon(icons::REFRESH),
            Row::new("Afficher les icônes du Bureau", Act::Icons).check(shown),
            Row::new("Ranger les icônes", Act::Tidy).icon(icons::GRID).when(shown),
            Row::Line,
            Row::new("Nouveau dossier", Act::Folder).icon(icons::FOLDER_NEW),
…
```

### [PLA-11] Actions

Exécute l’action choisie.

`crates/shade-win/src/plan/mod.rs` ligne 524

```rust
fn act(h: HWND, a: Act) {
    let v = with(|p| p.chosen()).unwrap_or_default();
    let first = v.first().cloned();
    match a {
        Act::Open => open(h, picked()),
        Act::With => first.iter().for_each(|p| shell::launch(h, p, w!("openas"), None, None)),
        Act::Cut | Act::Copy if !v.is_empty() => {
            let _ = ops::copy(h, &v, matches!(a, Act::Cut));
        }
        Act::Undo => annuler::undo(h),
        Act::Paste => ops::paste(h, &folder()),
        Act::PasteIn => {
…
```

### [PLA-12] Messages

Souris, clavier, écrans et fichiers déposés.

`crates/shade-win/src/plan/mod.rs` ligne 649

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let root = with(|p| p.screens[0].hwnd == h).unwrap_or(false);
    match m {
        WM_WINDOWPOSCHANGING => {
            let p = unsafe { &mut *(l.0 as *mut WINDOWPOS) };
            p.hwndInsertAfter = HWND_BOTTOM;
            p.flags &= !SWP_NOZORDER;
        }
        WM_ACTIVATE if w.0 & 0xFFFF != 0 => {
            let _ = unsafe { PostMessageW(Some(h), SINK, WPARAM(0), LPARAM(0)) };
        }
…
```

### [PLA-13] Bureau au fond

Chaque fois que le bureau reçoit le clavier, tous ses écrans sont remis derrière les applications.

`crates/shade-win/src/plan/mod.rs` ligne 37

```rust
const SINK: u32 = WM_APP + 28;
```

### [PLA-14] Icônes masquées

Choix de SHADE, sinon celui déjà fait dans Windows.

`crates/shade-win/src/plan/mod.rs` ligne 211

```rust
fn hidden(&self) -> bool {
    self.cfg.masquees.unwrap_or_else(|| number("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "HideIcons") == Some(1))
}
```

### [PLA-15] Fonds à jour

Redessine un écran dont le fond a changé.

`crates/shade-win/src/plan/mod.rs` ligne 362

```rust
fn walls(&mut self) {
    for s in &mut self.screens {
        let w = screen::wallpaper(&s.monitor);
        if w != s.wall {
            (s.wall, s.base) = (w, None);
            let _ = unsafe { InvalidateRect(Some(s.hwnd), None, false) };
        }
    }
}
```

### [PLA-16] Image du bureau

Prépare le fond d’un écran et le note au journal.

`crates/shade-win/src/plan/mod.rs` ligne 254

```rust
fn picture(&self, n: usize, all: &[Monitor]) -> Vec<u32> {
    let from = Instant::now();
    let (v, ok) = screen::picture_of(&all[n], all);
    let s = &self.screens[n];
    let state = if ok { "dessiné" } else { "illisible" };
    trace::note(&format!("fond de l’écran {} {state} en {} ms : {} (position {})", n + 1, from.elapsed().as_millis(), s.wall.path, s.wall.position));
    v
}
```

### [PLA-17] Écran sous le menu

Écran visé par le menu du bureau.

`crates/shade-win/src/plan/mod.rs` ligne 444

```rust
fn under(h: HWND) -> Option<usize> {
    let all = screen::monitors();
    let i = with(|p| p.screens.iter().position(|s| s.hwnd == h)).flatten()?;
    (all.len() > 1).then_some(i)
}
```


## ARC

Archives (shade-core)

### [ARC-01] Erreurs

Causes d’échec, en clair.

`crates/shade-core/src/archive.rs` ligne 14

```rust
#[derive(Debug, Error)]
pub enum ArchiveError {
    #[error("Cette archive est protégée par un mot de passe.")]
    Locked,
    #[error("Mot de passe incorrect.")]
    Password,
    #[error("Opération annulée.")]
    Stopped,
    #[error("Place insuffisante sur le disque.")]
    Room,
    #[error("Archive illisible : {0}")]
    Broken(String),
…
```

### [ARC-02] Avancement

Part faite et demande d’arrêt.

`crates/shade-core/src/archive.rs` ligne 46

```rust
#[derive(Debug, Default)]
pub struct Meter {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub stop: AtomicBool,
}
```

### [ARC-03] Genre

ZIP lu par SHADE ; les autres formats sont confiés à Windows.

`crates/shade-core/src/archive.rs` ligne 65

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Zip,
    Other,
}
```

### [ARC-04] Nom libre

Ajoute un numéro plutôt que d’écraser.

`crates/shade-core/src/archive.rs` ligne 90

```rust
pub fn free(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if fs::symlink_metadata(&p).is_err() {
        return p;
    }
    let e = extension(name);
    let (s, dot) = if e.is_empty() { (name, "") } else { (&name[..name.len() - e.len() - 1], ".") };
    (2..).map(|i| dir.join(format!("{s} ({i}){dot}{e}"))).find(|p| fs::symlink_metadata(p).is_err()).unwrap_or(p)
}
```

### [ARC-05] Nom sûr

Refuse de sortir du dossier et remplace les noms interdits par Windows.

`crates/shade-core/src/archive.rs` ligne 101

```rust
pub fn parts(name: &str) -> Option<Vec<String>> {
    let mut v = Vec::new();
    for c in name.split(['/', '\\']).filter(|c| !c.is_empty() && *c != ".") {
        if c == ".." {
            return None;
        }
        let c: String = c.chars().map(|c| if c.is_control() || "<>:\"|?*".contains(c) { '_' } else { c }).collect();
        let c = c.trim_end_matches(['.', ' ']);
        let c = if c.is_empty() { "_" } else { c };
        v.push(if valid_name(c).is_ok() { c.to_string() } else { format!("_{c}") });
    }
    (!v.is_empty() && v.len() < 128).then_some(v)
…
```

### [ARC-06] Dates

Passe des dates du ZIP, en heure locale, à celles du système.

`crates/shade-core/src/archive.rs` ligne 116

```rust
fn civil(t: SystemTime, offset: i64) -> Option<DateTime> {
    let s = t.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64 + offset;
    let (days, r) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    DateTime::from_date_and_time(y.try_into().ok()?, m as u8, (doy - (153 * mp + 2) / 5 + 1) as u8, (r / 3600) as u8, (r / 60 % 60) as u8, (r % 60) as u8).ok()
…
```

### [ARC-07] Parcours

Liste les fichiers sans suivre les liens.

`crates/shade-core/src/archive.rs` ligne 156

```rust
fn walk(p: &Path, rel: String, out: &mut Vec<(PathBuf, String, bool, u64)>, m: &Meter) -> Result<()> {
    m.check()?;
    let d = fs::symlink_metadata(p).map_err(at(p))?;
    if d.is_symlink() {
        return Ok(());
    }
    out.push((p.into(), rel.clone(), d.is_dir(), d.len()));
    if d.is_dir() {
        let mut v: Vec<_> = fs::read_dir(p).map_err(at(p))?.flatten().collect();
        v.sort_by_key(|e| e.file_name());
        for e in v {
            walk(&e.path(), format!("{rel}/{}", e.file_name().to_string_lossy()), out, m)?;
…
```

### [ARC-08] Compression

Écrit dans un fichier provisoire, renommé à la fin.

`crates/shade-core/src/archive.rs` ligne 176

```rust
pub fn pack(from: &[PathBuf], to: &Path, offset: i64, m: &Meter) -> Result<()> {
    let mut all = Vec::new();
    for p in from {
        let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        walk(p, n, &mut all, m)?;
    }
    let tmp = to.with_extension("zip.partiel");
    let r = write(&all, &tmp, offset, m).and_then(|_| fs::rename(&tmp, to).map_err(at(to)));
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
…
```

### [ARC-09] Extraction

Vérifie la place, puis retire ce qui a été créé en cas d’échec.

`crates/shade-core/src/archive.rs` ligne 232

```rust
pub fn unpack(zip: &Path, to: &Path, password: Option<&str>, offset: i64, room: u64, m: &Meter) -> Result<Vec<PathBuf>> {
    pull(zip, &Want::default(), to, password, offset, room, m)
}
```

### [ARC-10] Contenu

Liste pour l’aperçu, sans rien extraire.

`crates/shade-core/src/archive.rs` ligne 450

```rust
pub fn list(zip: &Path, max: usize) -> Result<(usize, u64, bool, Vec<String>)> {
    let mut z = ZipArchive::new(BufReader::new(File::open(zip).map_err(at(zip))?)).map_err(broken)?;
    let (mut size, mut locked, mut v) = (0u64, false, Vec::new());
    for i in 0..z.len() {
        let Ok(f) = z.by_index_raw(i) else { continue };
        size = size.saturating_add(f.size());
        locked |= f.encrypted();
        if v.len() < max {
            v.push(f.name().map(|n| n.into_owned()).unwrap_or_default());
        }
    }
    Ok((z.len(), size, locked, v))
…
```

### [ARC-11] Partie voulue d’une archive

Chemins choisis dans l’archive. Rien de choisi : tout est extrait.

`crates/shade-core/src/archive.rs` ligne 285

```rust
#[derive(Debug, Clone, Default)]
pub struct Want(HashSet<String>);
```

### [ARC-12] Sortie d’une extraction

Crée les fichiers sans rien écraser, et efface ce qui a été extrait en cas d’échec.

`crates/shade-core/src/archive.rs` ligne 306

```rust
pub struct Sink {
    to: PathBuf,
    made: bool,
    roots: HashMap<String, PathBuf>,
}
```

### [ARC-13] Chemin dans une archive

Sépare le fichier d’archive du chemin à l’intérieur. Un vrai dossier nommé « .zip » reste un dossier.

`crates/shade-core/src/archive.rs` ligne 356

```rust
pub fn inside(path: &str, file: impl Fn(&str) -> bool) -> Option<(String, String)> {
    let ends = path.char_indices().filter(|c| c.1 == '\\').map(|c| c.0).chain([path.len()]);
    for i in ends {
        let p = &path[..i];
        let name = p.rsplit('\\').next().unwrap_or(p);
        if kind(name).is_some() && file(p) {
            return Some((p.into(), path[i..].trim_matches('\\').into()));
        }
    }
    None
}
```

### [ARC-14] Catalogue d’une archive

Liste des éléments, lue une fois, sans rien extraire.

`crates/shade-core/src/archive.rs` ligne 373

```rust
#[derive(Debug, Clone)]
pub struct Item {
    pub at: Vec<String>,
    pub dir: bool,
    pub size: u64,
    pub time: Option<SystemTime>,
}
```

### [ARC-15] Un dossier de l’archive

Contenu d’un niveau, y compris les dossiers sous-entendus par les chemins.

`crates/shade-core/src/archive.rs` ligne 390

```rust
pub fn level(&self, inner: &str) -> Option<Vec<Entry>> {
    let base: Vec<String> = steps(inner).iter().map(|c| fold(c)).collect();
    let n = base.len();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut v: Vec<Entry> = Vec::new();
    let mut here = n == 0;
    for i in self.0.iter().filter(|i| i.at.len() >= n && i.at.iter().zip(&base).all(|(a, b)| fold(a) == *b)) {
        let Some(name) = i.at.get(n) else {
            here |= i.dir;
            continue;
        };
        here = true;
…
```

### [ARC-16] Recherche dans une archive

Noms trouvés sous le dossier affiché.

`crates/shade-core/src/archive.rs` ligne 421

```rust
pub fn search(&self, inner: &str, want: &str, max: usize) -> Vec<Entry> {
    let n = steps(inner).len();
    let under = Want::new(&[steps(inner)]);
    self.0
        .iter()
        .filter(|i| i.at.len() > n && (n == 0 || under.cut(&i.at).is_some()) && i.at.last().is_some_and(|l| fold(l).contains(want)))
        .take(max)
        .map(|i| Entry::new(&i.at[n..].join("\\"), i.size, stamp(i.time), i.dir, false, false))
        .collect()
}
```


## TRV

Travaux sur les archives

### [TRV-01] Travail

Compresser, extraire ici ou dans un dossier.

`crates/shade-win/src/fichiers/work.rs` ligne 18

```rust
#[derive(Debug, Clone)]
pub enum Task {
    Pack(Vec<PathBuf>),
    Here(Vec<PathBuf>),
    Folder(Vec<PathBuf>),
    Pull(PathBuf, Vec<Vec<String>>, PathBuf),
}
```

### [TRV-02] Fil

Travaille à côté de l’affichage.

`crates/shade-win/src/fichiers/work.rs` ligne 45

```rust
pub fn now(z: &Path, picks: &[Vec<String>]) -> Done {
    let (want, to) = (Want::new(picks), scratch());
    let got = if kind(&z.to_string_lossy()) == Some(Kind::Zip) {
        archive::pull(z, &want, &to, None, offset(), room(&std::env::temp_dir()), &Meter::default())?
    } else {
        foreign(z, &want, &to, &Meter::default())?
    };
    mark(z, &got);
    Ok(got)
}
```

### [TRV-03] Exécution

Choisit les noms et la méthode.

`crates/shade-win/src/fichiers/work.rs` ligne 91

```rust
fn run(t: &Task, m: &Meter) -> Done {
    let home = |p: &Path| p.parent().map(Path::to_path_buf).unwrap_or_default();
    match t {
        Task::Pack(v) => {
            let Some(p) = v.first() else { return Ok(Vec::new()) };
            let dir = home(p);
            let from = if v.len() == 1 { p.as_path() } else { dir.as_path() };
            let name = from.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Archive".into());
            let name = if v.len() == 1 && p.is_file() { stem(&name).to_string() } else { name };
            let to = free(&dir, &format!("{name}.zip"));
            pack(v, &to, offset(), m)?;
            Ok(vec![to])
…
```

### [TRV-04] Mot de passe

Demande le mot de passe, sans jamais l’enregistrer.

`crates/shade-win/src/fichiers/work.rs` ligne 122

```rust
fn open(p: &Path, want: &Want, to: &Path, name: &str, m: &Meter) -> Done {
    let mut key: Option<String> = None;
    loop {
        let help = match archive::pull(p, want, to, key.as_deref(), offset(), room(p.parent().unwrap_or(p)), m) {
            Err(ArchiveError::Locked) => format!("{name}\nCette archive est protégée. Le mot de passe n’est pas enregistré."),
            Err(ArchiveError::Password) => format!("{name}\nMot de passe incorrect. Réessayez."),
            r => return r,
        };
        key = Some(prompt::secret("Mot de passe", &help, "Extraire").ok_or(ArchiveError::Stopped)?);
    }
}
```

### [TRV-05] Autres formats

7z, RAR et tar, avec le programme `tar.exe` fourni par Windows.

`crates/shade-win/src/fichiers/work.rs` ligne 135

```rust
fn foreign(p: &Path, want: &Want, to: &Path, m: &Meter) -> Done {
    let mut sink = Sink::new(to)?;
    let r = biblio::walk(p, m, |h, r: &mut dyn std::io::Read| {
        let Some(from) = want.cut(&h.at) else { return Ok(()) };
        let v = &h.at[from..];
        if h.dir {
            return sink.place(v, true).map(|_| ());
        }
        if let Some(l) = &h.link {
            let Some(n) = want.cut(l) else { return Ok(()) };
            let (a, b) = (sink.place(&l[n..], false)?, sink.place(v, false)?);
            return std::fs::copy(&a, &b).map(|_| ()).map_err(|e| ArchiveError::File(b.display().to_string(), e));
…
```

### [TRV-06] Origine Internet

Reporte la marque des fichiers téléchargés, pour que Windows garde ses avertissements.

`crates/shade-win/src/fichiers/work.rs` ligne 221

```rust
fn mark(zip: &Path, got: &[PathBuf]) {
    let zone = |p: &Path| {
        let mut s = p.as_os_str().to_os_string();
        s.push(":Zone.Identifier");
        PathBuf::from(s)
    };
    let Ok(origin) = std::fs::read(zone(zip)) else { return };
    let mut todo = got.to_vec();
    while let Some(p) = todo.pop() {
        let Ok(d) = std::fs::symlink_metadata(&p) else { continue };
        if d.is_dir() && !d.is_symlink() {
            todo.extend(std::fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path()));
…
```

### [TRV-07] Extraction d’une partie

Même suite pour tous les formats, avec la marque « vient d’Internet » recopiée.

`crates/shade-win/src/fichiers/work.rs` ligne 154

```rust
fn take(p: &Path, want: &Want, to: &Path, m: &Meter) -> Done {
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let got = if kind(&name) == Some(Kind::Zip) { open(p, want, to, &name, m)? } else { foreign(p, want, to, m)? };
    mark(p, &got);
    Ok(got)
}
```

### [TRV-08] Catalogues gardés

Les quatre dernières archives lues, tant que le fichier ne change pas.

`crates/shade-win/src/fichiers/work.rs` ligne 162

```rust
type Kept = (PathBuf, u64, Option<SystemTime>, Arc<Catalogue>);
```

### [TRV-09] Dossier ou archive

Vérifie que le chemin passe par un vrai fichier d’archive.

`crates/shade-win/src/fichiers/work.rs` ligne 193

```rust
pub fn inside(p: &Path) -> Option<(PathBuf, String)> {
    archive::inside(&p.to_string_lossy(), |f| Path::new(f).is_file()).map(|(a, b)| (a.into(), b))
}
```

### [TRV-10] Copies temporaires

Fichiers ouverts depuis une archive. Effacés au lancement suivant de SHADE.

`crates/shade-win/src/fichiers/work.rs` ligne 198

```rust
fn shelf() -> PathBuf {
    std::env::temp_dir().join("SHADE-archives")
}
```


## TMP

Cadence

### [TMP-01] Attente précise

Minuterie de haute précision, que Windows ne ralentit pas en arrière-plan.

`crates/shade-win/src/tempo.rs` ligne 7

```rust
pub struct Tempo(Option<HANDLE>);
```

### [TMP-02] Bridage d’arrière-plan

Demande à Windows de ne pas brider SHADE quand un jeu est au premier plan. Ce réglage ne concerne que SHADE.

`crates/shade-win/src/tempo.rs` ligne 37

```rust
pub fn unbridle() {
    let s = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
        StateMask: 0,
    };
    let _ = unsafe {
        SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, (&raw const s).cast(), size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32)
    };
}
```

### [TMP-03] Priorité des fils

Fils d’animation et de son un peu plus prioritaires. Les calculs lourds gardent la priorité normale.

`crates/shade-win/src/tempo.rs` ligne 49

```rust
pub fn ahead() {
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
}
```


## OUT

Outils du menu contextuel

### [OUT-01] Outils sur un fichier

Actions proposées selon le type : fond d’écran, impression, administrateur, emplacement, raccourci.

`crates/shade-win/src/fichiers/outils.rs` ligne 14

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tool {
    Wall(Option<usize>),
    Print,
    Admin,
    Reveal,
    Link(bool),
}
```

### [OUT-02] Lignes du menu

Chaque action n’apparaît que si elle convient à toute la sélection. Avec plusieurs écrans, le fond d’écran se choisit écran par écran.

`crates/shade-win/src/fichiers/outils.rs` ligne 32

```rust
pub fn rows<A>(v: &[PathBuf], f: impl Fn(Tool) -> A) -> Vec<Row<A>> {
    let mut r = Vec::new();
    if v.is_empty() || v.iter().any(|p| p.is_dir()) {
        return r;
    }
    let images = v.iter().all(|p| picture(p));
    if let [p] = v {
        let all = screen::monitors();
        let name = "Définir en fond d’écran";
        if images && all.len() > 1 {
            let mut s = vec![Row::new("Tous les écrans", f(Tool::Wall(None))), Row::Line];
            s.extend(
…
```

### [OUT-03] Créer un raccourci

Dans le même dossier ou sur le Bureau.

`crates/shade-win/src/fichiers/outils.rs` ligne 67

```rust
pub fn links<A>(v: &[PathBuf], f: impl Fn(Tool) -> A) -> Row<A> {
    let home = ops::known(&FOLDERID_Desktop);
    if v.first().and_then(|p| p.parent()) == home.as_deref() {
        return Row::new("Créer un raccourci", f(Tool::Link(false))).icon(icons::LINK);
    }
    Row::sub("Créer un raccourci", vec![Row::new("Dans ce dossier", f(Tool::Link(false))), Row::new("Sur le Bureau", f(Tool::Link(true)))]).icon(icons::LINK)
}
```

### [OUT-04] Exécution

L’impression et l’élévation passent par les commandes de Windows, qui demande l’accord habituel.

`crates/shade-win/src/fichiers/outils.rs` ligne 76

```rust
pub fn run(owner: HWND, v: &[PathBuf], t: Tool) {
    let each = |verb: PCWSTR| v.iter().for_each(|p| ops::launch(owner, p, verb, None, None));
    let Some(first) = v.first() else { return };
    let r = match t {
        Tool::Wall(s) => wall(first, s),
        Tool::Link(desk) => v.iter().try_for_each(|p| link(p, desk)),
        Tool::Print => {
            each(w!("print"));
            Ok(())
        }
        Tool::Admin => {
            each(w!("runas"));
…
```

### [OUT-05] Fond d’écran

Appliqué à un écran ou à tous. Si le service de Windows ne répond pas, réglage classique pour tous les écrans.

`crates/shade-win/src/fichiers/outils.rs` ligne 104

```rust
fn wall(p: &Path, on: Option<usize>) -> Result<()> {
    let all = screen::monitors();
    fond::set(on.and_then(|i| all.get(i)), fond::Change { path: Some(p.to_string_lossy().into_owned()), ..Default::default() })
}
```

### [OUT-06] Raccourci

Fichier .lnk avec un nom libre : aucun raccourci existant n’est écrasé.

`crates/shade-win/src/fichiers/outils.rs` ligne 110

```rust
fn link(p: &Path, desk: bool) -> Result<()> {
    let dir = if desk { ops::known(&FOLDERID_Desktop) } else { p.parent().map(Path::to_path_buf) };
    let Some(dir) = dir else { return Ok(()) };
    let stem = if p.is_dir() { p.file_name() } else { p.file_stem() }.unwrap_or_default().to_string_lossy().into_owned();
    let name = |i: u32| dir.join(if i == 1 { format!("{stem} - Raccourci.lnk") } else { format!("{stem} - Raccourci ({i}).lnk") });
    let Some(to) = (1..500).map(name).find(|t| !t.exists()) else { return Ok(()) };
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?;
        l.SetPath(&HSTRING::from(p.as_os_str()))?;
        if let Some(d) = p.parent() {
            l.SetWorkingDirectory(&HSTRING::from(d.as_os_str()))?;
        }
…
```


## IAA

Usage des assistants (shade-core)

### [IAA-01] Jauge

Pourcentage consommé et heure de remise à zéro.

`crates/shade-core/src/assist.rs` ligne 21

```rust
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Gauge {
    pub pct: f32,
    pub fin: u64,
}
```

### [IAA-02] État d’une session

Libre, terminé, travaille, erreur ou attend une réponse. L’ordre donne la priorité d’affichage.

`crates/shade-core/src/assist.rs` ligne 28

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Libre,
    Fini,
    Travaille,
    Erreur,
    Attend,
}
```

### [IAA-03] Relevé

Jauges, courbe du jour et sessions en cours. Ni question, ni réponse, ni identifiant de compte n’y figure.

`crates/shade-core/src/assist.rs` ligne 77

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Usage {
    pub cinq_heures: Option<Gauge>,
    pub sept_jours: Option<Gauge>,
    pub releve: u64,
    pub courbe: Vec<(u64, f32)>,
    pub sessions: BTreeMap<String, Session>,
}
```

### [IAA-04] Lecture d’un message

Claude Code envoie deux sortes de messages : la ligne d’état (jauges) et les événements (statut).

`crates/shade-core/src/assist.rs` ligne 89

```rust
pub fn absorb(&mut self, v: &Value, now: u64) -> bool {
    let before = self.clone();
    let id: String = v["session_id"].as_str().unwrap_or_default().chars().take(80).collect();
    match v["hook_event_name"].as_str() {
        Some(e) => self.event(e, &id, v, now),
        None => {
            let l = &v["rate_limits"];
            let (a, b) = (gauge(&l["five_hour"], now), gauge(&l["seven_day"], now));
            let old = now.saturating_sub(self.releve) > 600;
            let fresh = merge(&mut self.cinq_heures, a, old, now) | merge(&mut self.sept_jours, b, old, now);
            if fresh {
                self.releve = now;
…
```

### [IAA-05] Événement

Met à jour l’état de la session. Seul le nom du dossier de travail est gardé.

`crates/shade-core/src/assist.rs` ligne 121

```rust
fn event(&mut self, e: &str, id: &str, v: &Value, now: u64) {
    if id.is_empty() {
        return;
    }
    let nested = v["agent_id"].is_string();
    let etat = match e {
        "SessionEnd" => {
            self.sessions.remove(id);
            return;
        }
        "SessionStart" => State::Libre,
        "UserPromptSubmit" | "PreToolUse" | "PostToolUse" | "PostToolUseFailure" => State::Travaille,
…
```

### [IAA-06] État affiché

Le plus important des sessions récentes. Un travail terminé ou en erreur disparaît après dix minutes.

`crates/shade-core/src/assist.rs` ligne 145

```rust
pub fn top(&self, now: u64) -> Option<&Session> {
    let live = |s: &&Session| {
        let age = now.saturating_sub(s.vu);
        match s.etat {
            State::Libre => false,
            State::Fini | State::Erreur => age < 600,
            State::Travaille => age < 3 * 3600,
            State::Attend => true,
        }
    };
    self.sessions.values().filter(live).max_by_key(|s| (s.etat, s.vu))
}
```

### [IAA-07] Fusion des jauges

Une session en retard ne fait pas reculer la jauge, sauf si le relevé a plus de dix minutes.

`crates/shade-core/src/assist.rs` ligne 187

```rust
fn merge(slot: &mut Option<Gauge>, new: Option<Gauge>, old: bool, now: u64) -> bool {
    let Some(n) = new else { return false };
    let keep = slot.is_some_and(|s| s.fin > now && (n.fin + 60 < s.fin || (n.fin.abs_diff(s.fin) <= 60 && n.pct < s.pct && !old)));
    if !keep {
        *slot = Some(n);
    }
    !keep
}
```

### [IAA-08] Durées

Texte court : minutes, heures ou jours.

`crates/shade-core/src/assist.rs` ligne 197

```rust
pub fn span(s: u64) -> String {
    let m = s.div_ceil(60);
    match m {
        0..60 => format!("{m} min"),
        60..1440 => format!("{} h {:02}", m / 60, m % 60),
        _ => format!("{} j {} h", m / 1440, m % 1440 / 60),
    }
}
```

### [IAA-09] Liaison présente

Reconnaît les lignes ajoutées par SHADE dans les réglages de Claude Code.

`crates/shade-core/src/assist.rs` ligne 216

```rust
pub fn linked(v: &Value) -> bool {
    let hook = |g: &Value| g["hooks"].as_array().is_some_and(|h| h.iter().any(ours));
    ours(&v["statusLine"]) || v["hooks"].as_object().is_some_and(|h| h.values().any(|l| l.as_array().is_some_and(|l| l.iter().any(hook))))
}
```

### [IAA-10] Retrait

Enlève seulement les lignes de SHADE.

`crates/shade-core/src/assist.rs` ligne 228

```rust
pub fn unlink(v: &mut Value) {
    let Some(root) = v.as_object_mut() else { return };
    if root.get("statusLine").is_some_and(ours) {
        root.shift_remove("statusLine");
    }
    let Some(hooks) = root.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    hooks.retain(|_, l| {
        let Some(groups) = l.as_array_mut() else { return true };
        let all = groups.len();
        groups.retain_mut(|g| {
            let Some(h) = g["hooks"].as_array_mut() else { return true };
            let n = h.len();
…
```

### [IAA-11] Ajout

Ajoute les événements et la ligne d’état. Une ligne d’état personnelle est conservée.

`crates/shade-core/src/assist.rs` ligne 251

```rust
pub fn link(v: &mut Value, exe: &str, line: &str) -> Option<bool> {
    unlink(v);
    let root = v.as_object_mut()?;
    let hooks = root.entry("hooks").or_insert_with(|| Value::Object(Map::new())).as_object_mut()?;
    if EVENTS.iter().any(|(e, _)| hooks.get(*e).is_some_and(|l| !l.is_array())) {
        return None;
    }
    for (e, matcher) in EVENTS {
        let mut g = json!({ "hooks": [{ "type": "command", "command": exe, "args": [RELAY], "timeout": 5 }] });
        if let Some(m) = matcher {
            g["matcher"] = m.into();
        }
…
```

### [IAA-12] Geste

Sorte d’outil utilisé par Claude Code, déduite de son seul nom. Ni commande, ni chemin, ni contenu ne sont gardés.

`crates/shade-core/src/assist.rs` ligne 39

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gesture {
    Lire,
    Chercher,
    Ecrire,
    Noter,
    Commande,
    Web,
    Agents,
    Outil,
}
```

### [IAA-13] Lien complet

Vérifie que tous les événements suivis sont présents, pour compléter un lien posé par une version plus ancienne.

`crates/shade-core/src/assist.rs` ligne 222

```rust
pub fn complete(v: &Value) -> bool {
    let hook = |g: &Value| g["hooks"].as_array().is_some_and(|h| h.iter().any(ours));
    EVENTS.iter().all(|(e, _)| v["hooks"][e].as_array().is_some_and(|l| l.iter().any(hook)))
}
```


## RIA

Relevé de Claude Code

### [RIA-01] Fichier du relevé

Rangé à côté des réglages de SHADE, sur ce PC uniquement.

`crates/shade-win/src/assist.rs` ligne 20

```rust
pub fn path() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("usage-ia.json"))
}
```

### [RIA-02] Relais

Lancé par Claude Code (`--releve-ia`) : lit le message, met à jour le relevé et s’arrête. Aucun accès à Internet.

`crates/shade-win/src/assist.rs` ligne 51

```rust
pub fn relay() {
    let mut b = Vec::new();
    let _ = std::io::stdin().lock().take(32 << 20).read_to_end(&mut b);
    let Ok(v) = serde_json::from_slice::<Value>(&b) else { return };
    let Some(p) = path() else { return };
    if let Some(d) = p.parent() {
        let _ = fs::create_dir_all(d);
    }
    let lock = fs::File::create(p.with_extension("lock"));
    let _held = lock.as_ref().map(|l| l.lock());
    let (mut u, t) = (load(), now());
    if u.absorb(&v, t) {
…
```

### [RIA-03] Réglages de Claude Code

Lecture du fichier de réglages de l’utilisateur. Un fichier illisible n’est jamais modifié.

`crates/shade-win/src/assist.rs` ligne 73

```rust
fn settings() -> Option<PathBuf> {
    let dir = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    dir.or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".claude"))).map(|d| d.join("settings.json"))
}
```

### [RIA-04] Commande

Chemin court si le dossier contient des espaces, pour fonctionner avec Git Bash comme avec PowerShell.

`crates/shade-win/src/assist.rs` ligne 98

```rust
fn command() -> Option<(String, String)> {
    let exe = std::env::current_exe().ok()?.display().to_string();
    let mut line = exe.clone();
    if line.contains(' ') {
        let mut b = [0u16; 1024];
        let n = unsafe { GetShortPathNameW(&HSTRING::from(&exe), Some(&mut b)) } as usize;
        if n > 0 && n < b.len() {
            line = sys::wide(&b);
        }
    }
    let line = line.replace('\\', "/");
    let line = if line.contains([' ', '(', '\'', '&', '$']) { format!("\"{line}\"") } else { line };
…
```

### [RIA-05] Suivre

Ajoute ou retire la liaison, sur demande seulement. L’original est copié dans `settings.json.avant-shade`.

`crates/shade-win/src/assist.rs` ligne 114

```rust
pub fn follow(on: bool) -> Result<bool, String> {
    let p = settings().ok_or("Dossier de Claude Code introuvable.")?;
    if on && !installed() {
        return Err("Claude Code n’est pas installé pour ce compte Windows.".into());
    }
    let old = read(&p)?;
    let mut v = old.clone().unwrap_or_else(|| json!({}));
    let free = if on {
        let (exe, line) = command().ok_or("Emplacement de SHADE introuvable.")?;
        assist::link(&mut v, &exe, &line).ok_or("Les réglages de Claude Code ont une forme inattendue, rien n’a été changé.")?
    } else {
        assist::unlink(&mut v);
…
```

### [RIA-06] Réparation

Si SHADE a changé de dossier, la liaison existante est mise à jour au démarrage.

`crates/shade-win/src/assist.rs` ligne 144

```rust
pub fn repair() {
    let Some(v) = settings().and_then(|p| read(&p).ok().flatten()).filter(assist::linked) else { return };
    let Some((exe, _)) = command() else { return };
    let quoted = serde_json::to_string(&exe).unwrap_or_default();
    if !v["hooks"].to_string().contains(&quoted) || !assist::complete(&v) {
        let _ = follow(true);
    }
}
```

### [RIA-07] Case du menu

Active ou coupe le suivi. Couper efface aussi le relevé.

`crates/shade-win/src/assist.rs` ligne 154

```rust
pub fn toggle() {
    match follow(!linked()) {
        Ok(true) => {}
        Ok(false) => sys::alert(
            "Vous avez déjà votre propre ligne d’état dans Claude Code : SHADE l’a gardée.\n\nLe statut des sessions fonctionnera, mais pas les jauges d’usage.",
        ),
        Err(e) => sys::alert(&e),
    }
}
```

### [RIA-08] Surveillance

Relit le relevé seulement quand un des deux fichiers change.

`crates/shade-win/src/assist.rs` ligne 29

```rust
#[derive(Default)]
pub struct Watch {
    pub usage: Usage,
    pub on: bool,
    seen: Option<[Option<SystemTime>; 2]>,
}
```


## TRA

Journal de l’essai sans l’Explorateur

### [TRA-01] Journal

Écrit seulement pendant l’essai sans l’Explorateur, dans `essai-sans-explorateur.txt`, à côté des réglages. Rien n’est envoyé. Remis à zéro à chaque essai, 3000 lignes au plus.

`crates/shade-win/src/trace.rs` ligne 16

```rust
pub struct Trace {
    file: Option<std::fs::File>,
    born: Instant,
    lines: usize,
    front: isize,
    under: isize,
    shell: String,
    small: HashMap<isize, bool>,
    look: Option<Instant>,
}
```

### [TRA-02] Fiche d’une fenêtre

Programme, type, place et état. Le titre n’est jamais noté.

`crates/shade-win/src/trace.rs` ligne 32

```rust
fn card(h: HWND) -> String {
    let mut r = RECT::default();
    let mut hidden = 0u32;
    unsafe {
        let _ = GetWindowRect(h, &mut r);
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut hidden).cast(), 4);
    }
    let program = tasks::program(h);
    let name = program.rsplit('\\').next().unwrap_or_default();
    let more = [(unsafe { IsIconic(h) }.as_bool(), " réduite"), (hidden != 0, " masquée")].into_iter().filter(|m| m.0).map(|m| m.1).collect::<String>();
    format!("{name} [{}] {},{} {}x{}{more}", taskbar::class(h), r.left, r.top, r.right - r.left, r.bottom - r.top)
}
```

### [TRA-03] Suivi

Note la fenêtre de devant, celle qui se trouve sous la souris, et les fenêtres réduites ou rouvertes.

`crates/shade-win/src/trace.rs` ligne 85

```rust
pub fn tick(&mut self, windows: &[isize]) {
    let h = |n: isize| HWND(n as *mut _);
    let front = unsafe { GetForegroundWindow() };
    if front.0 as isize != self.front {
        self.front = front.0 as isize;
        self.say(&format!("devant : {}", card(front)));
        self.look = Some(Instant::now());
    }
    let shell = session::holder().map(|s| s.2).unwrap_or_default();
    if shell != self.shell {
        self.say(&format!("bureau de Windows tenu par : {shell}"));
        self.shell = shell;
…
```

### [TRA-04] Pile

Ordre des grandes fenêtres, juste après un changement.

`crates/shade-win/src/trace.rs` ligne 121

```rust
fn pile(&mut self) {
    let mut h = unsafe { GetTopWindow(None) }.ok();
    let (mut n, mut seen) = (0, 0);
    while let Some(w) = h.filter(|_| n < 14 && seen < 600) {
        seen += 1;
        let mut r = RECT::default();
        let big = unsafe { IsWindowVisible(w).as_bool() && GetWindowRect(w, &mut r).is_ok() } && r.right - r.left > 100 && r.bottom - r.top > 100;
        if big && taskbar::class(w) != "ShadeModule" {
            n += 1;
            self.say(&format!("    pile {n} : {}", card(w)));
        }
        h = unsafe { GetWindow(w, GW_HWNDNEXT) }.ok();
…
```

### [TRA-05] Note au journal

Ajoute une ligne depuis une autre partie du programme.

`crates/shade-win/src/trace.rs` ligne 46

```rust
pub fn note(s: &str) {
    if session::alone()
        && let Some(p) = path()
        && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p)
    {
        let _ = writeln!(f, "         {s}");
    }
}
```


## CTR

Panneaux de la barre (shade-core)

### [CTR-01] Son

Volumes, appareils et applications qui jouent du son.

`crates/shade-core/src/center.rs` ligne 6

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub on: bool,
}
```

### [CTR-02] Liaisons

Connexion active, réseaux Wi-Fi et appareils Bluetooth associés.

`crates/shade-core/src/center.rs` ligne 38

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Wifi {
    pub ssid: String,
    pub profile: String,
    pub signal: u32,
    pub secure: bool,
    pub known: bool,
    pub on: bool,
}
```

### [CTR-03] Notification

Texte, expéditeur, heure et lien éventuel.

`crates/shade-core/src/center.rs` ligne 73

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Note {
    pub id: u32,
    pub sender: String,
    pub title: String,
    pub body: String,
    pub link: Option<String>,
    pub at: u64,
}
```

### [CTR-04] Lecture d’une notification

Premier bloc de texte seulement. Un lien n’est gardé que s’il mène à une page web.

`crates/shade-core/src/center.rs` ligne 84

```rust
pub fn toast(xml: &str) -> Option<(String, String, Option<String>)> {
    let mut r = Reader::from_str(xml);
    let (mut lines, mut link): (Vec<String>, Option<String>) = (Vec::new(), None);
    let (mut depth, mut seen, mut kept) = (0, 0, true);
    let mut now = String::new();
    loop {
        match r.read_event().ok()? {
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == b"toast" => {
                let get = |k: &[u8]| {
                    e.attributes().flatten().find(|a| a.key.as_ref() == k).and_then(|a| a.unescape_value().ok()).map(|v| v.into_owned()).unwrap_or_default()
                };
                let to = get(b"launch");
…
```

### [CTR-05] Calendrier

Premier jour et longueur d’un mois. La semaine commence le lundi.

`crates/shade-core/src/center.rs` ligne 142

```rust
pub fn month(year: i32, month: u32) -> (u32, u32) {
    let days = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let (y, m) = if month < 3 { (year - 1, month + 12) } else { (year, month) };
    let h = (1 + 13 * (m as i32 + 1) / 5 + y + y / 4 - y / 100 + y / 400).rem_euclid(7);
    (((h + 5) % 7) as u32, days)
}
```

### [CTR-06] Profil Wi-Fi

Description attendue par Windows. Les noms sont échappés.

`crates/shade-core/src/center.rs` ligne 160

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auth {
    Open,
    Wpa,
    Wpa2,
    Wpa3,
}
```

### [CTR-07] Nom d’un programme

Nom du fichier sans « .x64 » ni autre suffixe technique, avec une majuscule.

`crates/shade-core/src/center.rs` ligne 31

```rust
pub fn program(stem: &str) -> String {
    let cut = ["-win64-shipping", "-wingdk-shipping", ".x64", "_x64", ".x86"].iter().find(|s| stem.to_ascii_lowercase().ends_with(**s));
    let s = cut.and_then(|c| stem.get(..stem.len() - c.len())).filter(|s| !s.is_empty()).unwrap_or(stem);
    s.chars().take(1).flat_map(char::to_uppercase).chain(s.chars().skip(1)).collect()
}
```


## CEN

Panneaux de la barre

### [CEN-01] Panneaux

Son, réseau, Bluetooth et notifications.

`crates/shade-win/src/dock/center.rs` ligne 24

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Sound,
    Net,
    Blue,
    Notes,
}
```

### [CEN-02] Demandes

Actions envoyées au fil de travail : la barre ne se fige jamais.

`crates/shade-win/src/dock/center.rs` ligne 59

```rust
enum Order {
    Look(Option<Page>),
    Level(Slide, f32),
    Mute(Slide),
    Device(String),
    Power(bool),
    Turn(u128, bool),
    Join(String, Option<String>),
    Leave,
    Drop(Option<u32>),
}
```

### [CEN-03] Lignes

Chaque panneau est une suite de lignes de hauteur connue.

`crates/shade-win/src/dock/center.rs` ligne 79

```rust
enum Line {
    Title(&'static str, Option<(&'static str, Press)>),
    Text(String),
    Level { icon: &'static str, name: String, at: f32, muted: bool, what: Slide },
    Choice { icon: &'static str, name: String, hint: String, on: bool, press: Option<Press> },
    Switch { icon: &'static str, name: &'static str, hint: String, on: bool, press: Press },
    Note(usize),
    Calendar,
}
```

### [CEN-04] État des panneaux

Dernières valeurs reçues, page ouverte et défilement.

`crates/shade-win/src/dock/center.rs` ligne 104

```rust
pub struct Center {
    pub panel: Panel,
    pub page: Option<Page>,
    pub hits: Vec<(Box2, Press)>,
    pub over: Option<usize>,
    pub slide: Option<(Slide, Box2)>,
    pub scroll: f32,
    room: f32,
    month: i32,
    more: bool,
    sound: Sound,
    links: Links,
…
```

### [CEN-05] Fil des notifications

Séparé des autres : une lecture lente ne retarde pas le son.

`crates/shade-win/src/dock/center.rs` ligne 197

```rust
fn reader(h: isize, rx: Receiver<Option<u32>>, tx: Sender<News>) {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut notes = Notes::default();
    let mut denied = false;
    loop {
        let m = match notes.read() {
            Reading::Notes(v) => {
                denied = false;
                Some(News::Notes(v))
            }
            Reading::Denied if !denied => {
                denied = true;
…
```

### [CEN-06] Réception

Met à jour les valeurs et compte les nouvelles notifications.

`crates/shade-win/src/dock/center.rs` ligne 276

```rust
pub fn receive(&mut self) -> (bool, Option<Note>) {
    let (mut any, mut new) = (false, None);
    while let Ok(n) = self.rx.try_recv() {
        any = true;
        match n {
            News::Sound(s) => {
                if self.slide.is_none() {
                    self.sound = s;
                }
            }
            News::Links(l) => {
                self.blue = l.blue.is_some();
…
```

### [CEN-07] Contenu

Lignes de la page ouverte.

`crates/shade-win/src/dock/center.rs` ligne 310

```rust
fn lines(&self, battery: Option<(u8, bool)>) -> Vec<Line> {
    let mut v = Vec::new();
    match self.page {
        Some(Page::Sound) => {
            let s = &self.sound;
            match s.output {
                Some((at, muted)) => v.push(Line::Level {
                    icon: if muted { icons::VOLUME_OFF } else { icons::VOLUME },
                    name: "Volume".into(),
                    at,
                    muted,
                    what: Slide::Output,
…
```

### [CEN-08] Ouverture

Un second clic referme le panneau.

`crates/shade-win/src/dock/center.rs` ligne 449

```rust
pub fn show_center(&mut self, p: Option<Page>) {
    let c = &mut self.center;
    let p = if c.page == p { None } else { p };
    (c.page, c.scroll, c.over, c.slide, c.month) = (p, 0.0, None, None, 0);
    c.more = false;
    if p == Some(Page::Notes) {
        c.fresh = 0;
    }
    c.send(Order::Look(p));
    if p.is_some() {
        self.tip.show(false);
    }
…
```

### [CEN-09] Dessin

Panneau de verre au-dessus de la barre, avec défilement.

`crates/shade-win/src/dock/center.rs` ligne 466

```rust
pub fn paint_center(&mut self) {
    let Some(page) = self.center.page else { return self.center.panel.show(false) };
    let k = self.k;
    let lines = self.center.lines(self.status.battery);
    let tabs = page != Page::Notes;
    let head = if tabs { 58.0 } else { 12.0 };
    let full: f32 = lines.iter().map(Line::height).sum::<f32>();
    let m = self.monitor.clone();
    let bar = self.bar.at;
    let tall = match self.cfg.cote {
        Side::Bas => bar[1] - m.rect.top,
        Side::Haut => m.rect.bottom - bar[1] - bar[3],
…
```

### [CEN-10] Souris

Survol et début d’un curseur.

`crates/shade-win/src/dock/center.rs` ligne 686

```rust
pub fn center_move(&mut self, x: f32, y: f32) {
    if self.center.slide.is_some() {
        return self.center_slide(x);
    }
    let o = self.center.hits.iter().rposition(|h| h.0.has(x, y));
    if o != self.center.over {
        self.center.over = o;
        self.paint_center();
    }
}
```

### [CEN-11] Curseurs

Le volume suit la souris.

`crates/shade-win/src/dock/center.rs` ligne 706

```rust
fn center_slide(&mut self, x: f32) {
    let c = &mut self.center;
    let Some((s, t)) = c.slide.clone() else { return };
    let v = ((x - t.x) / t.w).clamp(0.0, 1.0);
    match &s {
        Slide::Output => c.sound.output = Some((v, false)),
        Slide::Input => c.sound.input = Some((v, false)),
        Slide::Voice(p) => c.sound.voices.iter_mut().filter(|a| a.program == *p).for_each(|a| (a.level, a.muted) = (v, false)),
    }
    c.send(Order::Level(s, v));
    self.paint_center();
}
```

### [CEN-12] Clic

Action de la ligne visée.

`crates/shade-win/src/dock/center.rs` ligne 720

```rust
pub fn center_up(&mut self, x: f32, y: f32) -> Then {
    if self.center.slide.take().is_some() {
        return Then::Nothing;
    }
    let Some(p) = self.center.hits.iter().rev().find(|h| h.0.has(x, y)).map(|h| h.1.clone()) else { return Then::Nothing };
    let c = &mut self.center;
    match p {
        Press::Tab(p) if c.page != Some(p) => self.show_center(Some(p)),
        Press::Tab(_) | Press::Slide(_) => {}
        Press::Mute(Slide::Output) => {
            use shade_win::audio::{Source, Volume};
            Volume::toggle(Source::Output);
…
```

### [CEN-13] Nom d’un expéditeur

Nom lisible quand l’application n’est pas dans la liste des applications.

`crates/shade-win/src/dock/center.rs` ligne 788

```rust
fn guess(sender: &str) -> String {
    let s = sender.split('!').next().unwrap_or_default();
    let s = s.split('_').next().unwrap_or_default();
    s.rsplit(['\\', '.']).find(|p| p.len() > 2 && !p.eq_ignore_ascii_case("exe")).unwrap_or(s).to_string()
}
```


## MIX

Sorties audio et applications

### [MIX-01] Appareils audio

Sorties ou entrées actives, avec celle utilisée par Windows.

`crates/shade-win/src/mixer.rs` ligne 36

```rust
fn list(flow: EDataFlow) -> Result<Vec<Choice>> {
    unsafe {
        let e = devices()?;
        let now = e.GetDefaultAudioEndpoint(flow, eConsole).and_then(|d| d.GetId()).map(text).unwrap_or_default();
        let all = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
        let mut v = Vec::new();
        for i in 0..all.GetCount()? {
            let d = all.Item(i)?;
            let id = text(d.GetId()?);
            let name = d.OpenPropertyStore(STGM_READ).and_then(|s| s.GetValue(&PKEY_Device_FriendlyName)).map(|v| v.to_string()).unwrap_or_default();
            v.push(Choice { on: id == now, name, id });
        }
…
```

### [MIX-02] Applications sonores

Une entrée par programme, plus les sons de Windows.

`crates/shade-win/src/mixer.rs` ligne 53

```rust
fn sessions() -> Result<Vec<(String, String, ISimpleAudioVolume)>> {
    unsafe {
        let m: IAudioSessionManager2 = devices()?.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
        let all = m.GetSessionEnumerator()?;
        let mut v = Vec::new();
        for i in 0..all.GetCount()? {
            let c: IAudioSessionControl2 = all.GetSession(i)?.cast()?;
            if c.GetState()? == AudioSessionStateExpired {
                continue;
            }
            let system = c.IsSystemSoundsSession() == HRESULT(0);
            let pid = c.GetProcessId().unwrap_or(0);
…
```

### [MIX-03] État du son

Lu seulement quand le panneau est ouvert.

`crates/shade-win/src/mixer.rs` ligne 91

```rust
pub fn read() -> Sound {
    let get = |f| level(f).and_then(|v| unsafe { Ok((v.GetMasterVolumeLevelScalar()?, v.GetMute()?.as_bool())) }).ok();
    let mut voices: Vec<Voice> = Vec::new();
    for (program, name, v) in sessions().unwrap_or_default() {
        if voices.iter().any(|o| o.program == program) {
            continue;
        }
        let (level, muted) = unsafe { (v.GetMasterVolume().unwrap_or(1.0), v.GetMute().is_ok_and(|m| m.as_bool())) };
        voices.push(Voice { program, name, level, muted });
    }
    voices.sort_by_key(|v| (v.program.is_empty(), v.name.to_lowercase()));
    Sound { output: get(eRender), input: get(eCapture), outputs: list(eRender).unwrap_or_default(), inputs: list(eCapture).unwrap_or_default(), voices }
…
```

### [MIX-04] Volume

Déplacer un curseur rétablit aussi le son.

`crates/shade-win/src/mixer.rs` ligne 106

```rust
pub fn set(input: bool, to: f32) {
    if let Ok(v) = level(if input { eCapture } else { eRender }) {
        unsafe {
            let _ = v.SetMasterVolumeLevelScalar(to.clamp(0.0, 1.0), std::ptr::null());
            let _ = v.SetMute(false, std::ptr::null());
        }
    }
}
```

### [MIX-05] Appareil par défaut

Interface de Windows non documentée, la même que celle des Paramètres.

`crates/shade-win/src/mixer.rs` ligne 133

```rust
pub fn choose(id: &str) {
    type Set = unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT;
    unsafe {
        let Ok(u) = CoCreateInstance::<_, IUnknown>(&POLICY, None, CLSCTX_ALL) else { return };
        let mut p = std::ptr::null_mut();
        if u.query(&POLICY_CONFIG, &mut p).is_err() || p.is_null() {
            return;
        }
        let own = IUnknown::from_raw(p);
        let table = *(p as *const *const usize);
        let f: Set = std::mem::transmute(*table.add(13));
        let id = HSTRING::from(id);
…
```


## LIE

Réseau et Bluetooth

### [LIE-01] Radios

Allume ou coupe le Wi-Fi et le Bluetooth.

`crates/shade-win/src/links.rs` ligne 16

```rust
fn radio(kind: RadioKind) -> Option<Radio> {
    Radio::GetRadiosAsync().ok()?.join().ok()?.into_iter().find(|r| r.Kind().is_ok_and(|k| k == kind))
}
```

### [LIE-02] Carte Wi-Fi

Liste des réseaux. Windows peut demander l’accès à la position.

`crates/shade-win/src/links.rs` ligne 34

```rust
struct Wlan {
    handle: HANDLE,
    card: GUID,
}
```

### [LIE-03] Connexion Wi-Fi

La clé est transmise à Windows et n’est ni gardée ni notée par SHADE. Un nouveau réseau est oublié si la connexion échoue.

`crates/shade-win/src/links.rs` ligne 138

```rust
pub struct Joining {
    pub ssid: String,
    forget: bool,
    until: Instant,
}
```

### [LIE-04] Appareils Bluetooth

Appareils associés, état et batterie quand l’appareil la donne.

`crates/shade-win/src/links.rs` ligne 195

```rust
fn paired() -> Vec<Paired> {
    let on = h!("System.Devices.Aep.IsConnected");
    let kin = h!("System.Devices.Aep.ContainerId");
    let ask = |s: Result<HSTRING>| -> Result<Vec<Paired>> {
        let want: windows_collections::IIterable<HSTRING> = vec![on.clone(), kin.clone()].into();
        let all = DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&s?, &want)?.join()?;
        Ok(all
            .into_iter()
            .filter_map(|d| {
                let v = d.Properties().ok()?.Lookup(on).ok().and_then(|v| v.cast::<IReference<bool>>().ok()?.Value().ok());
                let c = d.Properties().ok()?.Lookup(kin).ok().and_then(|v| v.cast::<IReference<GUID>>().ok()?.Value().ok());
                Some(Paired { name: d.Name().ok()?.to_string(), on: v.unwrap_or(false), battery: None, sound: c.map(|c| c.to_u128()) })
…
```

### [LIE-05] État des liaisons

Réseaux et appareils ne sont cherchés que si leur panneau est ouvert.

`crates/shade-win/src/links.rs` ligne 246

```rust
pub fn read(old: &Links, networks: bool, devices: bool, joining: &mut Option<Joining>, turning: &mut Option<Turning>) -> Links {
    let mut n = Links { failed: old.failed.clone(), mute: old.mute, ..Default::default() };
    if let Ok(p) = NetworkInformation::GetInternetConnectionProfile() {
        n.name = p.ProfileName().map(|s| s.to_string()).unwrap_or_default();
        n.online = p.GetNetworkConnectivityLevel().is_ok_and(|l| l == NetworkConnectivityLevel::InternetAccess);
        let id = p.NetworkAdapter().and_then(|a| a.NetworkAdapterId()).ok();
        let hosts = NetworkInformation::GetHostNames().map(|h| h.into_iter().collect::<Vec<_>>()).unwrap_or_default();
        let own = hosts.iter().find(|h| {
            let on = h.IPInformation().and_then(|i| i.NetworkAdapter()).and_then(|a| a.NetworkAdapterId()).ok();
            on.is_some() && on == id && h.RawName().is_ok_and(|r| r.to_string().contains('.'))
        });
        n.address = own.and_then(|h| h.RawName().ok()).map(|s| s.to_string()).unwrap_or_default();
…
```

### [LIE-06] Changement en cours

Attend que l’appareil réponde, quinze secondes au plus.

`crates/shade-win/src/links.rs` ligne 182

```rust
pub struct Turning {
    pub id: u128,
    pub on: bool,
    until: Instant,
}
```


## NOT

Notifications de Windows

### [NOT-01] Base des notifications

Lue en lecture seule avec le SQLite de Windows. La méthode officielle de lecture du texte fait planter certaines versions de Windows 11.

`crates/shade-win/src/notes.rs` ligne 10

```rust
#[link(name = "winsqlite3", kind = "raw-dylib")]
unsafe extern "C" {
    fn sqlite3_open_v2(path: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_close_v2(db: *mut c_void) -> c_int;
    fn sqlite3_busy_timeout(db: *mut c_void, ms: c_int) -> c_int;
    fn sqlite3_prepare_v2(db: *mut c_void, sql: *const c_char, n: c_int, s: *mut *mut c_void, tail: *mut *const c_char) -> c_int;
    fn sqlite3_step(s: *mut c_void) -> c_int;
    fn sqlite3_bind_int64(s: *mut c_void, i: c_int, v: i64) -> c_int;
    fn sqlite3_column_int64(s: *mut c_void, i: c_int) -> i64;
    fn sqlite3_column_blob(s: *mut c_void, i: c_int) -> *const u8;
    fn sqlite3_column_bytes(s: *mut c_void, i: c_int) -> c_int;
    fn sqlite3_finalize(s: *mut c_void) -> c_int;
…
```

### [NOT-02] Une notification

Contenu, expéditeur et heure.

`crates/shade-win/src/notes.rs` ligne 46

```rust
fn read(&self, id: u32) -> Option<Note> {
    const ONE: &CStr = c"SELECT n.Payload, h.PrimaryId, n.ArrivalTime FROM Notification n JOIN NotificationHandler h ON h.RecordId = n.HandlerId WHERE n.Id = ?1 ORDER BY n.ArrivalTime DESC LIMIT 1";
    unsafe {
        let mut s = std::ptr::null_mut();
        if sqlite3_prepare_v2(self.0, ONE.as_ptr(), -1, &mut s, std::ptr::null_mut()) != 0 {
            return None;
        }
        sqlite3_bind_int64(s, 1, id as i64);
        let text = |i| {
            let (p, n) = (sqlite3_column_blob(s, i), sqlite3_column_bytes(s, i));
            if p.is_null() || n <= 0 { String::new() } else { String::from_utf8_lossy(std::slice::from_raw_parts(p, n as usize)).into_owned() }
        };
…
```

### [NOT-03] Suivi

Relit seulement si la base a changé.

`crates/shade-win/src/notes.rs` ligne 72

```rust
pub enum Reading {
    Same,
    Denied,
    Notes(Vec<Note>),
}
```

### [NOT-04] Lecture

Uniquement avec l’accord de Windows (Confidentialité, Notifications). Rien n’est enregistré par SHADE.

`crates/shade-win/src/notes.rs` ligne 99

```rust
pub fn read(&mut self) -> Reading {
    let s = Some(Self::stamp());
    if s == self.stamp && self.retry == 0 {
        return Reading::Same;
    }
    let Some(l) = listener() else { return Reading::Denied };
    let Ok(all) = l.GetNotificationsAsync(NotificationKinds::Toast).and_then(|a| a.join()) else { return Reading::Same };
    let ids: Vec<u32> = all.into_iter().filter_map(|n| n.Id().ok()).collect();
    self.gone.retain(|i| ids.contains(i));
    self.stamp = s;
    if ids == self.ids && self.retry == 0 {
        return Reading::Same;
…
```

### [NOT-05] Suppression

Retire une notification ou toutes, aussi dans Windows.

`crates/shade-win/src/notes.rs` ligne 122

```rust
pub fn drop(&mut self, id: Option<u32>) {
    let Some(l) = listener() else { return };
    match id {
        Some(i) => {
            let _ = l.RemoveNotification(i);
            self.gone.insert(i);
        }
        None => {
            let _ = l.ClearNotifications();
            self.gone.extend(self.ids.iter().copied());
        }
    }
…
```


## SUR

Surveillance de services (shade-core)

### [SUR-01] Adresse suivie

Nom affiché et adresse d’un site ou d’un service.

`crates/shade-core/src/watch.rs` ligne 9

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub nom: String,
    pub adresse: String,
}
```

### [SUR-02] Réglages de la surveillance

Adresses suivies et minutes entre deux vérifications.

`crates/shade-core/src/watch.rs` ligne 16

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Watch {
    pub cibles: Vec<Target>,
    pub minutes: u32,
}
```

### [SUR-03] Sorte de vérification

Page web, ou port d’une machine. Toute autre forme d’adresse est refusée.

`crates/shade-core/src/watch.rs` ligne 30

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe {
    Web(String),
    Port(String, u16),
}
```

### [SUR-04] État d’un service

En ligne, à surveiller, en panne ou pas encore vérifié.

`crates/shade-core/src/watch.rs` ligne 37

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Health {
    Up,
    Warn,
    Down,
    #[default]
    Unknown,
}
```

### [SUR-05] Service suivi

Dernier état, texte affiché et historique récent.

`crates/shade-core/src/watch.rs` ligne 47

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Site {
    pub target: String,
    pub name: String,
    pub health: Health,
    pub note: String,
    pub past: VecDeque<Health>,
}
```

### [SUR-06] Liste en texte

Une ligne par service, « nom = adresse ». Les lignes incomprises sont rendues à part.

`crates/shade-core/src/watch.rs` ligne 71

```rust
pub fn from_text(t: &str) -> (Vec<Target>, Vec<String>) {
    let (mut v, mut bad): (Vec<Target>, Vec<String>) = Default::default();
    for l in t.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (n, a) = l.split_once(" = ").or_else(|| l.split_once('=').filter(|(n, _)| !n.contains("://"))).unwrap_or(("", l));
        let (n, a) = (n.trim(), a.trim());
        if probe(a).is_none() {
            bad.push(l.into());
            continue;
        }
        if v.iter().all(|t| t.adresse != a) {
            v.push(Target { nom: if n.is_empty() { short(a) } else { n.chars().take(60).collect() }, adresse: a.into() });
        }
…
```

### [SUR-07] Lecture de la réponse

Code HTTP traduit en état : 401 et 403 comptent comme en ligne, car le serveur répond.

`crates/shade-core/src/watch.rs` ligne 98

```rust
pub fn judge(code: u32) -> Health {
    match code {
        200..=399 | 401 | 403 => Health::Up,
        400..=499 => Health::Warn,
        _ => Health::Down,
    }
}
```

### [SUR-08] Historique

Garde les trente derniers états.

`crates/shade-core/src/watch.rs` ligne 108

```rust
pub fn push(&mut self, h: Health, note: String) {
    (self.health, self.note) = (h, note);
    self.past.push_back(h);
    while self.past.len() > KEPT {
        self.past.pop_front();
    }
}
```


## POL

Polices de Windows

### [POL-01] Polices installées

Liste des familles de Windows, sans les polices en points ni les symboles.

`crates/shade-win/src/police.rs` ligne 14

```rust
pub fn families() -> Vec<String> {
    unsafe extern "system" fn each(f: *const LOGFONTW, _: *const TEXTMETRICW, kind: u32, l: LPARAM) -> i32 {
        let (f, v) = unsafe { (&*f, &mut *(l.0 as *mut Vec<String>)) };
        let n = crate::sys::wide(&f.lfFaceName);
        if kind != RASTER_FONTTYPE && f.lfCharSet != SYMBOL_CHARSET && !n.is_empty() && !n.starts_with('@') {
            v.push(n);
        }
        1
    }
    let mut v: Vec<String> = Vec::new();
    unsafe {
        let dc = CreateCompatibleDC(None);
…
```

### [POL-02] Lecture d’une police

Demande à Windows les tables d’une police, si la famille trouvée est bien celle demandée.

`crates/shade-win/src/police.rs` ligne 36

```rust
fn data(name: &str, weight: i32) -> Option<Vec<u8>> {
    unsafe {
        let dc = CreateCompatibleDC(None);
        let f = CreateFontW(
            -64,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
…
```

### [POL-03] Assemblage d’une police

Réunit les tables lues en un fichier de police complet, y compris pour une collection.

`crates/shade-win/src/police.rs` ligne 77

```rust
fn pack(v: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
    let cff = v.iter().any(|t| t.0.starts_with(b"CFF"));
    let mut out: Vec<u8> = if cff { b"OTTO".to_vec() } else { vec![0, 1, 0, 0] };
    out.extend((v.len() as u16).to_be_bytes());
    out.extend([0; 6]);
    let mut at = 12 + v.len() * 16;
    for (t, b) in v {
        out.extend(t);
        out.extend([0; 4]);
        out.extend((at as u32).to_be_bytes());
        out.extend((b.len() as u32).to_be_bytes());
        at += b.len().next_multiple_of(4);
…
```

### [POL-04] Police choisie

Police de SHADE, police de Windows ou fichier. Rien si elle ne peut pas être dessinée.

`crates/shade-win/src/police.rs` ligne 98

```rust
pub fn find(name: &str) -> Option<Font> {
    let f = match name {
        "doto" => Font::doto(),
        "dmsans" => Font::sans(),
        "sourcesans" => Font::source(),
        n if n.contains(['\\', '/']) => Font::from_bytes(std::fs::read(n).ok()?, [400.0, 700.0]),
        n => {
            let plain = data(n, 400)?;
            let strong = data(n, 700).filter(|b| *b != plain);
            Font::family(plain, strong)
        }
    };
…
```

### [POL-05] Pinceau de l’interface

Pinceau avec la police choisie pour la barre, les menus et les fenêtres, renouvelé si elle change.

`crates/shade-win/src/police.rs` ligne 126

```rust
pub fn brush() -> Option<Brush> {
    let n = look::config().interface;
    let f = find(&n).or_else(|| {
        let mut f = Font::sans().ok()?.with_fallback(shell::fallback);
        f.name = n;
        Some(f)
    })?;
    Some(Brush::new(f))
}
```


## FRM

Saisies des modules

### [FRM-01] Module affiché

Montre un module dès que son service est réglé.

`crates/shade-win/src/bureau/forms.rs` ligne 16

```rust
fn reveal(c: &mut Config, k: Kind) {
    c.modules.iter_mut().filter(|p| p.module == k).for_each(|p| p.visible = true);
}
```

### [FRM-02] Saisie de la ville

Ville de la météo.

`crates/shade-win/src/bureau/forms.rs` ligne 25

```rust
pub fn city() {
    let help = "Nom de votre ville. Seul ce nom est envoyé à Open-Meteo.\nLe module Lune et ciel s’en sert aussi.\nLaissez vide pour désactiver la météo.";
    if let Some(t) = prompt::ask("Météo", help, &look::config().meteo.ville, false) {
        look::change(|c| {
            c.meteo.ville = t.trim().chars().take(80).collect();
            reveal(c, Kind::Weather);
        });
    }
}
```

### [FRM-03] Saisie des flux

Adresses des flux RSS.

`crates/shade-win/src/bureau/forms.rs` ligne 36

```rust
pub fn rss() {
    let help = "Une adresse de flux par ligne (RSS ou Atom).\nLaissez vide pour désactiver le module.";
    if let Some(t) = prompt::ask("Flux RSS", help, &look::config().rss.flux.join("\n"), true) {
        look::change(|c| {
            c.rss.flux = lines(&t);
            reveal(c, Kind::Rss);
        });
    }
}
```

### [FRM-04] Saisie des valeurs

Codes de bourse.

`crates/shade-win/src/bureau/forms.rs` ligne 47

```rust
pub fn stocks() {
    let help = "Un code par ligne.\n\
        Devises : EUR/USD, EUR/PLN, EUR/GBP, EUR/CHF (codes à trois lettres).\n\
        Actions et indices : AIR.PA (Airbus), ^FCHI (CAC 40), BTC-EUR (Bitcoin).\n\
        Autres codes : cherchez un nom sur finance.yahoo.com, le code est affiché à côté.";
    if let Some(t) = prompt::ask("Bourse", help, &look::config().bourse.valeurs.iter().map(|s| from_symbol(s)).collect::<Vec<_>>().join("\n"), true) {
        look::change(|c| {
            c.bourse.valeurs = lines(&t).iter().map(|s| to_symbol(s)).collect();
            reveal(c, Kind::Stocks);
        });
    }
}
```

### [FRM-05] Saisie des services

Adresses à surveiller, avec la liste des lignes incomprises.

`crates/shade-win/src/bureau/forms.rs` ligne 61

```rust
pub fn sites() {
    let help = "Un site ou un service par ligne : nom = adresse.\n\
        Une adresse web (https://exemple.fr) ou une machine et son port (192.168.1.10:445).\n\
        Laissez vide pour ne rien surveiller.";
    let Some(t) = prompt::ask("Services web", help, &watch::to_text(&look::config().sites.cibles), true) else { return };
    let (v, bad) = watch::from_text(&t);
    look::change(|c| {
        c.sites.cibles = v;
        reveal(c, Kind::Sites);
    });
    if !bad.is_empty() {
        sys::alert(&format!("Ces lignes n’ont pas été comprises et ne sont pas gardées :\n{}", bad.join("\n")));
…
```

### [FRM-06] Choix des disques

Une case par disque trouvé. Les disques décochés sont retenus même débranchés.

`crates/shade-win/src/bureau/forms.rs` ligne 77

```rust
pub fn disks() {
    let hidden = look::config().disques_masques;
    let all = sensors::letters();
    let fields = all.iter().map(|d| Field::check(d, !hidden.contains(d))).collect();
    let help = "Les disques sont trouvés tout seuls : disques internes, clés USB et lecteurs réseau.\nDécochez ceux que vous ne voulez pas voir.";
    let form = Form { title: "Disques affichés", help, icon: shade_core::icons::DRIVE, fields, yes: "Enregistrer", no: Some("Annuler"), careful: false };
    if let Answer::Yes(v) = prompt::form(form) {
        look::change(|c| {
            c.disques_masques.retain(|d| !all.contains(d));
            c.disques_masques.extend(all.iter().zip(&v).filter(|(_, f)| !f.on()).map(|(d, _)| d.clone()));
        });
    }
…
```

### [FRM-07] Choix d’un fichier

Fenêtre de Windows pour une image ou un dossier.

`crates/shade-win/src/bureau/forms.rs` ligne 92

```rust
pub fn choose(folder: bool, from: &std::path::Path) -> Option<String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let more = if folder { FOS_PICKFOLDERS } else { Default::default() };
        d.SetOptions(d.GetOptions().ok()? | FOS_FORCEFILESYSTEM | more).ok()?;
        if !folder {
            let kinds = [COMDLG_FILTERSPEC { pszName: w!("Images"), pszSpec: w!("*.jpg;*.jpeg;*.png;*.bmp;*.webp;*.tif;*.tiff;*.heic;*.avif;*.jxr") }];
            let _ = d.SetFileTypes(&kinds);
        }
        if from.is_dir()
            && let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(from.as_os_str()), None)
…
```

### [FRM-08] Choix du fond

Image d’un écran ou de tous. Arrête le diaporama.

`crates/shade-win/src/bureau/forms.rs` ligne 114

```rust
pub fn wallpaper(on: Option<usize>) {
    let all = screen::monitors();
    let Some(m) = on.and_then(|i| all.get(i)).or(all.first()) else { return };
    let now = fond::kept(m).path;
    let Some(p) = choose(false, std::path::Path::new(&now).parent().unwrap_or(std::path::Path::new(""))) else { return };
    fond::set_reel(|r| r.actif = false);
    change(on, fond::Change { path: Some(p), ..Default::default() });
}
```

### [FRM-09] Dossier du diaporama

Choisit le dossier et montre une première image.

`crates/shade-win/src/bureau/forms.rs` ligne 134

```rust
pub fn reel_folder() {
    let r = fond::reel();
    if let Some(d) = choose(true, std::path::Path::new(&r.dossier)) {
        fond::set_reel(|r| (r.dossier, r.derniere, r.actif) = (d, String::new(), true));
        std::thread::spawn(|| {
            if !fond::advance() {
                sys::alert("Ce dossier ne contient aucune image utilisable en fond d’écran.");
                fond::set_reel(|r| r.actif = false);
            }
        });
    }
}
```

### [FRM-10] Dossier des captures

Choix du dossier où les images sont enregistrées.

`crates/shade-win/src/bureau/forms.rs` ligne 148

```rust
pub fn snip_folder() {
    let now = crate::capture::folder().unwrap_or_default();
    if let Some(d) = choose(true, &now) {
        look::change(|c| c.captures.dossier = d);
    }
}
```


## CCO

Centre de commande

### [CCO-01] Interrupteurs

Réglages à deux états du centre de commande.

`crates/shade-win/src/reglages/pages.rs` ligne 25

```rust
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
…
```

### [CCO-02] Curseurs

Réglages chiffrés, avec bornes, pas et unité.

`crates/shade-win/src/reglages/pages.rs` ligne 59

```rust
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
```

### [CCO-03] Listes

Réglages à choisir dans un menu.

`crates/shade-win/src/reglages/pages.rs` ligne 89

```rust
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
…
```

### [CCO-04] Boutons

Actions et saisies ouvertes depuis le centre de commande.

`crates/shade-win/src/reglages/pages.rs` ligne 105

```rust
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
…
```

### [CCO-05] Éléments d’une ligne

Interrupteur, curseur, liste, bouton ou couleurs.

`crates/shade-win/src/reglages/pages.rs` ligne 148

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Ctl {
    Switch(bool, Cmd),
    Slider(f32, Knob),
    Pick(String, Cmd),
    Push(String, Cmd),
    Colors(Vec<(String, Cmd)>, String, bool),
}
```

### [CCO-06] État des réglages

Lecture des trois fichiers de réglages et de l’état des parties.

`crates/shade-win/src/reglages/pages.rs` ligne 182

```rust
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
…
```

### [CCO-07] Pages

Contenu de chaque page, construit à partir de l’état.

`crates/shade-win/src/reglages/pages.rs` ligne 242

```rust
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
…
```

### [CCO-08] Ouverture

Une seule fenêtre, sur son propre fil. Une seconde demande la ramène devant.

`crates/shade-win/src/reglages/mod.rs` ligne 45

```rust
pub fn open() {
    open_at(usize::MAX);
}
```

### [CCO-09] Fenêtre

Création, icône et boucle des messages.

`crates/shade-win/src/reglages/mod.rs` ligne 130

```rust
fn run() -> Option<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: GetModuleHandleW(None).ok()?.into(),
            lpszClassName: CLASS,
            hIcon: sys::icon(true),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);
…
```

### [CCO-10] Messages

Souris, clavier et changements venus des autres parties.

`crates/shade-win/src/reglages/mod.rs` ligne 176

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let cmd = match m {
        WM_LBUTTONDOWN => with(|c| c.down(at)).flatten(),
        WM_LBUTTONUP => with(|c| c.up(at)).flatten(),
        WM_MOUSEMOVE => {
            with(|c| c.motion(at));
            None
        }
        WM_MOUSEWHEEL => {
            with(|c| c.roll(-((w.0 >> 16) as i16 as f32) / 120.0 * 64.0));
            None
…
```

### [CCO-11] Exécution

Applique une commande, hors de l’accès à la fenêtre.

`crates/shade-win/src/reglages/mod.rs` ligne 229

```rust
fn obey(h: HWND, c: Cmd) {
    match c {
        Cmd::Page(n) => {
            with(|c| c.turn_to(n));
        }
        Cmd::Close => {
            let _ = unsafe { DestroyWindow(h) };
        }
        Cmd::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Cmd::Flip(f) => flip(f),
…
```

### [CCO-12] Réglages de l’explorateur

Écrit le fichier puis prévient les fenêtres ouvertes.

`crates/shade-win/src/reglages/mod.rs` ligne 332

```rust
fn prefs(f: impl FnOnce(&mut FilesConfig)) {
    let Some(p) = sys::config_path().map(|p| p.with_file_name("fichiers.json")) else { return };
    let mut c = FilesConfig::load(&p);
    f(&mut c);
    match c.save(&p) {
        Ok(_) => bus::tell(bus::PREFS),
        Err(e) => sys::alert(&e.to_string()),
    }
}
```

### [CCO-13] Choix dans une liste

Menu placé sous le bouton.

`crates/shade-win/src/reglages/mod.rs` ligne 343

```rust
fn choose(l: List, cmd: Cmd) {
    let at = with(|c| {
        let b = c.spots.iter().find(|s| s.cmd == cmd).map(|s| s.at).unwrap_or_default();
        Place::Below(c.panel.at[0] + (b.x + b.w) as i32, c.panel.at[1] + (b.y + b.h + 4.0 * c.k) as i32)
    })
    .unwrap_or(Place::Cursor);
    let c = look::config();
    match l {
        List::Font | List::Face => {
            let now = if l == List::Font { &c.police } else { &c.interface };
            let own = [("Doto (pixel)", "doto"), ("DM Sans", "dmsans"), ("Source Sans 3", "sourcesans")].map(|(n, v)| (n.to_string(), v.to_string()));
            let mut all: Vec<(String, String)> = own.into();
…
```

### [CCO-14] Valeur d’un curseur

Écrit le réglage dans la partie concernée.

`crates/shade-win/src/reglages/mod.rs` ligne 483

```rust
fn write(k: Knob, v: f32) {
    match k {
        Knob::Hard => look::change(|c| c.verre.durete = v),
        Knob::Blur => look::change(|c| c.verre.flou = v),
        Knob::Radius => look::change(|c| c.verre.arrondi = v),
        Knob::Modules => look::change(|c| c.taille = v),
        Knob::Bar => dock::app::send(Act::Size(v)),
        Knob::Text => prefs(|c| (c.texte, c.hauteur_ligne) = (v, (v / 0.44).round())),
        Knob::Icons => prefs(|c| c.taille_icones = v),
    }
}
```

### [CCO-15] Taille

Fenêtre centrée, limitée à la place libre de l’écran.

`crates/shade-win/src/reglages/mod.rs` ligne 529

```rust
fn fit(&mut self, middle: bool) {
    let m = self.monitor.work;
    let w = ((WIDE * self.k) as i32).min(m.right - m.left - 16);
    let h = ((TALL * self.k) as i32).min(m.bottom - m.top - 16);
    let [x, y, ..] = self.panel.at;
    let (x, y) = if middle { ((m.left + m.right - w) / 2, (m.top + m.bottom - h) / 2) } else { (x, y) };
    self.panel.at = [x.clamp(m.left - w / 2, m.right - w / 2), y.clamp(m.top, (m.bottom - 60).max(m.top)), w, h];
}
```

### [CCO-16] Changement d’écran

Reprend l’échelle et le verre de l’écran d’arrivée.

`crates/shade-win/src/reglages/mod.rs` ligne 548

```rust
fn settle(&mut self) {
    let [x, y, w, h] = self.panel.at;
    let all = screen::monitors();
    let Some(m) = all.iter().find(|m| m.contains(x + w / 2, y + h / 2)).or(all.first()) else { return };
    if m.name != self.monitor.name || m.dpi != self.k || m.rect != self.monitor.rect {
        self.monitor = m.clone();
        self.k = m.dpi;
        self.fit(false);
        self.reglass();
    }
    self.draw();
}
```

### [CCO-17] Relecture

Reprend les réglages changés ailleurs, sauf pendant un glissement.

`crates/shade-win/src/reglages/mod.rs` ligne 562

```rust
fn reread(&mut self) {
    if matches!(self.hold, Some(Hold::Slide(..))) || self.due.is_some() {
        return;
    }
    self.state = State::read();
    let fresh = police::refresh(&mut self.brush);
    if self.state.cfg.verre != self.glass || fresh {
        self.reglass();
    }
    self.sections = self.state.page(self.page);
    self.draw();
}
```

### [CCO-18] Envoi différé

Limite les écritures pendant qu’un curseur bouge.

`crates/shade-win/src/reglages/mod.rs` ligne 614

```rust
fn flush(&mut self) {
    let _ = unsafe { KillTimer(Some(self.panel.hwnd), 2) };
    if let Some(k) = self.due.take() {
        write(k, *self.state.knob(k));
        self.sent = Instant::now();
        if matches!(k, Knob::Hard | Knob::Blur | Knob::Radius) {
            self.reglass();
            self.draw();
        }
    }
}
```

### [CCO-19] Souris

Curseurs, défilement, déplacement de la fenêtre et clics.

`crates/shade-win/src/reglages/mod.rs` ligne 627

```rust
fn down(&mut self, p: (f32, f32)) -> Option<Cmd> {
    self.focus = None;
    let spot = self.under(p).cloned();
    let hold = match spot {
        Some(Spot { cmd: Cmd::Slide(k), at, .. }) => Some(Hold::Slide(k, at)),
        Some(_) => None,
        None if p.0 > self.panel.at[2] as f32 - 16.0 * self.k && self.view().has(p.0, p.1) => Some(Hold::Bar(p.1, self.scroll)),
        None => Some(Hold::Move(cursor(), self.panel.at)),
    };
    self.hold = hold;
    if self.hold.is_some() {
        unsafe { SetCapture(self.panel.hwnd) };
…
```

### [CCO-20] Clavier

Pages aux flèches, éléments avec Tab, action avec Espace ou Entrée, Échap pour fermer.

`crates/shade-win/src/reglages/mod.rs` ligne 688

```rust
fn key(&mut self, k: VIRTUAL_KEY) -> Option<Cmd> {
    let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
    let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
    let page = |n: usize| Some(Cmd::Page(n % PAGES.len()));
    match k {
        VK_ESCAPE => return Some(Cmd::Close),
        VK_TAB if ctrl => return page(self.page + if shift { PAGES.len() - 1 } else { 1 }),
        VK_TAB => {
            let all: Vec<Cmd> = self.spots.iter().filter(|s| !s.fixed).map(|s| s.cmd.clone()).collect();
            let n = all.len();
            if n > 0 {
                let now = self.focus.as_ref().and_then(|f| all.iter().position(|c| c == f));
…
```

### [CCO-21] Dessin

Volet des pages, titre et cartes défilantes.

`crates/shade-win/src/reglages/mod.rs` ligne 741

```rust
fn draw(&mut self) {
    let k = self.k;
    let at = self.panel.at;
    let skin = Skin { back: self.back.as_deref(), monitor: &self.monitor, glass: &self.glass, k, turn: self.turn };
    self.panel.begin(at, (self.glass.arrondi * k).min(28.0 * k), &skin);
    let view = self.view();
    let (ink, accent) = (self.ink, self.accent);
    let shade = Color { r: 255 - ink.r, g: 255 - ink.g, b: 255 - ink.b, a: 1.0 };
    let (f, b) = (&mut self.panel.frame, &mut self.brush);
    let (wide, tall) = (at[2] as f32, at[3] as f32);
    f.fill(Box2::new(0.0, 0.0, wide, tall), shade.alpha(0.3));
    f.fill(Box2::new(0.0, 0.0, SIDE * k, tall), shade.alpha(0.25));
…
```

### [CCO-22] Ligne

Libellé, note et éléments alignés à droite.

`crates/shade-win/src/reglages/mod.rs` ligne 836

```rust
fn line(&mut self, r: Box2, l: &pages::Line) {
    let (k, ink) = (self.k, self.ink);
    let first = self.spots.len();
    let mut x = r.x + r.w - 16.0 * k;
    let mid = r.y + r.h / 2.0;
    for c in l.ctl.iter().rev() {
        x = self.ctl(x, mid, c) - 10.0 * k;
    }
    self.spots[first..].reverse();
    let room = x - r.x - 20.0 * k;
    let t = self.b.elide(&l.label, 14.0 * k, false, room);
    self.f.text(self.b, r.x + 16.0 * k, if l.note.is_empty() { mid + 5.0 * k } else { mid - 3.0 * k }, 14.0 * k, &t, Align::Left, false, ink);
…
```

### [CCO-23] Élément

Dessin et zone cliquable de chaque élément.

`crates/shade-win/src/reglages/mod.rs` ligne 855

```rust
fn ctl(&mut self, right: f32, mid: f32, c: &Ctl) -> f32 {
    let (k, ink, accent) = (self.k, self.ink, self.accent);
    match c {
        Ctl::Switch(on, cmd) => {
            let r = Box2::new(right - 42.0 * k, mid - 12.0 * k, 42.0 * k, 24.0 * k);
            self.halo(r, 12.0 * k, cmd);
            let back = if *on { accent.alpha(if self.over(cmd) { 1.0 } else { 0.85 }) } else { ink.alpha(if self.over(cmd) { 0.3 } else { 0.2 }) };
            self.f.round(self.b, r, 12.0 * k, back);
            let x = if *on { r.x + r.w - 21.0 * k } else { r.x + 3.0 * k };
            let knob = if *on && accent.luminance() > 0.7 { Color::INK } else { Color::WHITE };
            self.f.round(self.b, Box2::new(x, r.y + 3.0 * k, 18.0 * k, 18.0 * k), 9.0 * k, knob);
            self.spot(r, cmd);
…
```

### [CCO-24] Page des fonds

Image de chaque écran, présentation et diaporama.

`crates/shade-win/src/reglages/pages.rs` ligne 292

```rust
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
…
```

### [CCO-25] Page Captures

Réglages de la touche, de la retouche et du dossier.

`crates/shade-win/src/reglages/pages.rs` ligne 463

```rust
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
…
```


## CPG

Compagnon (shade-core)

### [CPG-01] Pose

Les seize poses du compagnon et leur planche : ombre, corps, accessoires, paupières, puis les mains levées des poses au clavier.

`crates/shade-core/src/buddy.rs` ligne 12

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Salut,
    Lit,
    Code,
    Idee,
    Cherche,
    Note,
    Dort,
    Fete,
    Alerte,
    Nuage,
…
```

### [CPG-02] Humeur

Choisit la pose et le texte : d’abord la session de Claude Code la plus importante, sinon copie, musique, nuit ou repos.

`crates/shade-core/src/buddy.rs` ligne 81

```rust
pub fn mood(d: &Snapshot) -> (Pose, &'static str, String) {
    if let Remote::Ready(u) = &d.usage
        && let Some(s) = u.top(d.clock)
    {
        let (p, t) = work(s, d.clock);
        return (p, t, s.nom.clone());
    }
    let (p, t) = rest(d);
    (p, t, String::new())
}
```

### [CPG-03] Mouvement

Décalage du corps et des accessoires, transparence et clignement pour une étape donnée, huit étapes par seconde.

`crates/shade-core/src/buddy.rs` ligne 140

```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sway {
    pub body: (i8, i8),
    pub plus: (i8, i8),
    pub glow: u8,
    pub blink: bool,
    pub hands: u8,
}
```

### [CPG-04] Images à la bonne taille

Une seule pose en mémoire, relue quand la pose ou la taille change.

`crates/shade-core/src/buddy.rs` ligne 193

```rust
pub struct Sprites {
    pub pose: Pose,
    pub size: u32,
    pub layers: [Option<Pixmap>; 6],
}
```

### [CPG-05] Réduction

Moyenne des points de la planche, pour garder un dessin net à toute taille.

`crates/shade-core/src/buddy.rs` ligne 232

```rust
fn shrink(sheet: &Pixmap, left: u32, size: u32) -> Option<Pixmap> {
    let mut out = Pixmap::new(size, size)?;
    let (src, wide) = (sheet.data(), sheet.width() as usize);
    if left + CELL > sheet.width() {
        return None;
    }
    let k = CELL as f32 / size as f32;
    let span = |i: u32| {
        let (a, b) = (i as f32 * k, ((i + 1) as f32 * k).min(CELL as f32));
        (a as u32..(b.ceil() as u32).min(CELL)).map(move |p| (p, (b.min(p as f32 + 1.0) - a.max(p as f32)).max(0.0)))
    };
    let mut any = false;
…
```

### [CPG-06] Dessin du compagnon

Superpose les couches, avec les paupières quand il cligne.

`crates/shade-core/src/buddy.rs` ligne 206

```rust
pub fn draw(&self, c: &mut Canvas, x: f32, y: f32, w: Sway) {
    let of = CELL as f32;
    for (p, off, glow) in [(&self.layers[0], (0, 0), 255), (&self.layers[1], w.body, 255), (&self.layers[2], w.plus, w.glow)] {
        if let Some(p) = p {
            c.sprite(p, x, y, off, of, glow);
        }
    }
    for (i, p) in self.layers[4..].iter().enumerate() {
        if let Some(p) = p.as_ref().filter(|_| w.hands >> i & 1 == 1) {
            c.sprite(p, x, y, w.body, of, 255);
        }
    }
…
```


## VIS

Visionneuse d’images (shade-core)

### [VIS-01] Image en mémoire

Points en couleurs prémultipliées, au format des fenêtres.

`crates/shade-core/src/viewer.rs` ligne 5

```rust
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Picture {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u32>,
}
```

### [VIS-02] Moitié

Image réduite de moitié, en moyennant quatre points.

`crates/shade-core/src/viewer.rs` ligne 18

```rust
pub fn half(&self) -> Self {
    let (w, h) = ((self.w / 2).max(1), (self.h / 2).max(1));
    let mut px = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let (a, b) = ((y * 2).min(self.h - 1), (y * 2 + 1).min(self.h - 1));
        for x in 0..w {
            let (l, r) = ((x * 2).min(self.w - 1), (x * 2 + 1).min(self.w - 1));
            let p = [(l, a), (r, a), (l, b), (r, b)].map(|(x, y)| self.px[(y * self.w + x) as usize]);
            let two = |s: u32| (p.iter().map(|p| p >> s & 0xFF).sum::<u32>() + 2) / 4;
            px.push(two(24) << 24 | two(16) << 16 | two(8) << 8 | two(0));
        }
    }
…
```

### [VIS-03] Image affichée

L’image et ses réductions successives, calculées au premier besoin.

`crates/shade-core/src/viewer.rs` ligne 35

```rust
#[derive(Debug, Clone, Default)]
pub struct Shown {
    levels: Vec<Picture>,
}
```

### [VIS-04] Rendu

Dessine la partie visible, tournée et à l’échelle, sur plusieurs fils si elle est grande. Points nets au-delà de 400 %.

`crates/shade-core/src/viewer.rs` ligne 59

```rust
pub fn draw(&mut self, f: &mut Frame, area: Box2, dest: Box2, turn: u8) {
    let (w, h) = self.size();
    let side = if turn.is_multiple_of(2) { w } else { h };
    if side == 0 || dest.w < 0.5 || dest.h < 0.5 {
        return;
    }
    let Some(p) = self.level(dest.w / side as f32) else { return };
    let hit = area.meet(dest).meet(Box2::new(0.0, 0.0, f.w as f32, f.h as f32));
    let (x0, x1) = (hit.x.round() as i32, (hit.x + hit.w).round() as i32);
    let (y0, y1) = (hit.y.round() as i32, (hit.y + hit.h).round() as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
…
```

### [VIS-05] Lissage

Mélange les quatre points voisins.

`crates/shade-core/src/viewer.rs` ligne 113

```rust
fn smooth(p: &Picture, u: f32, v: f32) -> u32 {
    let (x, y) = ((u * p.w as f32 - 0.5).clamp(0.0, p.w as f32 - 1.0), (v * p.h as f32 - 0.5).clamp(0.0, p.h as f32 - 1.0));
    let (l, t) = (x as u32, y as u32);
    let (fx, fy) = (((x - l as f32) * 256.0) as u32, ((y - t as f32) * 256.0) as u32);
    let (r, b) = ((l + 1).min(p.w - 1), (t + 1).min(p.h - 1));
    let at = |x: u32, y: u32| p.px[(y * p.w + x) as usize];
    if fx | fy == 0 {
        return at(l, t);
    }
    let mix = |a: u32, b: u32, k: u32| {
        let two = |m: u32| ((a & m) * (256 - k) + (b & m) * k) >> 8 & m;
        let hi = (((a >> 8 & 0x00FF_00FF) * (256 - k) + (b >> 8 & 0x00FF_00FF) * k) >> 8 & 0x00FF_00FF) << 8;
…
```

### [VIS-06] Vue

Zoom, déplacement et rotation dans la place disponible.

`crates/shade-core/src/viewer.rs` ligne 140

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub size: (f32, f32),
    pub room: (f32, f32),
    pub turn: u8,
    pub zoom: f32,
    pub at: (f32, f32),
    pub fit: bool,
}
```

### [VIS-07] Limites

Ajuste à la fenêtre si demandé, et garde l’image dans le cadre.

`crates/shade-core/src/viewer.rs` ligne 167

```rust
pub fn settle(&mut self) {
    if self.fit {
        (self.zoom, self.at) = (self.whole(), (0.0, 0.0));
    }
    let (w, h) = self.turned();
    let slack = |side: f32, room: f32| ((side * self.zoom - room) / 2.0).max(0.0);
    let (x, y) = (slack(w, self.room.0), slack(h, self.room.1));
    self.at = (self.at.0.clamp(-x, x), self.at.1.clamp(-y, y));
}
```

### [VIS-08] Zoom sous la souris

Le point visé reste en place. La molette s’arrête à la taille ajustée et à 100 %.

`crates/shade-core/src/viewer.rs` ligne 184

```rust
pub fn zoom_to(&mut self, zoom: f32, spot: (f32, f32)) {
    let zoom = zoom.clamp(self.whole().min(ZOOMS.0), ZOOMS.1);
    let k = zoom / self.zoom;
    let from = |s: f32, room: f32, at: f32| (s - room / 2.0) - ((s - room / 2.0) - at) * k;
    self.at = (from(spot.0, self.room.0, self.at.0), from(spot.1, self.room.1, self.at.1));
    (self.zoom, self.fit) = (zoom, false);
    self.settle();
}
```

### [VIS-09] Formats

Extensions ouvertes par la visionneuse.

`crates/shade-core/src/viewer.rs` ligne 215

```rust
pub fn viewable(name: &str) -> bool {
    let e = name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    matches!(
        e.as_str(),
        "jpg" | "jpeg" | "jpe" | "jfif" | "png" | "bmp" | "dib" | "gif" | "tif" | "tiff" | "webp" | "heic" | "heif" | "avif" | "ico" | "jxr" | "wdp" | "dds"
    )
}
```


## VIF

Visionneuse d’images

### [VIF-01] Image lue

Une ou plusieurs vues avec leur durée, taille d’origine, et si la lecture est complète.

`crates/shade-win/src/images/lire.rs` ligne 14

```rust
pub struct Loaded {
    pub frames: Vec<(Picture, u32)>,
    pub size: (u32, u32),
    pub whole: bool,
}
```

### [VIF-02] Sens de la photo

Traduit l’orientation notée par l’appareil photo.

`crates/shade-win/src/images/lire.rs` ligne 37

```rust
fn stand(turn: u32) -> WICBitmapTransformOptions {
    match turn {
        2 => WICBitmapTransformFlipHorizontal,
        3 => WICBitmapTransformRotate180,
        4 => WICBitmapTransformFlipVertical,
        5 => WICBitmapTransformOptions(WICBitmapTransformRotate90.0 | WICBitmapTransformFlipVertical.0),
        6 => WICBitmapTransformRotate90,
        7 => WICBitmapTransformOptions(WICBitmapTransformRotate90.0 | WICBitmapTransformFlipHorizontal.0),
        8 => WICBitmapTransformRotate270,
        _ => WICBitmapTransformRotate0,
    }
}
```

### [VIF-03] Lecture

Lit une image avec les outils de Windows, d’abord à la taille de la fenêtre.

`crates/shade-win/src/images/lire.rs` ligne 71

```rust
pub fn read(p: &Path, room: Option<(u32, u32)>) -> Result<Loaded> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let d = f.CreateDecoderFromFilename(&HSTRING::from(p.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let count = d.GetFrameCount()?;
        if d.GetContainerFormat()? == GUID_ContainerFormatGif
            && count > 1
            && let Some(l) = reel(&f, &d, count)
        {
            return Ok(l);
        }
        let ico = d.GetContainerFormat()? == GUID_ContainerFormatIco;
…
```

### [VIF-04] GIF animé

Compose chaque vue en respectant les zones et les effacements.

`crates/shade-win/src/images/lire.rs` ligne 110

```rust
fn reel(f: &IWICImagingFactory, d: &IWICBitmapDecoder, count: u32) -> Option<Loaded> {
    unsafe {
        let q = d.GetMetadataQueryReader().ok()?;
        let (w, h) = (number(&q, w!("/logscrdesc/Width"))?, number(&q, w!("/logscrdesc/Height"))?);
        let n = (REEL / (w as u64 * h as u64).max(1)).min(count as u64) as u32;
        if n < 2 {
            return None;
        }
        let mut base = vec![0u32; w as usize * h as usize];
        let mut frames = Vec::new();
        for i in 0..n {
            let fr = d.GetFrame(i).ok()?;
…
```

### [VIF-05] Ouverture

Une seule fenêtre, sur son propre fil. Une nouvelle image la réutilise.

`crates/shade-win/src/images/mod.rs` ligne 49

```rust
pub fn open(p: PathBuf, all: Vec<PathBuf>) {
    match WINDOW.compare_exchange(0, ALONE, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => {
            std::thread::spawn(move || {
                if let Err(e) = run((p, all)) {
                    sys::alert(&format!("La visionneuse n’a pas pu s’ouvrir.\n\n{e}"));
                }
                WINDOW.store(0, Ordering::SeqCst);
                host::ended();
            });
        }
        Err(h) if h != ALONE => {
…
```

### [VIF-06] Images du dossier

Images voisines dans l’ordre naturel, quand l’explorateur n’a pas donné les siennes.

`crates/shade-win/src/images/mod.rs` ligne 172

```rust
fn siblings(p: &Path) -> Vec<PathBuf> {
    let name = |p: &PathBuf| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut v: Vec<PathBuf> =
        p.parent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| accepts(p)).collect();
    v.sort_by(|a, b| natural(&name(a), &name(b)));
    v
}
```

### [VIF-07] Lecteur

Fil qui lit les images demandées.

`crates/shade-win/src/images/mod.rs` ligne 181

```rust
fn worker(hwnd: isize, rx: Receiver<Ask>, tx: Sender<Reply>) {
    let _ = unsafe { OleInitialize(None) };
    while let Ok(a) = rx.recv() {
        let data = lire::read(&a.path, a.room).map_err(|e| e.message());
        if tx.send(Reply { path: a.path, data }).is_err() || !bus::post(hwnd, NEWS, 0, 0) {
            return;
        }
    }
}
```

### [VIF-08] Fenêtre

Création sur l’écran de la souris et boucle des messages.

`crates/shade-win/src/images/mod.rs` ligne 192

```rust
fn run(first: Call) -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        OleInitialize(None)?;
        let inst = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            hIcon: sys::icon(true),
            hIconSm: sys::icon(false),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
…
```

### [VIF-09] Messages

Souris, clavier, écran et changements de réglages.

`crates/shade-win/src/images/mod.rs` ligne 274

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let hit = match m {
        WM_NCCALCSIZE if w.0 != 0 => {
            if unsafe { IsZoomed(h) }.as_bool() {
                let p = unsafe { &mut *(l.0 as *mut NCCALCSIZE_PARAMS) };
                let d = unsafe { GetDpiForWindow(h) };
                let e = unsafe { GetSystemMetricsForDpi(SM_CXFRAME, d) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, d) };
                p.rgrc[0].left += e;
                p.rgrc[0].right -= e;
                p.rgrc[0].top += e;
                p.rgrc[0].bottom -= e;
…
```

### [VIF-10] Actions

Boutons et touches qui agissent sur la fenêtre ou le fichier.

`crates/shade-win/src/images/mod.rs` ligne 383

```rust
fn press(h: HWND, x: Hit, mouse: bool) {
    match x {
        Hit::Close => {
            let _ = unsafe { DestroyWindow(h) };
        }
        Hit::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Hit::Grow => {
            let _ = unsafe { ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }) };
        }
        Hit::Full => full(h),
…
```

### [VIF-11] Plein écran

Couvre l’écran, puis rend sa place à la fenêtre.

`crates/shade-win/src/images/mod.rs` ligne 413

```rust
fn full(h: HWND) {
    let Some(old) = with(|a| a.full.take()) else { return };
    unsafe {
        let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
        match old {
            Some(p) => {
                SetWindowLongPtrW(h, GWL_STYLE, (style | WS_OVERLAPPEDWINDOW.0) as isize);
                let _ = SetWindowPlacement(h, &p);
                let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
            }
            None => {
                let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
…
```

### [VIF-12] Menu

Copier, renommer, diaporama, fond d’écran, impression et propriétés.

`crates/shade-win/src/images/mod.rs` ligne 442

```rust
fn options(h: HWND, mouse: bool) {
    let Some((Some(p), play, at)) = with(|a| {
        let b = a.hits.iter().find(|x| x.1 == Hit::Menu).map(|x| x.0).unwrap_or_default();
        (a.path(), a.play, (b.x + b.w / 2.0, b.y))
    }) else {
        return;
    };
    let one = [p.clone()];
    let mut v = vec![
        Row::new("Copier\tCtrl+C", Act::Copy).icon(icons::COPY),
        Row::new("Renommer…\tF2", Act::Rename).icon(icons::PENCIL),
        Row::new("Diaporama\tF5", Act::Play).icon(icons::PLAY).check(play),
…
```

### [VIF-13] Place

Zone de l’image, sous la barre de titre.

`crates/shade-win/src/images/mod.rs` ligne 571

```rust
fn room(&self) -> Box2 {
    let (w, h) = (self.frame.w as f32, self.frame.h as f32);
    if self.full.is_some() { Box2::new(0.0, 0.0, w, h) } else { Box2::new(0.0, TOP * self.k, w, (h - TOP * self.k).max(1.0)) }
}
```

### [VIF-14] Liste

Prend l’ordre donné par l’explorateur, ou lit le dossier.

`crates/shade-win/src/images/mod.rs` ligne 592

```rust
fn show(&mut self, (p, all): Call) {
    let all = if all.len() > 1 { all } else { siblings(&p) };
    self.at = all.iter().position(|x| *x == p).unwrap_or(0);
    self.all = if all.contains(&p) { all } else { vec![p] };
    self.kept.clear();
    self.turn_to(self.at);
}
```

### [VIF-15] Détail

Relit l’image en entier quand le zoom le demande.

`crates/shade-win/src/images/mod.rs` ligne 647

```rust
fn refine(&mut self) {
    self.dirty();
    let Some(k) = self.path().and_then(|p| self.kept.iter().find(|k| k.path == p)) else { return };
    let have = k.frames.first().map_or(0, |f| f.0.size().0) as f32;
    if !k.whole && k.size.0 as f32 * self.view.zoom > have * 1.02 {
        let p = k.path.clone();
        self.fetch(p, true);
    }
}
```

### [VIF-16] Fichier disparu

Passe à l’image suivante après une suppression.

`crates/shade-win/src/images/mod.rs` ligne 679

```rust
fn prune(&mut self) {
    let Some(p) = self.path().filter(|p| !p.exists()) else { return };
    self.all.retain(|x| *x != p);
    self.kept.retain(|k| k.path != p);
    if self.all.is_empty() {
        let _ = unsafe { PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        return;
    }
    self.turn_to(self.at.min(self.all.len() - 1));
}
```

### [VIF-17] Clavier

Raccourcis de la visionneuse.

`crates/shade-win/src/images/mod.rs` ligne 721

```rust
fn key(&mut self, k: VIRTUAL_KEY) -> Option<Hit> {
    let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
    let (ctrl, shift) = (down(VK_CONTROL), down(VK_SHIFT));
    let n = self.all.len();
    match k {
        VK_ESCAPE if self.full.is_some() => return Some(Hit::Full),
        VK_ESCAPE => return Some(Hit::Close),
        VK_F11 | VK_F => return Some(Hit::Full),
        VK_LEFT | VK_PRIOR | VK_BACK => return Some(Hit::Prev),
        VK_RIGHT | VK_NEXT | VK_SPACE => return Some(Hit::Next),
        VK_HOME if n > 0 => self.turn_to(0),
        VK_END if n > 0 => self.turn_to(n - 1),
…
```

### [VIF-18] Déplacement

Glisse l’image sous la souris.

`crates/shade-win/src/images/mod.rs` ligne 790

```rust
fn down(&mut self, p: (f32, f32)) -> Option<Hit> {
    if self.under(p).is_none() {
        self.press = Some((p, self.view.at));
        unsafe { SetCapture(self.hwnd) };
    }
    None
}
```

### [VIF-19] Dessin

Verre, image, titre et barre d’outils.

`crates/shade-win/src/images/mod.rs` ligne 855

```rust
fn draw(&mut self) {
    self.fill();
    if self.full.is_none() {
        let big = unsafe { IsZoomed(self.hwnd) }.as_bool();
        let r = if big { 0.0 } else { self.glass.arrondi.min(32.0) * self.k };
        self.frame.outline(r, if big { 0.0 } else { 1.0 }, self.ink.alpha(0.2));
    }
}
```


## LEC

Lecteur (shade-core)

### [LEC-01] Vidéo ou son

Reconnu à l’extension du fichier.

`crates/shade-core/src/player.rs` ligne 9

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Audio,
    Video,
}
```

### [LEC-02] Fichier .ts

Une vidéo commence par l’octet 0x47. Sinon, c’est du TypeScript.

`crates/shade-core/src/player.rs` ligne 28

```rust
pub fn stream(name: &str, head: &[u8]) -> bool {
    !extension(name).eq_ignore_ascii_case("ts") || head.first() == Some(&0x47)
}
```

### [LEC-03] Durée affichée

Minutes et secondes, avec les heures si besoin.

`crates/shade-core/src/player.rs` ligne 33

```rust
pub fn clock(s: f64) -> String {
    let s = if s.is_finite() { s.max(0.0) as u64 } else { 0 };
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
```

### [LEC-04] Réglages du lecteur

Volume et son coupé, dans lecteur.json. Aucun historique de lecture.

`crates/shade-core/src/player.rs` ligne 40

```rust
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    pub volume: f32,
    pub muet: bool,
    pub reprise: bool,
}
```

### [LEC-05] Place sur une barre

Entre 0 et 1.

`crates/shade-core/src/player.rs` ligne 151

```rust
pub fn part(b: Box2, x: f32) -> f32 {
    ((x - b.x) / b.w.max(1.0)).clamp(0.0, 1.0)
}
```

### [LEC-06] Coins arrondis

Masque des commandes en plein écran.

`crates/shade-core/src/player.rs` ligne 156

```rust
pub fn corner(w: i32, h: i32, r: f32, alpha: f32) -> Vec<u8> {
    let (fw, fh) = (w as f32, h as f32);
    let edge = |v: f32, size: f32| (r - v).max(v - (size - r)).max(0.0);
    let mut out = Vec::with_capacity((w.max(0) * h.max(0)) as usize);
    for y in 0..h {
        let dy = edge(y as f32 + 0.5, fh);
        for x in 0..w {
            let d = edge(x as f32 + 0.5, fw).hypot(dy);
            out.push(((r - d + 0.5).clamp(0.0, 1.0) * alpha * 255.0) as u8);
        }
    }
    out
…
```

### [LEC-07] Vidéos en cours

Fichier reprises.json, écrit seulement si l’option est activée.

`crates/shade-core/src/player.rs` ligne 67

```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Marks(pub Vec<Mark>);
```

### [LEC-08] Moment à retenir

Vidéos de deux minutes ou plus, ni au tout début ni à la fin. Cent au plus.

`crates/shade-core/src/player.rs` ligne 92

```rust
pub fn note(&mut self, file: &str, time: f64, length: f64) {
    self.0.retain(|m| m.fichier != file);
    if length >= 120.0 && time >= 20.0 && time < length * 0.95 {
        self.0.insert(0, Mark { fichier: file.into(), temps: (time * 10.0).round() / 10.0 });
    }
    self.0.truncate(100);
}
```

### [LEC-09] Types proposés à Windows

Sans « ts », partagé avec TypeScript.

`crates/shade-core/src/player.rs` ligne 102

```rust
pub const CLAIMED: [(&str, Kind); 21] = [
    ("mp4", Kind::Video),
    ("mkv", Kind::Video),
    ("avi", Kind::Video),
    ("mov", Kind::Video),
    ("webm", Kind::Video),
    ("wmv", Kind::Video),
    ("flv", Kind::Video),
    ("m4v", Kind::Video),
    ("mpg", Kind::Video),
    ("mpeg", Kind::Video),
    ("m2ts", Kind::Video),
…
```

### [LEC-10] Définition

Nom courant d’une taille d’image : 720p, 1080p, 2K, 4K, 8K. Vaut aussi à la verticale.

`crates/shade-core/src/player.rs` ligne 127

```rust
pub fn quality(w: u32, h: u32) -> String {
    let (long, short) = (w.max(h), w.min(h));
    match long {
        0 => String::new(),
        7680.. => "8K".into(),
        6000.. => "6K".into(),
        5120.. => "5K".into(),
        3840.. => "4K".into(),
        2560.. => "2K (1440p)".into(),
        2048.. => "2K".into(),
        1920.. => "1080p".into(),
        1280 => "720p".into(),
…
```

### [LEC-11] Cadence

Images par seconde, depuis la valeur de Windows en millièmes.

`crates/shade-core/src/player.rs` ligne 144

```rust
pub fn cadence(thousandths: u32) -> String {
    let t = format!("{:.2}", thousandths as f64 / 1000.0);
    let t = t.trim_end_matches('0').trim_end_matches('.').replace('.', ",");
    if thousandths == 0 { String::new() } else { format!("{t} images/s") }
}
```


## SST

Sous-titres (shade-core)

### [SST-01] Une réplique

Début et fin en secondes.

`crates/shade-core/src/subs.rs` ligne 1

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub from: f64,
    pub to: f64,
    pub text: String,
}
```

### [SST-02] Encodage d’un fichier

UTF-8, UTF-16 ou Windows-1252.

`crates/shade-core/src/subs.rs` ligne 9

```rust
pub fn decode(b: &[u8]) -> String {
    let wide = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b.as_chunks::<2>().0.iter().map(|c| f(*c)).collect::<Vec<_>>());
    match b {
        [0xEF, 0xBB, 0xBF, r @ ..] => String::from_utf8_lossy(r).into_owned(),
        [0xFF, 0xFE, r @ ..] => wide(r, u16::from_le_bytes),
        [0xFE, 0xFF, r @ ..] => wide(r, u16::from_be_bytes),
        _ => match std::str::from_utf8(b) {
            Ok(t) => t.into(),
            Err(_) => b.iter().map(|c| latin(*c)).collect(),
        },
    }
}
```

### [SST-03] Moment écrit dans un fichier

Heures facultatives, virgule ou point.

`crates/shade-core/src/subs.rs` ligne 31

```rust
fn moment(t: &str) -> Option<f64> {
    let t = t.trim().replace(',', ".");
    let mut s = 0.0;
    for p in t.split(':') {
        s = s * 60.0 + p.trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)?;
    }
    Some(s)
}
```

### [SST-04] Lecture SRT et VTT

Les balises de mise en forme sont retirées.

`crates/shade-core/src/subs.rs` ligne 56

```rust
pub fn parse(t: &str) -> Vec<Line> {
    let mut v: Vec<Line> = Vec::new();
    let mut open: Option<Line> = None;
    let close = |l: Option<Line>, v: &mut Vec<Line>| {
        if let Some(mut l) = l {
            l.text = plain(l.text.trim_end());
            if !l.text.trim().is_empty() && l.to > l.from {
                v.push(l);
            }
        }
    };
    for l in t.lines() {
…
```

### [SST-05] Répliques à un moment

Plusieurs peuvent se chevaucher.

`crates/shade-core/src/subs.rs` ligne 87

```rust
pub fn at(v: &[Line], t: f64) -> String {
    let n = v.partition_point(|l| l.from <= t);
    v[n.saturating_sub(12)..n].iter().filter(|l| l.to > t).map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n")
}
```

### [SST-06] Sous-titres d’une vidéo

Même nom que la vidéo, langue facultative : « film.fr.srt ».

`crates/shade-core/src/subs.rs` ligne 93

```rust
pub fn belongs(film: &str, sub: &str) -> Option<String> {
    let (stem, ext) = sub.rsplit_once('.')?;
    if !["srt", "vtt"].iter().any(|e| ext.eq_ignore_ascii_case(e)) {
        return None;
    }
    let own = film.rsplit_once('.').map_or(film, |f| f.0).to_lowercase();
    let rest = stem.to_lowercase();
    let rest = rest.strip_prefix(&own)?;
    match rest.trim_start_matches(['.', '_', '-', ' ']) {
        "" => Some("Sous-titres".into()),
        _ if !rest.starts_with(['.', '_', '-', ' ']) => None,
        "fr" | "fre" | "fra" | "french" => Some("Français".into()),
…
```

### [SST-07] Contour du texte

Épaissit le texte pour le détacher de l’image.

`crates/shade-core/src/subs.rs` ligne 111

```rust
pub fn halo(cover: &[u8], w: usize, h: usize, r: usize) -> Vec<u8> {
    let run = |src: &[u8], step: usize, len: usize, lines: usize, jump: usize| {
        let mut out = vec![0; src.len()];
        for l in 0..lines {
            for i in 0..len {
                let (a, b) = (i.saturating_sub(r), (i + r + 1).min(len));
                out[l * jump + i * step] = (a..b).map(|j| src[l * jump + j * step]).max().unwrap_or(0);
            }
        }
        out
    };
    if w * h != cover.len() || w == 0 {
…
```


## LCT

Lecteur vidéo et audio

### [LCT-01] État de la lecture

Commun aux deux moteurs.

`crates/shade-win/src/lecteur/moteur.rs` ligne 1

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    Loading,
    Playing,
    Paused,
    Ended,
    Failed(u32),
}
```

### [LCT-02] Moteur

Ce que chaque moteur doit savoir faire.

`crates/shade-win/src/lecteur/moteur.rs` ligne 23

```rust
pub trait Engine {
    fn state(&self) -> State;
    fn play(&self, on: bool);
    fn time(&self) -> f64;
    fn length(&self) -> f64;
    fn seek(&self, s: f64);
    fn volume(&self, v: f32, mute: bool);
    fn rate(&self, r: f64);
    fn size(&self) -> Option<(u32, u32)>;
    fn shape(&self) -> Option<(f64, f64)>;
    fn fit(&self);
    fn tracks(&self) -> Tracks;
…
```

### [LCT-03] Fichiers acceptés

Fichiers acceptés.

`crates/shade-win/src/lecteur/mod.rs` ligne 67

```rust
pub fn accepts(p: &Path) -> bool {
    let Some(n) = p.file_name().map(|n| n.to_string_lossy()) else { return false };
    player::kind(&n).is_some() && {
        let mut head = [0; 1];
        !n.to_ascii_lowercase().ends_with(".ts") || std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut head)).is_ok_and(|()| player::stream(&n, &head))
    }
}
```

### [LCT-04] Ouverture

Le lecteur est un processus à part : un décodeur qui plante n’emporte pas la barre.

`crates/shade-win/src/lecteur/mod.rs` ligne 81

```rust
pub fn open(p: &Path) {
    let r = std::env::current_exe().and_then(|e| std::process::Command::new(e).arg(ORDER).arg(p).spawn());
    if let Err(e) = r {
        sys::alert(&format!("Le lecteur n’a pas pu s’ouvrir.\n\n{e}"));
    }
}
```

### [LCT-05] Ce que montrent les commandes

Ce que montrent les commandes.

`crates/shade-win/src/lecteur/mod.rs` ligne 133

```rust
struct Shown {
    time: f64,
    length: f64,
    playing: bool,
    volume: f32,
    mute: bool,
    full: bool,
    hot: Option<Hit>,
    near: bool,
    more: bool,
    ink: Color,
    accent: Color,
…
```

### [LCT-06] Fichiers du même genre

Voisins du fichier ouvert, dans l’ordre des noms.

`crates/shade-win/src/lecteur/mod.rs` ligne 213

```rust
fn siblings(p: &Path) -> Vec<PathBuf> {
    let name = |p: &PathBuf| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut v: Vec<PathBuf> = p
        .parent()
        .and_then(|d| std::fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|x| x == p || genre(x) == genre(p) && accepts(x))
        .collect();
    v.sort_by(|a, b| natural(&name(a), &name(b)));
…
```

### [LCT-07] Une seule fenêtre

Un second fichier s’ouvre dans le lecteur déjà ouvert.

`crates/shade-win/src/lecteur/mod.rs` ligne 229

```rust
pub fn main(path: Option<PathBuf>) {
    let Some(path) = path else { return };
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    if let Ok(h) = unsafe { FindWindowW(CLASS, None) } {
        let t: Vec<u16> = path.to_string_lossy().encode_utf16().collect();
        let d = COPYDATASTRUCT { dwData: 1, cbData: (t.len() * 2) as u32, lpData: t.as_ptr() as *mut _ };
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
            SendMessageW(h, WM_COPYDATA, None, Some(LPARAM(&raw const d as isize)));
        }
…
```

### [LCT-08] Messages de la fenêtre

Messages de la fenêtre.

`crates/shade-win/src/lecteur/mod.rs` ligne 372

```rust
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let at = (l.0 as i16 as f32, (l.0 >> 16) as i16 as f32);
    let hit = match m {
        WM_NCCALCSIZE if w.0 != 0 => {
            if unsafe { IsZoomed(h) }.as_bool() {
                let p = unsafe { &mut *(l.0 as *mut NCCALCSIZE_PARAMS) };
                let d = unsafe { GetDpiForWindow(h) };
                let e = unsafe { GetSystemMetricsForDpi(SM_CXFRAME, d) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, d) };
                p.rgrc[0].left += e;
                p.rgrc[0].right -= e;
                p.rgrc[0].top += e;
                p.rgrc[0].bottom -= e;
…
```

### [LCT-09] Boutons

Boutons.

`crates/shade-win/src/lecteur/mod.rs` ligne 561

```rust
fn press(h: HWND, x: Hit, mouse: bool) {
    match x {
        Hit::Close => {
            let _ = unsafe { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        Hit::Shrink => {
            let _ = unsafe { ShowWindow(h, SW_MINIMIZE) };
        }
        Hit::Grow => {
            let _ = unsafe { ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }) };
        }
        Hit::Full => full(h),
…
```

### [LCT-10] Plein écran

Plein écran.

`crates/shade-win/src/lecteur/mod.rs` ligne 581

```rust
fn full(h: HWND) {
    let Some(old) = with(|a| a.full.take()) else { return };
    unsafe {
        let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
        match old {
            Some(p) => {
                SetWindowLongPtrW(h, GWL_STYLE, (style | WS_OVERLAPPEDWINDOW.0) as isize);
                let _ = SetWindowPlacement(h, &p);
                let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
            }
            None => {
                let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
…
```

### [LCT-11] Menu du lecteur

Pistes, sous-titres, vitesse et moteur.

`crates/shade-win/src/lecteur/mod.rs` ligne 615

```rust
fn options(h: HWND, mouse: bool) {
    let Some((p, tracks, rate, by, resume, at)) = with(|a| {
        let b = a.hits.iter().find(|x| x.1 == Hit::Menu).map(|x| x.0).unwrap_or_default();
        let mut t = a.engine.as_ref().map(|e| e.tracks()).unwrap_or_default();
        if a.by == By::Windows && !a.subs.is_empty() {
            t.words.push(Track { id: -1, name: "Aucun".into(), on: a.sub.is_none() });
            t.words.extend(a.subs.iter().enumerate().map(|(i, s)| Track { id: i as i32, name: s.0.clone(), on: a.sub == Some(i) }));
        }
        (a.path(), t, a.rate, a.by, a.cfg.reprise, (b.x + b.w / 2.0, b.y))
    }) else {
        return;
    };
…
```

### [LCT-12] Place de l’image

Place de l’image.

`crates/shade-win/src/lecteur/mod.rs` ligne 770

```rust
fn film(&self) -> Box2 {
    let (w, h) = (self.frame.w as f32, self.frame.h as f32);
    if self.full.is_some() { Box2::new(0.0, 0.0, w, h) } else { Box2::new(0.0, TOP * self.k, w, (h - (TOP + BAR) * self.k).max(1.0)) }
}
```

### [LCT-13] Ouvrir un fichier

Ouvrir un fichier.

`crates/shade-win/src/lecteur/mod.rs` ligne 810

```rust
fn show(&mut self, p: PathBuf) {
    self.all = siblings(&p);
    self.at = self.all.iter().position(|x| *x == p).unwrap_or(0);
    if self.all.is_empty() {
        self.all.push(p);
    }
    (self.asked, self.rate) = (None, 1.0);
    self.load();
}
```

### [LCT-14] Démarrage du moteur

Une surface d’image neuve à chaque fichier.

`crates/shade-win/src/lecteur/mod.rs` ligne 850

```rust
fn begin(&mut self) {
    let Some(p) = self.path() else { return };
    self.stop();
    self.file = Some(p.clone());
    (self.tuned, self.lived, self.since) = (false, false, Instant::now());
    let made = unsafe {
        CreateWindowExW(WINDOW_EX_STYLE(0), SCREEN, None, WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS, 0, 0, 16, 16, Some(self.hwnd), None, None, None)
    };
    self.screen = made.unwrap_or_default();
    match self.by {
        By::Windows => match media::Player::new(self.hwnd, self.screen, &p, self.turn) {
            Ok(e) => self.engine = Some(Box::new(e)),
…
```

### [LCT-15] Relais entre moteurs

VLC prend la suite si Windows échoue, sauf si un moteur a été choisi dans le menu.

`crates/shade-win/src/lecteur/mod.rs` ligne 881

```rust
fn relay(&mut self, why: &str) {
    if self.by == By::Windows && self.asked.is_none() && vlc::here() {
        self.stop();
        self.by = By::Vlc;
        return self.begin();
    }
    self.stop();
    let mute = self.path().is_some_and(|p| genre(&p) == Some(Kind::Audio)) && unsafe { waveOutGetNumDevs() } == 0;
    self.failed = Some(if mute {
        "Aucune sortie audio : branchez un casque ou des enceintes.".into()
    } else if self.by == By::Windows && !vlc::here() {
        "Windows ne sait pas lire ce fichier. Installez VLC : SHADE utilisera son moteur.".into()
…
```

### [LCT-16] Suivi de la lecture

Cinq fois par seconde : erreurs, fin, morceau suivant.

`crates/shade-win/src/lecteur/mod.rs` ligne 900

```rust
fn look(&mut self) {
    let Some(e) = &self.engine else { return };
    let s = e.state();
    if let State::Failed(_) = s {
        return self.relay("Le fichier est abîmé ou son format est inconnu.");
    }
    let live = matches!(s, State::Playing | State::Paused);
    if s == State::Ended && !self.lived && e.length() <= 0.0 {
        return self.relay("Le fichier est abîmé ou son format est inconnu.");
    }
    let shape = e.shape();
    if !self.lived && live && (e.length() > 0.0 || e.time() > 0.0) {
…
```

### [LCT-17] Écran allumé

Pendant une vidéo seulement.

`crates/shade-win/src/lecteur/mod.rs` ligne 954

```rust
fn stay(&mut self, on: bool) {
    let on = on && self.engine.as_ref().is_some_and(|e| e.size().is_some());
    if on != self.awake {
        self.awake = on;
        unsafe { SetThreadExecutionState(if on { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }) };
    }
}
```

### [LCT-18] Commandes

Commandes.

`crates/shade-win/src/lecteur/mod.rs` ligne 1028

```rust
fn go(&mut self, x: Hit) {
    let n = self.all.len();
    match x {
        Hit::Before if self.times().0 > 5.0 || self.at == 0 => self.jump(0.0),
        Hit::Before => {
            self.at -= 1;
            return self.load();
        }
        Hit::After if self.at + 1 < n => {
            self.at += 1;
            return self.load();
        }
…
```

### [LCT-19] Clavier

Clavier.

`crates/shade-win/src/lecteur/mod.rs` ligne 1271

```rust
fn key(&mut self, k: VIRTUAL_KEY) -> Option<Hit> {
    match k {
        VK_ESCAPE if self.full.is_some() => return Some(Hit::Full),
        VK_ESCAPE => return Some(Hit::Close),
        VK_F11 | VK_F => return Some(Hit::Full),
        VK_SPACE | VK_K => return Some(Hit::Play),
        VK_LEFT => return Some(Hit::Back),
        VK_RIGHT => return Some(Hit::Forward),
        VK_PRIOR | VK_P => return Some(Hit::Before),
        VK_NEXT | VK_N => return Some(Hit::After),
        VK_M => return Some(Hit::Mute),
        VK_I => self.report(),
…
```

### [LCT-20] Barres à glisser

Le temps change au relâchement, le volume tout de suite.

`crates/shade-win/src/lecteur/mod.rs` ligne 1309

```rust
fn down(&mut self, p: (f32, f32)) {
    if let Some(h @ (Hit::Track | Hit::Volume)) = self.under(p) {
        unsafe { SetCapture(self.hwnd) };
        self.slide(h, p.0);
    }
}
```

### [LCT-21] Commandes en plein écran

Fenêtre posée sur l’image, transparente à la souris.

`crates/shade-win/src/lecteur/mod.rs` ligne 1382

```rust
fn steer(&mut self) {
    if self.full.is_none() || !self.bars || self.leaving {
        let _ = unsafe { ShowWindow(self.pilot, SW_HIDE) };
        if self.full.is_some() {
            self.hits.clear();
        }
        return;
    }
    let k = self.k;
    let (w, h) = (self.frame.w as f32, self.frame.h as f32);
    let b = Box2::new(0.0, 0.0, (w - 48.0 * k).min(920.0 * k).round(), (BAR * k).round());
    let at = (((w - b.w) / 2.0).round(), h - b.h - (28.0 * k).round());
…
```

### [LCT-22] Dessin de la fenêtre

Dessin de la fenêtre.

`crates/shade-win/src/lecteur/mod.rs` ligne 1433

```rust
fn draw(&mut self) {
    let k = self.k;
    let (wide, tall) = (self.frame.w as f32, self.frame.h as f32);
    let whole = Box2::new(0.0, 0.0, wide, tall);
    let tint = Color::hex(&self.glass.teinte).unwrap_or(Color::INK);
    let full = self.full.is_some();
    self.frame.clip(None);
    match &self.back {
        _ if full => self.frame.fill(whole, Color { r: 0, g: 0, b: 0, a: 1.0 }),
        Some((b, m)) => {
            let mut p = POINT::default();
            let _ = unsafe { ClientToScreen(self.hwnd, &mut p) };
…
```

### [LCT-23] Sans image

Musique, chargement ou erreur.

`crates/shade-win/src/lecteur/mod.rs` ligne 1498

```rust
fn cover(&mut self, film: Box2, name: &str, kind: Option<Kind>, ink: Color) {
    let k = self.k;
    let side = (film.h * 0.56).min(300.0 * k).max(40.0 * k).round();
    if self.art.as_ref().is_none_or(|a| a.0 != side as u32) {
        self.art = self.card.cover.clone().and_then(|c| image::fit(c, side as u32, side as u32, true)).map(|mut c| {
            let m = player::corner(side as i32, side as i32, 22.0 * k, 1.0);
            for (p, a) in c.data_mut().as_chunks_mut::<4>().0.iter_mut().zip(m) {
                p.iter_mut().for_each(|v| *v = (*v as u32 * a as u32 / 255) as u8);
            }
            (side as u32, c)
        });
    }
…
```

### [LCT-24] Dessin des commandes

Dessin des commandes.

`crates/shade-win/src/lecteur/mod.rs` ligne 1549

```rust
fn controls(f: &mut Frame, b: &mut Brush, r: Box2, k: f32, s: &Shown) -> Vec<(Box2, Hit)> {
    let mut hits = Vec::new();
    let ink = s.ink;
    let done = if s.length > 0.0 { (s.time / s.length).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let edge = 18.0 * k;
    let side = b.width("0:00:00", 12.5 * k, false).max(34.0 * k);
    let y = r.y + 24.0 * k;
    f.text(b, r.x + edge, y + 4.5 * k, 12.5 * k, &clock(s.time), Align::Left, false, ink.alpha(0.8));
    f.text(b, r.x + r.w - edge, y + 4.5 * k, 12.5 * k, &clock(s.length), Align::Right, false, ink.alpha(0.8));
    let mut line = |x: f32, y: f32, w: f32, v: f32, hot: bool, c: Color| {
        let t = if hot { 6.0 } else { 4.0 } * k;
        f.round(b, Box2::new(x, y - t / 2.0, w, t), t / 2.0, ink.alpha(0.2));
…
```

### [LCT-25] Taille de l’image

La surface suit les proportions de la vidéo. Les bandes noires sont dessinées par SHADE, opaques.

`crates/shade-win/src/lecteur/mod.rs` ligne 789

```rust
fn fit(&mut self) {
    let f = self.film();
    let shape = self.engine.as_ref().and_then(|e| e.shape());
    self.live = shape;
    if !self.screen.is_invalid() {
        let b = shape.map_or(f, |s| {
            let z = (f.w as f64 / s.0).min(f.h as f64 / s.1);
            let (w, h) = ((s.0 * z).round().max(1.0) as f32, (s.1 * z).round().max(1.0) as f32);
            Box2::new((f.x + (f.w - w) / 2.0).round(), (f.y + (f.h - h) / 2.0).round(), w, h)
        });
        unsafe {
            let _ = MoveWindow(self.screen, b.x as i32, b.y as i32, b.w as i32, b.h as i32, true);
…
```

### [LCT-26] Copie des informations de lecture

Sans nom de fichier ni chemin, pour signaler un problème.

`crates/shade-win/src/lecteur/mod.rs` ligne 1253

```rust
fn report(&self) {
    let Some(e) = &self.engine else { return };
    let (w, h) = e.size().unwrap_or_default();
    let kind = self.path().and_then(|p| p.extension().map(|x| x.to_string_lossy().into_owned())).unwrap_or_default();
    let mut v = vec![
        ("SHADE", env!("CARGO_PKG_VERSION").to_string()),
        ("Moteur", if self.by == By::Vlc { "VLC".into() } else { "Windows".into() }),
        ("Fichier", kind),
        ("Taille", format!("{w} × {h}")),
        ("Instant", format!("{:.1} / {:.1} s, {:?}", e.time(), e.length(), e.state())),
        ("Depuis l’ouverture", format!("{:.1} s", self.since.elapsed().as_secs_f32())),
    ];
…
```

### [LCT-27] Touches multimédia

Une même touche peut arriver par deux chemins : la seconde est ignorée.

`crates/shade-win/src/lecteur/mod.rs` ligne 1107

```rust
fn media(&mut self, x: Hit) {
    if self.tapped.elapsed() > Duration::from_millis(300) {
        self.tapped = Instant::now();
        self.go(x);
    }
}
```

### [LCT-28] Titre et pochette reçus

Transmis aussi à Windows, pour le module Média.

`crates/shade-win/src/lecteur/mod.rs` ligne 1126

```rust
fn carded(&mut self, c: Card) {
    if c.turn != self.turn {
        return;
    }
    self.card = c;
    if self.card.title.is_empty() {
        self.card.title = self.path().and_then(|p| p.file_stem().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
    }
    if let (Some(k), Some(g)) = (&self.keys, self.path().and_then(|p| genre(&p))) {
        k.name(g, &self.card.title, &self.card.artist, &self.card.album, self.card.cover.as_ref());
    }
    self.tell();
…
```

### [LCT-29] Choix des sous-titres

Le français d’abord.

`crates/shade-win/src/lecteur/mod.rs` ligne 1142

```rust
fn seek_words(&mut self) {
    (self.subs, self.sub) = (Vec::new(), None);
    if let Some(p) = self.path().filter(|p| genre(p) == Some(Kind::Video)) {
        let film = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        for e in p.parent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten() {
            if let Some(t) = subs::belongs(&film, &e.file_name().to_string_lossy()) {
                self.subs.push((t, e.path()));
            }
        }
        self.subs.sort_by_key(|s| (s.0 != "Français", s.0 != "Sous-titres", s.0.clone()));
        self.sub = (!self.subs.is_empty()).then_some(0);
    }
…
```

### [LCT-30] Affichage des sous-titres

Fenêtre posée sur l’image, transparente à la souris.

`crates/shade-win/src/lecteur/mod.rs` ligne 1172

```rust
fn speak(&mut self) {
    let t = match &self.engine {
        Some(e) if self.by == By::Windows && !self.lines.is_empty() && self.live.is_some() && !self.leaving => subs::at(&self.lines, e.time()),
        _ => String::new(),
    };
    let off = t.is_empty() || unsafe { IsIconic(self.hwnd) }.as_bool();
    let f = self.film();
    let mut o = POINT { x: f.x as i32, y: f.y as i32 };
    let _ = unsafe { ClientToScreen(self.hwnd, &mut o) };
    let up = self.full.is_some() && self.bars;
    let key = (if off { String::new() } else { t }, [o.x, o.y, f.w as i32, f.h as i32, up as i32, self.k.to_bits() as i32]);
    if key == self.said {
…
```

### [LCT-31] Reprise d’une vidéo

Option coupée au départ. La couper efface la liste.

`crates/shade-win/src/lecteur/mod.rs` ligne 1214

```rust
fn mark(&mut self) {
    self.marked = Instant::now();
    let (Some(e), Some(p)) = (&self.engine, self.file.clone()) else { return };
    if !self.cfg.reprise || !self.lived || genre(&p) != Some(Kind::Video) {
        return;
    }
    if let Some(f) = marks() {
        let mut m = Marks::load(&f);
        let old = m.clone();
        m.note(&p.to_string_lossy(), if self.seen == State::Ended { e.length() } else { e.time() }, e.length());
        if m != old {
            let _ = m.save(&f);
…
```


## LFI

Lecteur : pochettes et titres

### [LFI-01] Fiche d’un fichier

Titre, artiste, album et pochette.

`crates/shade-win/src/lecteur/fiche.rs` ligne 21

```rust
#[derive(Default)]
pub struct Card {
    pub turn: usize,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover: Option<Pixmap>,
}
```

### [LFI-02] Lecture de la fiche

Par Windows, sur un fil à part. Sans pochette dans le fichier, celle du dossier est prise.

`crates/shade-win/src/lecteur/fiche.rs` ligne 40

```rust
pub fn ask(main: HWND, p: PathBuf, kind: Option<Kind>, turn: usize) {
    let h = main.0 as isize;
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let mut c = Card { turn, ..Default::default() };
        if let Ok(s) = unsafe { SHGetPropertyStoreFromParsingName::<_, _, IPropertyStore>(&HSTRING::from(p.as_os_str()), None, GPS_DEFAULT) } {
            (c.title, c.artist, c.album) = (read(&s, &TITLE), read(&s, &ARTIST), read(&s, &ALBUM));
        }
        if kind == Some(Kind::Audio) {
            c.cover = cover(&p);
        }
        let b = Box::into_raw(Box::new(c));
…
```


## LTO

Lecteur : touches multimédia

### [LTO-01] Commandes multimédia de Windows

Reçues même si le lecteur est derrière une autre fenêtre.

`crates/shade-win/src/lecteur/touches.rs` ligne 14

```rust
pub struct Keys(SystemMediaTransportControls);
```

### [LTO-02] État transmis à Windows

État transmis à Windows.

`crates/shade-win/src/lecteur/touches.rs` ligne 44

```rust
pub fn tell(&self, s: State, near: bool, more: bool) {
    let _ = self.0.SetPlaybackStatus(match s {
        State::Playing => MediaPlaybackStatus::Playing,
        State::Paused => MediaPlaybackStatus::Paused,
        State::Loading => MediaPlaybackStatus::Changing,
        _ => MediaPlaybackStatus::Stopped,
    });
    let _ = self.0.SetIsPreviousEnabled(near);
    let _ = self.0.SetIsNextEnabled(more);
}
```

### [LTO-03] Titre transmis à Windows

Titre transmis à Windows.

`crates/shade-win/src/lecteur/touches.rs` ligne 67

```rust
pub fn name(&self, kind: Kind, title: &str, artist: &str, album: &str, cover: Option<&Pixmap>) {
    let go = || {
        let u = self.0.DisplayUpdater()?;
        u.ClearAll()?;
        if kind == Kind::Audio {
            u.SetType(MediaPlaybackType::Music)?;
            let m = u.MusicProperties()?;
            m.SetTitle(&HSTRING::from(title))?;
            m.SetArtist(&HSTRING::from(artist))?;
            m.SetAlbumTitle(&HSTRING::from(album))?;
        } else {
            u.SetType(MediaPlaybackType::Video)?;
…
```


## LDF

Lecteur : application par défaut

### [LDF-01] SHADE est déclaré

SHADE est déclaré.

`crates/shade-win/src/lecteur/defaut.rs` ligne 24

```rust
pub fn declared() -> bool {
    sys::reg_text(HKEY_CURRENT_USER, LIST, "SHADE").is_some_and(|v| v == OWN)
}
```

### [LDF-02] Déclaration à Windows

Dans la partie du registre du compte, sans droits d’administrateur.

`crates/shade-win/src/lecteur/defaut.rs` ligne 29

```rust
pub fn declare() -> Result<()> {
    let exe = std::env::current_exe().map(|e| e.display().to_string()).unwrap_or_default();
    for (k, n) in [(Kind::Video, "Vidéo"), (Kind::Audio, "Morceau de musique")] {
        let c = format!("{CLASSES}\\{}", class(k));
        set(&c, "", n)?;
        set(&c, "FriendlyTypeName", n)?;
        set(&format!("{c}\\Application"), "ApplicationName", "SHADE")?;
        set(&format!("{c}\\DefaultIcon"), "", &format!("\"{exe}\",0"))?;
        set(&format!("{c}\\shell\\open\\command"), "", &command())?;
    }
    set(OWN, "ApplicationName", "SHADE")?;
    set(OWN, "ApplicationDescription", "Lecteur vidéo et audio de SHADE")?;
…
```

### [LDF-03] Retrait

Efface tout ce que la déclaration a écrit.

`crates/shade-win/src/lecteur/defaut.rs` ligne 51

```rust
pub fn withdraw() {
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(LIST), w!("SHADE"));
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(OWN));
        for (e, k) in CLAIMED {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(format!("{CLASSES}\\.{e}\\OpenWithProgids")), &HSTRING::from(class(k)));
        }
        for k in [Kind::Video, Kind::Audio] {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(format!("{CLASSES}\\{}", class(k))));
        }
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
…
```

### [LDF-04] Chemin réparé

Si shade.exe a été déplacé.

`crates/shade-win/src/lecteur/defaut.rs` ligne 66

```rust
pub fn repair() {
    let now = sys::reg_text(HKEY_CURRENT_USER, &format!("{CLASSES}\\SHADE.Video\\shell\\open\\command"), "");
    if declared() && now.is_none_or(|c| c != command()) {
        let _ = declare();
    }
}
```

### [LDF-05] Choix du lecteur par défaut

Windows réserve ce choix à l’utilisateur : SHADE ouvre seulement la page des Paramètres.

`crates/shade-win/src/lecteur/defaut.rs` ligne 74

```rust
pub fn choose() {
    match declare() {
        Ok(()) => sys::open("ms-settings:defaultapps?registeredAppUser=SHADE"),
        Err(e) => sys::alert(&format!("SHADE n’a pas pu se déclarer auprès de Windows.\n\n{}", e.message())),
    }
}
```


## LEI

Lecteur : affichage de l’image

### [LEI-01] Carte graphique

Carte dédiée ou puce intégrée. Sans elle, le rendu logiciel de Windows prend le même chemin.

`crates/shade-win/src/lecteur/ecran.rs` ligne 19

```rust
fn make(kind: D3D_DRIVER_TYPE, flags: D3D11_CREATE_DEVICE_FLAG) -> Result<ID3D11Device> {
    let mut d = None;
    unsafe {
        D3D11CreateDevice(None, kind, HMODULE::default(), flags | D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d), None, None)?;
        let d: ID3D11Device = d.ok_or(E_POINTER)?;
        let _ = d.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
        Ok(d)
    }
}
```

### [LEI-02] État partagé

Taille voulue, images affichées et dernière erreur.

`crates/shade-win/src/lecteur/ecran.rs` ligne 41

```rust
#[derive(Default)]
pub struct Shared {
    pub stop: AtomicBool,
    pub size: AtomicU64,
    pub frames: AtomicU32,
    pub fault: AtomicU32,
}
```

### [LEI-03] Tampons d’affichage

Trois images, une seule en attente.

`crates/shade-win/src/lecteur/ecran.rs` ligne 63

```rust
fn new(d: &ID3D11Device, screen: HWND, size: (u32, u32)) -> Result<Self> {
    unsafe {
        let f: IDXGIFactory2 = d.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: size.0,
            Height: size.1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 3,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
…
```

### [LEI-04] Affichage d’une image

Agrandie par la carte, calée sur l’écran.

`crates/shade-win/src/lecteur/ecran.rs` ligne 88

```rust
fn show(&mut self, e: &IMFMediaEngine, size: (u32, u32)) -> Result<()> {
    unsafe {
        if size != self.size {
            self.swap.ResizeBuffers(0, size.0, size.1, DXGI_FORMAT_UNKNOWN, FLAGS)?;
            self.size = size;
        }
        let t: ID3D11Texture2D = self.swap.GetBuffer(0)?;
        let r = RECT { left: 0, top: 0, right: size.0 as i32, bottom: size.1 as i32 };
        let black = MFARGB { rgbAlpha: 255, ..Default::default() };
        e.TransferVideoFrame(&t, None, &r, Some(&black))?;
        self.swap.Present(1, DXGI_PRESENT(0)).ok()
    }
…
```

### [LEI-05] Fil d’affichage

SHADE demande chaque image au moteur, sur un fil à part de la fenêtre.

`crates/shade-win/src/lecteur/ecran.rs` ligne 114

```rust
pub fn start(engine: IMFMediaEngine, device: ID3D11Device, screen: HWND, main: HWND, shared: Arc<Shared>) {
    let w = Work { engine, device, screen: screen.0 as isize, main: main.0 as isize, shared };
    std::thread::spawn(move || run(w));
}
```

### [LEI-06] Nouvelle image

Vrai si le moteur en a une à montrer.

`crates/shade-win/src/lecteur/ecran.rs` ligne 160

```rust
fn next(e: &IMFMediaEngine, late: bool) -> (bool, bool) {
    let mut at = 0;
    (unsafe { (Interface::vtable(e).OnVideoStreamTick)(e.as_raw(), &mut at) } == S_OK, late)
}
```


## LMF

Lecteur : moteur de Windows

### [LMF-01] Media Foundation

Chargé à la demande : Windows N ne l’a pas toujours.

`crates/shade-win/src/lecteur/media.rs` ligne 23

```rust
struct Lib {
    file: unsafe extern "system" fn(MF_FILE_ACCESSMODE, MF_FILE_OPENMODE, MF_FILE_FLAGS, PCWSTR, *mut Raw) -> HRESULT,
    attributes: unsafe extern "system" fn(*mut Raw, u32) -> HRESULT,
    manager: unsafe extern "system" fn(*mut u32, *mut Raw) -> HRESULT,
}
```

### [LMF-02] Événements du moteur

Événements du moteur.

`crates/shade-win/src/lecteur/media.rs` ligne 50

```rust
#[implement(IMFMediaEngineNotify)]
struct Ear(isize, usize);
```

### [LMF-03] Carte partagée avec le moteur

Le décodage et l’affichage utilisent la même carte graphique.

`crates/shade-win/src/lecteur/media.rs` ligne 75

```rust
fn share(l: &Lib, d: &ID3D11Device) -> Result<IMFDXGIDeviceManager> {
    unsafe {
        let (mut token, mut p) = (0, std::ptr::null_mut());
        (l.manager)(&mut token, &mut p).ok()?;
        let m: IMFDXGIDeviceManager = take(p)?;
        m.ResetDevice(d, token)?;
        Ok(m)
    }
}
```

### [LMF-04] Lecteur de Windows

Le fichier est ouvert directement : les noms avec # ou % passent.

`crates/shade-win/src/lecteur/media.rs` ligne 87

```rust
pub fn new(main: HWND, screen: HWND, path: &Path, turn: usize) -> Result<Self> {
    let l = lib().ok_or(E_NOTIMPL)?;
    unsafe {
        let mut p = std::ptr::null_mut();
        (l.attributes)(&mut p, 4).ok()?;
        let a: IMFAttributes = take(p)?;
        let ear: IMFMediaEngineNotify = Ear(main.0 as isize, turn).into();
        a.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &ear.cast::<IUnknown>()?)?;
        a.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32)?;
        let device = ecran::device()?;
        let manager = share(l, &device)?;
        a.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &manager.cast::<IUnknown>()?)?;
…
```

### [LMF-05] Volume perçu

Le carré de la valeur affichée.

`crates/shade-win/src/lecteur/media.rs` ligne 187

```rust
fn volume(&self, v: f32, mute: bool) {
    unsafe {
        let _ = self.engine.SetVolume((v * v) as f64);
        let _ = self.engine.SetMuted(mute);
    }
}
```

### [LMF-06] Place de l’image

Place de l’image.

`crates/shade-win/src/lecteur/media.rs` ligne 221

```rust
fn fit(&self) {
    let mut r = RECT::default();
    unsafe {
        let _ = GetClientRect(self.screen, &mut r);
    }
    self.shared.size.store((r.right.max(0) as u64) << 32 | r.bottom.max(0) as u64, Ordering::Relaxed);
}
```

### [LMF-07] Pistes audio

Pistes audio.

`crates/shade-win/src/lecteur/media.rs` ligne 230

```rust
fn tracks(&self) -> Tracks {
    let sound = self
        .sounds()
        .into_iter()
        .enumerate()
        .map(|(n, i)| Track {
            id: i as i32,
            name: [self.text(i, &MF_SD_STREAM_NAME), self.text(i, &MF_SD_LANGUAGE)].into_iter().flatten().next().unwrap_or(format!("Piste {}", n + 1)),
            on: unsafe { self.more.GetStreamSelection(i) }.is_ok_and(|b| b.as_bool()),
        })
        .collect();
    Tracks { sound, words: Vec::new() }
…
```

### [LMF-08] Proportions

Proportions.

`crates/shade-win/src/lecteur/media.rs` ligne 213

```rust
fn shape(&self) -> Option<(f64, f64)> {
    let size = self.size()?;
    let (mut w, mut h) = (0, 0);
    let ok = unsafe { self.engine.GetVideoAspectRatio(Some(&mut w), Some(&mut h)) }.is_ok() && w > 0 && h > 0;
    Some(if ok { (w as f64, h as f64) } else { (size.0 as f64, size.1 as f64) })
}
```

### [LMF-09] Informations de lecture

Carte, formats, images affichées et perdues.

`crates/shade-win/src/lecteur/media.rs` ligne 256

```rust
fn facts(&self) -> Vec<(&'static str, String)> {
    let number = |k| unsafe { self.more.GetStatistics(k) }.map(|v| v.to_string()).unwrap_or_default();
    let kinds = (0..unsafe { self.more.GetNumberOfStreams() }.unwrap_or(0)).filter_map(|i| self.code(i)).collect::<Vec<_>>().join(", ");
    vec![
        ("Carte", self.card.clone()),
        ("Formats", kinds),
        ("Images affichées", self.shared.frames.load(Ordering::Relaxed).to_string()),
        ("Images perdues", number(MF_MEDIA_ENGINE_STATISTIC_FRAMES_DROPPED)),
        ("Erreur d’affichage", format!("{:#x}", self.shared.fault.load(Ordering::Relaxed))),
    ]
}
```


## LVL

Lecteur : moteur de VLC

### [LVL-01] Fonctions de libVLC

Version 3 seulement.

`crates/shade-win/src/lecteur/vlc.rs` ligne 24

```rust
struct Lib {
    make: unsafe extern "C" fn(i32, *const *const c_char) -> Ptr,
    media: unsafe extern "C" fn(Ptr, *const c_char) -> Ptr,
    drop_media: unsafe extern "C" fn(Ptr),
    player: unsafe extern "C" fn(Ptr) -> Ptr,
    drop_player: unsafe extern "C" fn(Ptr),
    window: unsafe extern "C" fn(Ptr, Ptr),
    mouse: unsafe extern "C" fn(Ptr, u32),
    keys: unsafe extern "C" fn(Ptr, u32),
    play: unsafe extern "C" fn(Ptr) -> i32,
    pause: unsafe extern "C" fn(Ptr, i32),
    stop: unsafe extern "C" fn(Ptr),
…
```

### [LVL-02] VLC installé

Dossier lu dans la partie du registre réservée aux administrateurs.

`crates/shade-win/src/lecteur/vlc.rs` ligne 104

```rust
fn folder() -> Option<PathBuf> {
    let p = PathBuf::from(sys::reg_text(HKEY_LOCAL_MACHINE, "SOFTWARE\\VideoLAN\\VLC", "InstallDir")?);
    p.join("libvlc.dll").is_file().then_some(p)
}
```

### [LVL-03] Options de VLC

Sans titre à l’écran, sans statistiques et sans recherche sur Internet.

`crates/shade-win/src/lecteur/vlc.rs` ligne 118

```rust
const OPTIONS: [&CStr; 6] =
    [c"--intf=dummy", c"--no-video-title-show", c"--no-osd", c"--no-snapshot-preview", c"--no-metadata-network-access", c"--no-media-library"];
```

### [LVL-04] Réveil de VLC

Sur un fil à part : le premier chargement peut être long.

`crates/shade-win/src/lecteur/vlc.rs` ligne 174

```rust
pub fn wake(main: HWND, msg: u32) {
    let h = main.0 as isize;
    std::thread::spawn(move || {
        CORE.get_or_init(load);
        bus::post(h, msg, 0, 0);
    });
}
```

### [LVL-05] Lecteur de VLC

Lecteur de VLC.

`crates/shade-win/src/lecteur/vlc.rs` ligne 191

```rust
pub fn new(main: HWND, screen: HWND, path: &Path) -> Option<Self> {
    let core = CORE.get()?.as_ref()?;
    let name = CString::new(path.to_str()?).ok()?;
    unsafe {
        let m = (core.0.media)(core.1, name.as_ptr());
        if m.is_null() {
            return None;
        }
        let p = (core.0.player)(m);
        (core.0.drop_media)(m);
        if p.is_null() {
            return None;
…
```

### [LVL-06] État de VLC

État de VLC.

`crates/shade-win/src/lecteur/vlc.rs` ligne 231

```rust
fn state(&self) -> State {
    match unsafe { (self.core.0.state)(self.p) } {
        3 => State::Playing,
        4 => State::Paused,
        5 | 6 => State::Ended,
        7 => State::Failed(0),
        _ => State::Loading,
    }
}
```

### [LVL-07] Arrêt de VLC

Sur un fil à part, sinon la fenêtre et VLC s’attendent.

`crates/shade-win/src/lecteur/vlc.rs` ligne 343

```rust
impl Drop for Player {
    fn drop(&mut self) {
        let (core, p, main, screen) = (self.core, self.p as isize, self.main, self.screen);
        std::thread::spawn(move || {
            unsafe {
                (core.0.stop)(p as Ptr);
                (core.0.drop_player)(p as Ptr);
            }
            bus::post(main, GONE, screen as usize, 0);
        });
    }
}
```

### [LVL-08] Proportions

Pixels non carrés et vidéos tournées compris.

`crates/shade-win/src/lecteur/vlc.rs` ligne 275

```rust
fn shape(&self) -> Option<(f64, f64)> {
    let (w, h) = self.size().filter(|_| self.time() > 0.0)?;
    let mut out = (w as f64, h as f64);
    unsafe {
        let m = (self.core.0.of)(self.p);
        if m.is_null() {
            return Some(out);
        }
        let mut v: *mut *mut Stream = std::ptr::null_mut();
        let n = (self.core.0.streams)(m, &mut v);
        for i in 0..n as usize {
            let Some(p) = (*v.add(i)).as_ref().filter(|s| s.kind == 1).and_then(|s| s.video.as_ref()) else { continue };
…
```

### [LVL-09] Informations de lecture

Images décodées, affichées et perdues par VLC.

`crates/shade-win/src/lecteur/vlc.rs` ligne 329

```rust
fn facts(&self) -> Vec<(&'static str, String)> {
    let mut c = Counts::default();
    unsafe {
        let m = (self.core.0.of)(self.p);
        if !m.is_null() {
            (self.core.0.counts)(m, &mut c);
            (self.core.0.drop_media)(m);
        }
    }
    vec![("Images décodées", c.decoded.to_string()), ("Images affichées", c.shown.to_string()), ("Images perdues", c.lost.to_string())]
}
```


## MAJ

Mises à jour (shade-core)

### [MAJ-01] Version

Trois nombres comparables.

`crates/shade-core/src/update.rs` ligne 7

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub [u32; 3]);
```

### [MAJ-02] Refus

Raisons de refuser une mise à jour.

`crates/shade-core/src/update.rs` ligne 28

```rust
#[derive(Debug, Error, PartialEq)]
pub enum UpdateError {
    #[error("La signature de la mise à jour est illisible.")]
    Unreadable,
    #[error("La signature de la mise à jour n’est pas celle de SHADE. Rien n’a été installé.")]
    Forged,
    #[error("La mise à jour annoncée n’est pas plus récente. Rien n’a été installé.")]
    Old,
}
```

### [MAJ-03] Version annoncée

Version écrite dans la signature.

`crates/shade-core/src/update.rs` ligne 47

```rust
pub fn claimed(sig: &str) -> Option<Version> {
    let l = sig.lines().find_map(|l| l.strip_prefix("trusted comment: "))?;
    l.split_whitespace().find_map(|w| w.strip_prefix("version:")).and_then(Version::read)
}
```

### [MAJ-04] Contrôle

Vérifie la signature, le fichier et que la version est plus récente. Un retour à une ancienne version est refusé.

`crates/shade-core/src/update.rs` ligne 53

```rust
pub fn check(exe: &[u8], sig: &str, key: &str, now: Version) -> Result<Version, UpdateError> {
    let key = PublicKey::from_base64(key).map_err(|_| UpdateError::Unreadable)?;
    let s = Signature::decode(sig).map_err(|_| UpdateError::Unreadable)?;
    key.verify(exe, &s, false).map_err(|_| UpdateError::Forged)?;
    let v = claimed(sig).ok_or(UpdateError::Unreadable)?;
    if !exe.starts_with(b"MZ") {
        return Err(UpdateError::Forged);
    }
    if v <= now { Err(UpdateError::Old) } else { Ok(v) }
}
```


## MJW

Mises à jour sous Windows

### [MJW-01] État

Recherche en cours, à jour, installée ou en échec.

`crates/shade-win/src/maj.rs` ligne 24

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Idle,
    Busy,
    Current,
    Ready(Version),
    Failed(String),
}
```

### [MJW-02] Remplacement

Met de côté le programme lancé, pose le nouveau, et remet l’ancien en cas d’échec.

`crates/shade-win/src/maj.rs` ligne 70

```rust
fn olds(exe: &Path) -> impl Iterator<Item = PathBuf> {
    [".ancien", ".ancien2", ".ancien3", ".ancien4"].into_iter().map(|e| beside(exe, e))
}
```

### [MJW-03] Téléchargement

Lit la signature publiée, puis le programme seulement s’il est plus récent.

`crates/shade-win/src/maj.rs` ligne 85

```rust
fn fetch() -> Result<Option<Version>, String> {
    let lost = |_| "GitHub n’a pas répondu. Nouvel essai plus tard.".to_string();
    let none = |e: &windows::core::Error| e.code().0 as u32 & 0xFFFF == 404;
    let text = |b: Vec<u8>| String::from_utf8(b).map_err(|_| update::UpdateError::Unreadable.to_string());
    let sig = match services::get(&update::news()) {
        Ok(b) => text(b)?,
        Err(e) if none(&e) => return Ok(None),
        Err(e) => return Err(lost(e)),
    };
    let own = Version::own();
    let Some(v) = update::claimed(&sig).filter(|v| *v > own) else { return Ok(None) };
    let sig = text(services::get(&update::file(v, "shade.exe.minisig")).map_err(lost)?)?;
…
```

### [MJW-04] Recherche

Une seule à la fois, sur son propre fil.

`crates/shade-win/src/maj.rs` ligne 105

```rust
pub fn search(asked: bool) {
    if matches!(state(), State::Ready(_)) || BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        set(State::Busy);
        let mut new = None;
        set(match fetch() {
            Ok(Some(v)) => {
                mark(&v.to_string());
                new = Some(v);
                State::Ready(v)
…
```

### [MJW-05] Chaque jour

Recherche quotidienne si elle est activée, et nettoyage de l’ancienne version.

`crates/shade-win/src/maj.rs` ligne 183

```rust
pub fn watch() {
    std::thread::spawn(|| {
        if let Ok(exe) = std::env::current_exe() {
            std::thread::sleep(Duration::from_secs(10));
            olds(&exe).for_each(|p| {
                let _ = fs::remove_file(p);
            });
        }
        greet();
        let mut last: Option<Instant> = None;
        loop {
            std::thread::sleep(Duration::from_secs(50));
…
```

### [MJW-06] Relance

Attend la fin de l’ancien programme avant de démarrer le nouveau.

`crates/shade-win/src/maj.rs` ligne 204

```rust
pub fn restart() {
    if !host::free() {
        return;
    }
    if session::alone() {
        if session::renew() {
            return host::close();
        }
        return sys::alert("Le gardien de la session ne répond pas. La nouvelle version sera active au prochain lancement.");
    }
    let run = std::env::current_exe().and_then(|e| std::process::Command::new(e).args([AFTER, &std::process::id().to_string()]).spawn());
    match run {
…
```

### [MJW-07] Inviter à relancer

Attend la fin d’un plein écran. Si la recherche était automatique, « Plus tard » est le choix par défaut.

`crates/shade-win/src/maj.rs` ligne 129

```rust
fn invite(v: Version, asked: bool) {
    if !asked && playing() {
        dock::app::send(Act::Say("Mise à jour installée".into(), format!("SHADE {v} vous attend. Rien ne presse.")));
    }
    while !asked && playing() {
        std::thread::sleep(Duration::from_secs(5));
    }
    let mut help = String::from("La mise à jour est installée. SHADE disparaît quelques secondes, le temps de se relancer. Vos applications restent ouvertes.");
    if fichiers::win::count() > 0 {
        help += "\n\nVos fenêtres de dossiers se fermeront.";
    }
    let title = format!("SHADE {v} est prêt");
…
```

### [MJW-08] Plein écran

Une application couvre tout un écran.

`crates/shade-win/src/maj.rs` ligne 148

```rust
fn playing() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        let mut r = RECT::default();
        !h.is_invalid()
            && GetWindowRect(h, &mut r).is_ok()
            && !matches!(dock::taskbar::class(h).as_str(), "Progman" | "WorkerW" | "ShadePlan")
            && screen::monitors().iter().any(|m| screen::covers(m, &r, false))
    }
}
```

### [MJW-09] Version attendue

Retient la version installée, pour confirmer la mise à jour après la relance.

`crates/shade-win/src/maj.rs` ligne 160

```rust
fn note() -> Option<PathBuf> {
    sys::config_path().map(|p| p.with_file_name("maj.txt"))
}
```

### [MJW-10] Ligne du menu

Affichée tant que la relance n’a pas eu lieu.

`crates/shade-win/src/maj.rs` ligne 58

```rust
pub fn invitation() -> Option<String> {
    let State::Ready(v) = state() else { return None };
    Some(format!("Relancer pour passer à la version {v}"))
}
```


## FND

Fonds d’écran (shade-core)

### [FND-01] Fond d’un écran

Image, position et couleur.

`crates/shade-core/src/wall.rs` ligne 10

```rust
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Wallpaper {
    pub path: String,
    pub position: i32,
    pub color: u32,
}
```

### [FND-02] Diaporama

Dossier, rythme, ordre et dernière image montrée.

`crates/shade-core/src/wall.rs` ligne 19

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reel {
    pub actif: bool,
    pub dossier: String,
    pub minutes: u32,
    pub melange: bool,
    pub par_ecran: bool,
    pub derniere: String,
}
```

### [FND-03] Fonds retenus

Dernier fond connu de chaque écran, avec l’empreinte des réglages de Windows à ce moment.

`crates/shade-core/src/wall.rs` ligne 37

```rust
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Walls {
    pub ecrans: BTreeMap<String, Wallpaper>,
    pub empreinte: String,
    pub a_transmettre: bool,
    pub diaporama: Reel,
}
```

### [FND-04] Souvenir valable

Un fond retenu ne sert que si Windows n’a pas changé depuis, ou si le choix vient de SHADE.

`crates/shade-core/src/wall.rs` ligne 58

```rust
pub fn known(&self, screen: &str, mark: &str) -> Option<&Wallpaper> {
    self.ecrans.get(screen).filter(|_| self.a_transmettre || self.empreinte == mark)
}
```

### [FND-05] Images utilisables

Images proposées au diaporama, sans GIF ni icônes.

`crates/shade-core/src/wall.rs` ligne 86

```rust
pub fn usable(name: &str) -> bool {
    let e = name.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    viewable(name) && !matches!(e.as_str(), "gif" | "ico" | "dds")
}
```

### [FND-06] Image suivante

Dans l’ordre ou au hasard, sans répéter la précédente ni celles des autres écrans.

`crates/shade-core/src/wall.rs` ligne 98

```rust
pub fn next<'a>(all: &'a [String], last: &str, taken: &[&str], dice: Option<u64>) -> Option<&'a String> {
    let from = all.iter().position(|n| n == last).map_or(0, |i| i + 1);
    let turn = all.iter().cycle().skip(from).take(all.len());
    let good: Vec<&String> = turn.clone().filter(|n| *n != last && !taken.contains(&n.as_str())).collect();
    match dice {
        Some(d) if !good.is_empty() => {
            let mixed = d.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29) >> 8;
            good.get((mixed % good.len() as u64) as usize).copied()
        }
        _ => good.first().copied().or(turn.clone().next()),
    }
}
```

### [FND-07] Empreinte

Résumé court des réglages de Windows, pour voir un changement.

`crates/shade-core/src/wall.rs` ligne 112

```rust
pub fn mark(parts: &[Vec<u8>]) -> String {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for p in parts {
        for b in p.iter().chain(&[0xFF, 0x00]) {
            h = (h ^ *b as u64).wrapping_mul(0x0100_0000_01B3);
        }
    }
    format!("{h:016x}")
}
```


## FDW

Fonds d’écran

### [FDW-01] Sans l’Explorateur

SHADE gère seul les fonds et ne s’adresse plus au service de l’Explorateur.

`crates/shade-win/src/fond.rs` ligne 26

```rust
pub fn solo() {
    SOLO.store(true, Ordering::Relaxed);
}
```

### [FDW-02] État de Windows

Empreinte des réglages de fond d’écran dans le registre.

`crates/shade-win/src/fond.rs` ligne 71

```rust
fn stamp() -> String {
    let mut v: Vec<Vec<u8>> = ["WallPaper", "WallpaperStyle", "TileWallpaper", "TranscodedImageCache"].map(|n| raw(DESK, n)).into();
    v.extend((0..8).map(|i| raw(DESK, &format!("TranscodedImageCache_{i:03}"))));
    v.push(raw(COLORS, "Background"));
    mark(&v)
}
```

### [FDW-03] Fond du registre

Dernier recours : une image pour tous les écrans.

`crates/shade-win/src/fond.rs` ligne 79

```rust
fn registry() -> Wallpaper {
    let mut c = text(COLORS, "Background").split_whitespace().filter_map(|n| n.parse::<u8>().ok()).collect::<Vec<_>>();
    c.resize(3, 0);
    let color = u32::from_le_bytes([c[0], c[1], c[2], 0]);
    Wallpaper { path: text(DESK, "WallPaper"), position: position(&text(DESK, "WallpaperStyle"), &text(DESK, "TileWallpaper")), color }
}
```

### [FDW-04] Fond actuel

Demande à Windows, ou au souvenir quand l’Explorateur est absent.

`crates/shade-win/src/fond.rs` ligne 120

```rust
fn of(m: &Monitor) -> Wallpaper {
    let kept = |w: &Walls| w.ecrans.get(&m.name).cloned();
    if !SOLO.load(Ordering::Relaxed) {
        if let Some(w) = with(|w| w.a_transmettre.then(|| kept(w)).flatten()).flatten() {
            return w;
        }
        if let Ok(v) = windows(m) {
            let s = stamp();
            with(|w| {
                w.empreinte = s;
                if w.ecrans.get(&m.name) != Some(&v) {
                    w.ecrans.insert(m.name.clone(), v.clone());
…
```

### [FDW-05] Changement

Image, position ou couleur à modifier.

`crates/shade-win/src/fond.rs` ligne 154

```rust
#[derive(Debug, Clone, Default)]
pub struct Change {
    pub path: Option<String>,
    pub position: Option<i32>,
    pub color: Option<u32>,
}
```

### [FDW-06] Application

Par le service de Windows, sinon par SHADE et le registre.

`crates/shade-win/src/fond.rs` ligne 182

```rust
pub fn set(on: Option<&Monitor>, c: Change) -> Result<()> {
    if SOLO.load(Ordering::Relaxed) || apply(on, &c).is_err() {
        alone(on, &c)?;
    }
    refresh();
    bus::tell(bus::WALL);
    bus::tell(bus::PREFS);
    Ok(())
}
```

### [FDW-07] Transmission

Rend à Windows les choix faits sans l’Explorateur.

`crates/shade-win/src/fond.rs` ligne 245

```rust
fn hand_over() {
    let Some(v) = with(|w| w.a_transmettre.then(|| w.ecrans.clone())).flatten() else { return };
    if with(|w| w.empreinte.clone()).is_some_and(|m| m != stamp()) {
        with(|w| w.a_transmettre = false);
        return;
    }
    let done = screen::monitors().iter().filter_map(|m| v.get(&m.name).map(|w| (m, w))).all(|(m, w)| {
        let c = Change { path: Some(w.path.clone()), position: Some(w.position), color: Some(w.color) };
        apply(Some(m), &c).is_ok()
    });
    if done {
        with(|w| w.a_transmettre = false);
…
```

### [FDW-08] Avance du diaporama

Choisit et applique la ou les images suivantes.

`crates/shade-win/src/fond.rs` ligne 270

```rust
pub fn advance() -> bool {
    let r = reel();
    let dir = Path::new(&r.dossier);
    let names = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    let all = wall::sorted(names);
    let mut last = r.derniere.clone();
    let mut taken: Vec<String> = Vec::new();
    let dice = |n: u64| r.melange.then(|| SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0) ^ (n << 40));
    let screens = screen::monitors();
    let each: Vec<Option<&Monitor>> = if r.par_ecran && screens.len() > 1 { screens.iter().map(Some).collect() } else { vec![None] };
    for (i, m) in each.into_iter().enumerate() {
        let held: Vec<&str> = taken.iter().map(String::as_str).collect();
…
```

### [FDW-09] Diaporama

Change d’image au rythme choisi, avec ou sans l’Explorateur.

`crates/shade-win/src/fond.rs` ligne 295

```rust
pub fn watch() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if !SOLO.load(Ordering::Relaxed) {
            hand_over();
        }
        refresh();
        let _ = tx.send(());
        let mut last = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(3));
…
```

### [FDW-10] Fonds relevés

Seul endroit qui interroge Windows. Le reste de SHADE lit ce relevé.

`crates/shade-win/src/fond.rs` ligne 193

```rust
fn refresh() -> bool {
    let v: Vec<_> = screen::monitors().iter().map(|m| (m.name.clone(), of(m))).collect();
    NOW.lock().is_ok_and(|mut n| {
        let new = *n != v;
        *n = v;
        new
    })
}
```

### [FDW-11] Verre préparé

Calcule le verre du nouveau fond avant de prévenir les fenêtres.

`crates/shade-win/src/fond.rs` ligne 208

```rust
fn warm() -> Vec<Arc<Backdrop>> {
    let g = look::config().verre;
    let all = screen::monitors();
    if g.actif { all.iter().filter_map(|m| screen::shared(m, &all, g.flou)).map(|b| b.0).collect() } else { Vec::new() }
}
```
