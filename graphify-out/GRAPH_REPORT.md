# Graph Report - rosm  (2026-12-20)

## Corpus Check
- 54 files · ~124,638 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .osm 2, .xml 1)

## Summary
- 1599 nodes · 4064 edges · 52 communities (44 shown, 8 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 304 edges (avg confidence: 0.7)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `05206af8`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Panels and Tags Editor
- 3D GPU Renderer
- Action Enum
- formats.rs
- Presets Parser
- Python Tools
- Building 3D Panel
- OSM API Client
- Imagery Tiles
- Validators
- DataSet Index and Lookup
- UI Theme
- Roof Geometry
- Prim
- Network UI
- style.rs
- App Editing Helpers
- 2D Tile Renderer
- 3D Scene Builder
- App Layers and Files
- App Dialogs and Palette
- sync.rs
- Map View UI
- read_osm
- .layer
- Sym
- Undo Commands
- DataSet
- dialog.rs
- rosm
- Keymap
- Script Input
- S3DB Tag Parsing
- labels.rs
- CI Workflow
- tiny
- Map Drag Modes
- Tool Dialog Helpers
- rosm
- Entry Point and Args
- Plan: Performance
- Plan: Core Crates
- .run
- Plan: JOSM Parity
- Plan: Principles
- Plan: App and Styles
- Plan: Upload and API
- Plan: 3D Buildings
- Workspace Crates
- Carto Symbols
- Plan: glam
- Plan: Remote Control

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 166 edges
2. `Prim` - 150 edges
3. `App` - 113 edges
4. `Action` - 85 edges
5. `Edit` - 57 edges
6. `P` - 33 edges
7. `R` - 31 edges
8. `panel()` - 28 edges
9. `Roof` - 28 edges
10. `sel_ways()` - 22 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `Editor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/building3d.rs
- `App` --references--> `DownloadDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `Imagery`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/imagery.rs
- `App` --references--> `Net`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/net.rs
- `App` --references--> `Script`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/script.rs

## Import Cycles
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/sync.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/roofs.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (52 total, 8 thin omitted)

### Community 0 - "Panels and Tags Editor"
Cohesion: 0.06
Nodes (69): describe(), apply_changes(), body(), body_font(), bottom_band(), button_bar(), cell(), cell_id() (+61 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO, BLUR, COLOR, COMMON, cross(), DEPTH, DEPTH_FNS, dot() (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.03
Nodes (66): Action, AddIntersections, AddNode, AddSource, AlignLine, Circle, CircleArc, CloseLayer (+58 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (15): add_node(), add_way(), collect(), geojson_features(), geometry(), new_meta(), owned(), PBF_WHOLE_MAX (+7 more)

### Community 4 - "Presets Parser"
Cohesion: 0.05
Nodes (47): paint(), Choice, collect_chunks(), Ctx, Ctx<'a>, El, Field, Check (+39 more)

### Community 5 - "Python Tools"
Cohesion: 0.05
Nodes (17): main(), shot(), blocks(), Colors, main(), cls(), num(), table() (+9 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.05
Nodes (75): Act, All, Each, angle(), arrow(), chip(), common(), COMMON_SHAPES (+67 more)

### Community 7 - "OSM API Client"
Cohesion: 0.06
Nodes (39): agent(), body(), check(), Conflict, conflict_and_diff_parsing(), CS_PLACEHOLDER, download(), entry() (+31 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.06
Nodes (29): builtin(), decode(), fetch(), Fetched, Error, Image, None, Imagery (+21 more)

### Community 9 - "Validators"
Cohesion: 0.14
Nodes (29): merc_scale(), changed_scope(), codes(), crossings(), ds(), DUPLICATE_M, duplicate_nodes(), finds_each_problem() (+21 more)

### Community 10 - "DataSet Index and Lookup"
Cohesion: 0.15
Nodes (7): Member, Relation, State, Node, Rel, Way, unique()

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, c(), DISABLED, ERROR (+27 more)

### Community 12 - "Roof Geometry"
Cohesion: 0.09
Nodes (46): courtyard_and_heights(), Mesh, build(), corner(), EDGE, EDGE_SELECTED, emit(), emit_for_test() (+38 more)

### Community 13 - "Prim"
Cohesion: 0.10
Nodes (73): Edit, point_in_ring(), seg_dist(), Way, align_line(), circle(), combine(), delete() (+65 more)

### Community 14 - "Network UI"
Cohesion: 0.08
Nodes (17): change_counts(), ConflictState, geometry(), Msg, Conflict, Downloaded, LoggedIn, Unknown (+9 more)

### Community 15 - "style.rs"
Cohesion: 0.08
Nodes (38): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, background(), carto() (+30 more)

### Community 17 - "2D Tile Renderer"
Cohesion: 0.07
Nodes (28): area_geometry(), BAND_PT, bench_tessellate(), carto_depth(), Cpu, DEPTH, depth_of(), Draw (+20 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.10
Nodes (13): Entry, every_shape_meshes(), gabled_roof(), GROUND, ground(), house(), LINE_STRIDE, MAX_PRIMITIVES (+5 more)

### Community 19 - "App Layers and Files"
Cohesion: 0.10
Nodes (14): ago(), App, Clip, file_name(), fr_coord(), Layer, Loaded, Mode (+6 more)

### Community 20 - "App Dialogs and Palette"
Cohesion: 0.11
Nodes (7): action_icon(), list_row(), Row, Action, Preset, search_window(), hint()

### Community 21 - "sync.rs"
Cohesion: 0.11
Nodes (15): Meta, Counts, DataSet, diff_must_match_what_was_sent(), esc(), merge_keeps_local_edits(), MergeReport, Op (+7 more)

### Community 22 - "Map View UI"
Cohesion: 0.14
Nodes (24): attribution(), centroid(), draw_mode(), draw_target(), in_visible_fill(), map_ui(), NODE_R, node_visible() (+16 more)

### Community 23 - "read_osm"
Cohesion: 0.25
Nodes (12): actions_and_escaping(), attrs(), Cur, Node, None, Rel, Way, esc() (+4 more)

### Community 26 - "Undo Commands"
Cohesion: 0.13
Nodes (10): bbox(), Change, Command, Entry, merc_roundtrip(), mp_rings(), R, to_latlon() (+2 more)

### Community 27 - "DataSet"
Cohesion: 0.14
Nodes (23): is_selected(), Scene, signature(), areas_in(), building_rels(), centre(), contains(), footprints() (+15 more)

### Community 28 - "dialog.rs"
Cohesion: 0.05
Nodes (53): alert(), BG, body(), BOX_LINE, button(), button_key(), c(), Cell (+45 more)

### Community 29 - "rosm"
Cohesion: 0.29
Nodes (7): Ce qu'il fait, Compiler et lancer, Contenu tiers, Développement assisté par IA, Licence, Options utiles, rosm

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), sc()

### Community 33 - "Script Input"
Cohesion: 0.17
Nodes (7): mods(), Script, Step, Dump, Events, Sleep, Until

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.17
Nodes (19): Over, roof_height_for(), spec(), tag(), colour(), DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL (+11 more)

### Community 36 - "labels.rs"
Cohesion: 0.08
Nodes (33): arrows(), carto_arrows(), draw(), hidden_until(), ICON_MPP, LABEL_MPP, oneway(), Pal (+25 more)

### Community 38 - "CI Workflow"
Cohesion: 0.11
Nodes (18): runs-on, steps, strategy, jobs, build, os, name, on (+10 more)

### Community 40 - "tiny"
Cohesion: 0.36
Nodes (3): merge_drag(), tiny(), undo_redo_and_index()

### Community 42 - "Map Drag Modes"
Cohesion: 0.15
Nodes (8): Drag, Move, None, Rotate, Rubber, Scale, ZoomBox, MapState

### Community 44 - "Tool Dialog Helpers"
Cohesion: 0.20
Nodes (4): parse_coords(), ToolDialog, Coords, Terrace

### Community 46 - "Entry Point and Args"
Cohesion: 0.33
Nodes (5): Args, bench(), main(), parse_args(), set_theme()

### Community 49 - "Plan: Performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 50 - "Plan: Core Crates"
Cohesion: 0.33
Nodes (6): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial)

### Community 53 - "Plan: JOSM Parity"
Cohesion: 0.29
Nodes (6): Interface au même agencement que JOSM, JOSM, josm_style.rs (import_josm_style.py), Palette de commandes (Ctrl+K), Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 54 - "Plan: Principles"
Cohesion: 0.25
Nodes (5): Sauvegarde automatique et restauration après crash, Imagerie de fond XYZ/TMS avec cache disque, Plan par étapes 0–10, rosm — éditeur OSM en Rust inspiré de JOSM, Zoom par paliers comme JOSM

### Community 55 - "Plan: App and Styles"
Cohesion: 0.25
Nodes (8): carto_style.rs (import_carto_style.py, openstreetmap-carto), tools/compare_osm.py (comparaison pixel avec tuiles OSM), crate app (fenêtre, modes, panneaux, style.rs, render.rs), egui, glyphon (cosmic-text), Mode --script / --screenshot (faux événements), wgpu (Vulkan Windows / Metal macOS), winit

### Community 56 - "Plan: Upload and API"
Cohesion: 0.33
Nodes (7): Gestion des conflits 409 (mien / leur), crate api (OAuth2, download, upload, conflits), keyring (Credential Manager / Keychain), tools/mock_osm.py (faux serveur OSM local), Upload changeset osmChange, ureq sur threads dédiés, Validation avant upload (osm::validate)

### Community 58 - "Plan: 3D Buildings"
Cohesion: 0.29
Nodes (7): crate b3d (maillage 3D sans GPU), earcutr, josm-3d-buildings plugin, Panneau « Bâtiment 3D », Saisie rapide 3D (QuickInput), Simple 3D Buildings (toits par minimum de plans), Vue 3D (port de josm-3d-buildings)

### Community 59 - "Workspace Crates"
Cohesion: 0.60
Nodes (5): api, b3d, osm, presets, rosm

## Knowledge Gaps
- **192 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Action` (+187 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 439 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `DataSet` to `Panels and Tags Editor`, `formats.rs`, `Building 3D Panel`, `OSM API Client`, `Validators`, `DataSet Index and Lookup`, `Roof Geometry`, `Prim`, `Network UI`, `style.rs`, `2D Tile Renderer`, `3D Scene Builder`, `App Layers and Files`, `sync.rs`, `Map View UI`, `read_osm`, `Sym`, `Undo Commands`, `S3DB Tag Parsing`, `labels.rs`, `tiny`, `.run`?**
  _High betweenness centrality (0.204) - this node is a cross-community bridge._
- **Are the 38 inferred relationships involving `DataSet` (e.g. with `add_node()` and `add_way()`) actually correct?**
  _`DataSet` has 38 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _192 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Panels and Tags Editor` be split into smaller, more focused modules?**
  _Cohesion score 0.058771929824561406 - nodes in this community are weakly interconnected._
- **Why does `Prim` connect `DataSet` to `Panels and Tags Editor`, `3D GPU Renderer`, `Building 3D Panel`, `Validators`, `DataSet Index and Lookup`, `Roof Geometry`, `Prim`, `App Editing Helpers`, `2D Tile Renderer`, `3D Scene Builder`, `App Layers and Files`, `sync.rs`, `Map View UI`, `Undo Commands`, `S3DB Tag Parsing`, `labels.rs`, `Map Drag Modes`, `Tool Dialog Helpers`, `.run`?**
  _High betweenness centrality (0.162) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Prim` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Prim` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.055087719298245616 - nodes in this community are weakly interconnected._