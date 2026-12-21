# Graph Report - rosm  (2026-12-22)

## Corpus Check
- 91 files · ~270,896 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2615 nodes · 6680 edges · 130 communities (103 shown, 27 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 529 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `eac96bec`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- labels.rs
- render3d.rs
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
- app.rs
- .layer
- render.rs
- ops.rs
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
- tag_checker.rs
- labels.rs
- IssueCode
- TagsState
- App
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
- crate osm (modèle, XML, commandes, undo, index spatial)
- gpx.rs
- crate app (fenêtre, modes, panneaux, style.rs, render.rs)
- Plan: Principles
- app_3d.rs
- crate api (OAuth2, download, upload, conflits)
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
- App
- download.rs
- attributes
- Tags
- Primitive
- relations.rs
- re
- tools.rs
- Map2d
- Language
- steps
- rasterize
- suggestion.yml
- View
- screen_rect
- write_plan
- Contributing to rosm
- Tags
- panel
- Drag
- contact_links
- plan_volume
- review.rs
- MainWindow
- validate
- style.rs
- script.rs
- Ui
- kv_style
- Mode
- osm_validate.rs
- map_ui
- upload
- post_note
- Cibles chiffrées de performance
- row
- carto_style.rs
- Issue
- Stroke
- EditScope
- Server
- DialogHeader
- draw_target
- CrossingKind
- notes.rs
- check_tags
- Cell
- text_field
- Severity
- StructureTool
- ShownLayerClick

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 251 edges
2. `Primitive` - 223 edges
3. `App` - 165 edges
4. `Action` - 111 edges
5. `Point2` - 82 edges
6. `Edit` - 80 edges
7. `viewport()` - 50 edges
8. `EditResult` - 36 edges
9. `Kind` - 35 edges
10. `panel()` - 32 edges

## Surprising Connections (you probably didn't know these)
- `rounding_leaves_no_needles_on_shared_sides()` --references--> `on`  [INFERRED]
  crates/app/src/polygons.rs → .github/workflows/ci.yml
- `rasterize()` --references--> `value`  [INFERRED]
  crates/app/src/splash_native.rs → .github/ISSUE_TEMPLATE/bug_report.yml
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `WAYS_0_1` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 2-file cycle: `crates/osm/src/tag_checker.rs -> crates/osm/src/tag_checks.rs -> crates/osm/src/tag_checker.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/building3d.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 4-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/building3d.rs -> crates/app/src/app.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (130 total, 27 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.18
Nodes (15): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+7 more)

### Community 1 - "render3d.rs"
Cohesion: 0.06
Nodes (45): fit(), AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot() (+37 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (90): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+82 more)

### Community 3 - "formats.rs"
Cohesion: 0.09
Nodes (24): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+16 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.05
Nodes (47): paint(), Choice, collect_chunks(), Field, Check, Combo, Key, Label (+39 more)

### Community 6 - "join_areas.rs"
Cohesion: 0.11
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.08
Nodes (23): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), login(), MAX_AREA, NOTES_CLOSED_DAYS, NOTES_LIMIT (+15 more)

### Community 8 - "imagery.rs"
Cohesion: 0.08
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.16
Nodes (21): mercator_scale_factor(), check_3d_tags(), crossing_kind(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes(), find_unconnected_road_ends() (+13 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.12
Nodes (11): bbox(), distinct_nodes(), edit_scope_rolls_back_changes_outside_it(), Member, merge_drag(), State, Node, Relation (+3 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.10
Nodes (33): Mesh, rgb(), emit(), emit_for_test(), normalize(), onion(), outline(), wall() (+25 more)

### Community 13 - "s3db.rs"
Cohesion: 0.06
Nodes (45): CachedBuilding, courtyard_and_heights(), every_shape_meshes(), gabled_roof(), GROUND, ground(), ground_square(), house() (+37 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (33): change_counts(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed(), HistoryWindow (+25 more)

### Community 15 - "app.rs"
Cohesion: 0.12
Nodes (12): action_icon(), CustomSourceForm, list_row(), Loaded, Data, Gpx, LoadedFile, PaletteState (+4 more)

### Community 17 - "render.rs"
Cohesion: 0.11
Nodes (26): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+18 more)

### Community 18 - "ops.rs"
Cohesion: 0.16
Nodes (30): Way, add_closed_way(), add_open_way(), combine(), combine_refuses_to_reverse_a_oneway(), delete(), delete_removes_members_and_empty_relations(), delete_way_takes_its_orphan_nodes() (+22 more)

### Community 19 - "filters.rs"
Cohesion: 0.06
Nodes (35): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+27 more)

### Community 20 - "splash.rs"
Cohesion: 0.05
Nodes (48): Args, bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED, age_label() (+40 more)

### Community 21 - "sync.rs"
Cohesion: 0.07
Nodes (27): Clip, Kind, Node, Relation, Way, Meta, Relation, Counts (+19 more)

### Community 22 - "map.rs"
Cohesion: 0.11
Nodes (26): attribution(), centroid(), DIRECTION_ARROW_SPACING, draw_direction_arrows(), draw_plus(), extrude_preview(), hatch_outside_downloaded(), hatching_skips_downloaded_spans() (+18 more)

### Community 23 - "read_osm"
Cohesion: 0.16
Nodes (22): mercator_to_latlon(), Node, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), OpenPrimitive, Node (+14 more)

### Community 24 - ".layer"
Cohesion: 0.17
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 26 - "edit3d.rs"
Cohesion: 0.05
Nodes (58): area_ways(), bounds_2d(), building_relations(), CARVE_COLOUR, CONTEXT_MARGIN_METRES, coverage(), coverage_and_hatch(), crosses_itself() (+50 more)

### Community 27 - "building3d.rs"
Cohesion: 0.10
Nodes (18): angle_difference(), COMMON_SHAPE_COUNT, hints(), NEIGHBOUR_KEYS, pressed_position(), RECENT_STYLES, RIDGE, ridge_clipped_to_outline() (+10 more)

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
Cohesion: 0.16
Nodes (15): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+7 more)

### Community 34 - "status_and_body"
Cohesion: 0.19
Nodes (17): agent(), download(), download_areas(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), history() (+9 more)

### Community 35 - "tag_checker.rs"
Cohesion: 0.15
Nodes (17): Cond, EQ, failed_checks(), FALSE, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), HAS (+9 more)

### Community 37 - "IssueCode"
Cohesion: 0.09
Nodes (21): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+13 more)

### Community 38 - "TagsState"
Cohesion: 0.13
Nodes (7): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), TagRow, TagsState

### Community 39 - "App"
Cohesion: 0.09
Nodes (31): bottom_band(), column(), column_inner(), detached(), DISPLAY_ORDER, Dock, .ALL, Bottom (+23 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.18
Nodes (16): download_text(), index_keeps_tms_and_mercator_wms_covering_the_point(), INDEX_MAX_AGE, INDEX_URL, IndexEntry, load_index(), load_wmts(), mercator_set() (+8 more)

### Community 41 - "hover_at"
Cohesion: 0.15
Nodes (28): a_corner_on_a_wall_edge_belongs_to_the_wall(), corners_of_the_outline(), floor_at(), frame_box(), height_on_the_vertical(), hover_at(), Model, model_left_half() (+20 more)

### Community 42 - "Gesture"
Cohesion: 0.10
Nodes (22): done_button(), Effects, Gesture, Footprint, FootprintTop, Height, Vertex, Wall (+14 more)

### Community 43 - "rosm"
Cohesion: 0.20
Nodes (10): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Making 3D buildings has never been easier, Third-party content, Translations (+2 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.12
Nodes (11): parse_coords(), SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords (+3 more)

### Community 45 - "rosm"
Cohesion: 0.29
Nodes (6): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.19
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 47 - "DataSet"
Cohesion: 0.11
Nodes (41): build_model(), ceiling_of(), draw_neighbours(), editable_parts(), exit_issues(), local_footprints(), map_neighbours(), node_rings() (+33 more)

### Community 48 - ".imagery_area_menu"
Cohesion: 0.22
Nodes (6): App, ImageryIndex, Failed, Loaded, Loading, NotLoaded

### Community 49 - "Roof"
Cohesion: 0.12
Nodes (16): SHAPES, Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped (+8 more)

### Community 50 - "crate osm (modèle, XML, commandes, undo, index spatial)"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 51 - "gpx.rs"
Cohesion: 0.21
Nodes (7): draw(), GpxLayer, parse(), Parsed, read(), reads_tracks_routes_and_waypoints(), TRACK_COLOUR

### Community 53 - "crate app (fenêtre, modes, panneaux, style.rs, render.rs)"
Cohesion: 0.15
Nodes (13): Interface au même agencement que JOSM, carto_style.rs (import_carto_style.py, openstreetmap-carto), tools/compare_osm.py (comparaison pixel avec tuiles OSM), crate app (fenêtre, modes, panneaux, style.rs, render.rs), egui, glyphon (cosmic-text), JOSM, josm_style.rs (import_josm_style.py) (+5 more)

### Community 54 - "Plan: Principles"
Cohesion: 0.25
Nodes (5): Sauvegarde automatique et restauration après crash, Imagerie de fond XYZ/TMS avec cache disque, Plan par étapes 0–10, rosm — éditeur OSM en Rust inspiré de JOSM, Zoom par paliers comme JOSM

### Community 56 - "crate api (OAuth2, download, upload, conflits)"
Cohesion: 0.33
Nodes (7): Gestion des conflits 409 (mien / leur), crate api (OAuth2, download, upload, conflits), keyring (Credential Manager / Keychain), tools/mock_osm.py (faux serveur OSM local), Upload changeset osmChange, ureq sur threads dédiés, Validation avant upload (osm::validate)

### Community 58 - "Plan: 3D Buildings"
Cohesion: 0.40
Nodes (6): crate b3d (maillage 3D sans GPU), earcutr, josm-3d-buildings plugin, Simple 3D Buildings (toits par minimum de plans), Vue 3D (port de josm-3d-buildings), wgpu (Vulkan Windows / Metal macOS)

### Community 59 - "Workspace Crates"
Cohesion: 0.73
Nodes (6): api, b3d, i18n, osm, presets, rosm

### Community 70 - "Kind"
Cohesion: 0.10
Nodes (19): answers_over_http(), App, ChangesetTags, Command, Area, Imagery, Import, LoadObjects (+11 more)

### Community 71 - "panels.rs"
Cohesion: 0.12
Nodes (24): describe(), apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), group_path() (+16 more)

### Community 72 - "Ui"
Cohesion: 0.23
Nodes (17): body_font(), command_stack(), fit_text(), imagery_row(), layers(), list_row(), paint_text_fit(), paint_visibility_checkbox() (+9 more)

### Community 73 - "polygons.rs"
Cohesion: 0.19
Nodes (20): pieces_of(), area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay() (+12 more)

### Community 74 - "App"
Cohesion: 0.08
Nodes (8): App, clipboard_tags(), file_name(), Layer, time_ago(), write_atomic(), take_keys(), App

### Community 75 - "download.rs"
Cohesion: 0.16
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "Tags"
Cohesion: 0.18
Nodes (4): Strings, Symbol, Tags, is_area()

### Community 78 - "Primitive"
Cohesion: 0.16
Nodes (46): new_member(), distance_to_segment(), Edit, Primitive, Node, Relation, Way, align_line() (+38 more)

### Community 79 - "relations.rs"
Cohesion: 0.13
Nodes (14): button(), button_at(), paint(), paint_with(), button_bar(), layers_bar(), message(), prim_icon() (+6 more)

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "tools.rs"
Cohesion: 0.27
Nodes (21): align_way_nodes_between_two_selected_or_around_one(), building_corners(), crossing_ways_get_a_node(), dataset_from_xml(), distribute_spreads_evenly(), extract_and_disconnect(), extrude(), extrude_segment_into_rectangle_or_translate_it() (+13 more)

### Community 82 - "Map2d"
Cohesion: 0.21
Nodes (3): DEPTH_FORMAT, Map2d, Pipelines

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "steps"
Cohesion: 0.10
Nodes (20): runs-on, steps, strategy, jobs, build, os, name, on (+12 more)

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "View"
Cohesion: 0.19
Nodes (5): MAX_STEP, METRES_PER_POINT_AT_STEP_0, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "write_plan"
Cohesion: 0.11
Nodes (16): apply(), corner_deletion_refusal(), deleting_corners_keeps_three(), Face, Bottom, Top, Vertex, Wall (+8 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "Tags"
Cohesion: 0.35
Nodes (15): appearance_row(), direction_compass(), Editor, height_gauge(), PendingWrite, SameForAll, Typed, pitch_dial() (+7 more)

### Community 92 - "panel"
Cohesion: 0.20
Nodes (13): direction_tag_value(), guessed_slope(), level_change(), neighbour_of(), panel(), PerBuilding, reversed_direction(), section_title() (+5 more)

### Community 93 - "Drag"
Cohesion: 0.14
Nodes (9): Drag, Extrude, Move, None, Rotate, RubberBand, Scale, ZoomBox (+1 more)

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "plan_volume"
Cohesion: 0.23
Nodes (17): a_missed_wall_leaves_no_strip(), adding_keeps_the_empty_space_inside_the_footprint(), building(), building_axis(), carving_along_shared_walls_leaves_the_neighbours(), carving_an_arcade(), carving_under_a_pitched_roof_splits_the_roof_off(), fill_and_merge() (+9 more)

### Community 97 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 101 - "validate"
Cohesion: 0.32
Nodes (11): changed_scope(), dataset_from_xml(), finds_crossings_tags_and_3d_problems(), finds_each_problem(), found_codes(), meaningful_tag_count(), nd(), road_end_near_road() (+3 more)

### Community 102 - "style.rs"
Cohesion: 0.14
Nodes (19): ACTIVE_THEME, background(), CASING, chosen_theme(), HOVER, node_style(), NodeStyle, rgba_color() (+11 more)

### Community 103 - "script.rs"
Cohesion: 0.16
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 105 - "Ui"
Cohesion: 0.17
Nodes (13): alert(), button(), button_key(), ButtonKind, Danger, Plain, Primary, hex_color() (+5 more)

### Community 106 - "kv_style"
Cohesion: 0.27
Nodes (13): filtered_style(), carto_way_style(), Cascade, cascade(), josm_way_style(), kv_style(), multipolygon_fill(), rgba() (+5 more)

### Community 107 - "Mode"
Cohesion: 0.15
Nodes (11): format_coordinate(), Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso (+3 more)

### Community 109 - "map_ui"
Cohesion: 0.44
Nodes (9): drag_and_release(), extrude_mode(), improve_way_mode(), level_filter(), map_ui(), pick(), select_mode(), zoom_mode() (+1 more)

### Community 110 - "upload"
Cohesion: 0.31
Nodes (6): login_rejects_a_wrong_state(), mock_server(), Prepared, prepared_sets_changeset(), upload(), upload_errors_are_sorted()

### Community 111 - "post_note"
Cohesion: 0.27
Nodes (10): change_note(), create_note(), Note, NoteAction, Close, Comment, Reopen, NoteComment (+2 more)

### Community 112 - "Cibles chiffrées de performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 115 - "carto_style.rs"
Cohesion: 0.23
Nodes (10): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, condition_holds() (+2 more)

### Community 116 - "Issue"
Cohesion: 0.23
Nodes (6): App, count(), detail(), panel(), Results, Issue

### Community 117 - "Stroke"
Cohesion: 0.19
Nodes (10): draw_box(), draw_plan(), draw_snap(), SnapKind, Crossing, Direction, Edge, FirstCorner (+2 more)

### Community 119 - "Server"
Cohesion: 0.36
Nodes (5): entry(), forget(), load(), save(), Server

### Community 120 - "DialogHeader"
Cohesion: 0.26
Nodes (11): body(), DialogHeader, error_line(), footer(), frame(), header(), inside(), list_box() (+3 more)

### Community 121 - "draw_target"
Cohesion: 0.52
Nodes (7): draw_mode(), draw_target(), DrawTarget, Empty, Node, Segment, node_visible()

### Community 122 - "CrossingKind"
Cohesion: 0.40
Nodes (5): CrossingKind, Building, Railway, Road, Waterway

### Community 123 - "notes.rs"
Cohesion: 0.11
Nodes (16): icon!, Note, a_note_read_again_replaces_the_one_held(), action_label(), App, CLOSED_COLOUR, draw(), hover_text() (+8 more)

### Community 124 - "check_tags"
Cohesion: 0.29
Nodes (7): check_tags(), Fix, Delete, MergeNodes, TagCheck, TrimTags, object_label()

### Community 126 - "text_field"
Cohesion: 0.60
Nodes (5): FieldInput, Commit, None, Preview, text_field()

### Community 127 - "Severity"
Cohesion: 0.40
Nodes (3): Severity, Error, Warning

### Community 128 - "StructureTool"
Cohesion: 0.50
Nodes (4): StructureTool, SetbackStorey, SplitIntoParts, ToPart

### Community 129 - "ShownLayerClick"
Cohesion: 0.50
Nodes (4): ShownLayerClick, Name, Remove, Visibility

## Knowledge Gaps
- **310 isolated node(s):** `Comment`, `Close`, `Reopen`, `Select`, `Draw` (+305 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 758 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **27 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `render3d.rs`, `Action Enum`, `imagery.rs`, `net.rs`, `app.rs`, `.layer`, `filters.rs`, `splash.rs`, `sync.rs`, `map.rs`, `edit3d.rs`, `building3d.rs`, `Keymap`, `measurement.rs`, `TagsState`, `App`, `imagery_sources.rs`, `hover_at`, `Gesture`, `tools_ui.rs`, `.imagery_area_menu`, `gpx.rs`, `Kind`, `panels.rs`, `Ui`, `download.rs`, `Primitive`, `relations.rs`, `Map2d`, `View`, `write_plan`, `Tags`, `panel`, `Drag`, `script.rs`, `Ui`, `Mode`, `map_ui`, `Issue`, `draw_target`, `notes.rs`?**
  _High betweenness centrality (0.202) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Comment`, `Close`, `Reopen` to the rest of the system?**
  _310 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render3d.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.056790123456790124 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `DataSet` to `labels.rs`, `formats.rs`, `join_areas.rs`, `api/src/lib.rs`, `validate.rs`, `osm/src/lib.rs`, `s3db.rs`, `net.rs`, `app.rs`, `render.rs`, `ops.rs`, `filters.rs`, `sync.rs`, `map.rs`, `read_osm`, `edit3d.rs`, `building3d.rs`, `measurement.rs`, `status_and_body`, `tag_checker.rs`, `Gesture`, `panels.rs`, `App`, `Tags`, `Primitive`, `relations.rs`, `tools.rs`, `write_plan`, `Tags`, `panel`, `plan_volume`, `review.rs`, `validate`, `style.rs`, `kv_style`, `map_ui`, `upload`, `Issue`, `EditScope`, `draw_target`, `check_tags`?**
  _High betweenness centrality (0.196) - this node is a cross-community bridge._
- **Are the 67 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 67 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.021739130434782608 - nodes in this community are weakly interconnected._