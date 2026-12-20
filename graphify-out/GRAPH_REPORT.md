# Graph Report - rosm  (2026-12-20)

## Corpus Check
- 66 files · ~134,734 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .osm 2, .xml 1)

## Summary
- 1671 nodes · 4182 edges · 86 communities (65 shown, 21 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 286 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ddc205c0`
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
- .layer
- 2D Tile Renderer
- 3D Scene Builder
- Plan
- App Dialogs and Palette
- sync.rs
- Map View UI
- read_osm
- .layer
- App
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
- Map2d
- CI Workflow
- Keymap
- IssueCode
- labels.rs
- Map Drag Modes
- rosm
- tools_ui.rs
- rosm
- .net_dialogs
- .ui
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
- ButtonKind
- .new
- carto_style.rs
- Tags
- preview.rs
- row
- table
- MapCallback
- modal
- Pos2
- validation.rs
- Smooth
- Resolve

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 166 edges
2. `Primitive` - 150 edges
3. `App` - 116 edges
4. `Action` - 85 edges
5. `Edit` - 57 edges
6. `Point2` - 33 edges
7. `EditResult` - 31 edges
8. `Roof` - 28 edges
9. `panel()` - 26 edges
10. `selected_ways()` - 22 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `Imagery`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/imagery.rs
- `select_mode()` --calls--> `inside()`  [INFERRED]
  crates/app/src/map.rs → crates/app/src/dialog.rs
- `draw()` --calls--> `way_screen_points()`  [INFERRED]
  crates/app/src/labels.rs → crates/app/src/map.rs
- `App` --references--> `Editor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/building3d.rs
- `App` --references--> `DownloadDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs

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

## Communities (86 total, 21 thin omitted)

### Community 0 - "Panels and Tags Editor"
Cohesion: 0.06
Nodes (69): describe(), apply_changes(), body_font(), bottom_band(), build_tag_vocabulary(), button_bar(), cell_id(), column() (+61 more)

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
Cohesion: 0.07
Nodes (35): agent(), CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), download(), entry(), fetch() (+27 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.07
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.13
Nodes (30): DataSet, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes() (+22 more)

### Community 10 - "DataSet Index and Lookup"
Cohesion: 0.12
Nodes (11): distinct_nodes(), Member, merge_drag(), Meta, Relation, State, Node, Relation (+3 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.18
Nodes (23): courtyard_and_heights(), centre(), contains(), footprints(), inner(), area(), ccw(), centroid() (+15 more)

### Community 13 - "Prim"
Cohesion: 0.09
Nodes (78): distance_to_segment(), Edit, point_in_ring(), Primitive, Node, Relation, Way, Way (+70 more)

### Community 14 - "Network UI"
Cohesion: 0.11
Nodes (14): App, change_counts(), ConflictState, geometry_signature(), Net, NetMessage, Conflict, Downloaded (+6 more)

### Community 15 - "style.rs"
Cohesion: 0.15
Nodes (25): ACTIVE_THEME, background(), carto_way_style(), Cascade, cascade(), CASING, condition_holds(), HOVER (+17 more)

### Community 16 - ".layer"
Cohesion: 0.13
Nodes (3): App, App, panel()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.13
Nodes (22): area_geometry(), AreaVertex, carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon(), LayerGpu (+14 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.16
Nodes (10): CachedBuilding, gabled_roof(), GROUND, ground(), house(), LINE_STRIDE, MAX_PRIMITIVES, Scene (+2 more)

### Community 19 - "Plan"
Cohesion: 0.17
Nodes (10): every_shape_meshes(), Mesh, corner(), emit(), emit_for_test(), normalize(), onion(), outline() (+2 more)

### Community 20 - "App Dialogs and Palette"
Cohesion: 0.19
Nodes (7): action_icon(), list_row(), Row, Action, Preset, search_window(), group_path()

### Community 21 - "sync.rs"
Cohesion: 0.08
Nodes (18): Kind, Node, Relation, Way, Counts, DataSet, diff_must_match_what_was_sent(), escape_xml() (+10 more)

### Community 22 - "Map View UI"
Cohesion: 0.13
Nodes (20): attribution(), centroid(), DIRECTION_ARROW_SPACING, in_visible_fill(), map_ui(), NODE_PICK_RADIUS, pick(), pick_with() (+12 more)

### Community 23 - "read_osm"
Cohesion: 0.20
Nodes (17): latlon_to_mercator(), merc_roundtrip(), mercator_to_latlon(), small_merge_updates_the_index(), actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload() (+9 more)

### Community 24 - ".layer"
Cohesion: 0.11
Nodes (20): entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits(), is_plural() (+12 more)

### Community 25 - "App"
Cohesion: 0.11
Nodes (8): App, Clip, CustomSourceForm, format_coordinate(), LoadedFile, PaletteState, TagRow, TagsState

### Community 26 - "osm/src/lib.rs"
Cohesion: 0.11
Nodes (10): bbox(), bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, multipolygon_rings(), Strings (+2 more)

### Community 27 - "DataSet"
Cohesion: 0.20
Nodes (15): is_selected(), sample_files(), signature(), union(), areas_in(), building_relations(), hidden(), is_area() (+7 more)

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
Cohesion: 0.35
Nodes (5): ALL, defaults(), parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "View Transform"
Cohesion: 0.19
Nodes (5): MAX_STEP, METRES_PER_POINT_AT_STEP_0, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 33 - "Script Input"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "solids"
Cohesion: 0.22
Nodes (17): build(), EDGE, EDGE_SELECTED, heights(), Hint, hint(), Local, local_for() (+9 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.17
Nodes (15): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+7 more)

### Community 37 - "Map2d"
Cohesion: 0.19
Nodes (4): DEPTH_FORMAT, Map2d, Pipelines, tile_origin()

### Community 38 - "CI Workflow"
Cohesion: 0.11
Nodes (18): runs-on, steps, strategy, jobs, build, os, name, on (+10 more)

### Community 40 - "IssueCode"
Cohesion: 0.13
Nodes (13): Results, IssueCode, CrossingBuildings, DuplicateNodes, HighwayThroughBuilding, LonelyNode, SelfIntersection, UnclosedArea (+5 more)

### Community 41 - "labels.rs"
Cohesion: 0.15
Nodes (17): icon!, carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT (+9 more)

### Community 42 - "Map Drag Modes"
Cohesion: 0.17
Nodes (8): Drag, Move, None, Rotate, RubberBand, Scale, ZoomBox, MapState

### Community 43 - "rosm"
Cohesion: 0.25
Nodes (8): AI-assisted development, Building and running, Licence, rosm, Third-party content, Translations, Useful options, What it does

### Community 44 - "tools_ui.rs"
Cohesion: 0.13
Nodes (8): Mode, Building, Draw, Select, Zoom, ToolDialog, Coords, Terrace

### Community 45 - "rosm"
Cohesion: 0.40
Nodes (4): Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - ".net_dialogs"
Cohesion: 0.21
Nodes (16): alert(), body(), button(), button_key(), error_line(), footer(), hex_color(), hint() (+8 more)

### Community 47 - ".ui"
Cohesion: 0.15
Nodes (4): file_name(), Layer, time_ago(), write_atomic()

### Community 48 - "draw_target"
Cohesion: 0.36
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
Cohesion: 0.26
Nodes (6): App, area_square_degrees(), DownloadDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 72 - "paint"
Cohesion: 0.33
Nodes (4): button(), button_at(), paint(), paint_with()

### Community 73 - "ButtonKind"
Cohesion: 0.50
Nodes (4): ButtonKind, Danger, Plain, Primary

### Community 74 - ".new"
Cohesion: 0.31
Nodes (5): Args, bench(), main(), parse_args(), bench_tessellate()

### Community 75 - "carto_style.rs"
Cohesion: 0.20
Nodes (11): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Kind (+3 more)

### Community 76 - "Tags"
Cohesion: 0.20
Nodes (7): node_style(), NodeStyle, Shape, Circle, Square, Node, Tags

### Community 81 - "modal"
Cohesion: 0.52
Nodes (6): DialogHeader, frame(), header(), inside(), modal(), window()

### Community 82 - "Pos2"
Cohesion: 0.52
Nodes (4): draw_direction_arrows(), draw_plus(), overlays(), way_screen_points()

### Community 84 - "Smooth"
Cohesion: 0.29
Nodes (6): ellipse_slope(), Smooth, Cone, Dome, Round, up()

### Community 85 - "Resolve"
Cohesion: 0.50
Nodes (4): Resolve, Later, Mine, Theirs

## Knowledge Gaps
- **194 isolated node(s):** `None`, `Error`, `None`, `Move`, `Rotate` (+189 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 475 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `validate.rs` to `Panels and Tags Editor`, `formats.rs`, `Building 3D Panel`, `OSM API Client`, `DataSet Index and Lookup`, `Point2`, `Prim`, `Network UI`, `style.rs`, `.layer`, `2D Tile Renderer`, `3D Scene Builder`, `sync.rs`, `Map View UI`, `read_osm`, `App`, `osm/src/lib.rs`, `DataSet`, `solids`, `labels.rs`, `.ui`, `draw_target`, `.new`, `Tags`, `Pos2`?**
  _High betweenness centrality (0.210) - this node is a cross-community bridge._
- **Are the 38 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 38 INFERRED edges - model-reasoned connections that need verification._
- **What connects `None`, `Error`, `None` to the rest of the system?**
  _194 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Panels and Tags Editor` be split into smaller, more focused modules?**
  _Cohesion score 0.059574468085106386 - nodes in this community are weakly interconnected._
- **Why does `App` connect `App` to `Panels and Tags Editor`, `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `Prim`, `Network UI`, `.layer`, `App Dialogs and Palette`, `Map View UI`, `View Transform`, `Script Input`, `Map2d`, `Keymap`, `IssueCode`, `Map Drag Modes`, `tools_ui.rs`, `.ui`, `draw_target`, `download.rs`, `.new`, `Pos2`, `validation.rs`?**
  _High betweenness centrality (0.183) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Primitive` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Primitive` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.058738738738738736 - nodes in this community are weakly interconnected._