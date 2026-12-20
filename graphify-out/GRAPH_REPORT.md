# Graph Report - rosm  (2026-12-20)

## Corpus Check
- 73 files · ~147,906 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 6 file(s) not represented in the graph (top: (none) 3, .osm 2, .xml 1)

## Summary
- 1917 nodes · 4717 edges · 99 communities (78 shown, 21 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 344 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `bc879fc6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Ui
- 3D GPU Renderer
- Action Enum
- formats.rs
- presets/src/lib.rs
- compare_osm.py
- Building 3D Panel
- api/src/lib.rs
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
- relations.rs
- splash.rs
- sync.rs
- Map View UI
- read_osm
- .layer
- .ui
- PanelId
- DataSet
- rosm
- import_josm_style.py
- Keymap
- View Transform
- Script Input
- review.rs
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
- panels.rs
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
- remote.rs
- .receive
- search.rs
- Tags
- Test
- carto_style.rs
- latlon_to_mercator
- Dock
- paint
- Theme
- preview.rs
- Pos2
- Language
- paint_text_fit
- rasterize
- screen_rect
- Ui
- upload
- fetch
- tag_cell
- Remote
- validation.rs
- download.rs
- MainWindow
- DialogHeader
- window_proc
- row
- Cell

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 186 edges
2. `Primitive` - 157 edges
3. `App` - 131 edges
4. `Action` - 90 edges
5. `Edit` - 61 edges
6. `Point2` - 33 edges
7. `EditResult` - 32 edges
8. `Kind` - 30 edges
9. `Roof` - 28 edges
10. `read_osm()` - 28 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `App` --references--> `Editor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/building3d.rs
- `App` --references--> `DownloadDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `Imagery`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/imagery.rs
- `App` --references--> `Net`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/net.rs

## Import Cycles
- 1-file cycle: `crates/app/src/net.rs -> crates/app/src/net.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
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

## Communities (99 total, 21 thin omitted)

### Community 0 - "Ui"
Cohesion: 0.37
Nodes (10): bottom_band(), button_bar(), column(), column_inner(), layers_bar(), panel_body(), panel_footer(), tags_bar() (+2 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.03
Nodes (69): Action, AddIntersections, AddNode, AddSource, AlignLine, Circle, CircleArc, CloseLayer (+61 more)

### Community 3 - "formats.rs"
Cohesion: 0.14
Nodes (14): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+6 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.05
Nodes (74): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+66 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.08
Nodes (21): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), login(), MAX_AREA, OSM_CLIENT_ID, parse_conflict() (+13 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.08
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.08
Nodes (40): Results, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes() (+32 more)

### Community 10 - "DataSet Index and Lookup"
Cohesion: 0.07
Nodes (22): bbox(), bbox_rectangle(), Change, Command, distinct_nodes(), EARTH_RADIUS_METRES, IndexEntry, MAX_MERCATOR_LATITUDE (+14 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.10
Nodes (37): courtyard_and_heights(), every_shape_meshes(), gabled_roof(), house(), corner(), emit(), emit_for_test(), normalize() (+29 more)

### Community 13 - "Prim"
Cohesion: 0.09
Nodes (78): distance_to_segment(), Edit, point_in_ring(), Way, add_closed_way(), add_open_way(), align_line(), centroid() (+70 more)

### Community 14 - "Network UI"
Cohesion: 0.07
Nodes (23): App, change_counts(), ConflictState, geometry_signature(), Net, NetMessage, Conflict, Downloaded (+15 more)

### Community 15 - "style.rs"
Cohesion: 0.18
Nodes (21): ACTIVE_THEME, carto_way_style(), Cascade, cascade(), CASING, condition_holds(), josm_way_style(), kv_style() (+13 more)

### Community 16 - ".layer"
Cohesion: 0.13
Nodes (3): App, App, panel()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.11
Nodes (23): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+15 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.10
Nodes (12): CachedBuilding, GROUND, ground(), LINE_STRIDE, MAX_PRIMITIVES, Mesh, sample_files(), Scene (+4 more)

### Community 19 - "relations.rs"
Cohesion: 0.16
Nodes (11): icon!, list_row(), message(), prim_icon(), selection(), App, bar(), new_member() (+3 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.15
Nodes (15): Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), node_coordinates(), osc_and_diff_roundtrip(), sample(), upload_action() (+7 more)

### Community 22 - "Map View UI"
Cohesion: 0.12
Nodes (23): attribution(), centroid(), describe(), DIRECTION_ARROW_SPACING, extrude_mode(), in_visible_fill(), map_ui(), NODE_PICK_RADIUS (+15 more)

### Community 23 - "read_osm"
Cohesion: 0.23
Nodes (18): mercator_to_latlon(), Meta, Node, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), pending_changeset_survives_a_save() (+10 more)

### Community 24 - ".layer"
Cohesion: 0.15
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - ".ui"
Cohesion: 0.12
Nodes (6): action_icon(), list_row(), Row, Action, Preset, search_window()

### Community 26 - "PanelId"
Cohesion: 0.18
Nodes (11): DISPLAY_ORDER, footer_height(), PanelId, Building3d, Layers, Preset, Relations, Selection (+3 more)

### Community 27 - "DataSet"
Cohesion: 0.14
Nodes (39): live_members(), is_selected(), signature(), areas_in(), build(), building_relations(), centre(), contains() (+31 more)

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
Cohesion: 0.20
Nodes (5): MAX_STEP, METRES_PER_POINT_AT_STEP_0, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 33 - "Script Input"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.17
Nodes (15): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+7 more)

### Community 37 - "Map2d"
Cohesion: 0.13
Nodes (6): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileBuffers, TileDraw

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "Mode"
Cohesion: 0.20
Nodes (7): format_coordinate(), Mode, Building, Draw, Extrude, Select, Zoom

### Community 40 - "App"
Cohesion: 0.11
Nodes (9): App, Clip, CustomSourceForm, file_name(), Layer, LoadedFile, PaletteState, time_ago() (+1 more)

### Community 41 - "labels.rs"
Cohesion: 0.16
Nodes (17): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+9 more)

### Community 42 - "Map Drag Modes"
Cohesion: 0.14
Nodes (9): Drag, Extrude, Move, None, Rotate, RubberBand, Scale, ZoomBox (+1 more)

### Community 43 - "rosm"
Cohesion: 0.25
Nodes (8): AI-assisted development, Building and running, Licence, rosm, Third-party content, Translations, Useful options, What it does

### Community 44 - "tools_ui.rs"
Cohesion: 0.13
Nodes (10): parse_coords(), SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords (+2 more)

### Community 45 - "rosm"
Cohesion: 0.40
Nodes (4): Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.19
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 47 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 48 - "draw_target"
Cohesion: 0.52
Nodes (7): draw_mode(), draw_target(), DrawTarget, Empty, Node, Segment, node_visible()

### Community 49 - "Plan: Performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 50 - "Plan: Core Crates"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 51 - "panels.rs"
Cohesion: 0.16
Nodes (22): apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), group_path(), kind_count_label() (+14 more)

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

### Community 70 - "remote.rs"
Cohesion: 0.15
Nodes (16): answers_over_http(), ChangesetTags, Command, Area, Imagery, Import, LoadObjects, parse() (+8 more)

### Community 71 - ".receive"
Cohesion: 0.27
Nodes (5): Args, bench(), main(), parse_args(), START_MAXIMIZED

### Community 72 - "search.rs"
Cohesion: 0.39
Nodes (5): josm_search_terms(), Query, Term, test_matches(), words()

### Community 73 - "Tags"
Cohesion: 0.23
Nodes (3): Strings, Symbol, Tags

### Community 74 - "Test"
Cohesion: 0.17
Nodes (15): Kind, Node, Relation, Way, parse_test(), Test, Closed, Id (+7 more)

### Community 75 - "carto_style.rs"
Cohesion: 0.20
Nodes (11): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Kind (+3 more)

### Community 76 - "latlon_to_mercator"
Cohesion: 0.67
Nodes (3): latlon_to_mercator(), merc_roundtrip(), small_merge_updates_the_index()

### Community 78 - "Dock"
Cohesion: 0.13
Nodes (11): detached(), Dock, .ALL, Bottom, Float, Left, Right, Separate (+3 more)

### Community 79 - "paint"
Cohesion: 0.33
Nodes (4): button(), button_at(), paint(), paint_with()

### Community 80 - "Theme"
Cohesion: 0.50
Nodes (4): set_theme(), Theme, Carto, Josm

### Community 81 - "preview.rs"
Cohesion: 0.23
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

### Community 82 - "Pos2"
Cohesion: 0.42
Nodes (6): draw_direction_arrows(), draw_plus(), extrude_preview(), overlays(), segment_under(), way_screen_points()

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "paint_text_fit"
Cohesion: 0.40
Nodes (7): body_font(), fit_text(), imagery_row(), layers(), paint_text_fit(), paint_visibility_checkbox(), weak_message()

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "Ui"
Cohesion: 0.19
Nodes (13): alert(), button(), button_key(), ButtonKind, Danger, Plain, Primary, hex_color() (+5 more)

### Community 91 - "upload"
Cohesion: 0.31
Nodes (6): login_rejects_a_wrong_state(), mock_server(), Prepared, prepared_sets_changeset(), upload(), upload_errors_are_sorted()

### Community 92 - "fetch"
Cohesion: 0.20
Nodes (14): agent(), download(), entry(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), forget() (+6 more)

### Community 93 - "tag_cell"
Cohesion: 0.39
Nodes (5): cell_id(), tag_cell(), tag_row(), TagRow, TagsState

### Community 94 - "Remote"
Cohesion: 0.22
Nodes (3): App, App, Remote

### Community 97 - "download.rs"
Cohesion: 0.21
Nodes (8): body(), footer(), App, area_square_degrees(), DownloadDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 100 - "DialogHeader"
Cohesion: 0.33
Nodes (9): DialogHeader, error_line(), frame(), header(), inside(), list_box(), modal(), spacer() (+1 more)

## Knowledge Gaps
- **220 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+215 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 562 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `Ui`, `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `validate.rs`, `Network UI`, `.layer`, `relations.rs`, `splash.rs`, `Map View UI`, `.ui`, `DataSet`, `Keymap`, `View Transform`, `Script Input`, `Map2d`, `Mode`, `Map Drag Modes`, `tools_ui.rs`, `draw_target`, `panels.rs`, `remote.rs`, `.receive`, `Dock`, `Pos2`, `paint_text_fit`, `tag_cell`, `Remote`, `validation.rs`, `download.rs`?**
  _High betweenness centrality (0.216) - this node is a cross-community bridge._
- **Are the 46 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 46 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _220 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.06298904538341157 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `DataSet` to `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `validate.rs`, `DataSet Index and Lookup`, `Prim`, `Network UI`, `style.rs`, `.layer`, `2D Tile Renderer`, `3D Scene Builder`, `relations.rs`, `sync.rs`, `Map View UI`, `read_osm`, `review.rs`, `App`, `labels.rs`, `draw_target`, `panels.rs`, `search.rs`, `Tags`, `Pos2`, `upload`, `fetch`?**
  _High betweenness centrality (0.178) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Primitive` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Primitive` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.028169014084507043 - nodes in this community are weakly interconnected._