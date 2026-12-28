# Black-Lab SHADE

*Smoked-glass Hovering App Dock Environment* : un bureau alternatif pour Windows, écrit en Rust, en verre fumé, léger et sans télémétrie.

![Modules en style Monolith](docs/images/monolith.jpg)

> **État : jalon 1, les modules de bureau.** SHADE fonctionne aujourd’hui par-dessus le bureau de Windows. Le dock, l’explorateur de fichiers et le remplacement complet d’`explorer.exe` arrivent aux jalons suivants.

## Modules

Horloge, calendrier, stockage, processeur / mémoire / carte graphique, réseau, infos IP, média, micro, volume, météo, flux RSS et bourse.

- **Deux styles** : *Monolith* (dalles jointives) et *Orbit* (cercles). Chaque module peut avoir le sien.
- **Modules sonores** : analyse en direct du son du PC et du micro, avec quatre variantes chacun (Bullseye, Bullseye inversé, K.I.T.T. / K.A.R.R. ou Vox Box).
- **Plusieurs écrans** : glissez un module où vous voulez. Si un écran est débranché, le module revient sur l’écran principal, puis reprend sa place.
- **Verre réglable** : teinte, accent, dureté, flou, arrondi, taille et police. Le verre peut être désactivé.

![Modules en style Orbit](docs/images/orbit.jpg)

## Utilisation

Lancez `shade.exe`, sans installation ni droit administrateur.

| Action | Effet |
|---|---|
| Clic droit sur un module ou sur l’icône près de l’horloge | Menu : modules, style, apparence, services |
| Glisser un module | Le déplacer, avec aimantation aux bords |
| Clic | Volume et micro : couper. Média : lecture ou pause. RSS : ouvrir l’article |
| Molette sur Volume | Régler le son |

Les réglages sont dans `%APPDATA%\SHADE\reglages.json`. Une modification à la main est prise en compte en quelques secondes. Pour utiliser votre propre police, indiquez le chemin d’un fichier `.ttf` ou `.otf` dans `police`.

> L’exécutable n’est pas signé : Windows SmartScreen peut afficher un avertissement au premier lancement.

## Vie privée

Aucune télémétrie, aucune publicité, aucun compte. **Par défaut, SHADE n’envoie aucune requête.** Chaque service ne démarre que si vous le configurez :

| Service | Destination | Ce qui est envoyé |
|---|---|---|
| Météo | open-meteo.com | Le nom de la ville choisie, puis ses coordonnées |
| Flux RSS | Les sites que vous ajoutez | Une simple lecture du flux |
| Bourse | Yahoo Finance | Les codes des valeurs suivies |
| IP externe | api.ipify.org | Rien d’autre que la requête |

Le son est analysé en mémoire, jamais enregistré ni transmis. Quand le module Micro est affiché, Windows indique que le micro est utilisé : masquez le module pour le libérer.

La source des cours de bourse n’est pas une interface officielle : elle peut changer ou s’interrompre, et les cours peuvent être différés.

## Feuille de route

1. **Modules de bureau** : en cours d’essai.
2. **Dock** : applications épinglées, fenêtres ouvertes, dock IA, tiroir à modules.
3. **Explorateur de fichiers** : onglets, aperçu, opérations sur les fichiers.
4. **Remplacement d’`explorer.exe`** : en option, avec un gardien qui rétablit le bureau de Windows en cas de problème.

## Compilation

Rust 1.88 ou plus récent.

```
cargo build --release
cargo test --workspace
```

Aperçu du rendu sans Windows : `cargo run --release -p shade-core --example planche -- fond.png sortie.png orbit`

```
crates/shade-core/   moteur : réglages, verre, dessin, son, flux (tous systèmes)
crates/shade-win/    application Windows
docs/                nomenclature du code
```

Le code `unsafe` est limité à `shade-win`, pour les appels à Windows ; le moteur n’en contient pas.

Le code ne contient pas de commentaires : chaque élément porte un code de référence, expliqué dans [docs/NOMENCLATURE.md](docs/NOMENCLATURE.md).

## Licence

[GPL-3.0](LICENSE) ou ultérieure. Polices Doto et DM Sans sous licence SIL OFL 1.1 (`assets/fonts`), icônes issues de [Lucide](https://lucide.dev) (ISC, `assets/LICENCE-lucide.txt`).
