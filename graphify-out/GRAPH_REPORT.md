# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 84 files · ~235,623 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2202 nodes · 5391 edges · 109 communities (86 shown, 23 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 450 edges (avg confidence: 0.68)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e68bdfa0`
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
- State
- UI Theme
- Point2
- EditResult
- net.rs
- App
- .layer
- 2D Tile Renderer
- 3D Scene Builder
- .ui
- splash.rs
- sync.rs
- map.rs
- read_osm
- .layer
- mesher.rs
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
- IssueCode
- CI Workflow
- PanelId
- carto_style.rs
- ops.rs
- tag_checker.rs
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- Edit
- Primitive
- tools.rs
- JOSM
- Roof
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
- icons.rs
- osm/src/lib.rs
- relations.rs
- re
- OpenPrimitive
- Map2d
- Language
- validation.rs
- rasterize
- suggestion.yml
- Kind
- screen_rect
- panels.rs
- Contributing to rosm
- quick.rs
- fetch
- main.rs
- contact_links
- Mesh
- theme
- MainWindow
- window_proc
- Server
- Local
- CrossingKind
- Fix
- DiffEntry
- Severity
- osm_validate.rs

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 217 edges
2. `Primitive` - 178 edges
3. `App` - 135 edges
4. `Action` - 107 edges
5. `Edit` - 77 edges
6. `EditResult` - 36 edges
7. `Kind` - 35 edges
8. `Point2` - 33 edges
9. `read_osm()` - 31 edges
10. `Roof` - 28 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `WAYS_0_1` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs
- `App` --references--> `Editor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/building3d.rs
- `App` --references--> `DownloadDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs

## Import Cycles
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 2-file cycle: `crates/osm/src/tag_checker.rs -> crates/osm/src/tag_checks.rs -> crates/osm/src/tag_checker.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/roofs.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (109 total, 23 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.12
Nodes (17): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+9 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (42): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+34 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (86): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+78 more)

### Community 3 - "formats.rs"
Cohesion: 0.14
Nodes (14): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+6 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.09
Nodes (46): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+38 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.09
Nodes (17): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, history_parsing(), HistoryVersion, login(), MAX_AREA, OSM_CLIENT_ID, parse_history() (+9 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.08
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.12
Nodes (37): DataSet, mercator_scale_factor(), changed_scope(), check_3d_tags(), check_tags(), crossing_kind(), dataset_from_xml(), distance_metres() (+29 more)

### Community 10 - "State"
Cohesion: 0.12
Nodes (11): bbox(), bbox_rectangle(), distinct_nodes(), merge_drag(), State, Node, Relation, Way (+3 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.13
Nodes (26): wall(), area(), ccw(), centroid(), clip(), contains(), convex(), deepest() (+18 more)

### Community 13 - "EditResult"
Cohesion: 0.16
Nodes (36): distance_to_segment(), align_line(), centroid(), circle(), EditResult, join_node_to_way(), orthogonalize(), reverse() (+28 more)

### Community 14 - "net.rs"
Cohesion: 0.05
Nodes (31): change_counts(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed(), HistoryWindow (+23 more)

### Community 15 - "App"
Cohesion: 0.09
Nodes (11): App, Clip, clipboard_tags(), CustomSourceForm, file_name(), Layer, LoadedFile, PaletteState (+3 more)

### Community 17 - "2D Tile Renderer"
Cohesion: 0.13
Nodes (24): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+16 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.13
Nodes (15): CachedBuilding, every_shape_meshes(), gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE (+7 more)

### Community 19 - ".ui"
Cohesion: 0.10
Nodes (7): action_icon(), format_coordinate(), list_row(), Row, Action, Preset, search_window()

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.14
Nodes (14): Counts, DataSet, diff_must_match_what_was_sent(), node_coordinates(), osc_and_diff_roundtrip(), sample(), upload_action(), upload_keeps_every_coordinate_of_the_file() (+6 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (52): attribution(), centroid(), DIRECTION_ARROW_SPACING, Drag, Extrude, Move, None, Rotate (+44 more)

### Community 23 - "read_osm"
Cohesion: 0.14
Nodes (23): mercator_to_latlon(), Node, Relation, merge_keeps_local_edits(), merge_layer_carries_edits_and_renumbers_new_objects(), MergeReport, merging_a_cut_way_blocks_the_upload(), small_merge_updates_the_index() (+15 more)

### Community 24 - ".layer"
Cohesion: 0.15
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "mesher.rs"
Cohesion: 0.15
Nodes (32): courtyard_and_heights(), signature(), areas_in(), build(), building_relations(), centre(), contains(), EDGE (+24 more)

### Community 26 - "style.rs"
Cohesion: 0.13
Nodes (27): ACTIVE_THEME, background(), carto_way_style(), Cascade, cascade(), CASING, chosen_theme(), HOVER (+19 more)

### Community 27 - "join_areas.rs"
Cohesion: 0.11
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 29 - "rosm"
Cohesion: 0.15
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.20
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - ".run"
Cohesion: 0.26
Nodes (3): App, Failed, Done

### Community 33 - "measurement.rs"
Cohesion: 0.08
Nodes (22): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+14 more)

### Community 34 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.17
Nodes (13): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+5 more)

### Community 37 - "IssueCode"
Cohesion: 0.09
Nodes (21): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+13 more)

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "PanelId"
Cohesion: 0.08
Nodes (29): button_bar(), column(), column_inner(), detached(), DISPLAY_ORDER, Dock, .ALL, Bottom (+21 more)

### Community 40 - "carto_style.rs"
Cohesion: 0.23
Nodes (10): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, condition_holds() (+2 more)

### Community 41 - "ops.rs"
Cohesion: 0.18
Nodes (25): Way, add_closed_way(), add_open_way(), combine_refuses_to_reverse_a_oneway(), delete(), delete_removes_members_and_empty_relations(), delete_way_takes_its_orphan_nodes(), douglas_peucker() (+17 more)

### Community 42 - "tag_checker.rs"
Cohesion: 0.15
Nodes (17): Cond, EQ, failed_checks(), FALSE, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), HAS (+9 more)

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

### Community 47 - "Edit"
Cohesion: 0.21
Nodes (5): Edit, Tags, replace_member_in_relation(), replace_membership(), unglue_relation()

### Community 48 - "Primitive"
Cohesion: 0.15
Nodes (14): Meta, Primitive, Node, Relation, Way, combine(), has_direction_tags(), merge_nodes() (+6 more)

### Community 49 - "tools.rs"
Cohesion: 0.32
Nodes (19): align_way_nodes_between_two_selected_or_around_one(), crossing_ways_get_a_node(), dataset_from_xml(), distribute_spreads_evenly(), extract_and_disconnect(), extrude(), extrude_segment_into_rectangle_or_translate_it(), multipolygon_with_hole() (+11 more)

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "Roof"
Cohesion: 0.13
Nodes (15): Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped, Hipped (+7 more)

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
Cohesion: 0.14
Nodes (14): answers_over_http(), App, ChangesetTags, parse(), parse_object(), parse_objects(), parses_josm_commands(), parses_objects_and_urls() (+6 more)

### Community 71 - "TagsState"
Cohesion: 0.15
Nodes (9): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), tag_cell(), tag_row(), TagRow (+1 more)

### Community 72 - "Ui"
Cohesion: 0.25
Nodes (16): body_font(), bottom_band(), fit_text(), imagery_row(), layers(), list_row(), paint_text_fit(), paint_visibility_checkbox() (+8 more)

### Community 73 - "Mode"
Cohesion: 0.20
Nodes (9): Mode, Building, BuildingPart, Draw, Extrude, Lasso, Measure, Select (+1 more)

### Community 74 - "Test"
Cohesion: 0.18
Nodes (15): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+7 more)

### Community 75 - "download.rs"
Cohesion: 0.20
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "icons.rs"
Cohesion: 0.33
Nodes (4): button(), button_at(), paint(), paint_with()

### Community 78 - "osm/src/lib.rs"
Cohesion: 0.13
Nodes (10): Change, Command, EARTH_RADIUS_METRES, IndexEntry, latlon_to_mercator(), MAX_MERCATOR_LATITUDE, merc_roundtrip(), multipolygon_rings() (+2 more)

### Community 79 - "relations.rs"
Cohesion: 0.17
Nodes (11): icon!, message(), prim_icon(), App, bar(), live_members(), new_member(), panel() (+3 more)

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 82 - "Map2d"
Cohesion: 0.13
Nodes (5): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileDraw

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "validation.rs"
Cohesion: 0.22
Nodes (5): App, count(), detail(), panel(), Results

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "Kind"
Cohesion: 0.17
Nodes (11): fetch_objects(), Command, Area, Imagery, Import, LoadObjects, Kind, Node (+3 more)

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "panels.rs"
Cohesion: 0.13
Nodes (21): describe(), apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), group_path() (+13 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 92 - "fetch"
Cohesion: 0.38
Nodes (9): agent(), download(), fetch(), fetch_for_review(), fetch_url(), history(), status_and_body(), success_body() (+1 more)

### Community 93 - "main.rs"
Cohesion: 0.25
Nodes (6): bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "Mesh"
Cohesion: 0.31
Nodes (6): Mesh, corner(), emit(), normalize(), onion(), outline()

### Community 97 - "theme"
Cohesion: 0.29
Nodes (5): App, set_theme(), Theme, Carto, Josm

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 102 - "Server"
Cohesion: 0.23
Nodes (8): download_areas(), entry(), forget(), load(), login_rejects_a_wrong_state(), mock_server(), save(), Server

### Community 104 - "CrossingKind"
Cohesion: 0.40
Nodes (5): CrossingKind, Building, Railway, Road, Waterway

### Community 105 - "Fix"
Cohesion: 0.40
Nodes (5): Fix, Delete, MergeNodes, TagCheck, TrimTags

### Community 106 - "DiffEntry"
Cohesion: 0.17
Nodes (11): Conflict, conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Prepared, prepared_sets_changeset(), Unknown, upload() (+3 more)

### Community 107 - "Severity"
Cohesion: 0.50
Nodes (3): Severity, Error, Warning

## Knowledge Gaps
- **263 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+258 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 672 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `validate.rs` to `labels.rs`, `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `State`, `EditResult`, `net.rs`, `App`, `.layer`, `2D Tile Renderer`, `3D Scene Builder`, `sync.rs`, `map.rs`, `read_osm`, `mesher.rs`, `style.rs`, `join_areas.rs`, `measurement.rs`, `review.rs`, `ops.rs`, `tag_checker.rs`, `Edit`, `Primitive`, `tools.rs`, `Test`, `osm/src/lib.rs`, `relations.rs`, `Kind`, `panels.rs`, `fetch`, `Server`, `DiffEntry`?**
  _High betweenness centrality (0.180) - this node is a cross-community bridge._
- **Are the 71 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 71 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _263 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `labels.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11806543385490754 - nodes in this community are weakly interconnected._
- **Why does `App` connect `App` to `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `net.rs`, `.layer`, `.ui`, `splash.rs`, `map.rs`, `Keymap`, `.run`, `measurement.rs`, `PanelId`, `tools_ui.rs`, `dialog.rs`, `Primitive`, `Kind`, `TagsState`, `Ui`, `Mode`, `download.rs`, `relations.rs`, `Map2d`, `validation.rs`, `panels.rs`?**
  _High betweenness centrality (0.166) - this node is a cross-community bridge._
- **Are the 63 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 63 INFERRED edges - model-reasoned connections that need verification._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.05639097744360902 - nodes in this community are weakly interconnected._