# Black-Lab SHADE

<img src="assets/img/shade.png" alt="" width="128" align="right">

*Smoked-glass Hovering App Dock Environment* : un bureau alternatif pour Windows, écrit en Rust, en verre fumé, léger et sans télémétrie.

Une seule application, `shade.exe`, d’environ 5 Mo : barre des tâches, explorateur de fichiers, lecteur, captures et modules de bureau. Vous activez ce que vous voulez, et Windows reste tel quel tant que vous ne décidez pas autrement.

> **Windows 10 et 11 uniquement.** SHADE remplace des éléments propres à Windows et ne fonctionne pas sous Linux.

![Bureau de SHADE : lecteur vidéo, explorateur, modules et barre](docs/images/bureau.jpg)

## En bref

| | |
|---|---|
| **[Barre des tâches](#barre-des-tâches)** | Flottante, avec menu, recherche, aperçus en direct, son, réseau et Bluetooth |
| **[Explorateur](#explorateur-de-fichiers)** | Onglets, double volet, cinq vues, archives ouvertes comme des dossiers, copie rapide, réseau, Ctrl+Z |
| **[Lecteur](#lecteur-vidéo-et-audio)** | Vidéo et musique, moteur de Windows, relais par VLC s’il est installé |
| **[Visionneuse](#visionneuse-dimages)** | Images et GIF animés, diaporama |
| **[Captures](#capture-décran)** | Fenêtre, zone ou écran, avec retouches |
| **[Modules](#modules)** | Météo, bourse, son, disques, services web… en cinq styles |
| **[Presse-papiers et fenêtres](#fenêtres-et-presse-papiers)** | Historique au choix, vue de toutes les fenêtres |
| **[Gestionnaire des tâches](#gestionnaire-des-tâches)** | Processus, performances, démarrage, services, connexions |
| **[Calculatrice](#calculatrice)** | Au clavier ou à la souris, avec historique ; aussi depuis la recherche du menu |
| **[Sans l’Explorateur](#sans-lexplorateur-de-windows-essai)** | SHADE à la place d’`explorer.exe`, à l’essai et réversible |

Aucun compte, aucune publicité, et [aucune requête sur Internet](#vie-privée) tant que vous ne configurez pas un service.

## Téléchargement

Prenez `shade.exe` dans la [dernière version](https://github.com/D-Goth/Black-Lab-SHADE/releases/latest). Windows 10 ou 11, 64 bits ; pas de version Linux. Le programme n’est pas signé pour Windows : SmartScreen peut afficher un avertissement au premier lancement.

Pour contrôler le fichier avec [minisign](https://jedisct1.github.io/minisign/), placez `shade.exe.minisig` à côté :

```
minisign -Vm shade.exe -P RWT5Mny28NxmxCbsM6rg0rI7uZU4xsez9QaBrlON2hJhVtfs3kDJLBND
```

## Une seule application

Lancez `shade.exe`, sans installation ni droit administrateur. La barre s’affiche ; tout le reste s’active depuis ses menus ou depuis l’icône près de l’horloge de Windows.

- **Un seul programme** : les parties partagent le fond de verre et les réglages. Chacune a son propre fil : un gros dossier ne ralentit pas la barre.
- **Une seule apparence** : accent, teinte, dureté, flou, arrondi et polices changent partout à la fois, sans redémarrage.
- **Menus en verre** : les menus de SHADE, et ceux que les autres applications ajoutent aux fichiers (7-Zip, « Envoyer vers »…).

| Commande | Effet |
|---|---|
| `shade.exe` | Lancer SHADE |
| `shade.exe "C:\Dossier"` | Ouvrir un dossier |
| `shade.exe --fichiers` | Ouvrir l’explorateur |
| `shade.exe --capture` | Capturer l’écran |
| `shade.exe --reglages` | Ouvrir le centre de commande |
| `shade.exe --taches` | Ouvrir le gestionnaire des tâches |
| `shade.exe --calculatrice` | Ouvrir la calculatrice |
| `shade.exe --rendre` | Rétablir l’Explorateur et la barre de Windows |

![Menus](docs/images/menus.jpg)

## Barre des tâches

![Barre et menu SHADE](docs/images/barre.jpg)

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
| Clic sur le volume, le réseau, le Bluetooth ou l’horloge | Panneau de SHADE : son et appareils, Wi-Fi, Bluetooth, notifications et calendrier |
| Clic sur un casque ou une enceinte dans le panneau Bluetooth | Connecter ou déconnecter un appareil déjà associé |
| Molette ou clic du milieu sur le volume | Régler ou couper le son ; une bulle montre le niveau (désactivable) |
| Touche Windows | Menu SHADE, quand la barre de Windows est remplacée (désactivable) |

Pour reconnaître la touche Windows, SHADE écoute le clavier dans ce seul mode. Il ne lit, ne garde et ne transmet aucune autre touche.

![Barre à gauche, menu ouvert et calculatrice](docs/images/cote.jpg)

- **Sur le bord de votre choix** : en bas, en haut, à gauche ou à droite. Menus, aperçus et panneaux s’ouvrent à côté.
- **Cachée au besoin** : elle glisse vers son bord et laisse toute la place aux fenêtres. Amenez la souris contre ce bord, ou ouvrez le menu SHADE, pour la revoir.
- **Favoris du menu** : clic droit sur une application du menu SHADE, « Ajouter aux favoris ». Ils s’affichent en haut, jusqu’à dix-huit. Glissez-les à la souris pour changer leur ordre ; Échap annule.
- **Trois hauteurs de menu** : compacte, normale ou grande.
- **Icônes de notification** : la flèche `^` montre les autres icônes. Choisissez celles à garder dans la barre depuis ses réglages.
- **Aperçus** : laissez la souris sur une application ouverte pour voir ses fenêtres en direct.

![Aperçus](docs/images/apercus.jpg)

## Explorateur de fichiers

![Explorateur en double volet, avec une archive ouverte à gauche](docs/images/volets.jpg)

- **Cinq vues** : détails, liste, icônes (de 40 à 256 px), tuiles et galerie. Le choix est retenu pour chaque dossier.
- **Miniatures** des images, vidéos et PDF, chargées à côté de l’affichage. Un fichier « en ligne seulement » (OneDrive) n’est jamais téléchargé pour un aperçu.
- Onglets, historique, chemin cliquable, favoris, disques avec leur occupation.
- **Volet d’aperçu** : image, texte, contenu d’une archive ; pour une vidéo, sa miniature, ses dimensions, sa définition (1080p, 4K, 8K), ses images par seconde et sa durée.
- **Chaque dossier garde son tri et sa vue.** « Utiliser ce tri partout » l’étend à tous les dossiers.
- « Ce PC » dans la vue de votre choix : détails, liste, icônes, tuiles ou galerie, avec l’espace libre de chaque disque.
- Lecture des dossiers et recherche sur des fils séparés : la fenêtre ne se bloque pas pendant un gros dossier.
- **Corbeille** : voir, trier, restaurer à l’emplacement d’origine sans rien écraser, supprimer ou vider. Accès par l’explorateur, la barre et le bureau.
- **Fenêtres en verre** partout où SHADE pose une question ou demande une saisie. Les identifiants réseau restent demandés par Windows.
- Glisser-déposer et presse-papiers compatibles avec les autres applications.
- **Barre d’actions** en haut des dossiers : nouveau, couper, copier, coller, renommer, supprimer, trier, affichage. Elle peut être masquée.
- **Favoris et réseau** dans le volet de gauche : glissez un dossier, ou saisissez une adresse `\\serveur\partage`. Les lecteurs réseau ont leur propre rubrique.
- **Copie rapide** : SHADE copie et déplace lui-même les fichiers, plusieurs à la fois. Débit, temps restant, pause et arrêt. En cas de conflit : remplacer, garder les deux ou ignorer. Un fichier remplacé ne l’est qu’une fois la copie complète, et l’original d’un déplacement ne part qu’après vérification.
- **Réseau local** : machines visibles, dossiers partagés d’un NAS ou d’un PC. Tapez `\\nom`, une adresse IP ou `smb://nom`. Si un identifiant est nécessaire, c’est Windows qui le demande et le garde.
- **Actions au clic droit** selon le fichier : fond d’écran (un écran ou tous), impression, administrateur, raccourci. Tout ce qu’ajoutent vos autres applications reste dans « Options des applications… ».
- **Archives ouvertes comme des dossiers** : ZIP, 7z, RAR, tar et cab. Parcourez, cherchez, copiez ou glissez ce qui vous intéresse, sans tout extraire.
  - Lecture seule : l’archive n’est jamais modifiée, et rien n’est écrasé à l’extraction.
  - Un fichier ouvert depuis une archive est une copie temporaire en lecture seule, effacée au lancement suivant de SHADE.
  - La marque « vient d’Internet » est recopiée sur les fichiers extraits.
  - Mot de passe : ZIP uniquement. Il est demandé à chaque extraction et n’est pas gardé.
  - Pour garder votre logiciel habituel : centre de commande, Explorateur, « Ouvrir les archives comme des dossiers ».
- **Archives au clic droit** : compresser en ZIP, extraire ici ou dans un dossier.
- **Double volet** (F3) : deux dossiers côte à côte dans un onglet. Glissez d’un volet à l’autre, ou utilisez F7 et F8. La séparation se déplace à la souris, un double-clic la recentre.
- Même verre, même teinte et même accent que le reste de SHADE.

| Raccourci | Effet |
|---|---|
| Ctrl+T, Ctrl+W, Ctrl+Tab | Ouvrir, fermer, changer d’onglet |
| Ctrl+Entrée | Ouvrir le dossier dans un nouvel onglet |
| Alt+← / → / ↑, Retour arrière | Précédent, suivant, dossier parent |
| Ctrl+L ou F4 | Saisir un chemin |
| Ctrl+F, puis Entrée | Filtrer, puis chercher dans les sous-dossiers |
| F3, Tab | Double volet, changer de volet |
| F7, F8 | Copier ou déplacer vers l’autre volet (extraire, depuis une archive) |
| F2, Suppr, Maj+Suppr | Renommer, corbeille, suppression définitive |
| Ctrl+Maj+N | Nouveau dossier |
| Ctrl+Maj+1 à 5 | Changer de vue |
| Ctrl+N | Nouvelle fenêtre |
| Ctrl+Z | Annuler |
| Ctrl+H | Fichiers cachés |
| Ctrl+molette | Taille des lignes ou des icônes |
| Maj+clic droit | Options ajoutées par les autres applications |

Le menu des réglages (en haut à droite) permet d’ouvrir les dossiers et Win+E avec SHADE. Ce choix ne touche que votre compte et se retire au même endroit. Décochez-le avant de supprimer `shade.exe`.

![Grandes icônes et volet d’aperçu d’une vidéo 4K](docs/images/vues.jpg)

**Annuler (Ctrl+Z)** : création, renommage, copie, déplacement et mise à la corbeille, jusqu’à 40 opérations depuis le lancement de SHADE. Le menu du dossier indique la prochaine.

- Rien n’est écrasé : si la place est prise, le fichier revient sous un autre nom.
- Les copies annulées vont à la corbeille. Sur un lecteur réseau, sans corbeille, Windows demande confirmation avant de supprimer.
- Un fichier modifié depuis la copie, ou ajouté dans le dossier copié, reste en place.
- Ne s’annulent pas : la suppression définitive, les fichiers remplacés, l’extraction d’archives, et les copies faites avec les droits d’administrateur.

Limites actuelles : les fenêtres « Ouvrir » et « Enregistrer sous » des autres applications restent celles de Windows, et certaines ouvrent encore l’Explorateur pour « Afficher dans le dossier ».

## Lecteur vidéo et audio

| Vidéo et sous-titres | Musique |
| --- | --- |
| ![Lecteur vidéo](docs/images/lecteur.jpg) | ![Lecteur de musique](docs/images/musique.jpg) |

Clic droit sur une vidéo ou un morceau, puis « Lire dans SHADE ». Pour l’utiliser au double-clic : centre de commande, Explorateur, « Lire vidéos et musique dans SHADE ». L’option est coupée au départ.

- **Moteur de Windows** par défaut, avec décodage par la carte graphique, dédiée ou intégrée. Vidéos jusqu’en 4K, et même en 8K si votre matériel le permet.
- **Moteur de VLC** (libVLC) si VLC 3 est installé : il prend le relais quand Windows ne sait pas lire un fichier. SHADE ne fournit pas VLC et ne modifie pas le vôtre.
- **Sous-titres** : un fichier `.srt` ou `.vtt` du même nom à côté de la vidéo (`film.srt`, `film.fr.srt`) s’affiche tout seul. Ceux qui sont intégrés à la vidéo demandent le moteur de VLC.
- **Musique** : pochette, titre, artiste et album, morceau suivant à la fin.
- **Touches multimédia** du clavier, même si le lecteur est derrière une autre fenêtre. Le module Média le pilote aussi.
- Pistes audio, vitesse et plein écran.
- **Reprendre les vidéos en cours** (menu « … ») : option coupée au départ. SHADE note alors le chemin et le moment des vidéos en cours dans `%APPDATA%\SHADE\reprises.json`. Couper l’option efface ce fichier.
- Sans cette option, aucun historique de lecture. Aucune requête sur Internet.

**Lecteur par défaut de Windows** : centre de commande, Explorateur, « Lecteur vidéo et audio par défaut », puis choisissez SHADE dans les Paramètres. Windows ne laisse aucune application faire ce choix à votre place. « Retirer » efface la déclaration.

| Raccourci | Effet |
|---|---|
| Espace | Lecture, pause |
| ←, → | Reculer ou avancer de 10 secondes |
| ↑, ↓, M | Volume, couper le son |
| F, F11 ou double-clic | Plein écran |
| Page préc., Page suiv. | Fichier précédent, suivant |
| I | Copier les informations de lecture (moteur, carte, images affichées), sans nom de fichier |

## Visionneuse d’images

![Visionneuse, avec les photos du dossier](docs/images/visionneuse.jpg)

Un double-clic sur une image l’ouvre dans SHADE, avec les autres images du dossier dans le même ordre.

- JPEG, PNG, GIF animé, WebP, BMP, TIFF et icônes ; HEIC et AVIF si Windows a leur module.
- Zoom sous la souris, rotation à l’écran, plein écran, diaporama. Le fichier n’est jamais modifié.
- Copier, renommer, mettre à la corbeille, imprimer, définir en fond d’écran.
- Pour garder votre application habituelle : centre de commande, Explorateur, « Ouvrir les images dans SHADE ».

| Raccourci | Effet |
|---|---|
| ← / → ou Espace | Image précédente, suivante |
| Molette, + / − | Zoom |
| 0 / 1 | Ajuster à la fenêtre, taille réelle |
| R, Maj+R | Tourner |
| F ou F11, double-clic | Plein écran |
| F5 | Diaporama |
| Suppr | Corbeille |

## Capture d’écran

![Capture](docs/images/capture.jpg)

Impr. écran fige l’image de tous les écrans. Cliquez sur une fenêtre, ou tracez une zone.

- Retouches : crayon, flèche, cadre, et masque. Le masque remplace les pixels par une couleur unie : le texte caché ne peut pas être retrouvé.
- L’image est copiée, puis enregistrée en PNG dans « Captures d’écran », ou dans le dossier de votre choix.
- Une note s’affiche quelques secondes : ouvrir l’image, son dossier, ou la mettre à la corbeille.
- Rien n’est envoyé sur Internet.
- Réglages : centre de commande, Captures. Vous pouvez y rendre la touche à Windows.

| Raccourci | Effet |
|---|---|
| Impr. écran | Choisir une fenêtre ou une zone |
| Alt+Impr. écran | Fenêtre active |
| Windows+Impr. écran | Tous les écrans |
| Espace / A | Écran sous la souris, tous les écrans |
| Entrée, Ctrl+C ou double-clic | Valider |
| Flèches, Maj+flèches | Déplacer la zone, changer sa taille (Ctrl : 10 pixels) |
| Ctrl+Z | Retirer la dernière retouche |
| Clic droit, Échap | Recommencer, annuler |

Limite actuelle : sur un écran en HDR, les couleurs peuvent être moins fidèles.

## Modules

![Modules en style Monolith](docs/images/monolith.jpg)

Horloge, calendrier, stockage, processeur / mémoire / carte graphique, réseau, infos IP, média, micro, volume, météo, lune et ciel, flux RSS, bourse, services web et compagnon.

- **Cinq styles**, au choix pour chaque module :
  - *Monolith* : dalles jointives
  - *Orbit* : cercles
  - *Filament* : grandes mesures dessinées au trait, sans fond ni bordure au départ. Le texte devient clair ou sombre selon ce qu’il y a derrière.
  - *Capsule* : pastilles d’une ligne
  - *Pellicule* : vues numérotées d’un film photo
- **Avec ou sans fond** : chaque style, ou un seul module, peut garder son fond de verre ou le perdre. Une ombre légère garde alors le texte lisible.
- **Modules sonores** : analyse en direct du son du PC et du micro, avec quatre variantes chacun (Bullseye et Vox Box, chacun avec sa version inversée).
- **Stockage** : les disques sont trouvés automatiquement, jusqu’à six. Trois présentations (anneaux, barres, segments), et le choix des disques affichés.
- **Services web** : état, temps de réponse et historique de vos sites ou machines. Une adresse `https://…`, ou une machine et son port (`192.168.1.10:445`). Un clic ouvre le site.
- **Bourse** : actions, indices et devises. Les devises s’écrivent simplement, par exemple `EUR/USD` ou `EUR/PLN`.
- **Dashboard** : avec ou sans la rampe lumineuse animée.
- **Lune et ciel** : phase de la lune dessinée comme dans votre ciel, part éclairée, levers et couchers du soleil et de la lune. Le lieu suit le fuseau horaire du PC, ou la ville de la météo. Tout est calculé sur le PC.
- **Plusieurs écrans** : glissez un module où vous voulez. Si un écran est débranché, le module revient sur l’écran principal, puis reprend sa place.
- **Notifications** : liste de celles gardées par Windows, avec son accord (Confidentialité, Notifications). Elles sont lues sur ce PC et SHADE n’en enregistre aucune.
- **Usage IA** (facultatif, coupé au départ) : jauges de 5 heures et de 7 jours et état des sessions, transmis par Claude Code installé sur ce PC. SHADE ne lit ni cookie, ni mot de passe, ni conversation, et n’envoie rien. L’activer ajoute des lignes aux réglages de Claude Code, après une copie de sauvegarde ; le couper les retire. SHADE n’est pas un produit d’Anthropic.
- **Compagnon** (facultatif) : un petit robot animé, avec ou sans les jauges. Quand Claude Code travaille, il lit, cherche, tape au clavier, lance des commandes ou réfléchit ; il vous fait signe si une réponse est attendue et fête la fin. Le reste du temps, il écoute la musique, suit vos copies, boit un café, regarde la lune ou dort. SHADE ne garde que la sorte d’outil utilisée, jamais les commandes ni les fichiers. Il reste immobile si les animations de Windows sont coupées.
- **Verre réglable** : teinte, accent, dureté, flou, arrondi, taille et police. Le verre peut être désactivé.

![Module Lune et ciel dans les cinq styles, et le compagnon qui regarde la lune](docs/images/lune.jpg)

| Orbit | Filament |
| --- | --- |
| ![Modules en style Orbit](docs/images/orbit.jpg) | ![Modules en style Filament](docs/images/filament.jpg) |
| **Capsule** | **Pellicule** |
| ![Modules en style Capsule](docs/images/capsule.jpg) | ![Modules en style Pellicule](docs/images/pellicule.jpg) |

### Utilisation

Affichez-les depuis le tiroir à modules de la barre.

| Action | Effet |
|---|---|
| Clic droit sur un module ou sur l’icône près de l’horloge | Menu : modules, style, apparence, services |
| Glisser un module | Le déplacer, avec aimantation aux bords |
| Clic | Volume et micro : couper. Média : lecture ou pause. RSS : ouvrir l’article. Services web : ouvrir le site |
| Molette sur Volume | Régler le son |

Les réglages sont dans `%APPDATA%\SHADE\reglages.json`. Une modification à la main est prise en compte en quelques secondes. Une police non installée peut servir aussi : indiquez le chemin d’un fichier `.ttf` ou `.otf` dans `police` ou `interface`.

Pour créer un module : [docs/MODULES.md](docs/MODULES.md).

## Fenêtres et presse-papiers

- **Toutes les fenêtres** (Win+Tab) : images en direct, chaque fenêtre sur son écran. Écrivez pour chercher, flèches et Entrée pour choisir, clic du milieu pour fermer.
- **Historique du presse-papiers** (Win+V) : textes, images et fichiers copiés, avec recherche et épingles. Coupé au départ.

L’historique du presse-papiers reste en mémoire : rien n’est écrit sur le disque ni envoyé, et tout s’efface à la fermeture de SHADE. Les copies que l’application d’origine demande de ne pas garder, comme celles des gestionnaires de mots de passe, sont ignorées.

Win+Tab demande le mode sans l’Explorateur, Win+V que l’historique soit activé. Dans les autres cas, ces raccourcis restent ceux de Windows : les deux fonctions s’ouvrent alors d’un clic droit sur la barre.

## Gestionnaire des tâches

![Gestionnaire des tâches](docs/images/taches.jpg)

Clic droit sur la barre, puis « Gestionnaire des tâches ». Celui de Windows reste disponible dans « Outils de Windows », et avec Ctrl+Maj+Échap.

- **Processus** : regroupés par programme, triés, avec recherche, priorité, redémarrage et fin de tâche. L’ordre ne bouge pas sous la souris.
- **Performances** : processeur et cœurs, mémoire, carte graphique avec la partie qui travaille (3D, décodage vidéo…), réseau et disques. Un disque qui ne répond plus est signalé.
- **Démarrage** : registre, dossier Démarrage et tâches planifiées, avec les fichiers manquants.
- **Services et connexions** : état, commandes, ports et programmes reliés.
- **Historique** : coupé au départ. Une fois activé, une mesure toutes les 5 secondes et les programmes les plus gourmands, gardés 30 jours au plus, avec les gels, les veilles et les arrêts brutaux.

« Lecture » et « Écriture » comptent tout ce que lit et écrit un programme, réseau compris. Les droits d’administrateur ne sont demandés que pour une action qui les exige.

L’historique reste sur votre PC, dans `%LOCALAPPDATA%\SHADE\historique`. Il s’efface d’un clic et n’est jamais envoyé.

## Calculatrice

| Calcul | Historique |
| --- | --- |
| ![Calculatrice](docs/images/calculatrice.jpg) | ![Historique des calculs](docs/images/calcul-historique.jpg) |

- **Où** : clic droit sur la barre, « Calculatrice SHADE » dans le menu, ou `shade.exe --calculatrice`. Elle peut rester au premier plan.
- **Dans la recherche du menu** : tapez `12*3,5`, le résultat s’affiche ; Entrée l’ouvre dans la calculatrice.
- **Calculs** : parenthèses, puissances, racines, π et pourcentages (`200+10%` donne 220). Le résultat s’affiche pendant la saisie.
- **Historique** : cinquante calculs, en mémoire seulement, effacés à la fermeture de SHADE.

| Raccourci | Effet |
| --- | --- |
| Entrée | Égal |
| Échap | Effacer, puis fermer |
| Ctrl+C, Ctrl+V | Copier le résultat, coller un calcul |
| Ctrl+H | Historique |
| F9 | Changer de signe |
| R, P | √ et π |

## Centre de commande

![Centre de commande](docs/images/centre.jpg)

Tous les réglages dans une seule fenêtre : apparence, modules, barre, explorateur, services et système. Les changements s’appliquent en direct.

- **Où** : première ligne du clic droit sur la barre, menu de l’icône près de l’horloge, ou menu d’un module.
- **Fond d’écran** : une image par écran ou la même partout, position, couleur et diaporama, avec ou sans l’Explorateur.
- **Couleurs** : celles proposées, ou la vôtre au format `#17b8a6`.
- **Polices** : celles de SHADE (Doto, DM Sans, Source Sans 3) ou toute police installée dans Windows, une pour les modules et une pour le reste.

## Sans l’Explorateur de Windows (essai)

Clic droit sur la barre, puis « Essayer sans l’Explorateur de Windows… ». SHADE ferme `explorer.exe` et prend toute sa place : bureau et icônes, barre, icônes de notification, menus, fichiers et raccourcis (Win+E, R, S, I, X, D et flèches).

- **Rien n’est modifié dans Windows** pendant l’essai : au redémarrage suivant, l’Explorateur revient.
- **Trois façons de revenir** : le menu de la barre, **Ctrl+Alt+Maj+E** en cas de blocage, ou un redémarrage.
- **Fonds d’écran** : SHADE les dessine et les gère lui-même. Vos choix sont rendus à Windows quand l’Explorateur revient.
- **Icônes du Bureau** : masquées ou affichées d’un clic droit sur le bureau. SHADE reprend d’abord votre choix de Windows.
- **Un gardien séparé** relance SHADE après un plantage. Après trois plantages en une minute, il rend la place à l’Explorateur.

### À chaque démarrage

Centre de commande, Système, « À la place de l’Explorateur, à chaque démarrage ». L’option est coupée au départ. Elle ne concerne que votre compte et ne demande pas de droits d’administrateur.

SHADE s’inscrit alors comme bureau de votre compte (valeur `Shell` de `HKEY_CURRENT_USER\Software\Microsoft\Windows NT\CurrentVersion\Winlogon`) et installe un gardien, `garde.exe`, dans `%LOCALAPPDATA%\SHADE`.

| Situation | Ce qui se passe |
|---|---|
| Maj maintenue à l’ouverture de session | Windows, pour cette fois |
| Mode sans échec | Toujours l’Explorateur |
| Ctrl+Alt+Maj+E, ou menu de la barre | Retour à l’Explorateur, jusqu’au prochain démarrage |
| Trois plantages en une minute, ou deux démarrages ratés | L’Explorateur reprend sa place et l’option se coupe |
| `shade.exe` déplacé ou supprimé | L’Explorateur reprend sa place et l’option se coupe |
| `shade.exe --rendre` | Remet tout comme avant |

En dernier recours : Ctrl+Maj+Échap, puis « Exécuter une nouvelle tâche » et `explorer.exe`.

- **Programmes de démarrage** : SHADE les lance une seule fois, sans ceux que vous avez désactivés dans le Gestionnaire des tâches. Ne sont pas lancés : les applications du Microsoft Store et les tâches `RunOnce` de la machine.
- **Antivirus** : remplacer le bureau de Windows est un réglage sensible, que certains antivirus surveillent. Une alerte est possible.
- **Avant de supprimer SHADE** : coupez l’option.

En cas de plantage, la ligne en cause est écrite dans `%APPDATA%\SHADE\plantage.txt`. Ce fichier reste sur votre PC. Avec SHADE à chaque démarrage, chaque prise de place et chaque retour à Windows est noté dans `journal-demarrage.txt`, au même endroit.

![Bureau de SHADE](docs/images/session.jpg)

## Mises à jour

Centre de commande, Système. La recherche automatique est coupée au départ ; « Chercher maintenant » fait une seule recherche.

Chaque version est signée. SHADE refuse un fichier dont la signature ne correspond pas à sa clé, ou plus ancien que la version en place. Vos réglages ne changent pas.

Une fois la mise à jour installée, SHADE propose de se relancer, y compris sans l’Explorateur de Windows. La fenêtre attend la fin d’un jeu ou d’une vidéo en plein écran. Avec « Plus tard », l’option reste dans le menu de la barre et dans le centre de commande.

## Vie privée

Aucune télémétrie, aucune publicité, aucun compte. **Par défaut, SHADE n’envoie aucune requête.** Chaque service ne démarre que si vous le configurez :

| Service | Destination | Ce qui est envoyé |
|---|---|---|
| Météo | open-meteo.com | Le nom de la ville choisie, puis ses coordonnées |
| Flux RSS | Les sites que vous ajoutez | Une simple lecture du flux |
| Bourse | Yahoo Finance | Les codes des valeurs suivies |
| Services web | Les adresses que vous ajoutez | Une visite de la page, ou une connexion au port |
| Mises à jour | github.com | Une demande par jour, sans identifiant |
| IP externe | api.ipify.org | Rien d’autre que la requête |

La page « Réseau local » interroge votre réseau local, à son ouverture seulement, pour trouver les machines qui partagent des dossiers. Rien ne sort sur Internet.

Le son est analysé en mémoire, jamais enregistré ni transmis. Quand le module Micro est affiché, Windows indique que le micro est utilisé : masquez le module pour le libérer.

La source des cours de bourse n’est pas une interface officielle : elle peut changer ou s’interrompre, et les cours peuvent être différés.

## Feuille de route

| Partie | État |
|---|---|
| Barre, explorateur, modules, lecteur, visionneuse, captures | Utilisables, en amélioration continue |
| Remplacement d’`explorer.exe`, pour une session ou à chaque démarrage | À l’essai |

Prévu ensuite :

- un sélecteur de dossiers propre à SHADE, et un accès à vos favoris depuis les fenêtres « Enregistrer sous » de Windows ;
- une calculatrice, un enregistreur et une horloge ;
- plus tard, une version séparée pour Linux.

## Compilation

Rust 1.89 ou plus récent.

```
cargo build --release
cargo test --workspace
```

Aperçu du rendu sans Windows : `cargo run --release -p shade-core --example planche -- fond.png sortie.png orbit`

```
crates/shade-core/   moteur : réglages, verre, dessin, son, flux (tous systèmes)
crates/shade-win/    application Windows
docs/                nomenclature du code, ajout d’un module
```

Le code `unsafe` est limité à `shade-win`, pour les appels à Windows ; le moteur n’en contient pas.

Une version publique se prépare avec le flux « Publier » de GitHub Actions : tests, construction, puis signature dans une étape séparée. La clé privée n’est jamais dans le dépôt.

Merci à [RustyFiles](https://github.com/gelenmedya/rustyfiles) (MIT) : ses notes sur la zone de travail de Windows ont servi à mettre au point la barre des tâches, et ses vues ont inspiré celles de l’explorateur. Merci aussi à [Smooth](https://github.com/fursonek/smooth) (GPL-3.0), dont le code a montré comment lire sans plantage le texte des notifications de Windows.

Le code ne contient pas de commentaires : chaque élément porte un code de référence, expliqué dans [docs/NOMENCLATURE.md](docs/NOMENCLATURE.md).

## Licence

[GPL-3.0](LICENSE) ou ultérieure. Polices Doto, DM Sans et Source Sans 3 sous licence SIL OFL 1.1 (`assets/fonts`), image du compagnon fournie pour le projet, icônes issues de [Lucide](https://lucide.dev) (ISC, `assets/LICENCE-lucide.txt`), villes des fuseaux horaires issues d’Unicode CLDR (`assets/LICENCE-unicode.txt`) et de la base IANA (domaine public).

---

SHADE vous plaît ? Une étoile aide d’autres personnes à le trouver.

[![Historique des étoiles de SHADE sur GitHub, en pixel art](https://raw.githubusercontent.com/D-Goth/Black-Lab-SHADE/etoiles/etoiles.svg)](https://github.com/D-Goth/Black-Lab-SHADE)
