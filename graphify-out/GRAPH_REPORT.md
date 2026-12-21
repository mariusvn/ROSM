# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 87 files · ~244,642 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2307 nodes · 5630 edges · 108 communities (82 shown, 26 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 471 edges (avg confidence: 0.68)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0607c9a1`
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
- imagery.rs
- validate.rs
- osm/src/lib.rs
- UI Theme
- Point2
- join_areas.rs
- net.rs
- Context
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
- theme
- Edit
- splash_native.rs
- rosm
- import_josm_style.py
- Keymap
- .run
- measurement.rs
- Ui
- s3db.rs
- labels.rs
- IssueCode
- CI Workflow
- PanelId
- imagery_sources.rs
- Smooth
- tag_checker.rs
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- PanelId
- Roof
- JOSM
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
- Ui
- download.rs
- attributes
- Symbol
- relations.rs
- re
- Map2d
- Language
- validation.rs
- rasterize
- suggestion.yml
- screen_rect
- panels.rs
- Contributing to rosm
- quick.rs
- fetch
- contact_links
- carto_style.rs
- icons.rs
- MainWindow
- kv_style
- DialogHeader
- upload
- .validate_layer
- osm_validate.rs
- Cell
- stroke
- Server
- Mesh
- row
- Conflict
- CrossingKind

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 228 edges
2. `Primitive` - 188 edges
3. `App` - 146 edges
4. `Action` - 109 edges
5. `Edit` - 80 edges
6. `EditResult` - 36 edges
7. `Kind` - 35 edges
8. `Point2` - 33 edges
9. `read_osm()` - 32 edges
10. `panel()` - 30 edges

## Surprising Connections (you probably didn't know these)
- `rasterize()` --references--> `value`  [INFERRED]
  crates/app/src/splash_native.rs → .github/ISSUE_TEMPLATE/bug_report.yml
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `WAYS_0_1` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs
- `App` --references--> `Imagery`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/imagery.rs

## Import Cycles
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`
- 2-file cycle: `crates/osm/src/tag_checker.rs -> crates/osm/src/tag_checks.rs -> crates/osm/src/tag_checker.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/building3d.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 4-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/building3d.rs -> crates/app/src/app.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (108 total, 26 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.17
Nodes (16): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+8 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (43): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+35 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (88): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+80 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (17): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+9 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.08
Nodes (53): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+45 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.11
Nodes (15): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, login(), login_rejects_a_wrong_state(), MAX_AREA, OSM_CLIENT_ID, pkce_challenge(), pkce_rfc7636_vector() (+7 more)

### Community 8 - "imagery.rs"
Cohesion: 0.08
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.11
Nodes (42): DataSet, mercator_scale_factor(), changed_scope(), check_3d_tags(), check_tags(), crossing_kind(), dataset_from_xml(), distance_metres() (+34 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.07
Nodes (21): bbox_rectangle(), Change, Command, distinct_nodes(), EARTH_RADIUS_METRES, IndexEntry, MAX_MERCATOR_LATITUDE, merge_drag() (+13 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.18
Nodes (19): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+11 more)

### Community 13 - "join_areas.rs"
Cohesion: 0.11
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (33): version(), change_counts(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed() (+25 more)

### Community 15 - "Context"
Cohesion: 0.12
Nodes (4): file_name(), Layer, time_ago(), write_atomic()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.11
Nodes (25): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+17 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.12
Nodes (17): CachedBuilding, courtyard_and_heights(), every_shape_meshes(), gabled_roof(), GROUND, ground(), ground_square(), house() (+9 more)

### Community 19 - "filters.rs"
Cohesion: 0.07
Nodes (31): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+23 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.09
Nodes (30): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+22 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (55): attribution(), centroid(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move, None (+47 more)

### Community 23 - "read_osm"
Cohesion: 0.14
Nodes (19): mercator_to_latlon(), actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), OpenPrimitive, Node, None (+11 more)

### Community 24 - ".layer"
Cohesion: 0.15
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "mesher.rs"
Cohesion: 0.09
Nodes (42): roof_thumbnail_mesh(), own_visibility(), selectable(), visibility(), filtered_style(), signature(), areas_in(), build() (+34 more)

### Community 26 - "theme"
Cohesion: 0.20
Nodes (11): chosen_theme(), node_style(), NodeStyle, set_theme(), Shape, Circle, Square, Theme (+3 more)

### Community 27 - "Edit"
Cohesion: 0.08
Nodes (92): distance_to_segment(), Edit, Way, add_closed_way(), add_open_way(), align_line(), centroid(), circle() (+84 more)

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
Cohesion: 0.24
Nodes (3): clipboard_tags(), App, Failed

### Community 33 - "measurement.rs"
Cohesion: 0.09
Nodes (22): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+14 more)

### Community 34 - "Ui"
Cohesion: 0.19
Nodes (13): alert(), button(), button_key(), ButtonKind, Danger, Plain, Primary, hex_color() (+5 more)

### Community 35 - "s3db.rs"
Cohesion: 0.10
Nodes (28): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+20 more)

### Community 37 - "IssueCode"
Cohesion: 0.08
Nodes (24): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+16 more)

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "PanelId"
Cohesion: 0.12
Nodes (14): column(), column_inner(), detached(), Dock, .ALL, Bottom, Float, Left (+6 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.08
Nodes (28): App, download_text(), ImageryIndex, Failed, Loaded, Loading, NotLoaded, index_keeps_tms_and_mercator_wms_covering_the_point() (+20 more)

### Community 41 - "Smooth"
Cohesion: 0.29
Nodes (6): ellipse_slope(), Smooth, Cone, Dome, Round, up()

### Community 42 - "tag_checker.rs"
Cohesion: 0.15
Nodes (17): Cond, EQ, failed_checks(), FALSE, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), HAS (+9 more)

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
Cohesion: 0.19
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 48 - "PanelId"
Cohesion: 0.13
Nodes (20): bottom_band(), button_bar(), DISPLAY_ORDER, footer_height(), layers_bar(), panel_footer(), PanelId, Building3d (+12 more)

### Community 49 - "Roof"
Cohesion: 0.13
Nodes (15): Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped, Hipped (+7 more)

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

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
Cohesion: 0.10
Nodes (19): answers_over_http(), App, ChangesetTags, Command, Area, Imagery, Import, LoadObjects (+11 more)

### Community 71 - "TagsState"
Cohesion: 0.15
Nodes (7): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), TagRow, TagsState

### Community 72 - "Ui"
Cohesion: 0.26
Nodes (16): body_font(), command_stack(), fit_text(), imagery_row(), layers(), list_row(), message(), paint_text_fit() (+8 more)

### Community 73 - "Mode"
Cohesion: 0.14
Nodes (11): format_coordinate(), Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso (+3 more)

### Community 74 - "Ui"
Cohesion: 0.08
Nodes (17): action_icon(), App, Clip, CustomSourceForm, list_row(), LoadedFile, PaletteState, Row (+9 more)

### Community 75 - "download.rs"
Cohesion: 0.15
Nodes (6): App, area_square_degrees(), DownloadDialog, map(), mercator_to_wgs84(), App

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 78 - "Symbol"
Cohesion: 0.24
Nodes (3): bbox(), Strings, Symbol

### Community 79 - "relations.rs"
Cohesion: 0.18
Nodes (9): prim_icon(), App, bar(), live_members(), new_member(), panel(), RelationEditor, selected_relation() (+1 more)

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 82 - "Map2d"
Cohesion: 0.20
Nodes (4): DEPTH_FORMAT, Map2d, Pipelines, tile_origin()

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "validation.rs"
Cohesion: 0.14
Nodes (5): DownloadObjectDialog, wgs84_to_mercator(), count(), detail(), Results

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
Cohesion: 0.15
Nodes (21): describe(), apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), kind_count_label() (+13 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 92 - "fetch"
Cohesion: 0.23
Nodes (14): agent(), download(), download_areas(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), history() (+6 more)

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "carto_style.rs"
Cohesion: 0.27
Nodes (8): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Rule

### Community 97 - "icons.rs"
Cohesion: 0.30
Nodes (5): error_line(), button(), button_at(), paint(), paint_with()

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 102 - "kv_style"
Cohesion: 0.20
Nodes (18): ACTIVE_THEME, carto_way_style(), Cascade, cascade(), CASING, condition_holds(), josm_way_style(), kv_style() (+10 more)

### Community 105 - "DialogHeader"
Cohesion: 0.29
Nodes (10): body(), DialogHeader, footer(), frame(), header(), inside(), list_box(), modal() (+2 more)

### Community 106 - "upload"
Cohesion: 0.24
Nodes (10): conflict_and_diff_parsing(), mock_server(), parse_conflict(), parse_diff(), Prepared, prepared_sets_changeset(), upload(), upload_errors_are_sorted() (+2 more)

### Community 110 - "stroke"
Cohesion: 0.21
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

### Community 111 - "Server"
Cohesion: 0.36
Nodes (5): entry(), forget(), load(), save(), Server

### Community 112 - "Mesh"
Cohesion: 0.24
Nodes (8): Mesh, corner(), emit(), emit_for_test(), normalize(), onion(), outline(), wall()

### Community 115 - "CrossingKind"
Cohesion: 0.40
Nodes (5): CrossingKind, Building, Railway, Road, Waterway

## Knowledge Gaps
- **274 isolated node(s):** `None`, `Error`, `Building`, `Railway`, `Road` (+269 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 694 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **26 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `Ui` to `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `imagery.rs`, `net.rs`, `Context`, `.layer`, `filters.rs`, `splash.rs`, `map.rs`, `mesher.rs`, `Keymap`, `.run`, `measurement.rs`, `PanelId`, `imagery_sources.rs`, `tools_ui.rs`, `PanelId`, `Kind`, `TagsState`, `Ui`, `Mode`, `download.rs`, `relations.rs`, `Map2d`, `validation.rs`, `panels.rs`?**
  _High betweenness centrality (0.206) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `None`, `Error`, `Building` to the rest of the system?**
  _274 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.05648148148148148 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `validate.rs` to `labels.rs`, `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `osm/src/lib.rs`, `join_areas.rs`, `net.rs`, `Context`, `.layer`, `2D Tile Renderer`, `3D Scene Builder`, `filters.rs`, `sync.rs`, `map.rs`, `read_osm`, `mesher.rs`, `Edit`, `measurement.rs`, `s3db.rs`, `tag_checker.rs`, `Ui`, `Symbol`, `relations.rs`, `panels.rs`, `fetch`, `kv_style`, `upload`?**
  _High betweenness centrality (0.194) - this node is a cross-community bridge._
- **Are the 67 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 67 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.022222222222222223 - nodes in this community are weakly interconnected._