# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 80 files · ~218,166 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2134 nodes · 5250 edges · 96 communities (75 shown, 21 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 422 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `44165e20`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- labels.rs
- 3D GPU Renderer
- Action Enum
- formats.rs
- presets/src/lib.rs
- compare_osm.py
- Building 3D Panel
- api/src/lib.rs
- Imagery Tiles
- validate.rs
- .update
- UI Theme
- Point2
- Primitive
- net.rs
- App
- .layer
- 2D Tile Renderer
- 3D Scene Builder
- DataSet
- splash.rs
- sync.rs
- map.rs
- read_osm
- .layer
- Primitive
- style.rs
- join_areas.rs
- rosm
- import_josm_style.py
- Keymap
- .run
- measurement.rs
- review.rs
- S3DB Tag Parsing
- labels.rs
- validation.rs
- CI Workflow
- PanelId
- carto_style.rs
- preview.rs
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- Tags
- JOSM
- two_node_way
- crate app (fenêtre, modes, panneaux, style.rs, render.rs)
- Plan: Principles
- app_3d.rs
- crate osm (modèle, XML, commandes, undo, index spatial)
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
- Kind
- TagsState
- Ui
- Mode
- Test
- download.rs
- attributes
- osm/src/lib.rs
- relations.rs
- OpenPrimitive
- Map2d
- Language
- .net_dialogs
- rasterize
- suggestion.yml
- screen_rect
- panels.rs
- Contributing to rosm
- quick.rs
- fetch
- contact_links
- theme
- MainWindow
- window_proc
- mock_server
- DiffEntry

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 205 edges
2. `Primitive` - 169 edges
3. `App` - 135 edges
4. `Action` - 107 edges
5. `Edit` - 76 edges
6. `EditResult` - 36 edges
7. `Kind` - 35 edges
8. `Point2` - 33 edges
9. `read_osm()` - 30 edges
10. `Roof` - 28 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `WAYS_0_1` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs
- `login()` --calls--> `reply()`  [INFERRED]
  crates/api/src/lib.rs → crates/app/src/remote.rs
- `App` --references--> `Editor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/building3d.rs

## Import Cycles
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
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

## Communities (96 total, 21 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.17
Nodes (16): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+8 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (86): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+78 more)

### Community 3 - "formats.rs"
Cohesion: 0.13
Nodes (15): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+7 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.09
Nodes (46): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+38 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.09
Nodes (21): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, entry(), forget(), history_parsing(), HistoryVersion, load(), login() (+13 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.06
Nodes (32): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+24 more)

### Community 9 - "validate.rs"
Cohesion: 0.15
Nodes (26): DataSet, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes() (+18 more)

### Community 10 - ".update"
Cohesion: 0.15
Nodes (8): distinct_nodes(), Member, Relation, State, Node, Relation, Way, merge_layer_carries_edits_and_renumbers_new_objects()

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (34): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+26 more)

### Community 12 - "Point2"
Cohesion: 0.15
Nodes (24): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+16 more)

### Community 13 - "Primitive"
Cohesion: 0.07
Nodes (98): parse_coords(), insert_nodes_lying_on_segments(), distance_to_segment(), Edit, Primitive, Node, Relation, Way (+90 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (28): change_counts(), ConflictState, history_changes(), history_lists_what_changed(), HistoryWindow, Net, NetMessage, Conflict (+20 more)

### Community 15 - "App"
Cohesion: 0.07
Nodes (15): action_icon(), App, CustomSourceForm, file_name(), format_coordinate(), Layer, list_row(), LoadedFile (+7 more)

### Community 17 - "2D Tile Renderer"
Cohesion: 0.11
Nodes (24): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+16 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.09
Nodes (16): CachedBuilding, every_shape_meshes(), gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE (+8 more)

### Community 19 - "DataSet"
Cohesion: 0.28
Nodes (15): signature(), areas_in(), building_relations(), centre(), contains(), footprints(), hidden(), inner() (+7 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.11
Nodes (19): Meta, Counts, DataSet, diff_must_match_what_was_sent(), merge_keeps_local_edits(), MergeReport, merging_a_cut_way_blocks_the_upload(), node_coordinates() (+11 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (53): attribution(), centroid(), describe(), DIRECTION_ARROW_SPACING, Drag, Extrude, Move, None (+45 more)

### Community 23 - "read_osm"
Cohesion: 0.18
Nodes (17): latlon_to_mercator(), merc_roundtrip(), mercator_to_latlon(), Node, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload() (+9 more)

### Community 24 - ".layer"
Cohesion: 0.16
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "Primitive"
Cohesion: 0.13
Nodes (26): courtyard_and_heights(), Mesh, build(), corner(), EDGE, EDGE_SELECTED, emit(), emit_for_test() (+18 more)

### Community 26 - "style.rs"
Cohesion: 0.16
Nodes (22): ACTIVE_THEME, carto_way_style(), Cascade, cascade(), CASING, condition_holds(), josm_way_style(), kv_style() (+14 more)

### Community 27 - "join_areas.rs"
Cohesion: 0.10
Nodes (45): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+37 more)

### Community 29 - "rosm"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - ".run"
Cohesion: 0.24
Nodes (3): clipboard_tags(), App, Failed

### Community 33 - "measurement.rs"
Cohesion: 0.08
Nodes (22): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+14 more)

### Community 34 - "review.rs"
Cohesion: 0.36
Nodes (11): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+3 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.08
Nodes (28): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+20 more)

### Community 37 - "validation.rs"
Cohesion: 0.10
Nodes (19): count(), detail(), Results, Fix, Delete, MergeNodes, Issue, IssueCode (+11 more)

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "PanelId"
Cohesion: 0.09
Nodes (24): detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left, Right (+16 more)

### Community 40 - "carto_style.rs"
Cohesion: 0.27
Nodes (8): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Rule

### Community 42 - "preview.rs"
Cohesion: 0.21
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

### Community 43 - "rosm"
Cohesion: 0.22
Nodes (9): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Third-party content, Translations, Useful options (+1 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.18
Nodes (10): SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords, JoinTags (+2 more)

### Community 45 - "rosm"
Cohesion: 0.29
Nodes (6): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.08
Nodes (43): alert(), BG, body(), BOX_LINE, button(), button_key(), ButtonKind, Danger (+35 more)

### Community 47 - "Tags"
Cohesion: 0.29
Nodes (3): Strings, Symbol, Tags

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "two_node_way"
Cohesion: 0.33
Nodes (3): merge_drag(), two_node_way(), undo_redo_and_index()

### Community 53 - "crate app (fenêtre, modes, panneaux, style.rs, render.rs)"
Cohesion: 0.14
Nodes (11): Mode --bench et overlay F12, Cache de maillage par bâtiment, carto_style.rs (import_carto_style.py, openstreetmap-carto), Cibles chiffrées de performance, tools/compare_osm.py (comparaison pixel avec tuiles OSM), crate app (fenêtre, modes, panneaux, style.rs, render.rs), egui, glyphon (cosmic-text) (+3 more)

### Community 54 - "Plan: Principles"
Cohesion: 0.25
Nodes (5): Sauvegarde automatique et restauration après crash, Imagerie de fond XYZ/TMS avec cache disque, Plan par étapes 0–10, rosm — éditeur OSM en Rust inspiré de JOSM, Zoom par paliers comme JOSM

### Community 56 - "crate osm (modèle, XML, commandes, undo, index spatial)"
Cohesion: 0.15
Nodes (14): Gestion des conflits 409 (mien / leur), crate api (OAuth2, download, upload, conflits), crate osm (modèle, XML, commandes, undo, index spatial), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), keyring (Credential Manager / Keychain), tools/mock_osm.py (faux serveur OSM local), OAuth 2.0 PKCE avec redirection loopback, Panneau « Bâtiment 3D » (+6 more)

### Community 58 - "Plan: 3D Buildings"
Cohesion: 0.40
Nodes (6): crate b3d (maillage 3D sans GPU), earcutr, josm-3d-buildings plugin, Simple 3D Buildings (toits par minimum de plans), Vue 3D (port de josm-3d-buildings), wgpu (Vulkan Windows / Metal macOS)

### Community 59 - "Workspace Crates"
Cohesion: 0.73
Nodes (6): api, b3d, i18n, osm, presets, rosm

### Community 70 - "Kind"
Cohesion: 0.09
Nodes (25): Clip, answers_over_http(), App, ChangesetTags, Command, Area, Imagery, Import (+17 more)

### Community 71 - "TagsState"
Cohesion: 0.26
Nodes (6): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), tag_cell(), tag_row()

### Community 72 - "Ui"
Cohesion: 0.22
Nodes (19): body_font(), bottom_band(), column(), column_inner(), fit_text(), imagery_row(), layers(), layers_bar() (+11 more)

### Community 73 - "Mode"
Cohesion: 0.20
Nodes (9): Mode, Building, BuildingPart, Draw, Extrude, Lasso, Measure, Select (+1 more)

### Community 74 - "Test"
Cohesion: 0.17
Nodes (16): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+8 more)

### Community 75 - "download.rs"
Cohesion: 0.20
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 78 - "osm/src/lib.rs"
Cohesion: 0.11
Nodes (9): bbox(), bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, MAX_MERCATOR_LATITUDE, multipolygon_rings() (+1 more)

### Community 79 - "relations.rs"
Cohesion: 0.11
Nodes (15): button(), button_at(), icon!, paint(), paint_with(), button_bar(), message(), prim_icon() (+7 more)

### Community 81 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 82 - "Map2d"
Cohesion: 0.13
Nodes (5): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileDraw

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - ".net_dialogs"
Cohesion: 0.24
Nodes (6): differing_tag_keys(), geometry_signature(), geometry_summary(), plural(), App, panel()

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "panels.rs"
Cohesion: 0.11
Nodes (25): apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), group_path(), kind_count_label() (+17 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 92 - "fetch"
Cohesion: 0.25
Nodes (13): agent(), download(), download_areas(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), history() (+5 more)

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 97 - "theme"
Cohesion: 0.24
Nodes (8): App, chosen_theme(), set_theme(), Theme, Carto, theme(), Josm, wireframe()

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 102 - "mock_server"
Cohesion: 0.29
Nodes (5): login_rejects_a_wrong_state(), mock_server(), Prepared, prepared_sets_changeset(), upload_errors_are_sorted()

### Community 106 - "DiffEntry"
Cohesion: 0.20
Nodes (7): Conflict, conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Unknown, Uploaded, DiffEntry

## Knowledge Gaps
- **246 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+241 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 638 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `Primitive`, `net.rs`, `.layer`, `splash.rs`, `map.rs`, `Keymap`, `.run`, `measurement.rs`, `validation.rs`, `PanelId`, `tools_ui.rs`, `dialog.rs`, `Kind`, `Ui`, `Mode`, `download.rs`, `relations.rs`, `Map2d`, `panels.rs`, `.add_layer`?**
  _High betweenness centrality (0.199) - this node is a cross-community bridge._
- **Are the 59 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 59 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _246 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.06164383561643835 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `validate.rs` to `labels.rs`, `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `.update`, `Primitive`, `net.rs`, `App`, `2D Tile Renderer`, `3D Scene Builder`, `DataSet`, `sync.rs`, `map.rs`, `read_osm`, `Primitive`, `style.rs`, `join_areas.rs`, `measurement.rs`, `review.rs`, `Tags`, `two_node_way`, `Test`, `osm/src/lib.rs`, `relations.rs`, `.net_dialogs`, `panels.rs`, `fetch`, `theme`, `mock_server`, `.add_layer`?**
  _High betweenness centrality (0.188) - this node is a cross-community bridge._
- **Are the 54 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 54 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.022727272727272728 - nodes in this community are weakly interconnected._