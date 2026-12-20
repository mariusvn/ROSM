# rosm — éditeur OSM en Rust, inspiré de JOSM, avec vue 3D

Objectif : **un JOSM perso, moderne et très performant — un outil de travail, pas un jeu**. Les features de JOSM qu'on utilise tous les jours,
la vue 3D du plugin `josm-3d-buildings` intégrée nativement, Windows et macOS.
La performance est une exigence, pas une finition : chaque étape est validée contre les cibles de la section 0.
La performance sert la productivité (réactivité, gros volumes, sobriété), pas le spectacle.

Hors périmètre (volontairement) : MapCSS, plugins, scripting, WMS complexe, GPX/notes/traces au départ,
gestion multi-projection (Web Mercator uniquement).

---

## 0. Principes : outil de travail, performance, modernité

### Un outil de travail d'abord
- **Ne jamais perdre une édition** : autosave continu, restauration après crash, upload sûr (pas de double envoi,
  reprise après coupure réseau), confirmation avant toute action destructive sur les données.
- **Sobre au repos** : rendu à la demande, uniquement quand une entrée ou une donnée change. Carte immobile
  = ~0 % CPU/GPU, pas de boucle de rendu continue. Ça tourne toute la journée sur un portable sur batterie.
- **Précis et prévisible** : pas d'animation qui retarde une action, pas d'inertie, zoom centré sur le curseur,
  snap et coordonnées exactes, mêmes gestes que JOSM pour garder la mémoire musculaire.
- **Clavier d'abord** : tout est faisable sans souris ; raccourcis JOSM + palette de commandes.
- **Dense et lisible** : densité d'information proche de JOSM (tables compactes, petites polices nettes),
  pas de gros widgets ; thème clair et sombre, contrastes suffisants.
- **Conventions du système** : dialogues de fichiers natifs, presse-papiers système, Cmd sur macOS,
  disposition des fenêtres mémorisée.
- **Tourne sur du matériel ordinaire** : un GPU intégré de portable suffit ; la 3D est optionnelle et ne
  ralentit jamais la 2D.
- **Erreurs claires** : messages compréhensibles (API, réseau, conflit), journal consultable, jamais de crash silencieux.


### Cibles chiffrées (machine de référence : la tienne, à fixer à l'étape 0)
| Mesure | Cible |
|---|---|
| Démarrage jusqu'à la fenêtre utilisable | < 0,5 s |
| Pan / zoom avec 1 M de nœuds chargés | aucune saccade : frame < 8 ms |
| Carte immobile, rien ne se passe | ~0 % CPU/GPU (aucune frame rendue) |
| Chargement d'un `.osm` de 100 Mo (~1 M nœuds) | < 3 s, fenêtre toujours réactive pendant le chargement |
| Édition → affichage | dans la frame suivante (seules les tuiles touchées sont reconstruites) |
| Clic / survol / snap | < 1 ms (index spatial) |
| Annuler une opération sur 10 000 objets | instantané (< 16 ms) |
| Maillage 3D de 10 000 bâtiments | < 1 s, en parallèle |
| Mémoire | ≤ 1/3 de JOSM pour les mêmes données |

### Comment on les tient
- **Rien ne bloque l'UI** : réseau, parsing, triangulation, maillage 3D et validation tournent sur des threads
  de travail (rayon) ; l'UI affiche la progression et reste utilisable.
- **Stockage compact** : nœuds en tableaux (struct-of-arrays) indexés par `u32`, table `id → index`,
  clés et valeurs de tags internées (une seule copie de `highway`, `residential`…). C'est là que JOSM perd le plus de mémoire.
- **GPU partout** : géométrie en buffers par tuile, instancing pour les nœuds et les lignes, une seule passe
  par type de primitive, atlas pour icônes et glyphes. Le CPU ne retouche que ce qui a changé.
- **Mesuré en continu** : benchmarks `criterion` (parsing, triangulation, maillage) sur `sample.osm` et un gros
  extrait (ex. une ville entière), profileur `puffin` intégré à l'app (overlay activable par raccourci),
  compteur de frame time dans la barre d'état en build debug. Une régression de perf bloque l'étape.

### Ce que « moderne » veut dire ici
- Zoom par paliers comme JOSM (un cran de molette = un palier, instantané, centré sur le curseur),
  paliers calés sur les niveaux de tuiles pour une imagerie nette ; rendu net en HiDPI/Retina
- Palette de commandes (Ctrl+K / Cmd+K) : toute action, tout preset, tout réglage cherchable au clavier,
  en plus des raccourcis JOSM
- Pas de dialogues bloquants pour download/upload/validation : tâches en arrière-plan et notifications discrètes
- Aperçu immédiat : survol d'un preset ou d'un toit = aperçu en 2D/3D avant de valider
- Thème clair et sombre, typographie lisible, icônes cohérentes, aucun effet décoratif

---

## 1. Liste de features

Légende : **[MVP]** indispensable pour éditer et uploader · **[V1]** confort attendu d'un utilisateur JOSM · **[+]** plus tard

### 1.1 Données et fichiers
- [MVP] Modèle OSM : nœuds, ways, relations, tags, versions, ids négatifs pour le nouveau, état modifié/supprimé
- [MVP] Ouvrir / enregistrer `.osm` (XML API 0.6)
- [MVP] Plusieurs calques de données, un actif ; fusion de calques
- [MVP] Sauvegarde automatique + restauration après crash (pas de perte de données)
- [V1] Ouvrir `.osc`, `.osm.pbf` en lecture seule
- [+] Sessions (calques + imagerie + vue)

### 1.2 Compte et API OSM
- [MVP] Connexion OAuth 2.0 (code d'autorisation + PKCE, redirection loopback `127.0.0.1`), jeton dans le trousseau
  système (Credential Manager / Keychain), choix du serveur (prod / dev `master.apis.dev.openstreetmap.org`)
- [MVP] Télécharger une zone (bbox dessinée sur la carte ou vue courante), limite de taille de l'API gérée
- [MVP] Upload : création du changeset (commentaire, source, hashtags), upload osmChange, fermeture,
  remappage des ids négatifs
- [MVP] Conflits : détection 409, re-téléchargement de l'objet, dialogue « mien / leur » simple
- [V1] Télécharger objet par id, relations incomplètes (download members), historique d'un objet (lien web)
- [V1] Remote control (port 8111) : « Éditer avec rosm » depuis openstreetmap.org (`load_and_zoom`, `zoom`, `load_object`)

### 1.3 Rendu 2D (référence : capture JOSM jointe)
- [MVP] Fond sombre, ways colorées par type (routes par classe, chemins, voies ferrées, cours d'eau, limites),
  bâtiments remplis semi-transparents + contour
- [MVP] Remplissage partiel des aires (bande intérieure le long du contour, comme JOSM) au lieu d'un aplat
- [MVP] Nœuds : carrés (non taggés / taggés / jonctions), croix de nœuds virtuels au milieu des segments
- [MVP] Flèches de sens (oneway et sens de la way sélectionnée)
- [MVP] Sélection, survol, état modifié visibles ; zoom/pan sans saccade sur ~1 M de nœuds
- [V1] Icônes de POI (atlas de textures), libellés le long des ways et au centre des aires, anti-collision
- [V1] Imagerie de fond : TMS/XYZ (OSM, ESRI World Imagery, …), cache disque, opacité, décalage (offset)
- [V1] Liste d'imagerie depuis l'editor-layer-index filtrée sur la vue
- [+] Style « wireframe » (raccourci Ctrl+W comme JOSM)
- Pas de MapCSS : le style est du code Rust (une table de règles tag → couleur/largeur/icône)

### 1.4 Édition (modes et actions)
- [MVP] Mode Sélection : clic, Ctrl/Shift+clic, rectangle et lasso, Alt+clic pour cycler les objets superposés,
  déplacer, rotation (Shift+Ctrl+glisser), mise à l'échelle (Alt+Ctrl+glisser)
- [MVP] Mode Dessin : nœuds, ways, fermer une aire, continuer une way, snap sur nœuds/segments
- [MVP] Supprimer, copier/coller, coller les tags
- [MVP] Annuler / refaire illimités (commandes)
- [MVP] Actions : orthogonaliser, aligner en cercle, aligner en ligne, inverser, scinder, combiner, fusionner
  nœuds, joindre un nœud à une way, dégluer, simplifier
- [V1] Mode Extrusion, mode Improve Way Accuracy
- [V1] Relations : éditeur de relation (membres, rôles, ordre), créer un multipolygone
- [+] Mode Zoom (rectangle), outil bâtiment (rectangle/cercle en 2 clics)

### 1.5 Tags et presets
- [MVP] Panneau tags/propriétés : table clé/valeur éditable, multi-sélection (valeurs différentes marquées),
  autocomplétion des clés/valeurs depuis les données chargées
- [MVP] Presets au format XML de JOSM (`defaultpresets.xml` + fichiers perso) : `item`, `group`, `key`, `text`,
  `combo`, `multiselect`, `check`, `label`, `link`, `optional`, `chunk`/`reference`, `preset_link`
- [MVP] Recherche de preset (F3), presets récents, preset détecté pour la sélection
- [V1] Éditeur de tags texte (coller `key=value` en vrac)
- [+] Presets iD (`id-tagging-schema`, JSON) en import

### 1.6 Validation
- [MVP] Avant upload : nœuds dupliqués, ways sans tag, aires non fermées, ways auto-intersectées,
  croisements bâtiment/bâtiment et route/bâtiment, nœuds non connectés proches d'une route
- [V1] Panneau de résultats, zoom sur l'erreur, corrections automatiques simples

### 1.7 Vue 3D (port de `josm-3d-buildings`)
- [MVP] Fenêtre/panneau 3D dockable synchronisé avec la sélection et la vue 2D
- [MVP] Maillage Simple 3D Buildings : `height`, `min_height`, `building:levels`, `building:part`,
  multipolygones, toits par minimum de plans (gabled, hipped, pyramidal, skillion, dome, …)
- [MVP] Cache par bâtiment (signature des tags/géométrie) : éditer un bâtiment ne remaille que lui
- [MVP] Caméra orbitale, MSAA, ombres soleil (shadow map PCF) et arêtes : utiles pour lire la forme des toits,
  désactivables ; rendu 3D lui aussi à la demande
- [V1] Éditeur de tags 3D contextuel, saisie rapide (« 12m 4n gabled NE tuile »), sélecteur de toit visuel,
  prévisualisation au survol avant validation, pipette de couleur sur l'imagerie, indices 2D (faîtage, pente)
- [V1] Clic dans la 3D = sélection dans la 2D
- [+] Sol texturé avec l'imagerie ; occlusion ambiante faite (étape 9), pas de bloom ni d'effets décoratifs

### 1.8 Interface — même agencement que JOSM (pas le même style)

```
┌───────────────────────────────────────────────────────────────────────────────┐
│ Fichier  Édition  Vue  Mode  Outils  Données  Sélection  Presets  Imagerie  … │  barre de menus
│ [ouvrir][enreg.][↓][↑] [annuler][refaire] [zoom…] [presets favoris…]          │  barre d'outils
├──┬──────────────────────────────────────────────────────────┬─────────────────┤
│S │ ├──┤ 20 m   (échelle)                                    │▾ Calques        │
│A │ level: [0]  (filtre de niveau)                           │▾ Tags/Membres   │
│Z │                                                          │▾ Sélection      │
│X │                    CARTE                                 │▾ Relations      │
│W │                                                          │▾ Validation     │
│… │                                                          │▸ Filtres        │
│3D│                                                          │▸ Vue 3D         │
├──┴──────────────────────────────────────────────────────────┴─────────────────┤
│ lat  lon │ angle │ cap │ distance │ objet sous le curseur │ aide du mode actif │  barre d'état
└───────────────────────────────────────────────────────────────────────────────┘
```

- [MVP] **Barre de menus** : Fichier, Édition, Vue, Mode, Outils, Données, Sélection, Presets, Imagerie, Fenêtres, Aide
  (chaque entrée affiche son raccourci)
- [MVP] **Barre d'outils** horizontale : ouvrir, enregistrer, télécharger, uploader, annuler/refaire, zoom ;
  [V1] presets favoris épinglés à droite (comme les icônes bâtiment/route/restaurant de JOSM)
- [MVP] **Palette verticale à gauche** : un bouton par mode (sélection, dessin, zoom, extrusion, improve way…)
  puis les toggles de panneaux, et un bouton 3D en bas
- [MVP] **Carte au centre** : barre d'échelle en haut à gauche ; [V1] filtre de niveau (`level:`) en surimpression
- [MVP] **Colonne de panneaux à droite**, empilés verticalement, redimensionnables :
  - en-tête de chaque panneau : replier/déplier, détacher en fenêtre flottante, fermer
  - barre de boutons en bas de chaque panneau (ex. Tags : Ajouter / Modifier / Supprimer ;
    Validation : Sélectionner / Corriger / Ignorer)
  - panneaux : Calques, Tags/Appartenances, Sélection, Relations, Validation, [V1] Filtres, Vue 3D
  - le panneau « Styles de rendu » de JOSM devient un simple choix Normal / Wireframe dans le menu Vue
- [MVP] **Barre d'état** : lat/lon du curseur, angle, cap, distance pendant le dessin, objet sous le curseur,
  texte d'aide du mode actif (« Glisser pour déplacer ; Shift pour ajouter… »)
- [V1] La disposition (panneaux ouverts, tailles, fenêtres détachées) est sauvegardée entre deux lancements
- [MVP] Raccourcis JOSM (ci-dessous), fichier de keymap modifiable
- [V1] Recherche (Ctrl+F) : syntaxe simple `key=value`, `type:way`, `id:123`
- [V1] Préférences : serveur, imagerie, style, raccourcis
- [V1] Thème clair et sombre
- [+] i18n (fr/en au départ)

### 1.9 Raccourcis principaux (alignés sur JOSM)

| Touche | Action | Touche | Action |
|---|---|---|---|
| S | Mode sélection | Q | Orthogonaliser |
| A | Mode dessin | O | Aligner en cercle |
| Z | Mode zoom | L | Aligner en ligne |
| X | Mode extrusion | R | Inverser la way |
| W | Improve way accuracy | P | Scinder la way |
| Suppr | Supprimer | C | Combiner les ways |
| Ctrl+Z / Ctrl+Y | Annuler / refaire | M | Fusionner les nœuds |
| Ctrl+C / Ctrl+V | Copier / coller | J | Joindre nœud à way |
| Ctrl+Shift+V | Coller les tags | G | Dégluer |
| Ctrl+Shift+↓ | Télécharger | Shift+Y | Simplifier |
| Ctrl+Shift+↑ | Uploader | Shift+V | Valider |
| F3 | Chercher un preset | Ctrl+F | Rechercher |
| Ctrl+A | Tout sélectionner | Échap | Désélectionner / quitter le mode |

Souris : clic droit glissé = déplacer la carte, molette = zoom, Ctrl+clic = basculer la sélection,
Alt+clic = cycler. Sur macOS, Ctrl → Cmd. À vérifier une par une contre la keymap JOSM en phase 3.

---

## 2. Choix techniques

| Sujet | Choix | Pourquoi |
|---|---|---|
| GPU | **wgpu** (backend Vulkan sous Windows, Metal sous macOS) | Vulkan n'existe pas nativement sur Mac (MoltenVK sinon). wgpu donne Vulkan sur Windows et Metal sur Mac avec un seul code WGSL. Alternative : `ash` + MoltenVK, beaucoup plus de code |
| Fenêtre / entrées | winit | standard, gère Cmd/Ctrl, HiDPI |
| UI (panneaux, dialogues) | egui | immédiat, rapide à écrire, s'intègre à wgpu. La colonne de droite est un `SidePanel` avec des panneaux repliables empilés (le modèle JOSM), les fenêtres détachées sont des viewports egui. egui_dock seulement si on veut des onglets plus tard |
| Texte sur la carte | glyphon (cosmic-text) | libellés le long des ways, rendu GPU |
| Triangulation | earcutr | remplissages d'aires et toits |
| Index spatial | rstar | clic, snap, requêtes de vue |
| XML OSM / presets | quick-xml | rapide, streaming |
| HTTP | ureq sur threads dédiés | pas besoin de tokio ; pool de threads pour les tuiles |
| OAuth2 | crate `oauth2` + `webbrowser` + mini serveur loopback | flux PKCE standard pour appli desktop |
| Secrets | keyring | Credential Manager / Keychain |
| Dialogues fichiers / presse-papiers | rfd / arboard | dialogues natifs, presse-papiers système |
| Maths | glam | vecteurs/matrices, f64 pour les coordonnées |

Points de conception :
- **Précision** : coordonnées en f64 (Web Mercator), envoyées au GPU en f32 relatives à l'origine d'une tuile.
- **Rendu 2D par tuiles** : les données sont découpées en tuiles spatiales, chaque tuile a ses buffers GPU
  (lignes en quads instanciés avec anti-aliasing dans le shader, aires triangulées, nœuds instanciés).
  Une édition ne reconstruit que les tuiles touchées. Sélection/survol dans un petit buffer dynamique à part.
- **Commandes** : toute modification passe par une `Command` (do/undo) ; c'est la base de l'annuler/refaire,
  de l'état « modifié » et de l'upload.
- **3D** : le code géométrique Java (`Roofs`, `BuildingMesher`, `S3db`, `SceneBuilder`, ~1 800 lignes) se porte
  quasi ligne à ligne en Rust dans une crate sans GPU, testable seule. Le rendu (`GLView`, `PostFx`) est
  réécrit en wgpu. Osm2World n'est pas repris (Java).

### Structure du workspace
```
rosm/
  crates/
    osm/        modèle, XML, commandes, undo, index spatial, opérations (orthogonaliser…)   [fait]
    presets/    parseur XML JOSM, correspondance preset ↔ tags, recherche                [fait]
    app/        binaire : fenêtre, thème, modes, raccourcis, panneaux, style de carte (style.rs),
                rendu 2D par tuiles (render.rs)                                          [fait]
    api/        OAuth2, download, upload, conflits                                       [fait]
    b3d/        maillage 3D Simple 3D Buildings (port Java, sans GPU)                    [fait]
```
Le style et le rendu 2D restent des modules de `app` tant qu'ils n'ont qu'un seul utilisateur.

### Licences
- Usage perso : les presets et icônes JOSM (GPL) peuvent être embarqués tels quels. À revoir seulement si rosm
  est un jour distribué (passer en GPL ou télécharger ces fichiers au lancement).

---

## 3. Plan par étapes

### Étape 9 (outils 3D) : faite
- Panneau « Bâtiment 3D » (Fenêtres, ou Alt+Maj+B qui ouvre la saisie rapide) sur les bâtiments et parties
  sélectionnés, ou ceux d'un nœud sélectionné. Chaque contrôle prévisualise au survol ou pendant la frappe, dans la
  vue 3D et sur la carte, sans rien écrire ; un clic ou Entrée écrit, en une étape d'annulation.
- Saisie rapide (port de QuickInput, français ou anglais) : « 12m 4n gabled NE tuile », « min3 t2.5 croupe ardoise
  toit#5e6570 », « 35° » (converti en roof:height pour chaque bâtiment, plafonné à la place sous height).
- Volume (hauteur, niveaux, base, ± niveau), 14 toits en vignettes dessinées sur le bâtiment sélectionné,
  hauteur du toit et pentes 15°/30°/45°, orientation (le long, en travers, auto) et direction de la pente,
  matériaux et couleurs des murs et du toit.
- Widgets à glisser (repris de l'addon) : jauge des hauteurs (base, haut des murs, sommet ; pas de 0,5 m,
  Maj 0,1 m), boussole de roof:direction aimantée perpendiculairement aux murs qui montre aussi le faîtage et
  les pentes en mode Auto, rapporteur de pente (pas de 5°). Vignettes des 14 toits rendues par le moteur 3D
  (MSAA, arêtes, ombres, occlusion), 9 formes courantes puis « + 5 formes ».
- Post-traitement 3D (vue et vignettes) : occlusion ambiante SSAO depuis la profondeur (noyau entrelacé 4×4,
  flou qui respecte les silhouettes) et adoucissement des hautes lumières. Pas de bloom : effet décoratif.
- Appentis : roof:direction est toujours écrit (la pente devinée, perpendiculaire au grand côté, si rien n'est
  donné) ; pas de « le long / en travers / auto » pour un appentis, alerte s'il en manque une dans les données.
- Panneaux ancrables : colonne de droite, colonne de gauche, bande du bas (panneaux côte à côte, largeurs
  réglables) ou fenêtre. Glisser l'en-tête (zones de dépôt et ligne d'insertion affichées) ou clic droit.
- Indices 2D sur la carte pour la sélection : faîtage (coupé au contour), arêtiers, flèche de pente, sommet
  des toits pointus, étiquette « 15 m · Deux pans ».
- Pas porté : pipette de couleur sur l'imagerie, outils de structure (scinder en parties, étage en retrait,
  « vers des parties »), styles récents, alignement sur les voisins, contrôles de tags 3D.

### Étape 8 (3D) : faite
- Crate `b3d` : port de josm-3d-buildings (S3db, Roofs, BuildingMesher, SceneBuilder). Toits par minimum de plans
  (14 formes, dont dôme, bulbe, cône, voûte), murs qui suivent le toit, parties qui héritent de la hauteur de leur
  bâtiment, contour caché quand les parties le couvrent, multipolygones avec cours. Cache par bâtiment.
- Panneau « Vue 3D » (Fenêtres) : rendu wgpu hors écran à la demande, MSAA 4×, ombres du soleil (shadow map PCF 2048),
  arêtes. Glisser : tourner ; clic droit, clic molette ou Maj+glisser : déplacer ; molette : zoom ;
  clic : sélectionne le bâtiment dans la 2D ; double-clic : cadre la sélection. La scène contient les bâtiments de
  la vue 2D et ceux de la sélection, et suit la carte quand on se déplace.
- Mesuré : `sample.osm` (153 bâtiments, 148 parties, 22 200 triangles) 14 ms la première fois, 5 ms depuis le cache.
- Pas fait : interrupteurs ombres et arêtes dans l'interface (le code les gère), sol texturé avec l'imagerie.

### Étape 7 (validation) : faite
- `osm::validate` : aire non fermée, nœuds dupliqués, way auto-intersectée, bâtiments qui se croisent, route qui
  traverse un bâtiment, fin de route non reliée à moins de 3 m d'une autre, way sans tag, nœud isolé.
- Panneau « Résultats de validation » (Maj+V, Outils) : groupes par type, clic = sélection et zoom, « Corriger »
  et « Tout corriger » (fusion des doublons, suppression des nœuds isolés) en une étape d'annulation.
- Envoi : validation des seules modifications ; s'il y a des erreurs, le bouton Envoyer est bloqué sauf case
  « Envoyer malgré les erreurs » ; les avertissements s'affichent sans bloquer.

### Étape 6 (imagerie + style) : faite
- Imagerie XYZ/TMS : OpenStreetMap, Esri World Imagery, IGN BD ORTHO, sources personnalisées ; cache disque
  (`<cache>/rosm/tiles`, 30 jours) et mémoire (600 textures), tuile parente affichée pendant le chargement,
  opacité (menu ou molette sur la ligne du calque), décalage est/nord par source, attribution sur la carte.
- Fenêtre « Télécharger… » (Ctrl+Shift+↓) : carte OSM, zone tracée à la souris ou saisie, surface en km² et
  limite de l'API vérifiées en direct ; « Télécharger la zone affichée » garde l'ancien comportement direct.
- Style : noms de rues le long des voies, noms et numéros, symboles de points d'intérêt d'openstreetmap-carto
  (CC0, `tools/import_carto_symbols.py`), flèches de sens unique, multipolygones remplis (anneaux assemblés,
  trous, remplissage partiel). 1 M de nœuds avec libellés : 2,1 ms CPU par image.
- Pas fait : liste d'imagerie de l'editor-layer-index, favoris de zones, Bing (clé requise).

### Formats ouverts (hors plan initial)
- `.osm`, `.osm.gz`, `.osm.bz2`, `.osm.xz`, `.osm.pbf`, GeoJSON. Un `.pbf` de plus de 64 Mo n'est lu que dans la vue
  (0,25 degré² au plus), ways complètes, trois passes parallèles (Montpellier dans l'extrait Languedoc-Roussillon de
  259 Mo : 2,1 s). GeoJSON : objets nouveaux, calque marqué « ne pas envoyer ». Seul un `.osm` simple est réenregistré
  dans son fichier ; les autres passent par « Enregistrer sous ».

### Étape 5 (API OSM) : faite, envoi réel pas encore essayé
- Connexion OAuth 2.0 PKCE (application publique, identifiant client dans `crates/api`, redirection
  `http://127.0.0.1:8113/oauth/callback`), jeton dans le trousseau du système, un par serveur.
- Téléchargement de la zone affichée (dans le calque actif, fusion qui garde les modifications locales, ou dans un
  nouveau calque). Vérifié en vrai sur openstreetmap.org (lecture seule).
- Envoi : contrôles avant envoi (ways vides ou > 2000 nœuds, références à des objets supprimés, tags > 255
  caractères), liste des objets et export du `.osc` exact, format aligné sur l'`OsmChangeBuilder` de JOSM,
  réponse du serveur vérifiée en entier avant d'être appliquée, conflit 409 avec « garder la mienne / prendre celle
  du serveur », résultat inconnu (coupure, 502/503/504) qui bloque tout renvoi jusqu'à vérification du groupe.
- Testé de bout en bout contre `tools/mock_osm.py` (faux serveur local) : envoi, conflit, panne 504.
  Les exécutions automatiques (`--script`, `--screenshot`) ne peuvent ni se connecter ni envoyer ailleurs qu'en local.
- Pas encore vérifié : connexion réelle sur openstreetmap.org, enregistrement du jeton dans le trousseau, envoi réel.

### État au 20/12/2026 : étapes 0 à 4 faites
- **Mesuré** sur un fichier de 361 Mo / 1 004 850 nœuds (sample.osm répété 330 fois) : lecture + parsing + index 2,2 s,
  découpage GPU 0,12 s, 1,5 ms CPU par image en vue d'ensemble, rien de redessiné au repos (`rosm --bench f.osm`).
- **Écarts au plan** : pas de `puffin` ni `criterion` ; à la place `--bench` et un affichage F12 (temps CPU de l'image,
  tuiles reconstruites). Les multipolygones ne sont pas encore remplis (étape 6). Libellés des presets en anglais
  (les traductions JOSM sont dans un format binaire, à voir plus tard).
- **Tests automatisés** : 14 tests unitaires, et un mode `--script "click x y; key Q; …" --screenshot out.png`
  qui injecte de faux événements (sans toucher à la vraie souris) pour vérifier l'interface.
- **Non vérifié** : la compilation macOS (CI GitHub prête dans `.github/workflows/ci.yml`, pas encore poussée) et le
  dialogue de récupération après crash (la sauvegarde automatique, elle, est vérifiée).

Chaque étape finit par quelque chose qu'on peut lancer et essayer.

| # | Étape | Livrable | Estimation |
|---|---|---|---|
| 0 | **Squelette** | Workspace cargo, fenêtre winit + wgpu + egui avec l'agencement JOSM (menus, barre d'outils, palette gauche, colonne de panneaux vides, barre d'état), CI GitHub Actions qui build Windows et macOS | 3–4 j |
| 1 | **Données + rendu 2D de base** | Stockage compact + tuiles GPU dès le départ. Ouvrir `sample.osm` et un gros extrait, pan/zoom par paliers comme JOSM, ways/nœuds/aires colorés, sélection au clic et au rectangle, panneau tags en lecture, benchmarks + overlay puffin | 2–3 sem |
| 2 | **Édition** | Commandes + undo/redo, modes sélection/dessin, déplacer, supprimer, édition des tags, enregistrer `.osm`, autosave | 2 sem |
| 3 | **Actions + raccourcis** | Q/O/L/R/P/C/M/J/G/Shift+Y, copier/coller, keymap JOSM, palette de commandes, barre d'état | 1–2 sem |
| 4 | **Presets** | Parseur XML JOSM, F3, formulaire de preset dans le panneau tags, autocomplétion | 1–2 sem |
| 5 | **API OSM** | OAuth2 (serveur dev d'abord), download bbox, upload changeset, conflits simples | 1–2 sem |
| 6 | **Imagerie + style complet** | Tuiles TMS avec cache, offset ; icônes, libellés, remplissage partiel, flèches oneway → rendu proche de la capture | 2 sem |
| 7 | **Validation** | Validateurs de 1.6, panneau de résultats, blocage/avertissement avant upload | 1 sem |
| 8 | **3D** | Port de la géométrie (tests contre `sample.osm`), vue wgpu orbitale avec ombres, synchro sélection | 2–3 sem |
| 9 | **Outils 3D** (fait) | Éditeur de tags 3D, saisie rapide, sélecteur de toit, prévisualisation au survol, indices 2D | 1–2 sem |
| 10 | **Finitions V1** | Relations/multipolygones, extrusion, remote control 8111, recherche, préférences, paquets `.msi` / `.app` signé | 2–3 sem |

Total indicatif : 4 à 6 mois à temps partiel pour une V1 utilisable au quotidien.

Le jalon qui compte : **fin de l'étape 5**, on peut déjà télécharger, éditer, tagger avec presets et uploader.

### Risques
- **Rendu texte/libellés** sur la carte : le plus long à rendre propre (placement, collisions). Gardé pour l'étape 6.
- **Conflits d'upload** : le dialogue de JOSM est riche ; on démarre avec « garder le mien / prendre le leur » par objet.
- **macOS** : pour un usage perso, une signature ad hoc suffit ; signature + notarisation seulement si distribution.
- **Perf sur gros volumes** : le découpage en tuiles et le stockage compact doivent être en place dès l'étape 1,
  sinon il faudra tout refaire. C'est la décision d'architecture la plus coûteuse à changer.
- **OAuth2** : il faut enregistrer une application sur openstreetmap.org (et sur le serveur dev) avec l'URI
  de redirection loopback.

## Styles (JOSM + aperçu carte OSM)
- `crates/app/src/josm_style.rs` : généré par `tools/import_josm_style.py <elemstyles.mapcss>` (règles way/area de JOSM, cascade dans l'ordre du fichier).
- `crates/app/src/carto_style.rs` : généré par `tools/import_carto_style.py <checkout openstreetmap-carto>` (couleurs des .mss, largeurs z17 de line-widths.yaml).
- Thème choisi dans Affichage, mémorisé ; `--theme carto` pour les captures ; `sleep N` (secondes) dans `--script`.
- Comparaison pixel à pixel avec les tuiles OSM : `python tools/compare_osm.py <fichier.osm> <lat> <lon> <zoom> <dossier>` (options `--view`, `--imagery osm`, `--no-data`). Sur Port Marianne (données à jour) : écart moyen 11,0 → 7,5/255 à z18, 19,0 → 11,8 à z17 ; ce qui reste est surtout du texte (police, placement).
