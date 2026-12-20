# Graph Report - rosm  (2026-12-20)

## Corpus Check
- 67 files · ~136,453 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .osm 2, .xml 1)

## Summary
- 1703 nodes · 4223 edges · 75 communities (59 shown, 16 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 304 edges (avg confidence: 0.67)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `37ed43a1`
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
- PanelId
- sync.rs
- Map View UI
- read_osm
- .layer
- App
- osm/src/lib.rs
- DataSet
- Audit fixes for rosm (brief for an agent)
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
- node_style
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
- two_node_way
- carto_style.rs
- Tags
- Theme
- Pos2

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 171 edges
2. `Primitive` - 150 edges
3. `App` - 116 edges
4. `Action` - 85 edges
5. `Edit` - 57 edges
6. `Point2` - 33 edges
7. `EditResult` - 31 edges
8. `Roof` - 28 edges
9. `panel()` - 26 edges
10. `Tags` - 22 edges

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

## Communities (75 total, 16 thin omitted)

### Community 0 - "Panels and Tags Editor"
Cohesion: 0.09
Nodes (50): describe(), apply_changes(), body_font(), bottom_band(), build_tag_vocabulary(), button_bar(), cell_id(), column() (+42 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.03
Nodes (66): Action, AddIntersections, AddNode, AddSource, AlignLine, Circle, CircleArc, CloseLayer (+58 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (15): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+7 more)

### Community 4 - "Presets Parser"
Cohesion: 0.05
Nodes (47): paint(), Choice, collect_chunks(), Field, Check, Combo, Key, Label (+39 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.05
Nodes (74): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+66 more)

### Community 7 - "OSM API Client"
Cohesion: 0.06
Nodes (34): agent(), CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), download(), entry(), fetch() (+26 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.06
Nodes (30): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+22 more)

### Community 9 - "validate.rs"
Cohesion: 0.07
Nodes (42): count(), detail(), Results, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M (+34 more)

### Community 10 - "DataSet Index and Lookup"
Cohesion: 0.16
Nodes (8): distinct_nodes(), Member, Meta, Relation, State, Node, Relation, Way

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.12
Nodes (26): courtyard_and_heights(), Local, area(), ccw(), centroid(), clip(), convex(), deepest() (+18 more)

### Community 13 - "Prim"
Cohesion: 0.09
Nodes (76): distance_to_segment(), Edit, point_in_ring(), Way, add_closed_way(), add_open_way(), align_line(), centroid() (+68 more)

### Community 14 - "Network UI"
Cohesion: 0.07
Nodes (18): change_counts(), ConflictState, geometry_signature(), Net, NetMessage, Conflict, Downloaded, LoggedIn (+10 more)

### Community 15 - "style.rs"
Cohesion: 0.19
Nodes (20): ACTIVE_THEME, background(), carto_way_style(), Cascade, cascade(), CASING, condition_holds(), HOVER (+12 more)

### Community 16 - ".layer"
Cohesion: 0.10
Nodes (5): App, Failed, App, App, panel()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.14
Nodes (23): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+15 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.13
Nodes (13): CachedBuilding, gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE, MAX_PRIMITIVES (+5 more)

### Community 19 - "Plan"
Cohesion: 0.22
Nodes (10): every_shape_meshes(), Mesh, corner(), emit(), emit_for_test(), normalize(), onion(), outline() (+2 more)

### Community 20 - "PanelId"
Cohesion: 0.09
Nodes (21): detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left, Right (+13 more)

### Community 21 - "sync.rs"
Cohesion: 0.09
Nodes (18): Uploaded, Kind, Node, Relation, Way, Counts, DataSet, diff_must_match_what_was_sent() (+10 more)

### Community 22 - "Map View UI"
Cohesion: 0.13
Nodes (20): attribution(), centroid(), DIRECTION_ARROW_SPACING, in_visible_fill(), map_ui(), NODE_PICK_RADIUS, pick(), pick_with() (+12 more)

### Community 23 - "read_osm"
Cohesion: 0.21
Nodes (20): latlon_to_mercator(), merc_roundtrip(), mercator_to_latlon(), Node, osc_and_diff_roundtrip(), small_merge_updates_the_index(), actions_and_escaping(), escape_xml() (+12 more)

### Community 24 - ".layer"
Cohesion: 0.12
Nodes (20): entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits(), is_plural() (+12 more)

### Community 25 - "App"
Cohesion: 0.07
Nodes (17): action_icon(), App, Clip, CustomSourceForm, file_name(), format_coordinate(), Layer, list_row() (+9 more)

### Community 26 - "osm/src/lib.rs"
Cohesion: 0.13
Nodes (9): bbox(), bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, MAX_MERCATOR_LATITUDE, multipolygon_rings() (+1 more)

### Community 27 - "DataSet"
Cohesion: 0.14
Nodes (29): signature(), areas_in(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+21 more)

### Community 28 - "Audit fixes for rosm (brief for an agent)"
Cohesion: 0.12
Nodes (15): 1. An unrelated failure unlocks the UI during an upload → double upload, 2. Nodes beyond ±85.0511° latitude are moved on save and upload, 3. Combine silently reverses a way and flips its direction tags, 4. Version-less `.osm` files are uploadable (PBF reader blocks the same case), 5. The "upload outcome unknown" block is lost after a restart, 6. The upload form rescans the whole layer three times per frame, 7. No test for the OAuth `state` check, 8. The OSM XML writer exists twice (+7 more)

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
Cohesion: 0.31
Nodes (8): build(), heights(), hint(), mix(), Over, Solid, solids(), Spec

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.20
Nodes (16): spec(), colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS (+8 more)

### Community 37 - "Map2d"
Cohesion: 0.16
Nodes (6): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileBuffers, TileDraw

### Community 38 - "CI Workflow"
Cohesion: 0.11
Nodes (18): runs-on, steps, strategy, jobs, build, os, name, on (+10 more)

### Community 39 - "Mode"
Cohesion: 0.33
Nodes (5): Mode, Building, Draw, Select, Zoom

### Community 40 - "node_style"
Cohesion: 0.40
Nodes (5): node_style(), NodeStyle, Shape, Circle, Square

### Community 41 - "labels.rs"
Cohesion: 0.16
Nodes (17): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+9 more)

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
Cohesion: 0.05
Nodes (54): alert(), BG, body(), BOX_LINE, button(), button_key(), ButtonKind, Danger (+46 more)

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

### Community 73 - "two_node_way"
Cohesion: 0.39
Nodes (3): merge_drag(), two_node_way(), undo_redo_and_index()

### Community 75 - "carto_style.rs"
Cohesion: 0.20
Nodes (11): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Kind (+3 more)

### Community 76 - "Tags"
Cohesion: 0.23
Nodes (3): Strings, Symbol, Tags

### Community 80 - "Theme"
Cohesion: 0.50
Nodes (4): set_theme(), Theme, Carto, Josm

### Community 82 - "Pos2"
Cohesion: 0.52
Nodes (4): draw_direction_arrows(), draw_plus(), overlays(), way_screen_points()

## Knowledge Gaps
- **197 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Action` (+192 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 494 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `DataSet` to `Panels and Tags Editor`, `formats.rs`, `Building 3D Panel`, `OSM API Client`, `validate.rs`, `DataSet Index and Lookup`, `Prim`, `Network UI`, `style.rs`, `.layer`, `2D Tile Renderer`, `3D Scene Builder`, `sync.rs`, `Map View UI`, `read_osm`, `App`, `osm/src/lib.rs`, `solids`, `S3DB Tag Parsing`, `labels.rs`, `draw_target`, `two_node_way`, `Tags`, `Pos2`?**
  _High betweenness centrality (0.190) - this node is a cross-community bridge._
- **Are the 43 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 43 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _197 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Panels and Tags Editor` be split into smaller, more focused modules?**
  _Cohesion score 0.09423076923076923 - nodes in this community are weakly interconnected._
- **Why does `Primitive` connect `DataSet` to `Panels and Tags Editor`, `3D GPU Renderer`, `Building 3D Panel`, `validate.rs`, `DataSet Index and Lookup`, `Prim`, `.layer`, `2D Tile Renderer`, `3D Scene Builder`, `sync.rs`, `Map View UI`, `App`, `osm/src/lib.rs`, `solids`, `S3DB Tag Parsing`, `labels.rs`, `Map Drag Modes`, `tools_ui.rs`, `draw_target`, `Tags`?**
  _High betweenness centrality (0.162) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Primitive` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Primitive` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.058738738738738736 - nodes in this community are weakly interconnected._