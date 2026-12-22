# Graph Report - rosm  (2026-12-22)

## Corpus Check
- 92 files · ~276,690 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2691 nodes · 6868 edges · 126 communities (100 shown, 26 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 544 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `66a49397`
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
- lean.rs
- validate.rs
- osm/src/lib.rs
- UI Theme
- Point2
- building3d.rs
- net.rs
- tools.rs
- .layer
- render.rs
- Ui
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
- Ui
- .build
- Primitive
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
- paint_text_fit
- Local
- polygons.rs
- .ui
- download.rs
- attributes
- .intern
- ops.rs
- relations.rs
- re
- script.rs
- Map2d
- Kind
- viewport
- rasterize
- suggestion.yml
- Mode
- screen_rect
- SnapKind
- Contributing to rosm
- ButtonKind
- s3db.rs
- Server
- contact_links
- plan_volume
- Notes
- MainWindow
- imagery.rs
- style.rs
- Prepared
- quick.rs
- App
- .fmt
- osm_validate.rs
- validation.rs
- hex_color
- post_note
- Cibles chiffrées de performance
- mesher.rs
- Section
- carto_style.rs
- validation.rs
- panels.rs
- row
- Severity
- Shape
- CrossingKind
- notes.rs
- Command
- preview.rs
- read_osm

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 252 edges
2. `Primitive` - 227 edges
3. `App` - 176 edges
4. `Action` - 119 edges
5. `Point2` - 82 edges
6. `Edit` - 81 edges
7. `viewport()` - 49 edges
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
- `NetMessage` --references--> `GpxLayer`  [INFERRED]
  crates/app/src/net.rs → crates/app/src/gpx.rs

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

## Communities (126 total, 26 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.17
Nodes (17): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+9 more)

### Community 1 - "render3d.rs"
Cohesion: 0.06
Nodes (46): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+38 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (95): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+87 more)

### Community 3 - "osm/src/lib.rs"
Cohesion: 0.10
Nodes (13): bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, EditScope, IndexEntry, latlon_to_mercator(), MAX_MERCATOR_LATITUDE (+5 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "join_areas.rs"
Cohesion: 0.11
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.08
Nodes (23): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, history_parsing(), HistoryVersion, login(), MAX_AREA, NOTES_CLOSED_DAYS, NOTES_LIMIT (+15 more)

### Community 8 - "lean.rs"
Cohesion: 0.12
Nodes (11): draw(), GHOST, height_follows_the_lean_and_refuses_what_goes_across_it(), height_tag(), Lean, map_input(), MIN_SHIFT_METRES, Picking (+3 more)

### Community 9 - "validate.rs"
Cohesion: 0.10
Nodes (42): DataSet, mercator_scale_factor(), changed_scope(), check_3d_tags(), check_tags(), crossing_kind(), dataset_from_xml(), distance_metres() (+34 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.12
Nodes (10): distinct_nodes(), edit_scope_rolls_back_changes_outside_it(), merge_drag(), State, Node, Relation, Way, two_node_way() (+2 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.12
Nodes (23): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+15 more)

### Community 13 - "building3d.rs"
Cohesion: 0.08
Nodes (54): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+46 more)

### Community 14 - "net.rs"
Cohesion: 0.05
Nodes (38): version(), change_counts(), changeset_hashtags(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), hashtags_come_from_the_field_and_the_comment() (+30 more)

### Community 15 - "tools.rs"
Cohesion: 0.14
Nodes (47): distance_to_segment(), EditResult, selected_nodes(), add_intersections(), align_way_nodes(), align_way_nodes_between_two_selected_or_around_one(), building_corners(), chain_rings() (+39 more)

### Community 16 - ".layer"
Cohesion: 0.13
Nodes (4): App, known_wall_top(), App, parse_coords()

### Community 17 - "render.rs"
Cohesion: 0.10
Nodes (24): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), filtered_style() (+16 more)

### Community 18 - "Ui"
Cohesion: 0.21
Nodes (13): body(), DialogHeader, footer(), frame(), header(), inside(), label(), label_note() (+5 more)

### Community 19 - "filters.rs"
Cohesion: 0.06
Nodes (33): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+25 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.08
Nodes (26): Kind, Node, Relation, Way, Meta, Relation, Counts, DataSet (+18 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (57): attribution(), centroid(), describe(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move (+49 more)

### Community 23 - "formats.rs"
Cohesion: 0.15
Nodes (15): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+7 more)

### Community 24 - "lean.rs"
Cohesion: 0.16
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - ".layer"
Cohesion: 0.19
Nodes (4): clipboard_tags(), App, Failed, App

### Community 26 - "edit3d.rs"
Cohesion: 0.06
Nodes (46): area_ways(), build_model(), building_relations(), CARVE_COLOUR, ceiling_of(), CONTEXT_MARGIN_METRES, DEFAULT_CEILING, editable_parts() (+38 more)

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
Cohesion: 0.15
Nodes (10): App, draw(), GpxLayer, MAX_TRACE_PAGES, osm_data_as_an_overlay(), parse(), Parsed, read() (+2 more)

### Community 33 - "measurement.rs"
Cohesion: 0.16
Nodes (15): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+7 more)

### Community 34 - "status_and_body"
Cohesion: 0.35
Nodes (12): agent(), download(), fetch(), fetch_for_review(), fetch_url(), history(), notes(), status_and_body() (+4 more)

### Community 35 - "tag_checker.rs"
Cohesion: 0.15
Nodes (17): Cond, EQ, failed_checks(), FALSE, fill_placeholders(), finds_and_fixes_deprecated_tags(), fix(), HAS (+9 more)

### Community 37 - "IssueCode"
Cohesion: 0.09
Nodes (21): IssueCode, CrossingBuildings, CrossingHighwayRailway, CrossingHighways, CrossingHighwayWaterway, CrossingRailwayWaterway, DeprecatedTag, DuplicateNodes (+13 more)

### Community 38 - "TagsState"
Cohesion: 0.09
Nodes (19): apply_changes(), build_tag_vocabulary(), cell_id(), complete(), CompletionKeys, completions(), down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list() (+11 more)

### Community 39 - "App"
Cohesion: 0.08
Nodes (24): detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left, Right (+16 more)

### Community 40 - "imagery_sources.rs"
Cohesion: 0.08
Nodes (28): App, download_text(), ImageryIndex, Failed, Loaded, Loading, NotLoaded, index_keeps_tms_and_mercator_wms_covering_the_point() (+20 more)

### Community 41 - "viewport"
Cohesion: 0.20
Nodes (16): draw_box(), draw_neighbours(), draw_plan(), floor_at(), height_on_the_vertical(), hover_at(), map_neighbours(), Projection (+8 more)

### Community 42 - "Gesture"
Cohesion: 0.09
Nodes (26): apply(), done_button(), Effects, Gesture, Footprint, FootprintTop, Height, Vertex (+18 more)

### Community 43 - "rosm"
Cohesion: 0.20
Nodes (10): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Making 3D buildings has never been easier, Third-party content, Translations (+2 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.18
Nodes (10): SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords, JoinTags (+2 more)

### Community 45 - "rosm"
Cohesion: 0.29
Nodes (6): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "Ui"
Cohesion: 0.27
Nodes (13): bottom_band(), button_bar(), column(), column_inner(), command_stack(), footer_height(), form_label(), layers_bar() (+5 more)

### Community 47 - ".build"
Cohesion: 0.28
Nodes (15): data_signature(), areas_in(), building_relations(), centre(), contains(), footprints(), hidden(), inner() (+7 more)

### Community 48 - "Primitive"
Cohesion: 0.19
Nodes (8): WAYS_0_1, Primitive, Node, Relation, Way, replace_member_in_relation(), replace_membership(), unglue_relation()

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
Nodes (15): answers_over_http(), ChangesetTags, imagery_name(), parse(), parse_object(), parse_objects(), parses_josm_commands(), parses_objects_and_urls() (+7 more)

### Community 71 - "paint_text_fit"
Cohesion: 0.20
Nodes (15): body_font(), fit_text(), group_path(), imagery_row(), layers(), paint_text_fit(), paint_visibility_checkbox(), preset_panel() (+7 more)

### Community 72 - "Local"
Cohesion: 0.21
Nodes (12): courtyard_and_heights(), heights(), Hint, hint(), Local, local_for(), Over, roof_height_for() (+4 more)

### Community 73 - "polygons.rs"
Cohesion: 0.08
Nodes (39): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+31 more)

### Community 74 - ".ui"
Cohesion: 0.06
Nodes (20): action_icon(), App, Clip, CustomSourceForm, file_name(), Layer, list_row(), Loaded (+12 more)

### Community 75 - "download.rs"
Cohesion: 0.17
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 78 - "ops.rs"
Cohesion: 0.12
Nodes (46): Way, add_closed_way(), add_open_way(), align_line(), best_circle(), best_circle_of_noisy_points(), centroid(), circle() (+38 more)

### Community 79 - "relations.rs"
Cohesion: 0.14
Nodes (11): button(), button_at(), paint(), paint_with(), App, bar(), live_members(), new_member() (+3 more)

### Community 80 - "re"
Cohesion: 0.29
Nodes (7): main(), parse_condition(), parse_message(), parse_selector(), properties(), rust_string(), unquote()

### Community 81 - "script.rs"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 82 - "Map2d"
Cohesion: 0.13
Nodes (6): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, tile_origin(), TileDraw

### Community 83 - "Kind"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "viewport"
Cohesion: 0.12
Nodes (35): a_corner_on_a_wall_edge_belongs_to_the_wall(), bounds_2d(), building_axis(), corners_of_the_outline(), coverage(), coverage_and_hatch(), crossings(), distance_to_segment() (+27 more)

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "Mode"
Cohesion: 0.15
Nodes (11): format_coordinate(), Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso (+3 more)

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "SnapKind"
Cohesion: 0.11
Nodes (17): corner_deletion_refusal(), deleting_corners_keeps_three(), draw_snap(), Face, Bottom, Top, Vertex, Wall (+9 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "ButtonKind"
Cohesion: 0.21
Nodes (10): button(), button_key(), ButtonKind, Danger, Plain, Primary, error_line(), hint() (+2 more)

### Community 92 - "s3db.rs"
Cohesion: 0.10
Nodes (28): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+20 more)

### Community 93 - "Server"
Cohesion: 0.19
Nodes (10): download_areas(), entry(), fetch_objects(), forget(), load(), login_rejects_a_wrong_state(), mock_server(), save() (+2 more)

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "plan_volume"
Cohesion: 0.15
Nodes (23): a_missed_wall_leaves_no_strip(), adding_keeps_the_empty_space_inside_the_footprint(), building(), carving_along_shared_walls_leaves_the_neighbours(), carving_an_arcade(), carving_under_a_pitched_roof_splits_the_roof_off(), crosses_itself(), drawn_ring_refusal() (+15 more)

### Community 97 - "Notes"
Cohesion: 0.31
Nodes (5): Note, a_note_read_again_replaces_the_one_held(), draw(), Notes, position()

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 101 - "imagery.rs"
Cohesion: 0.08
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 102 - "style.rs"
Cohesion: 0.14
Nodes (28): ACTIVE_THEME, carto_way_style(), Cascade, cascade(), CASING, chosen_theme(), condition_holds(), josm_way_style() (+20 more)

### Community 105 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 107 - ".fmt"
Cohesion: 0.25
Nodes (5): Conflict, conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Unknown

### Community 109 - "validation.rs"
Cohesion: 0.29
Nodes (3): count(), detail(), Results

### Community 110 - "hex_color"
Cohesion: 0.33
Nodes (5): alert(), Cell, hex_color(), segmented_switch(), table()

### Community 111 - "post_note"
Cohesion: 0.27
Nodes (10): change_note(), create_note(), Note, NoteAction, Close, Comment, Reopen, NoteComment (+2 more)

### Community 112 - "Cibles chiffrées de performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 113 - "mesher.rs"
Cohesion: 0.19
Nodes (15): Mesh, build(), corner(), EDGE, EDGE_SELECTED, emit(), emit_for_test(), mix() (+7 more)

### Community 114 - "Section"
Cohesion: 0.29
Nodes (6): Section, .ALL, Connection, General, Imagery, Map

### Community 115 - "carto_style.rs"
Cohesion: 0.27
Nodes (8): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Rule

### Community 117 - "panels.rs"
Cohesion: 0.17
Nodes (16): common_tag_value(), current_preset(), kind_count_label(), kind_with_id_label(), list_row(), MAP_IN_VIEW3D_PLACE, message(), prim_icon() (+8 more)

### Community 119 - "Severity"
Cohesion: 0.50
Nodes (3): Severity, Error, Warning

### Community 120 - "Shape"
Cohesion: 0.67
Nodes (3): Shape, Circle, Square

### Community 121 - "CrossingKind"
Cohesion: 0.40
Nodes (5): CrossingKind, Building, Railway, Road, Waterway

### Community 123 - "notes.rs"
Cohesion: 0.16
Nodes (10): icon!, action_label(), CLOSED_COLOUR, hover_text(), map_input(), MARKER_RADIUS, NewNote, Placing (+2 more)

### Community 126 - "Command"
Cohesion: 0.33
Nodes (6): Command, Area, Imagery, Import, LoadObjects, NamedImagery

### Community 131 - "preview.rs"
Cohesion: 0.25
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

### Community 137 - "read_osm"
Cohesion: 0.11
Nodes (30): mercator_to_latlon(), dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check() (+22 more)

## Knowledge Gaps
- **323 isolated node(s):** `LoggedIn`, `Downloaded`, `Uploaded`, `History`, `GpsTraces` (+318 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 776 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **26 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `.ui` to `labels.rs`, `render3d.rs`, `Action Enum`, `lean.rs`, `building3d.rs`, `net.rs`, `.layer`, `filters.rs`, `splash.rs`, `map.rs`, `.layer`, `edit3d.rs`, `Keymap`, `gpx.rs`, `measurement.rs`, `TagsState`, `App`, `imagery_sources.rs`, `viewport`, `Gesture`, `tools_ui.rs`, `Ui`, `Primitive`, `Kind`, `paint_text_fit`, `download.rs`, `relations.rs`, `script.rs`, `Map2d`, `Mode`, `ButtonKind`, `Notes`, `imagery.rs`, `validation.rs`, `Section`, `panels.rs`, `notes.rs`?**
  _High betweenness centrality (0.220) - this node is a cross-community bridge._
- **Are the 75 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 75 INFERRED edges - model-reasoned connections that need verification._
- **What connects `LoggedIn`, `Downloaded`, `Uploaded` to the rest of the system?**
  _323 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render3d.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.056790123456790124 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `validate.rs` to `labels.rs`, `osm/src/lib.rs`, `join_areas.rs`, `api/src/lib.rs`, `lean.rs`, `osm/src/lib.rs`, `building3d.rs`, `net.rs`, `tools.rs`, `.layer`, `render.rs`, `filters.rs`, `sync.rs`, `map.rs`, `formats.rs`, `edit3d.rs`, `b3d/src/lib.rs`, `measurement.rs`, `status_and_body`, `tag_checker.rs`, `TagsState`, `viewport`, `Gesture`, `Ui`, `.build`, `Primitive`, `Local`, `.ui`, `.intern`, `ops.rs`, `relations.rs`, `SnapKind`, `s3db.rs`, `Server`, `plan_volume`, `style.rs`, `Prepared`, `mesher.rs`, `panels.rs`, `read_osm`?**
  _High betweenness centrality (0.190) - this node is a cross-community bridge._
- **Are the 68 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 68 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.020618556701030927 - nodes in this community are weakly interconnected._