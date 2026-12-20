# Graph Report - english-i18n  (2026-12-20)

## Corpus Check
- 66 files · ~133,926 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 6 file(s) not represented in the graph (top: (none) 3, .osm 2, .xml 1)

## Summary
- 1659 nodes · 4191 edges · 66 communities (49 shown, 17 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 285 edges (avg confidence: 0.67)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e67cfe55`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Panels and Tags Editor
- 3D GPU Renderer
- Action Enum
- formats.rs
- Presets Parser
- compare_osm.py
- Building 3D Panel
- OSM API Client
- Imagery Tiles
- validate.rs
- DataSet Index and Lookup
- UI Theme
- Roof Geometry
- Prim
- Network UI
- style.rs
- .layer
- 2D Tile Renderer
- 3D Scene Builder
- App Dialogs and Palette
- sync.rs
- Map View UI
- read_osm
- i18n/src/lib.rs
- App
- osm/src/lib.rs
- Building Mesher
- dialog.rs
- main
- import_josm_style.py
- Keymap
- View Transform
- Script Input
- mesher.rs
- S3DB Tag Parsing
- MockOsmHandler
- Kind
- CI Workflow
- Keymap
- two_node_way
- Map Drag Modes
- rosm
- Tool Dialog Helpers
- rosm
- draw_target
- Plan: Performance
- Plan: Core Crates
- crate app (fenêtre, modes, panneaux, style.rs, render.rs)
- Plan: Principles
- app_3d.rs
- Plan: Upload and API
- app_dialogs.rs
- Plan: 3D Buildings
- Workspace Crates
- app_main.rs
- app_map.rs
- Carto Symbols
- Plan: glam
- Plan: Remote Control
- app_panels.rs
- app_styles.rs
- b3d_api_presets.rs
- osm_core.rs
- osm_edit.rs

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 166 edges
2. `Primitive` - 150 edges
3. `App` - 115 edges
4. `Action` - 85 edges
5. `Edit` - 57 edges
6. `Point2` - 33 edges
7. `EditResult` - 31 edges
8. `Roof` - 28 edges
9. `panel()` - 27 edges
10. `selected_ways()` - 22 edges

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
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/sync.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/roofs.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (66 total, 17 thin omitted)

### Community 0 - "Panels and Tags Editor"
Cohesion: 0.06
Nodes (68): describe(), apply_changes(), body_font(), bottom_band(), build_tag_vocabulary(), button_bar(), cell_id(), column() (+60 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.03
Nodes (66): Action, AddIntersections, AddNode, AddSource, AlignLine, Circle, CircleArc, CloseLayer (+58 more)

### Community 3 - "formats.rs"
Cohesion: 0.14
Nodes (14): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+6 more)

### Community 4 - "Presets Parser"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.05
Nodes (74): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+66 more)

### Community 7 - "OSM API Client"
Cohesion: 0.07
Nodes (35): agent(), CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), download(), entry(), fetch() (+27 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.07
Nodes (24): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+16 more)

### Community 9 - "validate.rs"
Cohesion: 0.07
Nodes (42): count(), detail(), Results, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M (+34 more)

### Community 10 - "DataSet Index and Lookup"
Cohesion: 0.15
Nodes (6): bbox(), distinct_nodes(), State, Node, Relation, Way

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (34): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+26 more)

### Community 12 - "Roof Geometry"
Cohesion: 0.12
Nodes (31): gabled_roof(), corner(), emit(), normalize(), onion(), wall(), area(), ccw() (+23 more)

### Community 13 - "Prim"
Cohesion: 0.10
Nodes (74): distance_to_segment(), Edit, point_in_ring(), Way, add_closed_way(), add_open_way(), align_line(), centroid() (+66 more)

### Community 14 - "Network UI"
Cohesion: 0.09
Nodes (19): App, change_counts(), ConflictState, geometry_signature(), Net, NetMessage, Conflict, Downloaded (+11 more)

### Community 15 - "style.rs"
Cohesion: 0.05
Nodes (55): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, carto_min_zoom(), carto_oneway_arrows() (+47 more)

### Community 16 - ".layer"
Cohesion: 0.13
Nodes (3): App, App, panel()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.07
Nodes (32): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_FORMAT, DEPTH_ID_STEP, depth_of(), extend_bbox() (+24 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.09
Nodes (18): CachedBuilding, every_shape_meshes(), GROUND, ground(), house(), is_selected(), LINE_STRIDE, MAX_PRIMITIVES (+10 more)

### Community 20 - "App Dialogs and Palette"
Cohesion: 0.15
Nodes (7): action_icon(), list_row(), Row, Action, Preset, search_window(), group_path()

### Community 21 - "sync.rs"
Cohesion: 0.16
Nodes (11): Counts, DataSet, diff_must_match_what_was_sent(), escape_xml(), osc_and_diff_roundtrip(), upload_action(), upload_problems_found(), UploadAction (+3 more)

### Community 22 - "Map View UI"
Cohesion: 0.16
Nodes (17): attribution(), centroid(), in_visible_fill(), map_ui(), NODE_PICK_RADIUS, overlays(), pick(), pick_with() (+9 more)

### Community 23 - "read_osm"
Cohesion: 0.18
Nodes (17): latlon_to_mercator(), merc_roundtrip(), mercator_to_latlon(), small_merge_updates_the_index(), actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload() (+9 more)

### Community 24 - "i18n/src/lib.rs"
Cohesion: 0.11
Nodes (20): entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits(), is_plural() (+12 more)

### Community 25 - "App"
Cohesion: 0.10
Nodes (16): App, Clip, CustomSourceForm, file_name(), Layer, LoadedFile, PaletteState, time_ago() (+8 more)

### Community 26 - "osm/src/lib.rs"
Cohesion: 0.13
Nodes (12): bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, Member, Meta, multipolygon_rings() (+4 more)

### Community 27 - "Building Mesher"
Cohesion: 0.16
Nodes (22): signature(), areas_in(), building_relations(), centre(), contains(), footprints(), hidden(), inner() (+14 more)

### Community 28 - "dialog.rs"
Cohesion: 0.05
Nodes (54): alert(), BG, body(), BOX_LINE, button(), button_key(), ButtonKind, Danger (+46 more)

### Community 29 - "main"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.35
Nodes (5): ALL, defaults(), parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "View Transform"
Cohesion: 0.19
Nodes (5): MAX_STEP, METRES_PER_POINT_AT_STEP_0, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 33 - "Script Input"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "mesher.rs"
Cohesion: 0.20
Nodes (17): courtyard_and_heights(), build(), EDGE, EDGE_SELECTED, heights(), hint(), Local, local_for() (+9 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.17
Nodes (13): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+5 more)

### Community 37 - "Kind"
Cohesion: 0.18
Nodes (7): Kind, Node, Relation, Way, kind_label(), merge_keeps_local_edits(), MergeReport

### Community 38 - "CI Workflow"
Cohesion: 0.11
Nodes (17): runs-on, steps, strategy, jobs, build, os, name, on (+9 more)

### Community 40 - "two_node_way"
Cohesion: 0.36
Nodes (3): merge_drag(), two_node_way(), undo_redo_and_index()

### Community 42 - "Map Drag Modes"
Cohesion: 0.15
Nodes (8): Drag, Move, None, Rotate, RubberBand, Scale, ZoomBox, MapState

### Community 43 - "rosm"
Cohesion: 0.25
Nodes (8): AI-assisted development, Building and running, Licence, rosm, Third-party content, Translations, Useful options, What it does

### Community 44 - "Tool Dialog Helpers"
Cohesion: 0.11
Nodes (10): format_coordinate(), Mode, Building, Draw, Select, Zoom, parse_coords(), ToolDialog (+2 more)

### Community 45 - "rosm"
Cohesion: 0.40
Nodes (4): Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 48 - "draw_target"
Cohesion: 0.52
Nodes (7): draw_mode(), draw_target(), DrawTarget, Empty, Node, Segment, node_visible()

### Community 49 - "Plan: Performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 50 - "Plan: Core Crates"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 53 - "crate app (fenêtre, modes, panneaux, style.rs, render.rs)"
Cohesion: 0.15
Nodes (13): Interface au même agencement que JOSM, carto_style.rs (import_carto_style.py, openstreetmap-carto), tools/compare_osm.py (comparaison pixel avec tuiles OSM), crate app (fenêtre, modes, panneaux, style.rs, render.rs), egui, glyphon (cosmic-text), JOSM, josm_style.rs (import_josm_style.py) (+5 more)

### Community 54 - "Plan: Principles"
Cohesion: 0.25
Nodes (5): Sauvegarde automatique et restauration après crash, Imagerie de fond XYZ/TMS avec cache disque, Plan par étapes 0–10, rosm — éditeur OSM en Rust inspiré de JOSM, Zoom par paliers comme JOSM

### Community 56 - "Plan: Upload and API"
Cohesion: 0.33
Nodes (7): Gestion des conflits 409 (mien / leur), crate api (OAuth2, download, upload, conflits), keyring (Credential Manager / Keychain), tools/mock_osm.py (faux serveur OSM local), Upload changeset osmChange, ureq sur threads dédiés, Validation avant upload (osm::validate)

### Community 58 - "Plan: 3D Buildings"
Cohesion: 0.40
Nodes (6): crate b3d (maillage 3D sans GPU), earcutr, josm-3d-buildings plugin, Simple 3D Buildings (toits par minimum de plans), Vue 3D (port de josm-3d-buildings), wgpu (Vulkan Windows / Metal macOS)

### Community 59 - "Workspace Crates"
Cohesion: 0.73
Nodes (6): api, b3d, i18n, osm, presets, rosm

## Knowledge Gaps
- **193 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Action` (+188 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 471 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `Building Mesher` to `Panels and Tags Editor`, `formats.rs`, `Building 3D Panel`, `OSM API Client`, `validate.rs`, `DataSet Index and Lookup`, `Prim`, `Network UI`, `style.rs`, `.layer`, `2D Tile Renderer`, `3D Scene Builder`, `sync.rs`, `Map View UI`, `read_osm`, `App`, `osm/src/lib.rs`, `mesher.rs`, `Kind`, `two_node_way`, `draw_target`?**
  _High betweenness centrality (0.192) - this node is a cross-community bridge._
- **Are the 38 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 38 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _193 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Panels and Tags Editor` be split into smaller, more focused modules?**
  _Cohesion score 0.060398078242964996 - nodes in this community are weakly interconnected._
- **Why does `App` connect `App` to `Panels and Tags Editor`, `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `validate.rs`, `Network UI`, `.layer`, `2D Tile Renderer`, `Ui`, `App Dialogs and Palette`, `Map View UI`, `Building Mesher`, `dialog.rs`, `View Transform`, `Script Input`, `Keymap`, `Map Drag Modes`, `Tool Dialog Helpers`, `draw_target`?**
  _High betweenness centrality (0.154) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Primitive` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Primitive` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.058738738738738736 - nodes in this community are weakly interconnected._