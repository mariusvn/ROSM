# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 89 files · ~264,817 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2536 nodes · 6437 edges · 129 communities (103 shown, 26 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 510 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5e76bd3b`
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
- b3d/src/lib.rs
- .layer
- render.rs
- PanelId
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
- script.rs
- Map2d
- Language
- .validate_layer
- rasterize
- suggestion.yml
- Mesh
- screen_rect
- SnapKind
- Contributing to rosm
- parts.rs
- relations.rs
- Target
- contact_links
- plan_volume
- review.rs
- MainWindow
- Kind
- style.rs
- Item
- Ui
- kv_style
- Mode
- osm_validate.rs
- DataSet
- upload
- .merge
- dataset_from_xml
- row
- carto_style.rs
- Field
- Stroke
- DataSet
- Server
- DialogHeader
- tr
- CrossingKind
- Severity
- Match
- Conflict
- OpenPrimitive
- .ui
- Resolve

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
- 2-file cycle: `crates/osm/src/tag_checker.rs -> crates/osm/src/tag_checks.rs -> crates/osm/src/tag_checker.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (129 total, 26 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.17
Nodes (16): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+8 more)

### Community 1 - "render3d.rs"
Cohesion: 0.06
Nodes (44): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+36 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (88): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+80 more)

### Community 3 - "formats.rs"
Cohesion: 0.14
Nodes (15): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+7 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.24
Nodes (11): Choice, collect_chunks(), Menu, Group, Item, Separator, parse_dom(), ParseContext (+3 more)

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
Cohesion: 0.13
Nodes (30): mercator_scale_factor(), check_3d_tags(), check_tags(), crossing_kind(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes() (+22 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.14
Nodes (10): distinct_nodes(), edit_scope_rolls_back_changes_outside_it(), Member, merge_drag(), State, Node, Relation, Way (+2 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.13
Nodes (23): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+15 more)

### Community 13 - "s3db.rs"
Cohesion: 0.17
Nodes (13): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+5 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (29): version(), change_counts(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), history_changes(), history_lists_what_changed() (+21 more)

### Community 15 - "b3d/src/lib.rs"
Cohesion: 0.12
Nodes (17): CachedBuilding, courtyard_and_heights(), every_shape_meshes(), gabled_roof(), GROUND, ground(), ground_square(), house() (+9 more)

### Community 17 - "render.rs"
Cohesion: 0.12
Nodes (23): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+15 more)

### Community 18 - "PanelId"
Cohesion: 0.10
Nodes (15): DISPLAY_ORDER, footer_height(), PanelId, Building3d, CommandStack, Filters, Layers, Measurement (+7 more)

### Community 19 - "filters.rs"
Cohesion: 0.06
Nodes (34): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+26 more)

### Community 20 - "splash.rs"
Cohesion: 0.05
Nodes (48): bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED, age_label(), backdrop() (+40 more)

### Community 21 - "sync.rs"
Cohesion: 0.14
Nodes (15): Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), node_coordinates(), osc_and_diff_roundtrip(), sample(), upload_action() (+7 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (56): pushed(), attribution(), centroid(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move (+48 more)

### Community 23 - "read_osm"
Cohesion: 0.27
Nodes (16): mercator_to_latlon(), Node, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), pending_changeset_survives_a_save(), read_osm() (+8 more)

### Community 24 - ".layer"
Cohesion: 0.16
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 26 - "edit3d.rs"
Cohesion: 0.06
Nodes (45): area_ways(), building_relations(), CARVE_COLOUR, ceiling_of(), CONTEXT_MARGIN_METRES, DEFAULT_CEILING, done_button(), editable_set() (+37 more)

### Community 27 - "building3d.rs"
Cohesion: 0.08
Nodes (53): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+45 more)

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
Cohesion: 0.16
Nodes (15): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+7 more)

### Community 34 - "status_and_body"
Cohesion: 0.25
Nodes (12): agent(), download(), download_areas(), fetch_for_review(), fetch_url(), history(), history_parsing(), HistoryVersion (+4 more)

### Community 35 - "tag_checker.rs"
Cohesion: 0.15
Nodes (17): Cond, EQ, failed_checks(), FALSE, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), HAS (+9 more)

### Community 37 - "IssueCode"
Cohesion: 0.07
Nodes (24): count(), detail(), Results, IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway (+16 more)

### Community 38 - "TagsState"
Cohesion: 0.14
Nodes (9): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), tag_cell(), tag_row(), TagRow (+1 more)

### Community 39 - "App"
Cohesion: 0.14
Nodes (18): App, bottom_band(), column(), column_inner(), detached(), Dock, .ALL, Bottom (+10 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.18
Nodes (16): download_text(), index_keeps_tms_and_mercator_wms_covering_the_point(), INDEX_MAX_AGE, INDEX_URL, IndexEntry, load_index(), load_wmts(), mercator_set() (+8 more)

### Community 41 - "hover_at"
Cohesion: 0.20
Nodes (16): fit(), floor_at(), height_on_the_vertical(), hover_at(), line_crosses_segment(), Projection, snap_on_wall(), snap_value() (+8 more)

### Community 42 - "Gesture"
Cohesion: 0.10
Nodes (23): apply(), Effects, Gesture, Footprint, FootprintTop, Height, Vertex, Wall (+15 more)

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
Cohesion: 0.21
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 47 - "DataSet"
Cohesion: 0.15
Nodes (31): areas_in(), build(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+23 more)

### Community 48 - ".imagery_area_menu"
Cohesion: 0.21
Nodes (6): App, ImageryIndex, Failed, Loaded, Loading, NotLoaded

### Community 49 - "Roof"
Cohesion: 0.12
Nodes (16): SHAPES, Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped (+8 more)

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "Point2"
Cohesion: 0.12
Nodes (35): bounds_2d(), building_axis(), corners_of_the_outline(), coverage(), coverage_and_hatch(), crosses_itself(), crossings(), distance_to_segment() (+27 more)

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
Cohesion: 0.13
Nodes (22): apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), kind_count_label(), kind_with_id_label() (+14 more)

### Community 72 - "Ui"
Cohesion: 0.23
Nodes (16): map_slot(), describe(), body_font(), command_stack(), fit_text(), imagery_row(), layers(), list_row() (+8 more)

### Community 73 - "polygons.rs"
Cohesion: 0.08
Nodes (39): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+31 more)

### Community 74 - "Ui"
Cohesion: 0.09
Nodes (12): action_icon(), CustomSourceForm, list_row(), LoadedFile, PaletteState, Row, Action, Preset (+4 more)

### Community 75 - "download.rs"
Cohesion: 0.31
Nodes (4): App, area_square_degrees(), map(), mercator_to_wgs84()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "Tags"
Cohesion: 0.27
Nodes (3): Strings, Symbol, Tags

### Community 78 - "Primitive"
Cohesion: 0.07
Nodes (96): distance_to_segment(), Edit, Primitive, Node, Relation, Way, Way, add_closed_way() (+88 more)

### Community 79 - "relations.rs"
Cohesion: 0.13
Nodes (7): DownloadDialog, DownloadObjectDialog, wgs84_to_mercator(), button(), button_at(), paint(), paint_with()

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "script.rs"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 82 - "Map2d"
Cohesion: 0.16
Nodes (6): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileBuffers, TileDraw

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "Mesh"
Cohesion: 0.22
Nodes (7): Mesh, emit(), emit_for_test(), normalize(), onion(), wall(), Plan

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "SnapKind"
Cohesion: 0.11
Nodes (18): corner_deletion_refusal(), deleting_corners_keeps_three(), draw_snap(), Face, Bottom, Top, Vertex, Wall (+10 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "parts.rs"
Cohesion: 0.26
Nodes (15): distance_m(), inset_ring(), is_volume_key(), LEVEL_HEIGHT, outline_to_part(), outline_to_part_moves_the_roof(), part_tags(), selected_volume() (+7 more)

### Community 92 - "relations.rs"
Cohesion: 0.20
Nodes (10): icon!, button_bar(), prim_icon(), App, bar(), live_members(), new_member(), panel() (+2 more)

### Community 93 - "Target"
Cohesion: 0.20
Nodes (10): josm(), matches_tags(), parses_josm_defaults(), Presets, Target, ClosedWay, Multipolygon, Node (+2 more)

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
Cohesion: 0.14
Nodes (19): ACTIVE_THEME, background(), CASING, chosen_theme(), HOVER, node_style(), NodeStyle, rgba_color() (+11 more)

### Community 103 - "Item"
Cohesion: 0.18
Nodes (8): paint(), Item, Type, ClosedWay, Multipolygon, Node, Relation, Way

### Community 105 - "Ui"
Cohesion: 0.16
Nodes (16): alert(), body(), button(), button_key(), Cell, error_line(), footer(), hex_color() (+8 more)

### Community 106 - "kv_style"
Cohesion: 0.27
Nodes (13): filtered_style(), carto_way_style(), Cascade, cascade(), josm_way_style(), kv_style(), multipolygon_fill(), rgba() (+5 more)

### Community 107 - "Mode"
Cohesion: 0.14
Nodes (11): format_coordinate(), Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso (+3 more)

### Community 109 - "DataSet"
Cohesion: 0.21
Nodes (5): is_way_member(), DataSet, EditScope, is_area(), short_label()

### Community 110 - "upload"
Cohesion: 0.27
Nodes (9): conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Prepared, prepared_sets_changeset(), upload(), upload_errors_are_sorted(), Uploaded (+1 more)

### Community 111 - ".merge"
Cohesion: 0.21
Nodes (7): Meta, Relation, merge_keeps_local_edits(), merge_layer_carries_edits_and_renumbers_new_objects(), MergeReport, merging_a_cut_way_blocks_the_upload(), small_merge_updates_the_index()

### Community 112 - "dataset_from_xml"
Cohesion: 0.36
Nodes (9): changed_scope(), dataset_from_xml(), finds_crossings_tags_and_3d_problems(), finds_each_problem(), found_codes(), nd(), road_end_near_road(), scope_limits_to_changes() (+1 more)

### Community 115 - "carto_style.rs"
Cohesion: 0.23
Nodes (10): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, condition_holds() (+2 more)

### Community 116 - "Field"
Cohesion: 0.21
Nodes (11): Field, Check, Combo, Key, Label, Link, Multi, Optional (+3 more)

### Community 117 - "Stroke"
Cohesion: 0.36
Nodes (5): draw_box(), draw_neighbours(), draw_plan(), map_neighbours(), party_walls()

### Community 118 - "DataSet"
Cohesion: 0.11
Nodes (11): bbox(), bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, latlon_to_mercator(), MAX_MERCATOR_LATITUDE (+3 more)

### Community 119 - "Server"
Cohesion: 0.25
Nodes (7): entry(), forget(), load(), login_rejects_a_wrong_state(), mock_server(), save(), Server

### Community 120 - "DialogHeader"
Cohesion: 0.52
Nodes (6): DialogHeader, frame(), header(), inside(), modal(), window()

### Community 121 - "tr"
Cohesion: 0.33
Nodes (4): ButtonKind, Danger, Plain, Primary

### Community 122 - "CrossingKind"
Cohesion: 0.40
Nodes (5): CrossingKind, Building, Railway, Road, Waterway

### Community 123 - "Severity"
Cohesion: 0.50
Nodes (3): Severity, Error, Warning

### Community 124 - "Match"
Cohesion: 0.29
Nodes (7): Match, Key, KeyRequired, KeyValue, KeyValueRequired, None, parse_match()

### Community 126 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 127 - ".ui"
Cohesion: 0.10
Nodes (4): file_name(), Layer, write_atomic(), App

### Community 128 - "Resolve"
Cohesion: 0.50
Nodes (4): Resolve, Chosen, Later, Theirs

## Knowledge Gaps
- **298 isolated node(s):** `Push`, `Rectangle`, `Polygon`, `Top`, `Bottom` (+293 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 736 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **26 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `render3d.rs`, `Action Enum`, `imagery.rs`, `net.rs`, `.layer`, `PanelId`, `filters.rs`, `splash.rs`, `map.rs`, `edit3d.rs`, `building3d.rs`, `Keymap`, `.run`, `measurement.rs`, `IssueCode`, `TagsState`, `imagery_sources.rs`, `hover_at`, `Gesture`, `tools_ui.rs`, `.imagery_area_menu`, `Kind`, `panels.rs`, `Ui`, `Ui`, `Primitive`, `relations.rs`, `script.rs`, `Map2d`, `relations.rs`, `Kind`, `Mode`, `Stroke`, `tr`, `.ui`?**
  _High betweenness centrality (0.218) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Push`, `Rectangle`, `Polygon` to the rest of the system?**
  _298 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render3d.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.058747160012982795 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `DataSet` to `labels.rs`, `formats.rs`, `join_areas.rs`, `api/src/lib.rs`, `validate.rs`, `osm/src/lib.rs`, `net.rs`, `b3d/src/lib.rs`, `.layer`, `render.rs`, `filters.rs`, `sync.rs`, `map.rs`, `read_osm`, `edit3d.rs`, `building3d.rs`, `measurement.rs`, `status_and_body`, `tag_checker.rs`, `Gesture`, `DataSet`, `Point2`, `panels.rs`, `Ui`, `Ui`, `Tags`, `Primitive`, `SnapKind`, `parts.rs`, `relations.rs`, `plan_volume`, `review.rs`, `Kind`, `style.rs`, `kv_style`, `upload`, `.merge`, `dataset_from_xml`, `Stroke`, `DataSet`, `.ui`?**
  _High betweenness centrality (0.213) - this node is a cross-community bridge._
- **Are the 67 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 67 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.022222222222222223 - nodes in this community are weakly interconnected._