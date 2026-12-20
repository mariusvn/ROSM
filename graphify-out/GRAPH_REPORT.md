# Graph Report - rosm  (2026-12-20)

## Corpus Check
- 68 files · ~139,814 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 6 file(s) not represented in the graph (top: (none) 3, .osm 2, .xml 1)

## Summary
- 1806 nodes · 4414 edges · 90 communities (69 shown, 21 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 309 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `1a27da17`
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
- Point2
- Prim
- Network UI
- style.rs
- .run
- 2D Tile Renderer
- 3D Scene Builder
- Plan
- splash.rs
- sync.rs
- Map View UI
- read_osm
- .layer
- .ui
- osm/src/lib.rs
- mesher.rs
- rosm
- import_josm_style.py
- Keymap
- View Transform
- Script Input
- solids
- S3DB Tag Parsing
- labels.rs
- Map2d
- CI Workflow
- Mode
- App
- labels.rs
- Map Drag Modes
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- OpenPrimitive
- draw_target
- Plan: Performance
- Plan: Core Crates
- hex_color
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
- .error
- .receive
- quick.rs
- two_node_way
- download.rs
- carto_style.rs
- IssueCode
- Roof
- Ui
- icons.rs
- Theme
- preview.rs
- Pos2
- Language
- validation.rs
- rasterize
- row
- MainWindow
- screen_rect
- window_proc

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 171 edges
2. `Primitive` - 150 edges
3. `App` - 122 edges
4. `Action` - 87 edges
5. `Edit` - 57 edges
6. `Point2` - 33 edges
7. `EditResult` - 31 edges
8. `Roof` - 28 edges
9. `panel()` - 26 edges
10. `Way` - 22 edges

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
- 1-file cycle: `crates/app/src/net.rs -> crates/app/src/net.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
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

## Communities (90 total, 21 thin omitted)

### Community 0 - "Panels and Tags Editor"
Cohesion: 0.06
Nodes (71): describe(), apply_changes(), body_font(), bottom_band(), build_tag_vocabulary(), button_bar(), cell_id(), column() (+63 more)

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
Cohesion: 0.10
Nodes (44): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+36 more)

### Community 7 - "OSM API Client"
Cohesion: 0.06
Nodes (41): agent(), CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), download(), entry(), fetch() (+33 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.07
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.13
Nodes (30): DataSet, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes() (+22 more)

### Community 10 - "DataSet Index and Lookup"
Cohesion: 0.15
Nodes (9): bbox_rectangle(), distinct_nodes(), Member, Meta, Relation, State, Node, Relation (+1 more)

### Community 11 - "UI Theme"
Cohesion: 0.09
Nodes (34): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+26 more)

### Community 12 - "Point2"
Cohesion: 0.13
Nodes (26): gabled_roof(), area(), ccw(), centroid(), clip(), contains(), convex(), deepest() (+18 more)

### Community 13 - "Prim"
Cohesion: 0.08
Nodes (80): distance_to_segment(), Edit, point_in_ring(), Primitive, Node, Relation, Way, Way (+72 more)

### Community 14 - "Network UI"
Cohesion: 0.07
Nodes (20): App, change_counts(), ConflictState, geometry_signature(), Net, NetMessage, Conflict, Downloaded (+12 more)

### Community 15 - "style.rs"
Cohesion: 0.18
Nodes (21): ACTIVE_THEME, carto_way_style(), Cascade, cascade(), CASING, condition_holds(), josm_way_style(), kv_style() (+13 more)

### Community 17 - "2D Tile Renderer"
Cohesion: 0.14
Nodes (23): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+15 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.12
Nodes (13): CachedBuilding, every_shape_meshes(), GROUND, ground(), house(), is_selected(), LINE_STRIDE, MAX_PRIMITIVES (+5 more)

### Community 19 - "Plan"
Cohesion: 0.20
Nodes (11): Mesh, rgb(), build(), corner(), emit(), emit_for_test(), mix(), normalize() (+3 more)

### Community 20 - "splash.rs"
Cohesion: 0.08
Nodes (36): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+28 more)

### Community 21 - "sync.rs"
Cohesion: 0.12
Nodes (12): Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), merge_keeps_local_edits(), MergeReport, upload_action(), upload_problems_found() (+4 more)

### Community 22 - "Map View UI"
Cohesion: 0.13
Nodes (20): attribution(), centroid(), DIRECTION_ARROW_SPACING, in_visible_fill(), map_ui(), NODE_PICK_RADIUS, pick(), pick_with() (+12 more)

### Community 23 - "read_osm"
Cohesion: 0.20
Nodes (21): latlon_to_mercator(), merc_roundtrip(), mercator_to_latlon(), Node, osc_and_diff_roundtrip(), small_merge_updates_the_index(), actions_and_escaping(), escape_xml() (+13 more)

### Community 24 - ".layer"
Cohesion: 0.17
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - ".ui"
Cohesion: 0.10
Nodes (7): action_icon(), list_row(), Row, Action, Preset, search_window(), group_path()

### Community 26 - "osm/src/lib.rs"
Cohesion: 0.11
Nodes (11): bbox(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, MAX_MERCATOR_LATITUDE, multipolygon_rings(), Strings (+3 more)

### Community 27 - "mesher.rs"
Cohesion: 0.23
Nodes (19): signature(), areas_in(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+11 more)

### Community 29 - "rosm"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "View Transform"
Cohesion: 0.19
Nodes (5): MAX_STEP, METRES_PER_POINT_AT_STEP_0, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 33 - "Script Input"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "solids"
Cohesion: 0.22
Nodes (10): courtyard_and_heights(), heights(), Hint, hint(), Local, local_for(), roof_height_for(), Solid (+2 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.18
Nodes (18): Over, spec(), tag(), colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF (+10 more)

### Community 37 - "Map2d"
Cohesion: 0.13
Nodes (6): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileBuffers, TileDraw

### Community 38 - "CI Workflow"
Cohesion: 0.11
Nodes (18): runs-on, steps, strategy, jobs, build, os, name, on (+10 more)

### Community 39 - "Mode"
Cohesion: 0.22
Nodes (6): format_coordinate(), Mode, Building, Draw, Select, Zoom

### Community 40 - "App"
Cohesion: 0.13
Nodes (9): App, Clip, CustomSourceForm, file_name(), Layer, LoadedFile, PaletteState, time_ago() (+1 more)

### Community 41 - "labels.rs"
Cohesion: 0.18
Nodes (16): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+8 more)

### Community 42 - "Map Drag Modes"
Cohesion: 0.17
Nodes (8): Drag, Move, None, Rotate, RubberBand, Scale, ZoomBox, MapState

### Community 43 - "rosm"
Cohesion: 0.25
Nodes (8): AI-assisted development, Building and running, Licence, rosm, Third-party content, Translations, Useful options, What it does

### Community 44 - "tools_ui.rs"
Cohesion: 0.20
Nodes (4): parse_coords(), ToolDialog, Coords, Terrace

### Community 45 - "rosm"
Cohesion: 0.40
Nodes (4): Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.18
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 47 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 48 - "draw_target"
Cohesion: 0.36
Nodes (7): draw_mode(), draw_target(), DrawTarget, Empty, Node, Segment, node_visible()

### Community 49 - "Plan: Performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 50 - "Plan: Core Crates"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 51 - "hex_color"
Cohesion: 0.15
Nodes (14): button(), button_key(), ButtonKind, Danger, Plain, Primary, Cell, hex_color() (+6 more)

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

### Community 71 - ".receive"
Cohesion: 0.17
Nodes (10): Args, bench(), main(), parse_args(), START_MAXIMIZED, recent_files_from_string(), recent_files_keep_the_newest_once(), recent_files_to_string() (+2 more)

### Community 72 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 73 - "two_node_way"
Cohesion: 0.29
Nodes (3): merge_drag(), two_node_way(), undo_redo_and_index()

### Community 74 - "download.rs"
Cohesion: 0.21
Nodes (8): body(), footer(), App, area_square_degrees(), DownloadDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 75 - "carto_style.rs"
Cohesion: 0.20
Nodes (11): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Kind (+3 more)

### Community 76 - "IssueCode"
Cohesion: 0.13
Nodes (13): Results, IssueCode, CrossingBuildings, DuplicateNodes, HighwayThroughBuilding, LonelyNode, SelfIntersection, UnclosedArea (+5 more)

### Community 77 - "Roof"
Cohesion: 0.13
Nodes (15): Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped, Hipped (+7 more)

### Community 78 - "Ui"
Cohesion: 0.24
Nodes (11): alert(), DialogHeader, error_line(), frame(), header(), inside(), list_box(), modal() (+3 more)

### Community 79 - "icons.rs"
Cohesion: 0.30
Nodes (5): button(), button_at(), icon!, paint(), paint_with()

### Community 80 - "Theme"
Cohesion: 0.50
Nodes (4): set_theme(), Theme, Carto, Josm

### Community 81 - "preview.rs"
Cohesion: 0.23
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

### Community 82 - "Pos2"
Cohesion: 0.52
Nodes (4): draw_direction_arrows(), draw_plus(), overlays(), way_screen_points()

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 87 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

## Knowledge Gaps
- **200 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Action` (+195 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 536 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `validate.rs` to `Panels and Tags Editor`, `formats.rs`, `Building 3D Panel`, `OSM API Client`, `DataSet Index and Lookup`, `Prim`, `Network UI`, `style.rs`, `.run`, `2D Tile Renderer`, `3D Scene Builder`, `Plan`, `sync.rs`, `Map View UI`, `read_osm`, `osm/src/lib.rs`, `mesher.rs`, `solids`, `S3DB Tag Parsing`, `App`, `labels.rs`, `draw_target`, `two_node_way`, `Pos2`?**
  _High betweenness centrality (0.204) - this node is a cross-community bridge._
- **Are the 43 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 43 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _200 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Panels and Tags Editor` be split into smaller, more focused modules?**
  _Cohesion score 0.05899122807017544 - nodes in this community are weakly interconnected._
- **Why does `Primitive` connect `Prim` to `Panels and Tags Editor`, `3D GPU Renderer`, `Building 3D Panel`, `validate.rs`, `DataSet Index and Lookup`, `.run`, `2D Tile Renderer`, `3D Scene Builder`, `Plan`, `sync.rs`, `Map View UI`, `osm/src/lib.rs`, `mesher.rs`, `solids`, `S3DB Tag Parsing`, `App`, `labels.rs`, `Map Drag Modes`, `tools_ui.rs`, `draw_target`, `.error`, `validation.rs`?**
  _High betweenness centrality (0.178) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Primitive` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Primitive` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.058738738738738736 - nodes in this community are weakly interconnected._