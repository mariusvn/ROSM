# Graph Report - rosm  (2026-12-22)

## Corpus Check
- 92 files · ~275,313 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2677 nodes · 6813 edges · 132 communities (106 shown, 26 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 541 edges (avg confidence: 0.68)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3634f23f`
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
- building3d.rs
- net.rs
- tr
- .layer
- render.rs
- view3d.rs
- filters.rs
- splash.rs
- sync.rs
- map.rs
- formats.rs
- lean.rs
- .layer
- edit3d.rs
- b3d/src/lib.rs
- splash_native.rs
- rosm
- import_josm_style.py
- Keymap
- gpx.rs
- measurement.rs
- status_and_body
- Renderer3d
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
- hex_color
- mesher.rs
- .imagery_area_menu
- Roof
- crate osm (modèle, XML, commandes, undo, index spatial)
- dialog.rs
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
- tags_bar
- paint_text_fit
- polygons.rs
- .ui
- download.rs
- attributes
- Tags
- Primitive
- relations.rs
- re
- Point2
- Map2d
- Kind
- Model
- rasterize
- suggestion.yml
- Notes
- screen_rect
- SnapKind
- Contributing to rosm
- icons.rs
- .build
- login
- contact_links
- plan_volume
- review.rs
- MainWindow
- imagery.rs
- style.rs
- upload
- quick.rs
- kv_style
- .fmt
- osm_validate.rs
- Ui
- row
- post_note
- Cibles chiffrées de performance
- Session
- Stroke
- carto_style.rs
- validation.rs
- View3d
- ButtonKind
- Kind
- Face
- CrossingKind
- ShownLayerClick
- notes.rs
- b3d/src/lib.rs
- Severity
- MAP_IN_VIEW3D_PLACE
- main.rs
- preview.rs
- fetch_tile
- TileSlot
- read_osm

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 252 edges
2. `Primitive` - 227 edges
3. `App` - 176 edges
4. `Action` - 119 edges
5. `Point2` - 82 edges
6. `Edit` - 81 edges
7. `viewport()` - 50 edges
8. `EditResult` - 37 edges
9. `Kind` - 35 edges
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
- 3-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/roofs.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/building3d.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 4-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/building3d.rs -> crates/app/src/app.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (132 total, 26 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.17
Nodes (17): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+9 more)

### Community 1 - "render3d.rs"
Cohesion: 0.11
Nodes (24): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, DEPTH_FORMAT, DEPTH_HELPERS_WGSL, inverse_undoes_projection(), invert(), MAIN_WGSL (+16 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (95): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+87 more)

### Community 3 - "osm/src/lib.rs"
Cohesion: 0.10
Nodes (12): PBF_WHOLE_MAX, bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, EditScope, IndexEntry, latlon_to_mercator() (+4 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "join_areas.rs"
Cohesion: 0.11
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.08
Nodes (25): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, Conflict, conflict_and_diff_parsing(), entry(), forget(), history_parsing(), HistoryVersion (+17 more)

### Community 8 - "Imagery"
Cohesion: 0.20
Nodes (3): builtin(), Imagery, Source

### Community 9 - "validate.rs"
Cohesion: 0.10
Nodes (43): DataSet, distance_to_segment(), mercator_scale_factor(), changed_scope(), check_3d_tags(), check_tags(), crossing_kind(), dataset_from_xml() (+35 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.12
Nodes (11): bbox(), distinct_nodes(), edit_scope_rolls_back_changes_outside_it(), Member, merge_drag(), State, Node, Relation (+3 more)

### Community 11 - "UI Theme"
Cohesion: 0.09
Nodes (34): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+26 more)

### Community 12 - "Point2"
Cohesion: 0.11
Nodes (24): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+16 more)

### Community 13 - "building3d.rs"
Cohesion: 0.07
Nodes (55): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+47 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (35): version(), change_counts(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed() (+27 more)

### Community 15 - "tr"
Cohesion: 0.29
Nodes (6): Section, .ALL, Connection, General, Imagery, Map

### Community 16 - ".layer"
Cohesion: 0.14
Nodes (4): App, known_wall_top(), map_input(), App

### Community 17 - "render.rs"
Cohesion: 0.12
Nodes (25): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), filtered_style() (+17 more)

### Community 18 - "view3d.rs"
Cohesion: 0.21
Nodes (15): cross(), dot(), look_at(), normalize(), subtract(), area_to_build(), Camera, FIELD_OF_VIEW (+7 more)

### Community 19 - "filters.rs"
Cohesion: 0.06
Nodes (35): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+27 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.09
Nodes (22): Meta, Relation, Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), merge_keeps_local_edits(), merge_layer_carries_edits_and_renumbers_new_objects() (+14 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (56): attribution(), centroid(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move, None (+48 more)

### Community 23 - "formats.rs"
Cohesion: 0.18
Nodes (14): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+6 more)

### Community 24 - "lean.rs"
Cohesion: 0.15
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - ".layer"
Cohesion: 0.22
Nodes (3): clipboard_tags(), App, Failed

### Community 26 - "edit3d.rs"
Cohesion: 0.07
Nodes (36): area_ways(), building_relations(), CARVE_COLOUR, ceiling_of(), CONTEXT_MARGIN_METRES, coverage_and_hatch(), crossings(), DEFAULT_CEILING (+28 more)

### Community 27 - "b3d/src/lib.rs"
Cohesion: 0.11
Nodes (16): CachedBuilding, every_shape_meshes(), gabled_roof(), GROUND, ground(), ground_square(), house(), is_selected() (+8 more)

### Community 29 - "rosm"
Cohesion: 0.15
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.20
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "gpx.rs"
Cohesion: 0.17
Nodes (9): App, draw(), GpxLayer, MAX_TRACE_PAGES, parse(), Parsed, read(), reads_tracks_routes_and_waypoints() (+1 more)

### Community 33 - "measurement.rs"
Cohesion: 0.05
Nodes (32): draw(), GHOST, height_follows_the_lean_and_refuses_what_goes_across_it(), height_tag(), Lean, MIN_SHIFT_METRES, Picking, PickKind (+24 more)

### Community 34 - "status_and_body"
Cohesion: 0.25
Nodes (14): agent(), download(), download_areas(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), history() (+6 more)

### Community 35 - "Renderer3d"
Cohesion: 0.25
Nodes (5): ground_bind_group(), ground_texture(), Renderer3d, RenderTarget, texture()

### Community 37 - "IssueCode"
Cohesion: 0.09
Nodes (21): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+13 more)

### Community 38 - "TagsState"
Cohesion: 0.15
Nodes (9): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), tag_cell(), tag_row(), TagRow (+1 more)

### Community 39 - "App"
Cohesion: 0.07
Nodes (34): bottom_band(), column(), column_inner(), detached(), DISPLAY_ORDER, Dock, .ALL, Bottom (+26 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.18
Nodes (16): download_text(), index_keeps_tms_and_mercator_wms_covering_the_point(), INDEX_MAX_AGE, INDEX_URL, IndexEntry, load_index(), load_wmts(), mercator_set() (+8 more)

### Community 41 - "viewport"
Cohesion: 0.17
Nodes (21): a_corner_on_a_wall_edge_belongs_to_the_wall(), distance_to_segment(), fit(), floor_at(), height_on_the_vertical(), Hover, hover_at(), Projection (+13 more)

### Community 42 - "Gesture"
Cohesion: 0.10
Nodes (25): apply(), Effects, Gesture, Footprint, FootprintTop, Height, Vertex, Wall (+17 more)

### Community 43 - "rosm"
Cohesion: 0.20
Nodes (10): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Making 3D buildings has never been easier, Third-party content, Translations (+2 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.07
Nodes (21): Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso, Measure (+13 more)

### Community 45 - "rosm"
Cohesion: 0.29
Nodes (6): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "hex_color"
Cohesion: 0.25
Nodes (6): alert(), Cell, hex_color(), segmented_switch(), table(), semibold()

### Community 47 - "mesher.rs"
Cohesion: 0.23
Nodes (16): courtyard_and_heights(), build(), EDGE, EDGE_SELECTED, heights(), hint(), local_for(), mix() (+8 more)

### Community 48 - ".imagery_area_menu"
Cohesion: 0.22
Nodes (6): App, ImageryIndex, Failed, Loaded, Loading, NotLoaded

### Community 49 - "Roof"
Cohesion: 0.12
Nodes (16): SHAPES, Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped (+8 more)

### Community 50 - "crate osm (modèle, XML, commandes, undo, index spatial)"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 51 - "dialog.rs"
Cohesion: 0.19
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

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
Cohesion: 0.13
Nodes (14): answers_over_http(), App, ChangesetTags, parse(), parse_object(), parse_objects(), parses_josm_commands(), parses_objects_and_urls() (+6 more)

### Community 71 - "tags_bar"
Cohesion: 0.40
Nodes (6): apply_changes(), TagChange, Remove, Rename, Set, tags_bar()

### Community 72 - "paint_text_fit"
Cohesion: 0.19
Nodes (22): body_font(), build_tag_vocabulary(), command_stack(), common_tag_value(), completions(), fit_text(), group_path(), imagery_row() (+14 more)

### Community 73 - "polygons.rs"
Cohesion: 0.08
Nodes (39): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+31 more)

### Community 74 - ".ui"
Cohesion: 0.05
Nodes (21): action_icon(), App, CustomSourceForm, file_name(), format_coordinate(), Layer, list_row(), Loaded (+13 more)

### Community 75 - "download.rs"
Cohesion: 0.17
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "Tags"
Cohesion: 0.16
Nodes (6): multipolygon_fill(), tags_style(), way_style(), Strings, Symbol, Tags

### Community 78 - "Primitive"
Cohesion: 0.06
Nodes (117): Edit, Primitive, Node, Relation, Way, Way, add_closed_way(), add_open_way() (+109 more)

### Community 79 - "relations.rs"
Cohesion: 0.12
Nodes (18): describe(), button_bar(), current_preset(), kind_count_label(), kind_with_id_label(), message(), prim_icon(), prim_row_label() (+10 more)

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "Point2"
Cohesion: 0.14
Nodes (24): bounds_2d(), coverage(), crosses_itself(), drawn_ring_refusal(), exit_issues(), frame_box(), in_footprints(), in_or_on_footprints() (+16 more)

### Community 82 - "Map2d"
Cohesion: 0.13
Nodes (5): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileDraw

### Community 83 - "Kind"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "Model"
Cohesion: 0.14
Nodes (18): building_axis(), corners_of_the_outline(), Model, model(), model_left_half(), model_left_half_and_separate_right(), moves_that_cross_or_overlap_are_refused(), NodeBank (+10 more)

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "Notes"
Cohesion: 0.26
Nodes (5): Note, a_note_read_again_replaces_the_one_held(), App, Notes, position()

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "SnapKind"
Cohesion: 0.18
Nodes (11): corner_deletion_refusal(), deleting_corners_keeps_three(), draw_snap(), SnapKind, Crossing, Direction, Edge, FirstCorner (+3 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "icons.rs"
Cohesion: 0.33
Nodes (4): button(), button_at(), paint(), paint_with()

### Community 92 - ".build"
Cohesion: 0.28
Nodes (15): data_signature(), areas_in(), building_relations(), centre(), contains(), footprints(), hidden(), inner() (+7 more)

### Community 93 - "login"
Cohesion: 0.25
Nodes (6): login(), login_rejects_a_wrong_state(), pkce_challenge(), pkce_rfc7636_vector(), query_param(), random_base64()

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

### Community 101 - "imagery.rs"
Cohesion: 0.16
Nodes (11): CACHE_MAX_AGE, Job, MAX_LOADED_TILES, quadkey(), RETRY_DELAY, Shared, tile_box(), tile_url() (+3 more)

### Community 102 - "style.rs"
Cohesion: 0.14
Nodes (19): ACTIVE_THEME, background(), CASING, chosen_theme(), HOVER, node_style(), NodeStyle, rgba_color() (+11 more)

### Community 103 - "upload"
Cohesion: 0.43
Nodes (5): mock_server(), Prepared, prepared_sets_changeset(), upload(), upload_errors_are_sorted()

### Community 105 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 106 - "kv_style"
Cohesion: 0.40
Nodes (9): carto_way_style(), Cascade, cascade(), josm_way_style(), kv_style(), rgba(), solid_line(), WayStyle (+1 more)

### Community 109 - "Ui"
Cohesion: 0.22
Nodes (13): body(), DialogHeader, error_line(), footer(), frame(), header(), inside(), label() (+5 more)

### Community 111 - "post_note"
Cohesion: 0.21
Nodes (12): change_note(), create_note(), Note, NoteAction, Close, Comment, Reopen, NoteComment (+4 more)

### Community 112 - "Cibles chiffrées de performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 113 - "Session"
Cohesion: 0.17
Nodes (8): GroundPending, SceneKey, Session, Tool, Polygon, Push, Rectangle, GpuMesh

### Community 114 - "Stroke"
Cohesion: 0.43
Nodes (4): draw_box(), draw_neighbours(), draw_plan(), map_neighbours()

### Community 115 - "carto_style.rs"
Cohesion: 0.23
Nodes (10): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, condition_holds() (+2 more)

### Community 116 - "validation.rs"
Cohesion: 0.24
Nodes (5): App, count(), detail(), panel(), Results

### Community 118 - "ButtonKind"
Cohesion: 0.28
Nodes (8): button(), button_key(), ButtonKind, Danger, Plain, Primary, hint(), mark_invalid()

### Community 119 - "Kind"
Cohesion: 0.18
Nodes (10): Clip, Command, Area, Imagery, Import, LoadObjects, Kind, Node (+2 more)

### Community 120 - "Face"
Cohesion: 0.40
Nodes (5): Face, Bottom, Top, Vertex, Wall

### Community 121 - "CrossingKind"
Cohesion: 0.40
Nodes (5): CrossingKind, Building, Railway, Road, Waterway

### Community 122 - "ShownLayerClick"
Cohesion: 0.50
Nodes (4): ShownLayerClick, Name, Remove, Visibility

### Community 123 - "notes.rs"
Cohesion: 0.15
Nodes (10): action_label(), CLOSED_COLOUR, draw(), hover_text(), map_input(), MARKER_RADIUS, NewNote, Placing (+2 more)

### Community 124 - "b3d/src/lib.rs"
Cohesion: 0.10
Nodes (28): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+20 more)

### Community 125 - "Severity"
Cohesion: 0.50
Nodes (3): Severity, Error, Warning

### Community 128 - "main.rs"
Cohesion: 0.24
Nodes (7): Args, bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED

### Community 132 - "fetch_tile"
Cohesion: 0.29
Nodes (8): decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image, None, only_images_are_cached()

### Community 136 - "TileSlot"
Cohesion: 0.50
Nodes (3): TileSlot, Missing, Ready

### Community 137 - "read_osm"
Cohesion: 0.15
Nodes (21): mercator_to_latlon(), Node, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), OpenPrimitive, Node (+13 more)

## Knowledge Gaps
- **322 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+317 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 775 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **26 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `.ui` to `labels.rs`, `Action Enum`, `Imagery`, `building3d.rs`, `net.rs`, `tr`, `.layer`, `view3d.rs`, `filters.rs`, `splash.rs`, `map.rs`, `.layer`, `edit3d.rs`, `Keymap`, `gpx.rs`, `measurement.rs`, `TagsState`, `App`, `imagery_sources.rs`, `viewport`, `Gesture`, `tools_ui.rs`, `.imagery_area_menu`, `Kind`, `tags_bar`, `paint_text_fit`, `download.rs`, `Primitive`, `relations.rs`, `Map2d`, `Notes`, `Session`, `validation.rs`, `View3d`, `Kind`, `notes.rs`, `main.rs`?**
  _High betweenness centrality (0.183) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _322 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render3d.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10804597701149425 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `validate.rs` to `labels.rs`, `osm/src/lib.rs`, `join_areas.rs`, `api/src/lib.rs`, `osm/src/lib.rs`, `building3d.rs`, `net.rs`, `.layer`, `render.rs`, `filters.rs`, `sync.rs`, `map.rs`, `formats.rs`, `edit3d.rs`, `b3d/src/lib.rs`, `measurement.rs`, `status_and_body`, `App`, `Gesture`, `mesher.rs`, `paint_text_fit`, `.ui`, `Tags`, `Primitive`, `relations.rs`, `Point2`, `SnapKind`, `.build`, `plan_volume`, `review.rs`, `style.rs`, `upload`, `Stroke`, `b3d/src/lib.rs`, `read_osm`?**
  _High betweenness centrality (0.172) - this node is a cross-community bridge._
- **Are the 68 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 68 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.020618556701030927 - nodes in this community are weakly interconnected._