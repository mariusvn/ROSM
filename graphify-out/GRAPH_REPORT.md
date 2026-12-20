# Graph Report - rosm  (2026-12-20)

## Corpus Check
- 53 files · ~123,986 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .osm 2, .xml 1)

## Summary
- 1588 nodes · 4061 edges · 64 communities (55 shown, 9 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 309 edges (avg confidence: 0.71)
- Token cost: 0 input · 0 output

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
- Mesh
- .intern
- Undo Commands
- Building Mesher
- Dialog Colors
- Dialog Widgets
- Download Dialog
- Keymap
- View Transform
- Script Input
- Building Hints and Heights
- S3DB Tag Parsing
- Code
- Quick 3D Input
- CI Workflow
- Roof Shapes
- tiny
- Icons
- Map Drag Modes
- validation.rs
- Tool Dialog Helpers
- rosm
- Entry Point and Args
- Draw Mode
- Plan: Performance
- Plan: Core Crates
- .run
- Dialog Frame
- Plan: JOSM Parity
- Plan: Principles
- Plan: App and Styles
- Plan: Upload and API
- Dialog Header
- Plan: 3D Buildings
- Workspace Crates
- Button Kinds
- Conflict Resolution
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
8. `Roof` - 28 edges
9. `panel()` - 28 edges
10. `sel_ways()` - 22 edges

## Surprising Connections (you probably didn't know these)
- `Key` --references--> `Tags`  [INFERRED]
  crates/app/src/view3d.rs → crates/app/src/building3d.rs
- `App` --references--> `View3d`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/view3d.rs
- `roof_tiles()` --references--> `View3d`  [INFERRED]
  crates/app/src/building3d.rs → crates/app/src/view3d.rs
- `member_index()` --references--> `Kind`  [INFERRED]
  crates/osm/src/ops.rs → crates/osm/src/lib.rs
- `new_meta()` --references--> `Meta`  [INFERRED]
  crates/osm/src/formats.rs → crates/osm/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/sync.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/roofs.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (64 total, 9 thin omitted)

### Community 0 - "Panels and Tags Editor"
Cohesion: 0.06
Nodes (68): describe(), apply_changes(), body(), body_font(), bottom_band(), button_bar(), cell(), cell_id() (+60 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO, BLUR, COLOR, COMMON, cross(), DEPTH, DEPTH_FNS, dot() (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.03
Nodes (66): Action, AddIntersections, AddNode, AddSource, AlignLine, Circle, CircleArc, CloseLayer (+58 more)

### Community 3 - "formats.rs"
Cohesion: 0.16
Nodes (15): add_node(), add_way(), collect(), geojson_features(), geometry(), new_meta(), owned(), PBF_WHOLE_MAX (+7 more)

### Community 4 - "Presets Parser"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Ctx, Ctx<'a>, El, Field, Check, Combo (+38 more)

### Community 5 - "Python Tools"
Cohesion: 0.05
Nodes (17): main(), shot(), blocks(), Colors, main(), cls(), num(), table() (+9 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.09
Nodes (46): Act, All, Each, angle(), arrow(), chip(), common(), COMMON_SHAPES (+38 more)

### Community 7 - "OSM API Client"
Cohesion: 0.06
Nodes (39): agent(), body(), check(), Conflict, conflict_and_diff_parsing(), CS_PLACEHOLDER, download(), entry() (+31 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.07
Nodes (25): builtin(), decode(), fetch(), Fetched, Error, Image, None, Imagery (+17 more)

### Community 9 - "Validators"
Cohesion: 0.13
Nodes (30): DataSet, merc_scale(), changed_scope(), codes(), crossings(), ds(), DUPLICATE_M, duplicate_nodes() (+22 more)

### Community 10 - "DataSet Index and Lookup"
Cohesion: 0.12
Nodes (9): Member, Meta, Relation, State, Node, Rel, Way, union() (+1 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, c(), DISABLED, ERROR (+27 more)

### Community 12 - "Roof Geometry"
Cohesion: 0.13
Nodes (26): gabled_roof(), area(), ccw(), centroid(), clip(), contains(), convex(), deepest() (+18 more)

### Community 13 - "Prim"
Cohesion: 0.09
Nodes (77): Edit, point_in_ring(), Prim, Node, Rel, Way, seg_dist(), Way (+69 more)

### Community 14 - "Network UI"
Cohesion: 0.10
Nodes (15): App, change_counts(), ConflictState, geometry(), Msg, Conflict, Downloaded, Failed (+7 more)

### Community 15 - "style.rs"
Cohesion: 0.06
Nodes (54): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, arrows(), carto_arrows() (+46 more)

### Community 17 - "2D Tile Renderer"
Cohesion: 0.07
Nodes (28): area_geometry(), BAND_PT, bench_tessellate(), carto_depth(), Cpu, DEPTH, depth_of(), Draw (+20 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.16
Nodes (11): Entry, GROUND, ground(), is_selected(), LINE_STRIDE, MAX_PRIMITIVES, sample_files(), Scene (+3 more)

### Community 19 - "App Layers and Files"
Cohesion: 0.09
Nodes (14): ago(), App, Clip, file_name(), fr_coord(), Layer, Loaded, Mode (+6 more)

### Community 20 - "App Dialogs and Palette"
Cohesion: 0.11
Nodes (7): action_icon(), list_row(), Row, Action, Preset, search_window(), group_path()

### Community 21 - "sync.rs"
Cohesion: 0.12
Nodes (13): Counts, DataSet, diff_must_match_what_was_sent(), esc(), merge_keeps_local_edits(), MergeReport, Op, op() (+5 more)

### Community 22 - "Map View UI"
Cohesion: 0.17
Nodes (17): attribution(), centroid(), in_visible_fill(), map_ui(), NODE_R, overlays(), pick(), pick_with() (+9 more)

### Community 23 - "read_osm"
Cohesion: 0.16
Nodes (16): merc_roundtrip(), to_latlon(), to_merc(), small_merge_updates_the_index(), actions_and_escaping(), attrs(), Cur, Node (+8 more)

### Community 24 - "Mesh"
Cohesion: 0.18
Nodes (11): every_shape_meshes(), house(), Mesh, rgb(), corner(), emit(), emit_for_test(), norm() (+3 more)

### Community 26 - "Undo Commands"
Cohesion: 0.16
Nodes (7): Change, Command, Entry, mp_rings(), R, Strings, Sym

### Community 27 - "Building Mesher"
Cohesion: 0.24
Nodes (18): signature(), building_rels(), centre(), contains(), EDGE, EDGE_SELECTED, footprints(), hidden() (+10 more)

### Community 28 - "Dialog Colors"
Cohesion: 0.19
Nodes (14): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+6 more)

### Community 29 - "Dialog Widgets"
Cohesion: 0.17
Nodes (16): alert(), body(), button(), button_key(), c(), Cell, error_line(), footer() (+8 more)

### Community 30 - "Download Dialog"
Cohesion: 0.24
Nodes (7): App, deg2(), DownloadDialog, fr(), map(), to_merc(), to_wgs()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), sc()

### Community 32 - "View Transform"
Cohesion: 0.20
Nodes (5): BASE, MAX_STEP, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 33 - "Script Input"
Cohesion: 0.17
Nodes (7): mods(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "Building Hints and Heights"
Cohesion: 0.20
Nodes (13): courtyard_and_heights(), build(), heights(), hint(), Local, local_for(), mix(), Over (+5 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.20
Nodes (16): spec(), colour(), DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction(), length() (+8 more)

### Community 36 - "Code"
Cohesion: 0.13
Nodes (13): Results, Code, CrossingBuildings, DuplicateNodes, HighwayThroughBuilding, LonelyNode, SelfIntersection, UnclosedArea (+5 more)

### Community 37 - "Quick 3D Input"
Cohesion: 0.25
Nodes (13): after(), colour(), COMPASS, fmt(), FR_SHAPES, hex(), levels(), MATERIALS (+5 more)

### Community 38 - "CI Workflow"
Cohesion: 0.12
Nodes (15): runs-on, steps, strategy, jobs, build, os, name, on (+7 more)

### Community 39 - "Roof Shapes"
Cohesion: 0.12
Nodes (16): SHAPES, Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped (+8 more)

### Community 40 - "tiny"
Cohesion: 0.39
Nodes (3): merge_drag(), tiny(), undo_redo_and_index()

### Community 41 - "Icons"
Cohesion: 0.30
Nodes (5): button(), button_at(), icon!, paint(), paint_with()

### Community 42 - "Map Drag Modes"
Cohesion: 0.17
Nodes (8): Drag, Move, None, Rotate, Rubber, Scale, ZoomBox, MapState

### Community 44 - "Tool Dialog Helpers"
Cohesion: 0.20
Nodes (4): parse_coords(), ToolDialog, Coords, Terrace

### Community 46 - "Entry Point and Args"
Cohesion: 0.23
Nodes (8): Args, bench(), main(), parse_args(), set_theme(), Theme, Carto, Josm

### Community 48 - "Draw Mode"
Cohesion: 0.36
Nodes (7): draw_mode(), draw_target(), node_visible(), Target, Empty, Node, Segment

### Community 49 - "Plan: Performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 50 - "Plan: Core Crates"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 52 - "Dialog Frame"
Cohesion: 0.52
Nodes (6): frame(), Head, header(), inside(), modal(), window()

### Community 53 - "Plan: JOSM Parity"
Cohesion: 0.29
Nodes (6): Interface au même agencement que JOSM, JOSM, josm_style.rs (import_josm_style.py), Palette de commandes (Ctrl+K), Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 54 - "Plan: Principles"
Cohesion: 0.29
Nodes (5): Sauvegarde automatique et restauration après crash, Imagerie de fond XYZ/TMS avec cache disque, Plan par étapes 0–10, rosm — éditeur OSM en Rust inspiré de JOSM, Zoom par paliers comme JOSM

### Community 55 - "Plan: App and Styles"
Cohesion: 0.29
Nodes (7): carto_style.rs (import_carto_style.py, openstreetmap-carto), tools/compare_osm.py (comparaison pixel avec tuiles OSM), crate app (fenêtre, modes, panneaux, style.rs, render.rs), egui, glyphon (cosmic-text), Mode --script / --screenshot (faux événements), winit

### Community 56 - "Plan: Upload and API"
Cohesion: 0.33
Nodes (7): Gestion des conflits 409 (mien / leur), crate api (OAuth2, download, upload, conflits), keyring (Credential Manager / Keychain), tools/mock_osm.py (faux serveur OSM local), Upload changeset osmChange, ureq sur threads dédiés, Validation avant upload (osm::validate)

### Community 58 - "Plan: 3D Buildings"
Cohesion: 0.40
Nodes (6): crate b3d (maillage 3D sans GPU), earcutr, josm-3d-buildings plugin, Simple 3D Buildings (toits par minimum de plans), Vue 3D (port de josm-3d-buildings), wgpu (Vulkan Windows / Metal macOS)

### Community 59 - "Workspace Crates"
Cohesion: 0.60
Nodes (5): api, b3d, osm, presets, rosm

### Community 60 - "Button Kinds"
Cohesion: 0.50
Nodes (4): Kind, Danger, Plain, Primary

### Community 61 - "Conflict Resolution"
Cohesion: 0.50
Nodes (4): Resolve, Later, Mine, Theirs

## Knowledge Gaps
- **192 isolated node(s):** `Set`, `Bottom`, `Float`, `Left`, `Right` (+187 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 431 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `Validators` to `Panels and Tags Editor`, `formats.rs`, `Building 3D Panel`, `OSM API Client`, `Imagery Tiles`, `DataSet Index and Lookup`, `Prim`, `Network UI`, `style.rs`, `2D Tile Renderer`, `3D Scene Builder`, `App Layers and Files`, `sync.rs`, `Map View UI`, `read_osm`, `.intern`, `Undo Commands`, `Building Mesher`, `Building Hints and Heights`, `S3DB Tag Parsing`, `tiny`, `Draw Mode`?**
  _High betweenness centrality (0.215) - this node is a cross-community bridge._
- **Are the 38 inferred relationships involving `DataSet` (e.g. with `add_node()` and `add_way()`) actually correct?**
  _`DataSet` has 38 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Set`, `Bottom`, `Float` to the rest of the system?**
  _192 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Panels and Tags Editor` be split into smaller, more focused modules?**
  _Cohesion score 0.059574468085106386 - nodes in this community are weakly interconnected._
- **Why does `Prim` connect `Prim` to `Panels and Tags Editor`, `3D GPU Renderer`, `Building 3D Panel`, `Imagery Tiles`, `Validators`, `DataSet Index and Lookup`, `style.rs`, `App Editing Helpers`, `2D Tile Renderer`, `3D Scene Builder`, `App Layers and Files`, `sync.rs`, `Map View UI`, `.intern`, `Undo Commands`, `Building Mesher`, `Building Hints and Heights`, `S3DB Tag Parsing`, `Map Drag Modes`, `validation.rs`, `Tool Dialog Helpers`, `Draw Mode`, `.run`?**
  _High betweenness centrality (0.191) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Prim` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Prim` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.056842105263157895 - nodes in this community are weakly interconnected._