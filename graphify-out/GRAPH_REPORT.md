# Graph Report - rosm  (2026-12-22)

## Corpus Check
- 92 files · ~273,875 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2668 nodes · 6770 edges · 127 communities (104 shown, 23 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 529 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `98a1ba45`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- labels.rs
- render3d.rs
- Action Enum
- osm/src/lib.rs
- presets/src/lib.rs
- compare_osm.py
- join_areas.rs
- api/src/lib.rs
- Imagery
- validate.rs
- osm/src/lib.rs
- UI Theme
- Point2
- panel
- net.rs
- tr
- .layer
- render.rs
- lean.rs
- filters.rs
- splash.rs
- sync.rs
- map.rs
- ops.rs
- lean.rs
- quick.rs
- edit3d.rs
- building3d.rs
- splash_native.rs
- rosm
- import_josm_style.py
- Keymap
- tools.rs
- measurement.rs
- status_and_body
- tag_checker.rs
- labels.rs
- IssueCode
- TagsState
- App
- imagery_sources.rs
- viewport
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
- paint_text_fit
- polygons.rs
- .ui
- download.rs
- attributes
- Tags
- Edit
- relations.rs
- re
- Mesh
- Map2d
- Kind
- Model
- rasterize
- suggestion.yml
- View
- screen_rect
- SnapKind
- Contributing to rosm
- Ui
- search.rs
- Drag
- contact_links
- plan_volume
- review.rs
- MainWindow
- imagery.rs
- theme
- script.rs
- MapCallback
- style.rs
- .fmt
- osm_validate.rs
- Pos2
- NoteAction
- Server
- Cibles chiffrées de performance
- Stroke
- carto_style.rs
- validation.rs
- Kind
- draw_target
- notes.rs
- b3d/src/lib.rs
- main.rs
- text_field
- preview.rs
- fetch_tile
- StructureTool
- TileSlot
- OpenPrimitive

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 253 edges
2. `Primitive` - 225 edges
3. `App` - 175 edges
4. `Action` - 118 edges
5. `Point2` - 82 edges
6. `Edit` - 80 edges
7. `viewport()` - 50 edges
8. `Kind` - 36 edges
9. `EditResult` - 36 edges
10. `read_osm()` - 32 edges

## Surprising Connections (you probably didn't know these)
- `rasterize()` --references--> `value`  [INFERRED]
  crates/app/src/splash_native.rs → .github/ISSUE_TEMPLATE/bug_report.yml
- `rounding_leaves_no_needles_on_shared_sides()` --references--> `on`  [INFERRED]
  crates/app/src/polygons.rs → .github/workflows/ci.yml
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `WAYS_0_1` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`
- 2-file cycle: `crates/osm/src/tag_checker.rs -> crates/osm/src/tag_checks.rs -> crates/osm/src/tag_checker.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (127 total, 23 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.17
Nodes (16): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+8 more)

### Community 1 - "render3d.rs"
Cohesion: 0.06
Nodes (43): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), ground_bind_group() (+35 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (94): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+86 more)

### Community 3 - "osm/src/lib.rs"
Cohesion: 0.08
Nodes (39): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+31 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "join_areas.rs"
Cohesion: 0.10
Nodes (45): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+37 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.08
Nodes (29): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), login(), login_rejects_a_wrong_state(), MAX_AREA, mock_server() (+21 more)

### Community 8 - "Imagery"
Cohesion: 0.17
Nodes (5): builtin(), Imagery, Job, Source, TileKey

### Community 9 - "validate.rs"
Cohesion: 0.09
Nodes (44): mercator_scale_factor(), changed_scope(), check_3d_tags(), check_tags(), crossing_kind(), CrossingKind, Building, Railway (+36 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.10
Nodes (13): bbox(), distinct_nodes(), edit_scope_rolls_back_changes_outside_it(), Member, merge_drag(), multipolygon_rings(), Relation, State (+5 more)

### Community 11 - "UI Theme"
Cohesion: 0.09
Nodes (34): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+26 more)

### Community 12 - "Point2"
Cohesion: 0.13
Nodes (31): bounds_2d(), coverage(), crosses_itself(), distance_to_segment(), drawn_ring_refusal(), exit_issues(), in_footprints(), in_or_on_footprints() (+23 more)

### Community 13 - "panel"
Cohesion: 0.19
Nodes (27): angle_difference(), appearance_row(), direction_compass(), direction_tag_value(), Editor, guessed_slope(), height_gauge(), level_change() (+19 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (37): version(), App, change_counts(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes() (+29 more)

### Community 15 - "tr"
Cohesion: 0.17
Nodes (7): App, Section, .ALL, Connection, General, Imagery, Map

### Community 16 - ".layer"
Cohesion: 0.13
Nodes (4): clipboard_tags(), Layer, App, App

### Community 17 - "render.rs"
Cohesion: 0.13
Nodes (23): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+15 more)

### Community 18 - "lean.rs"
Cohesion: 0.12
Nodes (12): draw(), GHOST, height_follows_the_lean_and_refuses_what_goes_across_it(), height_tag(), known_wall_top(), Lean, map_input(), MIN_SHIFT_METRES (+4 more)

### Community 19 - "filters.rs"
Cohesion: 0.10
Nodes (14): ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges(), panel() (+6 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.10
Nodes (20): Meta, Counts, DataSet, diff_must_match_what_was_sent(), merge_keeps_local_edits(), merge_layer_carries_edits_and_renumbers_new_objects(), MergeReport, merging_a_cut_way_blocks_the_upload() (+12 more)

### Community 22 - "map.rs"
Cohesion: 0.16
Nodes (23): attribution(), centroid(), DIRECTION_ARROW_SPACING, drag_and_release(), extrude_mode(), improve_way_mode(), in_visible_fill(), level_filter() (+15 more)

### Community 23 - "ops.rs"
Cohesion: 0.15
Nodes (32): Way, add_closed_way(), add_open_way(), combine(), combine_refuses_to_reverse_a_oneway(), delete(), delete_removes_members_and_empty_relations(), delete_way_takes_its_orphan_nodes() (+24 more)

### Community 24 - "lean.rs"
Cohesion: 0.15
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 26 - "edit3d.rs"
Cohesion: 0.06
Nodes (40): CARVE_COLOUR, CONTEXT_MARGIN_METRES, coverage_and_hatch(), crossings(), DEFAULT_CEILING, done_button(), ENVELOPE, ENVELOPE_COLOUR (+32 more)

### Community 27 - "building3d.rs"
Cohesion: 0.10
Nodes (18): COMMON_SHAPE_COUNT, hints(), NEIGHBOUR_KEYS, pressed_position(), RECENT_STYLES, RIDGE, ridge_clipped_to_outline(), ROOF_COLOURS (+10 more)

### Community 29 - "rosm"
Cohesion: 0.15
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.20
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "tools.rs"
Cohesion: 0.26
Nodes (23): align_way_nodes_between_two_selected_or_around_one(), building_corners(), crossing_ways_get_a_node(), dataset_from_xml(), distribute_spreads_evenly(), extract_and_disconnect(), extrude_segment_into_rectangle_or_translate_it(), multipolygon_with_hole() (+15 more)

### Community 33 - "measurement.rs"
Cohesion: 0.16
Nodes (15): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+7 more)

### Community 34 - "status_and_body"
Cohesion: 0.20
Nodes (18): agent(), download(), download_areas(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), history() (+10 more)

### Community 35 - "tag_checker.rs"
Cohesion: 0.15
Nodes (17): Cond, EQ, failed_checks(), FALSE, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), HAS (+9 more)

### Community 37 - "IssueCode"
Cohesion: 0.08
Nodes (24): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+16 more)

### Community 38 - "TagsState"
Cohesion: 0.14
Nodes (9): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), tag_cell(), tag_row(), TagRow (+1 more)

### Community 39 - "App"
Cohesion: 0.08
Nodes (26): detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left, Right (+18 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.16
Nodes (16): download_text(), index_keeps_tms_and_mercator_wms_covering_the_point(), INDEX_MAX_AGE, INDEX_URL, IndexEntry, load_index(), load_wmts(), mercator_set() (+8 more)

### Community 41 - "viewport"
Cohesion: 0.20
Nodes (18): fit(), floor_at(), height_on_the_vertical(), hover_at(), line_crosses_segment(), Projection, snap_on_wall(), snap_value() (+10 more)

### Community 42 - "Gesture"
Cohesion: 0.18
Nodes (11): Gesture, Footprint, FootprintTop, Height, Vertex, Wall, WallDepth, WallRectangle (+3 more)

### Community 43 - "rosm"
Cohesion: 0.20
Nodes (10): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Making 3D buildings has never been easier, Third-party content, Translations (+2 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.07
Nodes (21): Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso, Measure (+13 more)

### Community 45 - "rosm"
Cohesion: 0.29
Nodes (6): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.06
Nodes (48): alert(), BG, body(), BOX_LINE, button(), button_key(), ButtonKind, Danger (+40 more)

### Community 47 - "DataSet"
Cohesion: 0.08
Nodes (54): area_ways(), building_relations(), ceiling_of(), editable_parts(), editable_set(), enter(), node_rings(), number_tag() (+46 more)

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
Cohesion: 0.17
Nodes (9): App, draw(), GpxLayer, MAX_TRACE_PAGES, parse(), Parsed, read(), reads_tracks_routes_and_waypoints() (+1 more)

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
Cohesion: 0.13
Nodes (22): describe(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), group_path(), kind_count_label() (+14 more)

### Community 72 - "paint_text_fit"
Cohesion: 0.20
Nodes (13): body_font(), fit_text(), imagery_row(), layers(), paint_text_fit(), paint_visibility_checkbox(), shown_layer_row(), shown_layers() (+5 more)

### Community 73 - "polygons.rs"
Cohesion: 0.08
Nodes (39): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+31 more)

### Community 74 - ".ui"
Cohesion: 0.06
Nodes (19): action_icon(), App, CustomSourceForm, file_name(), format_coordinate(), list_row(), Loaded, Data (+11 more)

### Community 75 - "download.rs"
Cohesion: 0.17
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "Tags"
Cohesion: 0.24
Nodes (4): Strings, Symbol, Tags, meaningful_tag_count()

### Community 78 - "Edit"
Cohesion: 0.17
Nodes (38): distance_to_segment(), Edit, point_in_ring(), align_line(), centroid(), circle(), EditResult, join_node_to_way() (+30 more)

### Community 79 - "relations.rs"
Cohesion: 0.18
Nodes (9): icon!, message(), prim_icon(), App, bar(), new_member(), panel(), RelationEditor (+1 more)

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "Mesh"
Cohesion: 0.15
Nodes (14): Mesh, emit(), emit_for_test(), normalize(), onion(), outline(), wall(), ellipse_slope() (+6 more)

### Community 82 - "Map2d"
Cohesion: 0.18
Nodes (4): DEPTH_FORMAT, Map2d, Pipelines, tile_origin()

### Community 83 - "Kind"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "Model"
Cohesion: 0.13
Nodes (20): a_corner_on_a_wall_edge_belongs_to_the_wall(), building_axis(), corners_of_the_outline(), frame_box(), Model, model(), model_left_half(), model_left_half_and_separate_right() (+12 more)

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

### Community 89 - "SnapKind"
Cohesion: 0.11
Nodes (18): corner_deletion_refusal(), deleting_corners_keeps_three(), draw_snap(), Face, Bottom, Top, Vertex, Wall (+10 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "Ui"
Cohesion: 0.30
Nodes (15): apply_changes(), bottom_band(), button_bar(), column(), column_inner(), command_stack(), layers_bar(), list_row() (+7 more)

### Community 92 - "search.rs"
Cohesion: 0.39
Nodes (5): josm_search_terms(), Query, Term, test_matches(), words()

### Community 93 - "Drag"
Cohesion: 0.14
Nodes (9): Drag, Extrude, Move, None, Rotate, RubberBand, Scale, ZoomBox (+1 more)

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "plan_volume"
Cohesion: 0.11
Nodes (32): a_missed_wall_leaves_no_strip(), adding_keeps_the_empty_space_inside_the_footprint(), apply(), build_model(), building(), carving_along_shared_walls_leaves_the_neighbours(), carving_an_arcade(), carving_under_a_pitched_roof_splits_the_roof_off() (+24 more)

### Community 97 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 101 - "imagery.rs"
Cohesion: 0.18
Nodes (9): CACHE_MAX_AGE, MAX_LOADED_TILES, quadkey(), RETRY_DELAY, Shared, tile_box(), tile_url(), urls_and_boxes() (+1 more)

### Community 102 - "theme"
Cohesion: 0.20
Nodes (11): chosen_theme(), node_style(), NodeStyle, set_theme(), Shape, Circle, Square, Theme (+3 more)

### Community 103 - "script.rs"
Cohesion: 0.18
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 106 - "style.rs"
Cohesion: 0.20
Nodes (18): ACTIVE_THEME, carto_way_style(), Cascade, cascade(), CASING, condition_holds(), josm_way_style(), kv_style() (+10 more)

### Community 109 - "Pos2"
Cohesion: 0.21
Nodes (12): draw_direction_arrows(), draw_plus(), extrude_preview(), hatch_outside_downloaded(), hatching_skips_downloaded_spans(), overlays(), party_walls(), scale_bar() (+4 more)

### Community 110 - "NoteAction"
Cohesion: 0.50
Nodes (4): NoteAction, Close, Comment, Reopen

### Community 111 - "Server"
Cohesion: 0.23
Nodes (11): change_note(), create_note(), entry(), forget(), load(), Note, NoteComment, parse_note() (+3 more)

### Community 112 - "Cibles chiffrées de performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 114 - "Stroke"
Cohesion: 0.43
Nodes (4): draw_box(), draw_neighbours(), draw_plan(), map_neighbours()

### Community 115 - "carto_style.rs"
Cohesion: 0.27
Nodes (8): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Rule

### Community 116 - "validation.rs"
Cohesion: 0.22
Nodes (5): App, count(), detail(), panel(), Results

### Community 119 - "Kind"
Cohesion: 0.14
Nodes (17): Clip, Kind, Node, Relation, Way, parse_test(), Test, Closed (+9 more)

### Community 121 - "draw_target"
Cohesion: 0.52
Nodes (7): draw_mode(), draw_target(), DrawTarget, Empty, Node, Segment, node_visible()

### Community 123 - "notes.rs"
Cohesion: 0.12
Nodes (15): Note, a_note_read_again_replaces_the_one_held(), action_label(), App, CLOSED_COLOUR, draw(), hover_text(), map_input() (+7 more)

### Community 124 - "b3d/src/lib.rs"
Cohesion: 0.06
Nodes (44): CachedBuilding, courtyard_and_heights(), every_shape_meshes(), gabled_roof(), GROUND, ground(), ground_square(), house() (+36 more)

### Community 128 - "main.rs"
Cohesion: 0.24
Nodes (7): Args, bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED

### Community 129 - "text_field"
Cohesion: 0.60
Nodes (5): FieldInput, Commit, None, Preview, text_field()

### Community 131 - "preview.rs"
Cohesion: 0.23
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

### Community 132 - "fetch_tile"
Cohesion: 0.29
Nodes (8): decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image, None, only_images_are_cached()

### Community 133 - "StructureTool"
Cohesion: 0.50
Nodes (4): StructureTool, SetbackStorey, SplitIntoParts, ToPart

### Community 136 - "TileSlot"
Cohesion: 0.50
Nodes (3): TileSlot, Missing, Ready

### Community 137 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

## Knowledge Gaps
- **321 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+316 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 775 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `.ui` to `render3d.rs`, `Action Enum`, `Imagery`, `panel`, `net.rs`, `tr`, `.layer`, `lean.rs`, `filters.rs`, `splash.rs`, `map.rs`, `edit3d.rs`, `building3d.rs`, `Keymap`, `measurement.rs`, `TagsState`, `App`, `imagery_sources.rs`, `viewport`, `tools_ui.rs`, `DataSet`, `.imagery_area_menu`, `gpx.rs`, `Kind`, `panels.rs`, `paint_text_fit`, `download.rs`, `relations.rs`, `Map2d`, `View`, `Ui`, `Drag`, `plan_volume`, `script.rs`, `Pos2`, `validation.rs`, `Kind`, `draw_target`, `notes.rs`, `main.rs`?**
  _High betweenness centrality (0.212) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _321 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render3d.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.055246913580246915 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `DataSet` to `labels.rs`, `osm/src/lib.rs`, `join_areas.rs`, `api/src/lib.rs`, `validate.rs`, `osm/src/lib.rs`, `Point2`, `panel`, `net.rs`, `.layer`, `render.rs`, `lean.rs`, `filters.rs`, `sync.rs`, `map.rs`, `ops.rs`, `edit3d.rs`, `building3d.rs`, `tools.rs`, `measurement.rs`, `status_and_body`, `tag_checker.rs`, `panels.rs`, `.ui`, `Tags`, `Edit`, `relations.rs`, `Map2d`, `SnapKind`, `search.rs`, `plan_volume`, `review.rs`, `style.rs`, `Pos2`, `Stroke`, `draw_target`, `b3d/src/lib.rs`?**
  _High betweenness centrality (0.172) - this node is a cross-community bridge._
- **Are the 67 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 67 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.020833333333333332 - nodes in this community are weakly interconnected._