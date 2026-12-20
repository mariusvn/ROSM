# rosm

Éditeur OpenStreetMap de bureau, écrit en Rust, inspiré de [JOSM](https://josm.openstreetmap.de/).
Il reprend la disposition et les raccourcis de JOSM, avec un rendu GPU et une vue 3D des bâtiments intégrée.
Il tourne sur Windows et macOS.

C'est un outil de travail personnel : il garde l'essentiel de JOSM et laisse de côté MapCSS, les plugins et le
scripting. Le projet est jeune et rien n'est encore publié en version stable.

## Ce qu'il fait

- **Données** : ouvre et enregistre `.osm`, `.osm.gz`, `.osm.bz2`, `.osm.xz`, `.pbf` et GeoJSON.
  Le calque complet est gardé en mémoire de façon compacte, avec un index spatial.
- **Édition** : sélection, dessin de voies et de bâtiments, déplacement, rotation et mise à l'échelle.
  Il propose aussi les outils courants de JOSM (orthogonaliser, cercle, fusionner, scinder, maisons
  mitoyennes, multipolygones…), avec annulation et rétablissement.
- **Tags et presets** : éditeur de tags, presets JOSM (`defaultpresets.xml`), recherche de presets et
  palette de commandes (Ctrl+K).
- **Rendu** : carte 2D par tuiles GPU (wgpu), avec deux thèmes : un proche de JOSM, un proche de la carte
  openstreetmap.org. Rendu seulement quand quelque chose change.
- **Imagerie** : fonds XYZ/TMS avec cache disque, sources personnalisées et décalage.
- **Vue 3D** : bâtiments au format Simple 3D Buildings, avec 14 formes de toit, ombres et occlusion ambiante.
  Un panneau « Bâtiment 3D » sert à éditer hauteur, toit, direction et pente.
- **Serveur OSM** : connexion OAuth 2.0 (PKCE), téléchargement d'une zone et envoi d'un changeset.
  Avant l'envoi, rosm valide les modifications et gère les conflits ; il refuse d'envoyer deux fois le même
  changeset.
- **Sûreté** : sauvegarde automatique, récupération après plantage et enregistrement atomique.

Le détail des choix et des étapes est dans [PLAN.md](PLAN.md).

## Compiler et lancer

Il faut une chaîne Rust stable récente (édition 2024).

```
cargo run --release -p rosm -- data/sample.osm
```

`cargo test --workspace` lance les tests. Le dépôt est un workspace de cinq crates :

| Crate | Rôle |
|---|---|
| `osm` | modèle de données, formats, opérations d'édition, validation, osmChange |
| `presets` | lecture des presets JOSM |
| `api` | OAuth, téléchargement, envoi vers l'API OSM |
| `b3d` | maillage 3D des bâtiments (sans GPU) |
| `app` | l'application `rosm` : fenêtre, carte, panneaux, rendu 2D et 3D |

`tools/` contient des scripts Python de développement : import des styles JOSM et openstreetmap-carto,
comparaison de rendu avec les tuiles OSM, et un faux serveur OSM local pour tester l'envoi sans toucher à la
vraie base.

### Options utiles

- `--theme carto` : thème proche d'openstreetmap.org.
- `--view lat,lon,zoom` : vue de départ.
- `--bench fichier.osm` : mesure chargement, indexation et tessellation sans ouvrir de fenêtre.
- `--screenshot out.png`, `--script "…"` : captures et entrées simulées pour les vérifications automatiques.
- `ROSM_SERVER=http://127.0.0.1:9077` : utilise un serveur local (`python tools/mock_osm.py`) au lieu
  d'openstreetmap.org.

## Contenu tiers

- Les presets de `data/defaultpresets.xml` et les règles de style importées par `tools/import_josm_style.py`
  viennent de [JOSM](https://josm.openstreetmap.de/), sous licence GPL.
- Les symboles de `crates/app/assets/carto/` viennent
  d'[openstreetmap-carto](https://github.com/openstreetmap-carto/openstreetmap-carto), sous CC0.
- Les fichiers `.osm` de `data/` sont des extraits d'OpenStreetMap, © contributeurs OpenStreetMap,
  sous licence ODbL.

## Développement assisté par IA

La plus grande partie du code, des tests et de la documentation de ce dépôt a été écrite par une IA
(Claude, d'Anthropic, via Claude Code). Le travail a suivi les consignes de l'auteur, qui a relu et testé les
résultats. Le dépôt contient aussi un graphe du code (`graphify-out/`) et un `CLAUDE.md` qui guident ces agents.

Comme pour tout éditeur OSM, vérifiez vos modifications avant de les envoyer.

## Licence

Aucune licence n'a encore été choisie pour le code de rosm.
