# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 89 files · ~264,739 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2535 nodes · 6436 edges · 123 communities (96 shown, 27 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 510 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7b68c2a3`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- b3d/src/lib.rs
- view3d.rs
- Action Enum
- formats.rs
- presets/src/lib.rs
- compare_osm.py
- join_areas.rs
- api/src/lib.rs
- imagery.rs
- validate.rs
- osm/src/lib.rs
- UI Theme
- Point2
- s3db.rs
- net.rs
- NetMessage
- .layer
- render.rs
- render3d.rs
- filters.rs
- splash.rs
- sync.rs
- map.rs
- read_osm
- .layer
- quick.rs
- edit3d.rs
- building3d.rs
- splash_native.rs
- rosm
- import_josm_style.py
- Keymap
- .run
- measurement.rs
- status_and_body
- panel
- labels.rs
- IssueCode
- Renderer3d
- PanelId
- imagery_sources.rs
- hover_at
- Gesture
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- DataSet
- .imagery_area_menu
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
- panels.rs
- Ui
- polygons.rs
- Ui
- download.rs
- attributes
- Tags
- Primitive
- relations.rs
- re
- guessed_slope
- Map2d
- Language
- .validate_layer
- rasterize
- suggestion.yml
- text_field
- screen_rect
- SnapKind
- Contributing to rosm
- Face
- StructureTool
- mercator_scale_factor
- contact_links
- plan_volume
- review.rs
- MainWindow
- Kind
- style.rs
- Ui
- Mode
- osm_validate.rs
- Cell
- upload
- VolumeOp
- dataset_from_xml
- row
- check_tags
- .validate_layer
- DataSet
- Server
- tr
- CrossingKind
- Severity
- Conflict
- .ui

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 251 edges
2. `Primitive` - 223 edges
3. `App` - 158 edges
4. `Action` - 109 edges
5. `Point2` - 81 edges
6. `Edit` - 80 edges
7. `viewport()` - 48 edges
8. `EditResult` - 36 edges
9. `Kind` - 35 edges
10. `read_osm()` - 32 edges

## Surprising Connections (you probably didn't know these)
- `rasterize()` --references--> `value`  [INFERRED]
  crates/app/src/splash_native.rs → .github/ISSUE_TEMPLATE/bug_report.yml
- `rounding_leaves_no_needles_on_shared_sides()` --references--> `on`  [INFERRED]
  crates/app/src/polygons.rs → .github/workflows/ci.yml
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `WAYS_0_1` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/tag_checker.rs -> crates/osm/src/tag_checks.rs -> crates/osm/src/tag_checker.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (123 total, 27 thin omitted)

### Community 0 - "b3d/src/lib.rs"
Cohesion: 0.07
Nodes (33): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+25 more)

### Community 1 - "view3d.rs"
Cohesion: 0.15
Nodes (15): cross(), dot(), look_at(), normalize(), perspective(), subtract(), Camera, FIELD_OF_VIEW (+7 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (88): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+80 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (14): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+6 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "join_areas.rs"
Cohesion: 0.11
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.11
Nodes (14): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, login(), MAX_AREA, OSM_CLIENT_ID, pkce_challenge(), pkce_rfc7636_vector(), query_param() (+6 more)

### Community 8 - "imagery.rs"
Cohesion: 0.08
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.20
Nodes (15): check_3d_tags(), check_tags(), DUPLICATE_M, find_crossing_ways(), inside_outline(), inside_some_building(), layer_of(), metres() (+7 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.13
Nodes (10): distinct_nodes(), edit_scope_rolls_back_changes_outside_it(), Member, merge_drag(), State, Node, Relation, Way (+2 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.09
Nodes (30): emit(), emit_for_test(), normalize(), onion(), Solid, wall(), area(), ccw() (+22 more)

### Community 13 - "s3db.rs"
Cohesion: 0.10
Nodes (28): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+20 more)

### Community 14 - "net.rs"
Cohesion: 0.08
Nodes (20): version(), change_counts(), differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed(), HistoryWindow (+12 more)

### Community 15 - "NetMessage"
Cohesion: 0.16
Nodes (10): ConflictState, NetMessage, Conflict, Downloaded, History, LoggedIn, Unknown, Uploaded (+2 more)

### Community 17 - "render.rs"
Cohesion: 0.10
Nodes (26): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), filtered_style() (+18 more)

### Community 18 - "render3d.rs"
Cohesion: 0.12
Nodes (23): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, DEPTH_FORMAT, DEPTH_HELPERS_WGSL, inverse_undoes_projection(), invert(), MAIN_WGSL (+15 more)

### Community 19 - "filters.rs"
Cohesion: 0.07
Nodes (34): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+26 more)

### Community 20 - "splash.rs"
Cohesion: 0.05
Nodes (49): Args, bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED, age_label() (+41 more)

### Community 21 - "sync.rs"
Cohesion: 0.11
Nodes (24): Meta, Node, Relation, Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), merge_keeps_local_edits() (+16 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (56): attribution(), centroid(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move, None (+48 more)

### Community 23 - "read_osm"
Cohesion: 0.16
Nodes (19): mercator_to_latlon(), actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), OpenPrimitive, Node, None (+11 more)

### Community 24 - ".layer"
Cohesion: 0.16
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 26 - "edit3d.rs"
Cohesion: 0.06
Nodes (43): area_ways(), building_relations(), CARVE_COLOUR, ceiling_of(), CONTEXT_MARGIN_METRES, DEFAULT_CEILING, editable_set(), enter() (+35 more)

### Community 27 - "building3d.rs"
Cohesion: 0.09
Nodes (20): angle_difference(), COMMON_SHAPE_COUNT, hints(), NEIGHBOUR_KEYS, pressed_position(), RECENT_STYLES, RIDGE, ridge_clipped_to_outline() (+12 more)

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
Cohesion: 0.25
Nodes (5): App, Failed, Kind, Area, Way

### Community 33 - "measurement.rs"
Cohesion: 0.08
Nodes (22): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+14 more)

### Community 34 - "status_and_body"
Cohesion: 0.25
Nodes (12): agent(), download(), download_areas(), fetch_for_review(), fetch_url(), history(), history_parsing(), HistoryVersion (+4 more)

### Community 35 - "panel"
Cohesion: 0.26
Nodes (21): appearance_row(), direction_compass(), Editor, height_gauge(), level_change(), neighbour_of(), panel(), PendingWrite (+13 more)

### Community 37 - "IssueCode"
Cohesion: 0.09
Nodes (21): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+13 more)

### Community 38 - "Renderer3d"
Cohesion: 0.20
Nodes (5): ground_bind_group(), ground_texture(), Renderer3d, RenderTarget, texture()

### Community 39 - "PanelId"
Cohesion: 0.08
Nodes (32): bottom_band(), column(), column_inner(), detached(), DISPLAY_ORDER, Dock, .ALL, Bottom (+24 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.18
Nodes (16): download_text(), index_keeps_tms_and_mercator_wms_covering_the_point(), INDEX_MAX_AGE, INDEX_URL, IndexEntry, load_index(), load_wmts(), mercator_set() (+8 more)

### Community 41 - "hover_at"
Cohesion: 0.17
Nodes (19): draw_box(), draw_neighbours(), draw_plan(), floor_at(), height_on_the_vertical(), Hover, hover_at(), map_neighbours() (+11 more)

### Community 42 - "Gesture"
Cohesion: 0.10
Nodes (21): apply(), Effects, Gesture, Footprint, FootprintTop, Height, Vertex, Wall (+13 more)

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

### Community 47 - "DataSet"
Cohesion: 0.17
Nodes (30): areas_in(), build(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+22 more)

### Community 48 - ".imagery_area_menu"
Cohesion: 0.22
Nodes (6): App, ImageryIndex, Failed, Loaded, Loading, NotLoaded

### Community 49 - "Roof"
Cohesion: 0.12
Nodes (16): SHAPES, Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped (+8 more)

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "Point2"
Cohesion: 0.12
Nodes (36): bounds_2d(), building_axis(), corners_of_the_outline(), coverage(), coverage_and_hatch(), crosses_itself(), crossings(), distance_to_segment() (+28 more)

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

### Community 71 - "panels.rs"
Cohesion: 0.09
Nodes (30): apply_changes(), build_tag_vocabulary(), button_bar(), cell_id(), common_tag_value(), complete(), CompletionKeys, completions() (+22 more)

### Community 72 - "Ui"
Cohesion: 0.21
Nodes (17): describe(), body_font(), command_stack(), fit_text(), imagery_row(), layers(), list_row(), message() (+9 more)

### Community 73 - "polygons.rs"
Cohesion: 0.08
Nodes (39): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+31 more)

### Community 74 - "Ui"
Cohesion: 0.09
Nodes (13): action_icon(), App, CustomSourceForm, format_coordinate(), list_row(), LoadedFile, PaletteState, Row (+5 more)

### Community 75 - "download.rs"
Cohesion: 0.17
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "Tags"
Cohesion: 0.20
Nodes (4): Strings, Symbol, Tags, meaningful_tag_count()

### Community 78 - "Primitive"
Cohesion: 0.06
Nodes (114): distance_to_segment(), Edit, Primitive, Node, Relation, Way, Way, add_closed_way() (+106 more)

### Community 79 - "relations.rs"
Cohesion: 0.12
Nodes (13): button(), button_at(), icon!, paint(), paint_with(), prim_icon(), App, bar() (+5 more)

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "guessed_slope"
Cohesion: 0.40
Nodes (5): direction_tag_value(), guessed_slope(), reversed_direction(), with_skillion_direction(), write_changes()

### Community 82 - "Map2d"
Cohesion: 0.20
Nodes (4): DEPTH_FORMAT, Map2d, Pipelines, tile_origin()

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "text_field"
Cohesion: 0.60
Nodes (5): FieldInput, Commit, None, Preview, text_field()

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "SnapKind"
Cohesion: 0.18
Nodes (11): corner_deletion_refusal(), deleting_corners_keeps_three(), draw_snap(), SnapKind, Crossing, Direction, Edge, Free (+3 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "Face"
Cohesion: 0.40
Nodes (5): Face, Bottom, Top, Vertex, Wall

### Community 92 - "StructureTool"
Cohesion: 0.50
Nodes (4): StructureTool, SetbackStorey, SplitIntoParts, ToPart

### Community 93 - "mercator_scale_factor"
Cohesion: 0.67
Nodes (4): mercator_scale_factor(), distance_metres(), find_duplicate_nodes(), find_very_close_nodes()

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "plan_volume"
Cohesion: 0.18
Nodes (19): a_missed_wall_leaves_no_strip(), adding_keeps_the_empty_space_inside_the_footprint(), build_model(), building(), carving_along_shared_walls_leaves_the_neighbours(), carving_an_arcade(), carving_under_a_pitched_roof_splits_the_roof_off(), editable_parts() (+11 more)

### Community 97 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 101 - "Kind"
Cohesion: 0.17
Nodes (12): fetch(), fetch_objects(), Clip, Command, Area, Imagery, Import, LoadObjects (+4 more)

### Community 102 - "style.rs"
Cohesion: 0.07
Nodes (42): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, paint(), ACTIVE_THEME (+34 more)

### Community 105 - "Ui"
Cohesion: 0.22
Nodes (13): body(), DialogHeader, error_line(), footer(), frame(), header(), inside(), label() (+5 more)

### Community 107 - "Mode"
Cohesion: 0.18
Nodes (10): Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso, Measure (+2 more)

### Community 109 - "Cell"
Cohesion: 0.33
Nodes (5): alert(), Cell, hex_color(), segmented_switch(), table()

### Community 110 - "upload"
Cohesion: 0.27
Nodes (9): conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Prepared, prepared_sets_changeset(), upload(), upload_errors_are_sorted(), Uploaded (+1 more)

### Community 111 - "VolumeOp"
Cohesion: 0.27
Nodes (8): done_button(), status_box(), toolbar(), VolumeOp, Add, Carve, Fill, Merge

### Community 112 - "dataset_from_xml"
Cohesion: 0.36
Nodes (10): changed_scope(), dataset_from_xml(), finds_crossings_tags_and_3d_problems(), finds_each_problem(), found_codes(), nd(), road_end_near_road(), scope_limits_to_changes() (+2 more)

### Community 116 - "check_tags"
Cohesion: 0.40
Nodes (5): Fix, Delete, MergeNodes, TagCheck, TrimTags

### Community 117 - ".validate_layer"
Cohesion: 0.31
Nodes (4): count(), detail(), Results, Issue

### Community 118 - "DataSet"
Cohesion: 0.09
Nodes (13): PBF_WHOLE_MAX, bbox(), bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, EditScope, IndexEntry (+5 more)

### Community 119 - "Server"
Cohesion: 0.25
Nodes (7): entry(), forget(), load(), login_rejects_a_wrong_state(), mock_server(), save(), Server

### Community 121 - "tr"
Cohesion: 0.22
Nodes (8): button(), button_key(), ButtonKind, Danger, Plain, Primary, hint(), mark_invalid()

### Community 122 - "CrossingKind"
Cohesion: 0.22
Nodes (9): crossing_kind(), CrossingKind, Building, Railway, Road, Waterway, find_unconnected_road_ends(), is_building() (+1 more)

### Community 123 - "Severity"
Cohesion: 0.40
Nodes (3): Severity, Error, Warning

### Community 127 - ".ui"
Cohesion: 0.10
Nodes (6): clipboard_tags(), file_name(), Layer, time_ago(), write_atomic(), App

## Knowledge Gaps
- **297 isolated node(s):** `Area`, `Imagery`, `Import`, `LoadObjects`, `Node` (+292 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 735 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **27 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `Ui` to `view3d.rs`, `Action Enum`, `imagery.rs`, `net.rs`, `.layer`, `filters.rs`, `splash.rs`, `map.rs`, `edit3d.rs`, `building3d.rs`, `Keymap`, `measurement.rs`, `panel`, `PanelId`, `imagery_sources.rs`, `hover_at`, `Gesture`, `tools_ui.rs`, `.imagery_area_menu`, `Kind`, `panels.rs`, `Ui`, `download.rs`, `Primitive`, `relations.rs`, `guessed_slope`, `Map2d`, `Kind`, `Mode`, `.validate_layer`, `tr`, `.ui`?**
  _High betweenness centrality (0.212) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Area`, `Imagery`, `Import` to the rest of the system?**
  _297 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `b3d/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06838106370543542 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `DataSet` to `b3d/src/lib.rs`, `formats.rs`, `join_areas.rs`, `api/src/lib.rs`, `validate.rs`, `osm/src/lib.rs`, `s3db.rs`, `net.rs`, `NetMessage`, `.layer`, `render.rs`, `filters.rs`, `sync.rs`, `map.rs`, `read_osm`, `edit3d.rs`, `building3d.rs`, `measurement.rs`, `status_and_body`, `panel`, `hover_at`, `Gesture`, `Point2`, `panels.rs`, `Ui`, `Ui`, `Tags`, `Primitive`, `relations.rs`, `guessed_slope`, `SnapKind`, `mercator_scale_factor`, `plan_volume`, `review.rs`, `Kind`, `style.rs`, `upload`, `dataset_from_xml`, `.validate_layer`, `DataSet`, `CrossingKind`, `.ui`?**
  _High betweenness centrality (0.199) - this node is a cross-community bridge._
- **Are the 67 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 67 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.022222222222222223 - nodes in this community are weakly interconnected._