# Black-Lab SHADE

*Smoked-glass Hovering App Dock Environment* : un bureau alternatif pour Windows, écrit en Rust, en verre fumé, léger et sans télémétrie.

![Explorateur de fichiers](docs/images/fichiers.jpg)

> **État : en développement.** Une seule application, `shade.exe`, gère la barre des tâches, les fenêtres de dossiers, les menus et les modules de bureau. Le remplacement complet d’`explorer.exe` est l’étape suivante.

## Une seule application

Lancez `shade.exe`, sans installation ni droit administrateur. La barre s’affiche ; tout le reste s’active depuis ses menus ou depuis l’icône près de l’horloge de Windows.

- **Un seul programme** : les parties partagent le fond de verre et les réglages. Chacune a son propre fil : un gros dossier ne ralentit pas la barre.
- **Une seule apparence** : accent, teinte, dureté, flou et arrondi changent partout à la fois, sans redémarrage.
- **Menus en verre** : les menus de SHADE, et ceux que les autres applications ajoutent aux fichiers (7-Zip, « Envoyer vers »…).

| Commande | Effet |
|---|---|
| `shade.exe` | Lancer SHADE |
| `shade.exe "C:\Dossier"` | Ouvrir un dossier |
| `shade.exe --fichiers` | Ouvrir l’explorateur |
| `shade.exe --rendre` | Rétablir la barre de Windows |

![Menus](docs/images/menus.jpg)

## Explorateur de fichiers

- **Cinq vues** : détails, liste, icônes (de 40 à 256 px), tuiles et galerie. Le choix est retenu pour chaque dossier.
- **Miniatures** des images, vidéos et PDF, chargées à côté de l’affichage. Un fichier « en ligne seulement » (OneDrive) n’est jamais téléchargé pour un aperçu.

- Onglets, historique, chemin cliquable, favoris, disques avec leur occupation, volet d’aperçu.
- Lecture des dossiers et recherche sur des fils séparés : la fenêtre ne se bloque pas pendant un gros dossier.
- Copie, déplacement et corbeille confiés à Windows, avec sa fenêtre de progression et ses questions en cas de conflit.
- Glisser-déposer et presse-papiers compatibles avec les autres applications.
- Même verre, même teinte et même accent que le reste de SHADE.

| Raccourci | Effet |
|---|---|
| Ctrl+T, Ctrl+W, Ctrl+Tab | Ouvrir, fermer, changer d’onglet |
| Ctrl+Entrée | Ouvrir le dossier dans un nouvel onglet |
| Alt+← / → / ↑, Retour arrière | Précédent, suivant, dossier parent |
| Ctrl+L ou F4 | Saisir un chemin |
| Ctrl+F, puis Entrée | Filtrer, puis chercher dans les sous-dossiers |
| F2, Suppr, Maj+Suppr | Renommer, corbeille, suppression définitive |
| Ctrl+Maj+N | Nouveau dossier |
| Ctrl+Maj+1 à 5 | Changer de vue |
| Ctrl+N | Nouvelle fenêtre |
| Ctrl+H | Fichiers cachés |
| Ctrl+molette | Taille des lignes ou des icônes |
| Maj+clic droit | Options ajoutées par les autres applications |

Le menu des réglages (en haut à droite) permet d’ouvrir les dossiers et Win+E avec SHADE. Ce choix ne touche que votre compte et se retire au même endroit. Décochez-le avant de supprimer `shade.exe`.

![Vue en icônes](docs/images/vues.jpg)

Limites actuelles : pas d’annulation (Ctrl+Z), et certaines applications ouvrent encore l’Explorateur de Windows pour « Afficher dans le dossier ».

## Barre des tâches

![Barre et menu](docs/images/barre.jpg)

SHADE affiche une barre flottante sur l’écran principal : menu avec recherche, applications épinglées et ouvertes, assistants IA, tiroir à modules, réseau, batterie, volume et horloge.

- **Essai sans risque** : au premier lancement, la barre s’affiche au-dessus de celle de Windows et reprend ses épingles. Clic droit, puis « Remplacer la barre de Windows », pour masquer celle de Windows.
- **Retour garanti** : un processus gardien rétablit la barre de Windows dès que SHADE s’arrête, même après un plantage. En dernier recours, `shade.exe --rendre` fait la même chose.
- **Aucun réglage de Windows n’est modifié** : la barre est masquée pour la session en cours seulement.

| Action | Effet |
|---|---|
| Clic | Lancer, montrer ou réduire ; liste des fenêtres s’il y en a plusieurs |
| Maj+clic ou clic du milieu | Nouvelle fenêtre |
| Glisser une icône épinglée | Changer l’ordre |
| Clic droit | Menu de l’application, ou réglages de la barre |
| Molette ou clic sur le volume | Régler ou couper le son |
| Touche Windows | Menu SHADE, quand la barre de Windows est remplacée (désactivable) |

Pour reconnaître la touche Windows, SHADE écoute le clavier dans ce seul mode. Il ne lit, ne garde et ne transmet aucune autre touche.

Limites actuelles : les icônes de notification restent dans la barre de Windows, que la flèche `^` affiche momentanément. Il n’y a pas encore de miniatures des fenêtres.

## Modules

![Modules en style Monolith](docs/images/monolith.jpg)

Horloge, calendrier, stockage, processeur / mémoire / carte graphique, réseau, infos IP, média, micro, volume, météo, flux RSS et bourse.

- **Deux styles** : *Monolith* (dalles jointives) et *Orbit* (cercles). Chaque module peut avoir le sien.
- **Modules sonores** : analyse en direct du son du PC et du micro, avec quatre variantes chacun (Bullseye, Bullseye inversé, K.I.T.T. / K.A.R.R. ou Vox Box).
- **Plusieurs écrans** : glissez un module où vous voulez. Si un écran est débranché, le module revient sur l’écran principal, puis reprend sa place.
- **Verre réglable** : teinte, accent, dureté, flou, arrondi, taille et police. Le verre peut être désactivé.

![Modules en style Orbit](docs/images/orbit.jpg)

## Utilisation des modules

Affichez-les depuis le tiroir à modules de la barre.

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
2. **Explorateur de fichiers** : en cours d’essai.
3. **Barre des tâches** : en cours d’essai. À venir : icônes de notification et miniatures des fenêtres.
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

Merci à [RustyFiles](https://github.com/gelenmedya/rustyfiles) (MIT) : ses notes sur la zone de travail de Windows ont servi à mettre au point la barre des tâches, et ses vues ont inspiré celles de l’explorateur.

Le code ne contient pas de commentaires : chaque élément porte un code de référence, expliqué dans [docs/NOMENCLATURE.md](docs/NOMENCLATURE.md).

## Licence

[GPL-3.0](LICENSE) ou ultérieure. Polices Doto et DM Sans sous licence SIL OFL 1.1 (`assets/fonts`), icônes issues de [Lucide](https://lucide.dev) (ISC, `assets/LICENCE-lucide.txt`).
