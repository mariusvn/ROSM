# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 85 files · ~238,013 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2242 nodes · 5506 edges · 111 communities (88 shown, 23 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 452 edges (avg confidence: 0.68)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9c02e8f4`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- labels.rs
- 3D GPU Renderer
- Action Enum
- formats.rs
- Field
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
- filters.rs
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
- presets/src/lib.rs
- script.rs
- tag_checker.rs
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- Tags
- Ui
- Item
- JOSM
- LayerGpu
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
- paint_text_fit
- Mode
- Test
- download.rs
- attributes
- MapCallback
- osm/src/lib.rs
- relations.rs
- re
- two_node_way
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
- TagCheck
- Match
- MainWindow
- window_proc
- Server
- solids
- CrossingKind
- panel
- DiffEntry
- Severity
- osm_validate.rs
- Type
- .walk

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 223 edges
2. `Primitive` - 183 edges
3. `App` - 143 edges
4. `Action` - 109 edges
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
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/tag_checker.rs -> crates/osm/src/tag_checks.rs -> crates/osm/src/tag_checker.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/roofs.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (111 total, 23 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.18
Nodes (15): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+7 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (88): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+80 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (14): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+6 more)

### Community 4 - "Field"
Cohesion: 0.16
Nodes (17): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+9 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.09
Nodes (45): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+37 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.11
Nodes (14): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, login(), MAX_AREA, OSM_CLIENT_ID, pkce_challenge(), pkce_rfc7636_vector(), query_param() (+6 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.07
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.10
Nodes (42): DataSet, mercator_scale_factor(), changed_scope(), check_3d_tags(), check_tags(), crossing_kind(), dataset_from_xml(), distance_metres() (+34 more)

### Community 10 - ".update"
Cohesion: 0.13
Nodes (8): distinct_nodes(), Member, Relation, State, Node, Relation, Way, merge_layer_carries_edits_and_renumbers_new_objects()

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.14
Nodes (25): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+17 more)

### Community 13 - "Primitive"
Cohesion: 0.08
Nodes (96): distance_to_segment(), Edit, Primitive, Node, Relation, Way, Way, add_closed_way() (+88 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (31): change_counts(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed(), HistoryWindow (+23 more)

### Community 15 - "App"
Cohesion: 0.07
Nodes (17): action_icon(), App, Clip, CustomSourceForm, file_name(), format_coordinate(), Layer, list_row() (+9 more)

### Community 16 - ".layer"
Cohesion: 0.14
Nodes (3): App, App, panel()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.16
Nodes (18): greyed(), area_geometry(), AreaVertex, carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), filtered_style() (+10 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.09
Nodes (23): CachedBuilding, every_shape_meshes(), gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE (+15 more)

### Community 19 - "filters.rs"
Cohesion: 0.16
Nodes (15): Active, ACTIVE, ANY_ACTIVE, Filter, level_includes(), levels_and_ranges(), own_visibility(), set() (+7 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (42): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+34 more)

### Community 21 - "sync.rs"
Cohesion: 0.11
Nodes (19): Meta, Counts, DataSet, diff_must_match_what_was_sent(), merge_keeps_local_edits(), MergeReport, merging_a_cut_way_blocks_the_upload(), node_coordinates() (+11 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (57): levels(), selectable(), attribution(), centroid(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude (+49 more)

### Community 23 - "read_osm"
Cohesion: 0.17
Nodes (22): mercator_to_latlon(), Node, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), OpenPrimitive, Node (+14 more)

### Community 24 - ".layer"
Cohesion: 0.15
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "mesher.rs"
Cohesion: 0.23
Nodes (19): signature(), areas_in(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+11 more)

### Community 26 - "style.rs"
Cohesion: 0.08
Nodes (42): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, App, ACTIVE_THEME (+34 more)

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
Cohesion: 0.23
Nodes (4): clipboard_tags(), App, Failed, Done

### Community 33 - "measurement.rs"
Cohesion: 0.16
Nodes (15): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+7 more)

### Community 34 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.08
Nodes (28): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+20 more)

### Community 37 - "IssueCode"
Cohesion: 0.09
Nodes (21): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+13 more)

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "PanelId"
Cohesion: 0.08
Nodes (26): detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left, Right (+18 more)

### Community 40 - "presets/src/lib.rs"
Cohesion: 0.18
Nodes (11): josm(), matches_tags(), parse_dom(), parses_josm_defaults(), Presets, Target, ClosedWay, Multipolygon (+3 more)

### Community 41 - "script.rs"
Cohesion: 0.18
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 42 - "tag_checker.rs"
Cohesion: 0.18
Nodes (10): EQ, failed_checks(), FALSE, HAS, kind_bit(), matches(), NE, NOT (+2 more)

### Community 43 - "rosm"
Cohesion: 0.22
Nodes (9): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Third-party content, Translations, Useful options (+1 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.12
Nodes (11): parse_coords(), SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords (+3 more)

### Community 45 - "rosm"
Cohesion: 0.29
Nodes (6): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.08
Nodes (43): alert(), BG, body(), BOX_LINE, button(), button_key(), ButtonKind, Danger (+35 more)

### Community 47 - "Tags"
Cohesion: 0.20
Nodes (4): bbox(), Strings, Symbol, Tags

### Community 48 - "Ui"
Cohesion: 0.33
Nodes (13): apply_changes(), bottom_band(), button_bar(), column(), column_inner(), command_stack(), layers_bar(), panel_body() (+5 more)

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "LayerGpu"
Cohesion: 0.27
Nodes (6): version(), bench_tessellate(), is_filled_multipolygon(), LayerGpu, tile_key_of(), TileKey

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
Cohesion: 0.12
Nodes (14): answers_over_http(), App, ChangesetTags, parse(), parse_object(), parse_objects(), parses_josm_commands(), parses_objects_and_urls() (+6 more)

### Community 71 - "TagsState"
Cohesion: 0.14
Nodes (9): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), tag_cell(), tag_row(), TagRow (+1 more)

### Community 72 - "paint_text_fit"
Cohesion: 0.36
Nodes (7): body_font(), fit_text(), imagery_row(), layers(), paint_text_fit(), paint_visibility_checkbox(), suggestion_line()

### Community 73 - "Mode"
Cohesion: 0.18
Nodes (10): Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso, Measure (+2 more)

### Community 74 - "Test"
Cohesion: 0.17
Nodes (16): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+8 more)

### Community 75 - "download.rs"
Cohesion: 0.18
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "MapCallback"
Cohesion: 0.22
Nodes (4): MapCallback, Tile, TileBuffers, TileDraw

### Community 78 - "osm/src/lib.rs"
Cohesion: 0.12
Nodes (10): bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, latlon_to_mercator(), MAX_MERCATOR_LATITUDE, merc_roundtrip() (+2 more)

### Community 79 - "relations.rs"
Cohesion: 0.14
Nodes (12): button(), button_at(), paint(), paint_with(), message(), App, bar(), live_members() (+4 more)

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "two_node_way"
Cohesion: 0.36
Nodes (3): merge_drag(), two_node_way(), undo_redo_and_index()

### Community 82 - "Map2d"
Cohesion: 0.19
Nodes (4): DEPTH_FORMAT, Map2d, Pipelines, tile_origin()

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "validation.rs"
Cohesion: 0.29
Nodes (3): count(), detail(), Results

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "Kind"
Cohesion: 0.12
Nodes (12): Conflict, Unknown, Command, Area, Imagery, Import, LoadObjects, Kind (+4 more)

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "panels.rs"
Cohesion: 0.14
Nodes (23): describe(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), kind_count_label(), kind_with_id_label() (+15 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 92 - "fetch"
Cohesion: 0.23
Nodes (14): agent(), download(), download_areas(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), history() (+6 more)

### Community 93 - "main.rs"
Cohesion: 0.20
Nodes (7): Args, bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "TagCheck"
Cohesion: 0.33
Nodes (7): Cond, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), message(), TagCheck, TAG_CHECKS

### Community 97 - "Match"
Cohesion: 0.29
Nodes (7): Match, Key, KeyRequired, KeyValue, KeyValueRequired, None, parse_match()

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 102 - "Server"
Cohesion: 0.25
Nodes (7): entry(), forget(), load(), login_rejects_a_wrong_state(), mock_server(), save(), Server

### Community 103 - "solids"
Cohesion: 0.19
Nodes (15): courtyard_and_heights(), build(), heights(), Hint, hint(), Local, local_for(), mix() (+7 more)

### Community 104 - "CrossingKind"
Cohesion: 0.40
Nodes (5): CrossingKind, Building, Railway, Road, Waterway

### Community 106 - "DiffEntry"
Cohesion: 0.27
Nodes (9): conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Prepared, prepared_sets_changeset(), upload(), upload_errors_are_sorted(), Uploaded (+1 more)

### Community 107 - "Severity"
Cohesion: 0.50
Nodes (3): Severity, Error, Warning

### Community 109 - "Type"
Cohesion: 0.33
Nodes (6): Type, ClosedWay, Multipolygon, Node, Relation, Way

### Community 110 - ".walk"
Cohesion: 0.60
Nodes (4): Menu, Group, Item, Separator

## Knowledge Gaps
- **271 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+266 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 680 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `validate.rs` to `labels.rs`, `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `.update`, `Primitive`, `net.rs`, `App`, `.layer`, `2D Tile Renderer`, `3D Scene Builder`, `filters.rs`, `sync.rs`, `map.rs`, `read_osm`, `mesher.rs`, `style.rs`, `join_areas.rs`, `measurement.rs`, `review.rs`, `tag_checker.rs`, `Tags`, `LayerGpu`, `Test`, `osm/src/lib.rs`, `relations.rs`, `two_node_way`, `panels.rs`, `fetch`, `TagCheck`, `solids`, `DiffEntry`?**
  _High betweenness centrality (0.194) - this node is a cross-community bridge._
- **Are the 71 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 71 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _271 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.05754385964912281 - nodes in this community are weakly interconnected._
- **Why does `App` connect `App` to `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `Primitive`, `net.rs`, `.layer`, `filters.rs`, `splash.rs`, `map.rs`, `Keymap`, `.run`, `measurement.rs`, `PanelId`, `script.rs`, `tools_ui.rs`, `dialog.rs`, `Ui`, `Kind`, `TagsState`, `paint_text_fit`, `Mode`, `download.rs`, `relations.rs`, `Map2d`, `validation.rs`, `panels.rs`, `main.rs`, `panel`?**
  _High betweenness centrality (0.185) - this node is a cross-community bridge._
- **Are the 63 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 63 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.022222222222222223 - nodes in this community are weakly interconnected._