# Ajouter un module

Un module est un genre (`Kind`), des données et un dessin. L’exemple suit le module « Services web ».

| Étape | Fichier | À faire |
|---|---|---|
| 1. Le déclarer | `crates/shade-core/src/config.rs` | Ajouter le genre à `Kind`, à `Kind::ALL` et à `label`. S’il a plusieurs présentations, les nommer dans `variants`. |
| 2. Ses réglages | même fichier | Un champ dans `Config`, sa valeur de départ dans `Default`, ses limites dans `sanitize`. |
| 3. Ses données | `crates/shade-core/src/modules.rs` | Un champ dans `Snapshot`. `Remote<T>` gère les états « à configurer », « en cours » et « en échec ». |
| 4. Son dessin | même fichier | Sa largeur dans `size`, sa dalle dans `tile` (Monolith), ses cercles dans `orbit`. |
| 5. Sa source | `crates/shade-win/src/bureau/` | `sensors.rs` pour une mesure du PC, `services.rs` pour une demande sur le réseau. |
| 6. Sa saisie | `bureau/forms.rs`, `bureau/menu.rs`, `reglages/pages.rs` | La fenêtre de saisie, la ligne du menu et celle du centre de commande. |
| 7. Le clic | `bureau/app.rs` | Le cas du genre dans `click`. |
| 8. Sa documentation | `docs/nomenclature.toml`, `README.md` | Les codes ajoutés, et la destination dans « Vie privée » si le module va sur Internet. |

L’interrupteur, la variante, le style, la taille, l’écran et le placement fonctionnent sans autre code : ils viennent de `Kind::ALL`.

Le compilateur signale les étapes 1 et 4 oubliées.

## Voir le résultat sans Windows

```
cargo run --release -p shade-core --example planche -- fond.png sortie.png monolith 1
```

Le dernier nombre est la variante. Les données d’exemple sont dans `crates/shade-core/examples/planche.rs`.

## Règles

- Aucune demande réseau sans réglage saisi par l’utilisateur.
- Une source lente travaille sur son propre fil.
- Pas de commentaire dans le code : un code de référence, expliqué dans `docs/nomenclature.toml`.
