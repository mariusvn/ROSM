# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 89 files · ~262,724 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2512 nodes · 6383 edges · 120 communities (93 shown, 27 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 504 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d1b4716a`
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
- edit3d.rs
- ops.rs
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
- hover_at
- Gesture
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- .ui
- tag_checker.rs
- Roof
- JOSM
- Point2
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
- panels.rs
- polygons.rs
- Ui
- download.rs
- attributes
- osm/src/lib.rs
- Primitive
- relations.rs
- re
- Test
- Map2d
- Language
- Issue
- rasterize
- suggestion.yml
- Kind
- screen_rect
- prim_row_label
- Contributing to rosm
- quick.rs
- fetch
- .imagery_area_menu
- contact_links
- plan_volume
- review.rs
- MainWindow
- dataset_from_xml
- kv_style
- tools.rs
- NetMessage
- DialogHeader
- DiffEntry
- tr
- osm_validate.rs
- Cell
- Local
- mock_server
- Stroke
- row
- Mesh
- CrossingKind
- check_tags
- .validate_layer
- Severity
- MAP_IN_VIEW3D_PLACE

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 250 edges
2. `Primitive` - 221 edges
3. `App` - 158 edges
4. `Action` - 109 edges
5. `Edit` - 80 edges
6. `Point2` - 78 edges
7. `viewport()` - 46 edges
8. `EditResult` - 36 edges
9. `Kind` - 35 edges
10. `read_osm()` - 32 edges

## Surprising Connections (you probably didn't know these)
- `rasterize()` --references--> `value`  [INFERRED]
  crates/app/src/splash_native.rs → .github/ISSUE_TEMPLATE/bug_report.yml
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `WAYS_0_1` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs
- `App` --references--> `Session`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/edit3d.rs

## Import Cycles
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/tag_checker.rs -> crates/osm/src/tag_checks.rs -> crates/osm/src/tag_checker.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (120 total, 27 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.17
Nodes (16): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+8 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (42): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), ground_bind_group() (+34 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (88): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+80 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (14): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+6 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.08
Nodes (54): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+46 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.09
Nodes (21): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, entry(), forget(), history_parsing(), HistoryVersion, load(), login() (+13 more)

### Community 8 - "imagery.rs"
Cohesion: 0.08
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.18
Nodes (17): mercator_scale_factor(), check_3d_tags(), distance_metres(), DUPLICATE_M, find_duplicate_nodes(), find_unconnected_road_ends(), find_very_close_nodes(), inside_outline() (+9 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.12
Nodes (11): bbox(), distinct_nodes(), edit_scope_rolls_back_changes_outside_it(), Member, merge_drag(), State, Node, Relation (+3 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.13
Nodes (23): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+15 more)

### Community 13 - "join_areas.rs"
Cohesion: 0.11
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 14 - "net.rs"
Cohesion: 0.10
Nodes (18): change_counts(), differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed(), Net, plural() (+10 more)

### Community 17 - "2D Tile Renderer"
Cohesion: 0.11
Nodes (30): greyed(), selectable(), visibility(), area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP (+22 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.12
Nodes (17): CachedBuilding, courtyard_and_heights(), every_shape_meshes(), gabled_roof(), GROUND, ground(), ground_square(), house() (+9 more)

### Community 19 - "filters.rs"
Cohesion: 0.10
Nodes (16): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+8 more)

### Community 20 - "splash.rs"
Cohesion: 0.05
Nodes (49): Args, bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED, age_label() (+41 more)

### Community 21 - "sync.rs"
Cohesion: 0.09
Nodes (20): Meta, Counts, DataSet, diff_must_match_what_was_sent(), merge_keeps_local_edits(), merge_layer_carries_edits_and_renumbers_new_objects(), MergeReport, merging_a_cut_way_blocks_the_upload() (+12 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (56): attribution(), centroid(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move, None (+48 more)

### Community 23 - "read_osm"
Cohesion: 0.18
Nodes (21): mercator_to_latlon(), Relation, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), OpenPrimitive, Node (+13 more)

### Community 24 - ".layer"
Cohesion: 0.17
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "mesher.rs"
Cohesion: 0.24
Nodes (18): areas_in(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints(), hidden() (+10 more)

### Community 26 - "edit3d.rs"
Cohesion: 0.06
Nodes (41): area_ways(), building_relations(), CARVE_COLOUR, ceiling_of(), CONTEXT_MARGIN_METRES, coverage_and_hatch(), crossings(), DEFAULT_CEILING (+33 more)

### Community 27 - "ops.rs"
Cohesion: 0.14
Nodes (34): Way, add_closed_way(), add_open_way(), centroid(), combine(), combine_refuses_to_reverse_a_oneway(), delete(), delete_removes_members_and_empty_relations() (+26 more)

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
Cohesion: 0.21
Nodes (14): alert(), body(), button(), button_key(), error_line(), footer(), hex_color(), hint() (+6 more)

### Community 35 - "s3db.rs"
Cohesion: 0.10
Nodes (28): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+20 more)

### Community 37 - "IssueCode"
Cohesion: 0.09
Nodes (21): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+13 more)

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (20): runs-on, steps, strategy, jobs, build, os, name, on (+12 more)

### Community 39 - "PanelId"
Cohesion: 0.08
Nodes (24): detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left, Right (+16 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.16
Nodes (16): download_text(), index_keeps_tms_and_mercator_wms_covering_the_point(), INDEX_MAX_AGE, INDEX_URL, IndexEntry, load_index(), load_wmts(), mercator_set() (+8 more)

### Community 41 - "hover_at"
Cohesion: 0.15
Nodes (23): Face, Bottom, Top, Vertex, Wall, fit(), floor_at(), frame_box() (+15 more)

### Community 42 - "Gesture"
Cohesion: 0.09
Nodes (25): apply(), done_button(), Effects, Gesture, Footprint, FootprintTop, Height, Vertex (+17 more)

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
Cohesion: 0.21
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 47 - ".ui"
Cohesion: 0.12
Nodes (4): file_name(), Layer, time_ago(), write_atomic()

### Community 48 - "tag_checker.rs"
Cohesion: 0.15
Nodes (17): Cond, EQ, failed_checks(), FALSE, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), HAS (+9 more)

### Community 49 - "Roof"
Cohesion: 0.13
Nodes (15): Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped, Hipped (+7 more)

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "Point2"
Cohesion: 0.14
Nodes (31): bounds_2d(), corners_of_the_outline(), coverage(), crosses_itself(), distance_to_segment(), drawn_ring_refusal(), exit_issues(), in_footprints() (+23 more)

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
Cohesion: 0.11
Nodes (18): apply_changes(), build_tag_vocabulary(), cell_id(), complete(), CompletionKeys, completions(), down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list() (+10 more)

### Community 72 - "panels.rs"
Cohesion: 0.15
Nodes (30): describe(), body_font(), bottom_band(), button_bar(), column(), column_inner(), command_stack(), common_tag_value() (+22 more)

### Community 73 - "polygons.rs"
Cohesion: 0.20
Nodes (17): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+9 more)

### Community 74 - "Ui"
Cohesion: 0.06
Nodes (23): action_icon(), App, CustomSourceForm, format_coordinate(), list_row(), LoadedFile, Mode, Building (+15 more)

### Community 75 - "download.rs"
Cohesion: 0.18
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "osm/src/lib.rs"
Cohesion: 0.10
Nodes (14): PBF_WHOLE_MAX, bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, EditScope, IndexEntry, latlon_to_mercator() (+6 more)

### Community 78 - "Primitive"
Cohesion: 0.15
Nodes (42): distance_to_segment(), Edit, Primitive, Node, Relation, Way, align_line(), circle() (+34 more)

### Community 79 - "relations.rs"
Cohesion: 0.13
Nodes (13): panel(), button(), button_at(), icon!, paint(), paint_with(), App, bar() (+5 more)

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "Test"
Cohesion: 0.17
Nodes (16): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+8 more)

### Community 82 - "Map2d"
Cohesion: 0.14
Nodes (4): DEPTH_FORMAT, Map2d, MapCallback, Pipelines

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "Issue"
Cohesion: 0.31
Nodes (4): count(), detail(), Results, Issue

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "Kind"
Cohesion: 0.17
Nodes (11): Clip, Command, Area, Imagery, Import, LoadObjects, Kind, Node (+3 more)

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "prim_row_label"
Cohesion: 0.24
Nodes (7): current_preset(), kind_count_label(), kind_with_id_label(), prim_row_label(), selection_count_label(), target(), title_detail()

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 92 - "fetch"
Cohesion: 0.25
Nodes (13): agent(), download(), download_areas(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), history() (+5 more)

### Community 93 - ".imagery_area_menu"
Cohesion: 0.22
Nodes (6): App, ImageryIndex, Failed, Loaded, Loading, NotLoaded

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "plan_volume"
Cohesion: 0.19
Nodes (19): adding_keeps_the_empty_space_inside_the_footprint(), build_model(), building(), building_axis(), carving_an_arcade(), carving_under_a_pitched_roof_splits_the_roof_off(), editable_parts(), fill_and_merge() (+11 more)

### Community 97 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 101 - "dataset_from_xml"
Cohesion: 0.32
Nodes (11): changed_scope(), dataset_from_xml(), finds_crossings_tags_and_3d_problems(), finds_each_problem(), found_codes(), meaningful_tag_count(), nd(), road_end_near_road() (+3 more)

### Community 102 - "kv_style"
Cohesion: 0.07
Nodes (44): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, paint(), ACTIVE_THEME (+36 more)

### Community 103 - "tools.rs"
Cohesion: 0.27
Nodes (21): align_way_nodes_between_two_selected_or_around_one(), building_corners(), crossing_ways_get_a_node(), dataset_from_xml(), distribute_spreads_evenly(), extract_and_disconnect(), extrude(), extrude_segment_into_rectangle_or_translate_it() (+13 more)

### Community 104 - "NetMessage"
Cohesion: 0.12
Nodes (14): ConflictState, HistoryWindow, NetMessage, Conflict, Downloaded, History, LoggedIn, Unknown (+6 more)

### Community 105 - "DialogHeader"
Cohesion: 0.52
Nodes (6): DialogHeader, frame(), header(), inside(), modal(), window()

### Community 106 - "DiffEntry"
Cohesion: 0.20
Nodes (7): Conflict, conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Unknown, Uploaded, DiffEntry

### Community 107 - "tr"
Cohesion: 0.40
Nodes (4): ButtonKind, Danger, Plain, Primary

### Community 110 - "Local"
Cohesion: 0.20
Nodes (14): build(), heights(), Hint, hint(), Local, local_for(), mix(), Over (+6 more)

### Community 111 - "mock_server"
Cohesion: 0.29
Nodes (5): login_rejects_a_wrong_state(), mock_server(), Prepared, prepared_sets_changeset(), upload_errors_are_sorted()

### Community 112 - "Stroke"
Cohesion: 0.43
Nodes (4): draw_box(), draw_neighbours(), draw_plan(), map_neighbours()

### Community 114 - "Mesh"
Cohesion: 0.22
Nodes (7): Mesh, emit(), emit_for_test(), normalize(), onion(), wall(), Plan

### Community 115 - "CrossingKind"
Cohesion: 0.22
Nodes (9): crossing_kind(), CrossingKind, Building, Railway, Road, Waterway, find_crossing_ways(), is_building() (+1 more)

### Community 116 - "check_tags"
Cohesion: 0.29
Nodes (7): check_tags(), Fix, Delete, MergeNodes, TagCheck, TrimTags, object_label()

### Community 118 - "Severity"
Cohesion: 0.40
Nodes (3): Severity, Error, Warning

## Knowledge Gaps
- **292 isolated node(s):** `Push`, `Rectangle`, `Polygon`, `Top`, `Bottom` (+287 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 728 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **27 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `Ui` to `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `imagery.rs`, `net.rs`, `Context`, `.layer`, `filters.rs`, `splash.rs`, `map.rs`, `edit3d.rs`, `Keymap`, `.run`, `measurement.rs`, `PanelId`, `imagery_sources.rs`, `hover_at`, `Gesture`, `tools_ui.rs`, `.ui`, `Kind`, `TagsState`, `panels.rs`, `download.rs`, `Primitive`, `relations.rs`, `Map2d`, `Issue`, `Kind`, `prim_row_label`, `.imagery_area_menu`, `NetMessage`, `tr`?**
  _High betweenness centrality (0.244) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Push`, `Rectangle`, `Polygon` to the rest of the system?**
  _292 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.05679974034404414 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `2D Tile Renderer` to `labels.rs`, `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `validate.rs`, `osm/src/lib.rs`, `join_areas.rs`, `net.rs`, `Context`, `3D Scene Builder`, `filters.rs`, `sync.rs`, `map.rs`, `read_osm`, `mesher.rs`, `edit3d.rs`, `ops.rs`, `measurement.rs`, `s3db.rs`, `Gesture`, `.ui`, `tag_checker.rs`, `Point2`, `TagsState`, `panels.rs`, `Ui`, `osm/src/lib.rs`, `Primitive`, `relations.rs`, `Test`, `Issue`, `prim_row_label`, `fetch`, `plan_volume`, `review.rs`, `dataset_from_xml`, `kv_style`, `tools.rs`, `NetMessage`, `Local`, `mock_server`, `Stroke`, `CrossingKind`, `check_tags`?**
  _High betweenness centrality (0.175) - this node is a cross-community bridge._
- **Are the 67 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 67 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.022222222222222223 - nodes in this community are weakly interconnected._