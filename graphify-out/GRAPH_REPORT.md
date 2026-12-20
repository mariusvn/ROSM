# Graph Report - rosm  (2026-12-20)

## Corpus Check
- 66 files · ~133,938 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .osm 2, .xml 1)

## Summary
- 1660 nodes · 4198 edges · 81 communities (57 shown, 24 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 284 edges (avg confidence: 0.67)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `1b456acd`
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
- .ui
- App Dialogs and Palette
- sync.rs
- Map View UI
- read_osm
- .layer
- Sym
- osm/src/lib.rs
- DataSet
- dialog.rs
- rosm
- import_josm_style.py
- Keymap
- View Transform
- Script Input
- solids
- S3DB Tag Parsing
- labels.rs
- .merge
- CI Workflow
- Keymap
- tiny
- labels.rs
- Map Drag Modes
- rosm
- tools_ui.rs
- rosm
- Ui
- .run
- draw_target
- Plan: Performance
- Plan: Core Crates
- Roof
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
- quick.rs
- download.rs
- paint
- .net_dialogs
- .new
- Symbol
- Mode
- row
- table
- ToolDialog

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

## Communities (81 total, 24 thin omitted)

### Community 0 - "Panels and Tags Editor"
Cohesion: 0.06
Nodes (68): apply_changes(), body_font(), bottom_band(), build_tag_vocabulary(), button_bar(), cell_id(), column(), column_inner() (+60 more)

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
Nodes (39): agent(), CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), download(), entry(), fetch() (+31 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.07
Nodes (24): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+16 more)

### Community 9 - "validate.rs"
Cohesion: 0.07
Nodes (43): count(), detail(), Results, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M (+35 more)

### Community 10 - "DataSet Index and Lookup"
Cohesion: 0.18
Nodes (6): Member, Relation, State, Node, Relation, Way

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (34): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+26 more)

### Community 12 - "Roof Geometry"
Cohesion: 0.11
Nodes (33): courtyard_and_heights(), corner(), emit(), emit_for_test(), normalize(), onion(), outline(), wall() (+25 more)

### Community 13 - "Prim"
Cohesion: 0.09
Nodes (79): distance_to_segment(), Edit, point_in_ring(), Primitive, Node, Relation, Way, Way (+71 more)

### Community 14 - "Network UI"
Cohesion: 0.08
Nodes (19): App, change_counts(), ConflictState, geometry_signature(), Net, NetMessage, Conflict, Downloaded (+11 more)

### Community 15 - "style.rs"
Cohesion: 0.07
Nodes (39): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, paint(), ACTIVE_THEME (+31 more)

### Community 16 - ".layer"
Cohesion: 0.22
Nodes (3): App, App, panel()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.07
Nodes (29): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_FORMAT, DEPTH_ID_STEP, depth_of(), extend_bbox() (+21 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.11
Nodes (15): CachedBuilding, every_shape_meshes(), gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE (+7 more)

### Community 20 - "App Dialogs and Palette"
Cohesion: 0.15
Nodes (7): action_icon(), list_row(), Row, Action, Preset, search_window(), frame()

### Community 21 - "sync.rs"
Cohesion: 0.13
Nodes (13): Meta, Counts, DataSet, diff_must_match_what_was_sent(), escape_xml(), kind_label(), osc_and_diff_roundtrip(), upload_action() (+5 more)

### Community 22 - "Map View UI"
Cohesion: 0.15
Nodes (18): attribution(), centroid(), describe(), in_visible_fill(), map_ui(), NODE_PICK_RADIUS, overlays(), pick() (+10 more)

### Community 23 - "read_osm"
Cohesion: 0.20
Nodes (17): latlon_to_mercator(), merc_roundtrip(), mercator_to_latlon(), small_merge_updates_the_index(), actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload() (+9 more)

### Community 24 - ".layer"
Cohesion: 0.12
Nodes (20): entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits(), is_plural() (+12 more)

### Community 25 - "Sym"
Cohesion: 0.15
Nodes (9): App, Clip, CustomSourceForm, file_name(), LoadedFile, PaletteState, write_atomic(), TagRow (+1 more)

### Community 26 - "osm/src/lib.rs"
Cohesion: 0.11
Nodes (9): bbox(), bbox_rectangle(), Change, Command, distinct_nodes(), EARTH_RADIUS_METRES, IndexEntry, multipolygon_rings() (+1 more)

### Community 27 - "DataSet"
Cohesion: 0.24
Nodes (20): signature(), areas_in(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+12 more)

### Community 28 - "dialog.rs"
Cohesion: 0.18
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 29 - "rosm"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.38
Nodes (5): ALL, defaults(), parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "View Transform"
Cohesion: 0.19
Nodes (5): MAX_STEP, METRES_PER_POINT_AT_STEP_0, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 33 - "Script Input"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "solids"
Cohesion: 0.20
Nodes (13): build(), heights(), Hint, hint(), Local, local_for(), mix(), Over (+5 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.20
Nodes (16): spec(), colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS (+8 more)

### Community 38 - "CI Workflow"
Cohesion: 0.11
Nodes (18): runs-on, steps, strategy, jobs, build, os, name, on (+10 more)

### Community 40 - "tiny"
Cohesion: 0.36
Nodes (3): merge_drag(), two_node_way(), undo_redo_and_index()

### Community 41 - "labels.rs"
Cohesion: 0.16
Nodes (17): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+9 more)

### Community 42 - "Map Drag Modes"
Cohesion: 0.15
Nodes (8): Drag, Move, None, Rotate, RubberBand, Scale, ZoomBox, MapState

### Community 43 - "rosm"
Cohesion: 0.25
Nodes (8): AI-assisted development, Building and running, Licence, rosm, Third-party content, Translations, Useful options, What it does

### Community 45 - "rosm"
Cohesion: 0.40
Nodes (4): Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "Ui"
Cohesion: 0.22
Nodes (13): time_ago(), body(), DialogHeader, error_line(), footer(), header(), hint(), inside() (+5 more)

### Community 48 - "draw_target"
Cohesion: 0.52
Nodes (7): draw_mode(), draw_target(), DrawTarget, Empty, Node, Segment, node_visible()

### Community 49 - "Plan: Performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 50 - "Plan: Core Crates"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 51 - "Roof"
Cohesion: 0.12
Nodes (16): SHAPES, Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped (+8 more)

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

### Community 70 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 71 - "download.rs"
Cohesion: 0.23
Nodes (6): App, area_square_degrees(), DownloadDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 72 - "paint"
Cohesion: 0.30
Nodes (5): button(), button_at(), icon!, paint(), paint_with()

### Community 73 - ".net_dialogs"
Cohesion: 0.24
Nodes (11): alert(), button(), button_key(), ButtonKind, Danger, Plain, Primary, hex_color() (+3 more)

### Community 74 - ".new"
Cohesion: 0.23
Nodes (8): Args, bench(), main(), parse_args(), set_theme(), Theme, Carto, Josm

### Community 77 - "Mode"
Cohesion: 0.33
Nodes (5): Mode, Building, Draw, Select, Zoom

### Community 80 - "ToolDialog"
Cohesion: 0.67
Nodes (3): ToolDialog, Coords, Terrace

## Knowledge Gaps
- **193 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Action` (+188 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 470 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **24 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `DataSet` to `Panels and Tags Editor`, `formats.rs`, `Building 3D Panel`, `OSM API Client`, `validate.rs`, `DataSet Index and Lookup`, `Prim`, `Network UI`, `style.rs`, `2D Tile Renderer`, `3D Scene Builder`, `sync.rs`, `Map View UI`, `read_osm`, `Sym`, `osm/src/lib.rs`, `solids`, `S3DB Tag Parsing`, `.merge`, `tiny`, `labels.rs`, `.run`, `draw_target`, `.add_layer`, `Symbol`?**
  _High betweenness centrality (0.223) - this node is a cross-community bridge._
- **Are the 38 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 38 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _193 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Panels and Tags Editor` be split into smaller, more focused modules?**
  _Cohesion score 0.06124357176250585 - nodes in this community are weakly interconnected._
- **Why does `App` connect `Sym` to `Panels and Tags Editor`, `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `validate.rs`, `Prim`, `Network UI`, `.layer`, `2D Tile Renderer`, `.ui`, `App Dialogs and Palette`, `Map View UI`, `View Transform`, `Script Input`, `Keymap`, `Map Drag Modes`, `tools_ui.rs`, `Ui`, `.run`, `draw_target`, `download.rs`, `.new`, `.add_layer`, `Mode`, `ToolDialog`?**
  _High betweenness centrality (0.176) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Primitive` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Primitive` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.058738738738738736 - nodes in this community are weakly interconnected._