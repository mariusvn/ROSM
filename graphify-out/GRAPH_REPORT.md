# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 86 files · ~240,824 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2274 nodes · 5552 edges · 110 communities (84 shown, 26 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 456 edges (avg confidence: 0.68)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9b68ee09`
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
- .run
- splash_native.rs
- rosm
- import_josm_style.py
- Keymap
- .run
- measurement.rs
- Ui
- S3DB Tag Parsing
- labels.rs
- IssueCode
- CI Workflow
- PanelId
- imagery_sources.rs
- Imagery
- tag_checker.rs
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- Tags
- Ui
- Roof
- JOSM
- tags_panel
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
- carto_style.rs
- icons.rs
- MainWindow
- .imagery_area_menu
- .draw
- solids
- TagsState
- DialogHeader
- mock_server
- .validate_layer
- osm_validate.rs
- Cell

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 223 edges
2. `Primitive` - 183 edges
3. `App` - 146 edges
4. `Action` - 109 edges
5. `Edit` - 77 edges
6. `EditResult` - 36 edges
7. `Kind` - 35 edges
8. `Point2` - 33 edges
9. `read_osm()` - 31 edges
10. `Roof` - 28 edges

## Surprising Connections (you probably didn't know these)
- `rasterize()` --references--> `value`  [INFERRED]
  crates/app/src/splash_native.rs → .github/ISSUE_TEMPLATE/bug_report.yml
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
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

## Communities (110 total, 26 thin omitted)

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
Cohesion: 0.14
Nodes (14): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+6 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (47): paint(), Choice, collect_chunks(), Field, Check, Combo, Key, Label (+39 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.09
Nodes (46): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+38 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.08
Nodes (24): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), history_parsing(), HistoryVersion, login(), MAX_AREA (+16 more)

### Community 8 - "imagery.rs"
Cohesion: 0.13
Nodes (15): CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image, None (+7 more)

### Community 9 - "validate.rs"
Cohesion: 0.09
Nodes (50): DataSet, mercator_scale_factor(), changed_scope(), check_3d_tags(), check_tags(), crossing_kind(), CrossingKind, Building (+42 more)

### Community 10 - ".update"
Cohesion: 0.12
Nodes (12): distinct_nodes(), Member, Meta, Node, Relation, State, Node, Relation (+4 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.14
Nodes (25): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+17 more)

### Community 13 - "Primitive"
Cohesion: 0.05
Nodes (143): new_member(), a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision() (+135 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (33): version(), change_counts(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed() (+25 more)

### Community 15 - "App"
Cohesion: 0.07
Nodes (17): action_icon(), App, Clip, CustomSourceForm, format_coordinate(), Layer, list_row(), LoadedFile (+9 more)

### Community 17 - "2D Tile Renderer"
Cohesion: 0.11
Nodes (28): greyed(), visibility(), area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of() (+20 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.10
Nodes (16): CachedBuilding, every_shape_meshes(), gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE (+8 more)

### Community 19 - "filters.rs"
Cohesion: 0.11
Nodes (17): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+9 more)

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
Cohesion: 0.18
Nodes (18): mercator_to_latlon(), actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), OpenPrimitive, Node, None (+10 more)

### Community 24 - ".layer"
Cohesion: 0.16
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "mesher.rs"
Cohesion: 0.15
Nodes (29): Mesh, signature(), areas_in(), build(), building_relations(), centre(), contains(), corner() (+21 more)

### Community 26 - "style.rs"
Cohesion: 0.12
Nodes (31): ACTIVE_THEME, background(), carto_way_style(), Cascade, cascade(), CASING, chosen_theme(), HOVER (+23 more)

### Community 27 - ".run"
Cohesion: 0.13
Nodes (5): clipboard_tags(), file_name(), time_ago(), bookmarks_to_string(), App

### Community 29 - "rosm"
Cohesion: 0.15
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.20
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 33 - "measurement.rs"
Cohesion: 0.08
Nodes (22): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+14 more)

### Community 34 - "Ui"
Cohesion: 0.16
Nodes (18): alert(), body(), button(), button_key(), ButtonKind, Danger, Plain, Primary (+10 more)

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
Cohesion: 0.09
Nodes (27): bottom_band(), detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left (+19 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.20
Nodes (16): download_text(), index_keeps_tms_and_mercator_wms_covering_the_point(), INDEX_MAX_AGE, INDEX_URL, IndexEntry, load_index(), load_wmts(), mercator_set() (+8 more)

### Community 41 - "Imagery"
Cohesion: 0.15
Nodes (6): builtin(), Imagery, Source, TileSlot, Missing, Ready

### Community 42 - "tag_checker.rs"
Cohesion: 0.15
Nodes (17): Cond, EQ, failed_checks(), FALSE, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), HAS (+9 more)

### Community 43 - "rosm"
Cohesion: 0.22
Nodes (9): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Third-party content, Translations, Useful options (+1 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.11
Nodes (11): parse_coords(), SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords (+3 more)

### Community 45 - "rosm"
Cohesion: 0.29
Nodes (6): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.14
Nodes (17): BG, BOX_LINE, DANGER, DialogHeader<'a>, FOOT, HEAD, HEAD_LINE, HINT (+9 more)

### Community 48 - "Ui"
Cohesion: 0.44
Nodes (9): button_bar(), column(), column_inner(), command_stack(), layers_bar(), panel_body(), panel_footer(), tags_bar() (+1 more)

### Community 49 - "Roof"
Cohesion: 0.12
Nodes (16): SHAPES, Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped (+8 more)

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "tags_panel"
Cohesion: 0.21
Nodes (14): apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), form_label(), preset_form(), preset_panel(), suggestion_line() (+6 more)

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
Cohesion: 0.19
Nodes (6): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), tag_cell(), tag_row()

### Community 72 - "paint_text_fit"
Cohesion: 0.36
Nodes (7): body_font(), fit_text(), imagery_row(), layers(), paint_text_fit(), paint_visibility_checkbox(), weak_message()

### Community 73 - "Mode"
Cohesion: 0.18
Nodes (10): Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso, Measure (+2 more)

### Community 74 - "Test"
Cohesion: 0.17
Nodes (16): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+8 more)

### Community 75 - "download.rs"
Cohesion: 0.19
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 78 - "osm/src/lib.rs"
Cohesion: 0.10
Nodes (11): bbox(), bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, latlon_to_mercator(), MAX_MERCATOR_LATITUDE (+3 more)

### Community 79 - "relations.rs"
Cohesion: 0.20
Nodes (8): icon!, message(), App, bar(), live_members(), panel(), RelationEditor, selected_relation()

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "two_node_way"
Cohesion: 0.26
Nodes (3): merge_drag(), two_node_way(), undo_redo_and_index()

### Community 82 - "Map2d"
Cohesion: 0.20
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
Cohesion: 0.17
Nodes (11): fetch_objects(), Command, Area, Imagery, Import, LoadObjects, Kind, Node (+3 more)

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "panels.rs"
Cohesion: 0.21
Nodes (12): describe(), current_preset(), kind_count_label(), kind_with_id_label(), list_row(), prim_icon(), prim_row_label(), selection() (+4 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 92 - "fetch"
Cohesion: 0.21
Nodes (16): agent(), download(), download_areas(), entry(), fetch(), fetch_for_review(), fetch_url(), forget() (+8 more)

### Community 93 - "main.rs"
Cohesion: 0.25
Nodes (6): bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "carto_style.rs"
Cohesion: 0.23
Nodes (10): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, condition_holds() (+2 more)

### Community 97 - "icons.rs"
Cohesion: 0.33
Nodes (4): button(), button_at(), paint(), paint_with()

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 101 - ".imagery_area_menu"
Cohesion: 0.22
Nodes (6): App, ImageryIndex, Failed, Loaded, Loading, NotLoaded

### Community 102 - ".draw"
Cohesion: 0.33
Nodes (4): quadkey(), tile_box(), tile_url(), urls_and_boxes()

### Community 103 - "solids"
Cohesion: 0.21
Nodes (12): courtyard_and_heights(), heights(), hint(), Local, local_for(), Over, roof_height_for(), Solid (+4 more)

### Community 104 - "TagsState"
Cohesion: 0.29
Nodes (3): row_clicks_select_like_a_list(), TagRow, TagsState

### Community 105 - "DialogHeader"
Cohesion: 0.52
Nodes (6): DialogHeader, frame(), header(), inside(), modal(), window()

### Community 106 - "mock_server"
Cohesion: 0.29
Nodes (5): login_rejects_a_wrong_state(), mock_server(), Prepared, prepared_sets_changeset(), upload_errors_are_sorted()

## Knowledge Gaps
- **272 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+267 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 684 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **26 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `validate.rs` to `labels.rs`, `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `.update`, `Primitive`, `net.rs`, `App`, `2D Tile Renderer`, `3D Scene Builder`, `filters.rs`, `sync.rs`, `map.rs`, `read_osm`, `mesher.rs`, `style.rs`, `measurement.rs`, `tag_checker.rs`, `Tags`, `tags_panel`, `Test`, `osm/src/lib.rs`, `relations.rs`, `two_node_way`, `Kind`, `panels.rs`, `fetch`, `solids`, `mock_server`?**
  _High betweenness centrality (0.225) - this node is a cross-community bridge._
- **Are the 71 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 71 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _272 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.05754385964912281 - nodes in this community are weakly interconnected._
- **Why does `App` connect `App` to `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Primitive`, `net.rs`, `.layer`, `filters.rs`, `splash.rs`, `map.rs`, `.run`, `Keymap`, `.run`, `measurement.rs`, `PanelId`, `imagery_sources.rs`, `Imagery`, `tools_ui.rs`, `Ui`, `tags_panel`, `Kind`, `paint_text_fit`, `Mode`, `download.rs`, `relations.rs`, `Map2d`, `validation.rs`, `panels.rs`, `.imagery_area_menu`, `TagsState`?**
  _High betweenness centrality (0.186) - this node is a cross-community bridge._
- **Are the 63 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 63 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.022222222222222223 - nodes in this community are weakly interconnected._