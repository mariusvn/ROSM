# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 89 files · ~263,003 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2515 nodes · 6394 edges · 125 communities (97 shown, 28 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 506 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3c98558c`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- labels.rs
- 3D GPU Renderer
- Action Enum
- formats.rs
- presets/src/lib.rs
- compare_osm.py
- panel
- api/src/lib.rs
- Imagery
- validate.rs
- osm/src/lib.rs
- UI Theme
- Point2
- join_areas.rs
- net.rs
- .layer
- render.rs
- 3D Scene Builder
- filters.rs
- splash.rs
- sync.rs
- map.rs
- read_osm
- .layer
- mesher.rs
- edit3d.rs
- building3d.rs
- splash_native.rs
- rosm
- import_josm_style.py
- Keymap
- .run
- measurement.rs
- Ui
- parts.rs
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
- tag_cell
- panels.rs
- polygons.rs
- Ui
- download.rs
- attributes
- osm/src/lib.rs
- Primitive
- icons.rs
- re
- Test
- Map2d
- Language
- Issue
- rasterize
- suggestion.yml
- Kind
- screen_rect
- panels.rs
- Contributing to rosm
- quick.rs
- fetch
- .wmts_dialog
- contact_links
- plan_volume
- review.rs
- MainWindow
- dataset_from_xml
- kv_style
- imagery.rs
- tessellate
- DialogHeader
- relations.rs
- Mode
- osm_validate.rs
- Cell
- main.rs
- mock_server
- fetch_tile
- row
- MapCallback
- CrossingKind
- TagsState
- .validate_layer
- EditScope
- text_field
- Face
- TileSlot
- OpenPrimitive
- StructureTool
- Visibility

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 251 edges
2. `Primitive` - 223 edges
3. `App` - 158 edges
4. `Action` - 109 edges
5. `Edit` - 80 edges
6. `Point2` - 78 edges
7. `viewport()` - 47 edges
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

## Communities (125 total, 28 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.17
Nodes (16): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+8 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (44): fit(), AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot() (+36 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (88): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+80 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (15): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+7 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "panel"
Cohesion: 0.19
Nodes (27): angle_difference(), appearance_row(), direction_compass(), direction_tag_value(), Editor, guessed_slope(), height_gauge(), level_change() (+19 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.09
Nodes (22): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, conflict_and_diff_parsing(), history_parsing(), HistoryVersion, login(), MAX_AREA, OSM_CLIENT_ID (+14 more)

### Community 8 - "Imagery"
Cohesion: 0.17
Nodes (5): builtin(), Imagery, Job, Source, TileKey

### Community 9 - "validate.rs"
Cohesion: 0.12
Nodes (32): mercator_scale_factor(), check_3d_tags(), check_tags(), crossing_kind(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes() (+24 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.11
Nodes (12): bbox(), distinct_nodes(), edit_scope_rolls_back_changes_outside_it(), Member, merge_drag(), State, Node, Relation (+4 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.09
Nodes (38): corner_deletion_refusal(), crosses_itself(), deleting_corners_keeps_three(), drawn_ring_refusal(), segments_cross(), Mesh, corner(), emit() (+30 more)

### Community 13 - "join_areas.rs"
Cohesion: 0.11
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (32): change_counts(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed(), HistoryWindow (+24 more)

### Community 17 - "render.rs"
Cohesion: 0.16
Nodes (13): area_geometry(), AreaVertex, carto_depth(), DEPTH_ID_STEP, depth_of(), LineInstance, MarkerInstance, PARTIAL_FILL_BAND_POINTS (+5 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.07
Nodes (30): CachedBuilding, courtyard_and_heights(), every_shape_meshes(), gabled_roof(), GROUND, ground(), ground_square(), house() (+22 more)

### Community 19 - "filters.rs"
Cohesion: 0.11
Nodes (14): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+6 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.10
Nodes (22): Meta, Relation, Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), merge_keeps_local_edits(), merge_layer_carries_edits_and_renumbers_new_objects() (+14 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (57): attribution(), centroid(), describe(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move (+49 more)

### Community 23 - "read_osm"
Cohesion: 0.25
Nodes (16): mercator_to_latlon(), Node, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), pending_changeset_survives_a_save(), read_osm() (+8 more)

### Community 24 - ".layer"
Cohesion: 0.17
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "mesher.rs"
Cohesion: 0.17
Nodes (31): areas_in(), build(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+23 more)

### Community 26 - "edit3d.rs"
Cohesion: 0.05
Nodes (49): area_ways(), building_relations(), CARVE_COLOUR, ceiling_of(), CONTEXT_MARGIN_METRES, coverage_and_hatch(), crossings(), DEFAULT_CEILING (+41 more)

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

### Community 33 - "measurement.rs"
Cohesion: 0.08
Nodes (22): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+14 more)

### Community 34 - "Ui"
Cohesion: 0.19
Nodes (13): alert(), button(), button_key(), ButtonKind, Danger, Plain, Primary, hex_color() (+5 more)

### Community 35 - "parts.rs"
Cohesion: 0.26
Nodes (15): distance_m(), inset_ring(), is_volume_key(), LEVEL_HEIGHT, outline_to_part(), outline_to_part_moves_the_roof(), part_tags(), selected_volume() (+7 more)

### Community 37 - "IssueCode"
Cohesion: 0.08
Nodes (24): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+16 more)

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (20): runs-on, steps, strategy, jobs, build, os, name, on (+12 more)

### Community 39 - "PanelId"
Cohesion: 0.07
Nodes (25): detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left, Right (+17 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.15
Nodes (21): download_text(), ImageryIndex, Failed, Loaded, Loading, NotLoaded, index_keeps_tms_and_mercator_wms_covering_the_point(), INDEX_MAX_AGE (+13 more)

### Community 41 - "hover_at"
Cohesion: 0.17
Nodes (18): draw_box(), draw_neighbours(), draw_plan(), floor_at(), height_on_the_vertical(), Hover, hover_at(), map_neighbours() (+10 more)

### Community 42 - "Gesture"
Cohesion: 0.09
Nodes (25): apply(), Effects, Gesture, Footprint, FootprintTop, Height, Vertex, Wall (+17 more)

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
Cohesion: 0.19
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 47 - ".ui"
Cohesion: 0.12
Nodes (6): clipboard_tags(), file_name(), Layer, time_ago(), write_atomic(), App

### Community 48 - "tag_checker.rs"
Cohesion: 0.15
Nodes (17): Cond, EQ, failed_checks(), FALSE, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), HAS (+9 more)

### Community 49 - "Roof"
Cohesion: 0.12
Nodes (16): SHAPES, Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped (+8 more)

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "Point2"
Cohesion: 0.19
Nodes (22): bounds_2d(), corners_of_the_outline(), coverage(), distance_to_segment(), exit_issues(), frame_box(), in_footprints(), in_or_on_footprints() (+14 more)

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

### Community 71 - "tag_cell"
Cohesion: 0.29
Nodes (6): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), tag_cell(), tag_row()

### Community 72 - "panels.rs"
Cohesion: 0.23
Nodes (20): body_font(), bottom_band(), button_bar(), column(), column_inner(), command_stack(), fit_text(), imagery_row() (+12 more)

### Community 73 - "polygons.rs"
Cohesion: 0.22
Nodes (16): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+8 more)

### Community 74 - "Ui"
Cohesion: 0.08
Nodes (13): action_icon(), App, CustomSourceForm, format_coordinate(), list_row(), LoadedFile, PaletteState, Row (+5 more)

### Community 75 - "download.rs"
Cohesion: 0.17
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "osm/src/lib.rs"
Cohesion: 0.13
Nodes (11): bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, latlon_to_mercator(), MAX_MERCATOR_LATITUDE, merc_roundtrip() (+3 more)

### Community 78 - "Primitive"
Cohesion: 0.07
Nodes (97): new_member(), distance_to_segment(), Edit, Primitive, Node, Relation, Way, Way (+89 more)

### Community 79 - "icons.rs"
Cohesion: 0.30
Nodes (5): error_line(), button(), button_at(), paint(), paint_with()

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "Test"
Cohesion: 0.17
Nodes (16): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+8 more)

### Community 82 - "Map2d"
Cohesion: 0.19
Nodes (4): DEPTH_FORMAT, Map2d, Pipelines, tile_origin()

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "Issue"
Cohesion: 0.22
Nodes (3): count(), detail(), Results

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "Kind"
Cohesion: 0.18
Nodes (7): Conflict, Unknown, Clip, Kind, Node, Relation, Way

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "panels.rs"
Cohesion: 0.12
Nodes (24): apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), group_path(), kind_count_label() (+16 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 92 - "fetch"
Cohesion: 0.20
Nodes (17): agent(), download(), download_areas(), entry(), fetch(), fetch_for_review(), fetch_objects(), fetch_url() (+9 more)

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "plan_volume"
Cohesion: 0.14
Nodes (20): adding_keeps_the_empty_space_inside_the_footprint(), build_model(), building(), building_axis(), carving_an_arcade(), carving_under_a_pitched_roof_splits_the_roof_off(), editable_parts(), fill_and_merge() (+12 more)

### Community 97 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 101 - "dataset_from_xml"
Cohesion: 0.36
Nodes (9): changed_scope(), dataset_from_xml(), finds_crossings_tags_and_3d_problems(), finds_each_problem(), found_codes(), nd(), road_end_near_road(), scope_limits_to_changes() (+1 more)

### Community 102 - "kv_style"
Cohesion: 0.07
Nodes (43): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, paint(), ACTIVE_THEME (+35 more)

### Community 103 - "imagery.rs"
Cohesion: 0.16
Nodes (9): CACHE_MAX_AGE, MAX_LOADED_TILES, quadkey(), RETRY_DELAY, Shared, tile_box(), tile_url(), urls_and_boxes() (+1 more)

### Community 104 - "tessellate"
Cohesion: 0.20
Nodes (12): greyed(), version(), visibility(), bench_tessellate(), extend_bbox(), filtered_style(), is_filled_multipolygon(), LayerGpu (+4 more)

### Community 105 - "DialogHeader"
Cohesion: 0.29
Nodes (10): body(), DialogHeader, footer(), frame(), header(), inside(), list_box(), modal() (+2 more)

### Community 106 - "relations.rs"
Cohesion: 0.22
Nodes (8): message(), prim_icon(), App, bar(), live_members(), panel(), RelationEditor, selected_relation()

### Community 107 - "Mode"
Cohesion: 0.17
Nodes (10): Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso, Measure (+2 more)

### Community 110 - "main.rs"
Cohesion: 0.25
Nodes (6): bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED

### Community 111 - "mock_server"
Cohesion: 0.29
Nodes (5): login_rejects_a_wrong_state(), mock_server(), Prepared, prepared_sets_changeset(), upload_errors_are_sorted()

### Community 112 - "fetch_tile"
Cohesion: 0.29
Nodes (8): decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image, None, only_images_are_cached()

### Community 114 - "MapCallback"
Cohesion: 0.22
Nodes (4): MapCallback, Tile, TileBuffers, TileDraw

### Community 115 - "CrossingKind"
Cohesion: 0.40
Nodes (5): CrossingKind, Building, Railway, Road, Waterway

### Community 116 - "TagsState"
Cohesion: 0.25
Nodes (3): row_clicks_select_like_a_list(), TagRow, TagsState

### Community 119 - "text_field"
Cohesion: 0.60
Nodes (5): FieldInput, Commit, None, Preview, text_field()

### Community 120 - "Face"
Cohesion: 0.40
Nodes (5): Face, Bottom, Top, Vertex, Wall

### Community 121 - "TileSlot"
Cohesion: 0.50
Nodes (3): TileSlot, Missing, Ready

### Community 122 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 123 - "StructureTool"
Cohesion: 0.50
Nodes (4): StructureTool, SetbackStorey, SplitIntoParts, ToPart

### Community 124 - "Visibility"
Cohesion: 0.50
Nodes (4): Visibility, Greyed, Hidden, Shown

## Knowledge Gaps
- **292 isolated node(s):** `Push`, `Rectangle`, `Polygon`, `Top`, `Bottom` (+287 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 728 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **28 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `Ui` to `3D GPU Renderer`, `Action Enum`, `panel`, `Imagery`, `net.rs`, `.add_layer`, `.layer`, `filters.rs`, `splash.rs`, `map.rs`, `edit3d.rs`, `building3d.rs`, `Keymap`, `measurement.rs`, `PanelId`, `imagery_sources.rs`, `hover_at`, `Gesture`, `tools_ui.rs`, `.ui`, `Kind`, `panels.rs`, `download.rs`, `Primitive`, `Map2d`, `Issue`, `Kind`, `panels.rs`, `relations.rs`, `Mode`, `TagsState`?**
  _High betweenness centrality (0.209) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Push`, `Rectangle`, `Polygon` to the rest of the system?**
  _292 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.05709876543209876 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `mesher.rs` to `labels.rs`, `formats.rs`, `panel`, `api/src/lib.rs`, `validate.rs`, `osm/src/lib.rs`, `Point2`, `join_areas.rs`, `net.rs`, `.add_layer`, `render.rs`, `3D Scene Builder`, `filters.rs`, `sync.rs`, `map.rs`, `read_osm`, `edit3d.rs`, `building3d.rs`, `measurement.rs`, `parts.rs`, `hover_at`, `Gesture`, `.ui`, `tag_checker.rs`, `Point2`, `Ui`, `osm/src/lib.rs`, `Primitive`, `Test`, `panels.rs`, `fetch`, `plan_volume`, `review.rs`, `dataset_from_xml`, `kv_style`, `tessellate`, `relations.rs`, `mock_server`, `EditScope`?**
  _High betweenness centrality (0.181) - this node is a cross-community bridge._
- **Are the 67 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 67 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.022222222222222223 - nodes in this community are weakly interconnected._