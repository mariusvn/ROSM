# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 80 files · ~216,023 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2111 nodes · 5201 edges · 103 communities (80 shown, 23 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 413 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f1c8fcae`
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
- Imagery Tiles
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
- DataSet
- splash.rs
- sync.rs
- map.rs
- read_osm
- .layer
- Primitive
- style.rs
- join_areas.rs
- rosm
- import_josm_style.py
- Keymap
- .layer
- measurement.rs
- review.rs
- S3DB Tag Parsing
- labels.rs
- Roof
- CI Workflow
- PanelId
- carto_style.rs
- .merge
- preview.rs
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- Tags
- View
- Pos2
- JOSM
- two_node_way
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
- Mode
- Test
- download.rs
- attributes
- script.rs
- osm/src/lib.rs
- relations.rs
- map_ui
- OpenPrimitive
- Map2d
- Language
- .validate_layer
- rasterize
- suggestion.yml
- screen_rect
- prim_row_label
- Contributing to rosm
- quick.rs
- fetch
- contact_links
- theme
- MainWindow
- window_proc
- Server
- Drag
- .run
- draw_target
- Kind

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 201 edges
2. `Primitive` - 169 edges
3. `App` - 134 edges
4. `Action` - 104 edges
5. `Edit` - 76 edges
6. `EditResult` - 36 edges
7. `Point2` - 33 edges
8. `Kind` - 32 edges
9. `read_osm()` - 30 edges
10. `Roof` - 28 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `WAYS_0_1` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs
- `login()` --calls--> `reply()`  [INFERRED]
  crates/api/src/lib.rs → crates/app/src/remote.rs
- `App` --references--> `Editor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/building3d.rs

## Import Cycles
- 1-file cycle: `crates/app/src/net.rs -> crates/app/src/net.rs`
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/roofs.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (103 total, 23 thin omitted)

### Community 0 - "labels.rs"
Cohesion: 0.18
Nodes (15): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+7 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (83): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+75 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (15): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+7 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.09
Nodes (46): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+38 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.09
Nodes (23): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, conflict_and_diff_parsing(), login(), MAX_AREA, OSM_CLIENT_ID, parse_conflict(), parse_diff() (+15 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.06
Nodes (32): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+24 more)

### Community 9 - "validate.rs"
Cohesion: 0.07
Nodes (44): count(), detail(), Results, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M (+36 more)

### Community 10 - ".update"
Cohesion: 0.15
Nodes (7): bbox(), distinct_nodes(), Member, State, Node, Relation, Way

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (34): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+26 more)

### Community 12 - "Point2"
Cohesion: 0.14
Nodes (25): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+17 more)

### Community 13 - "Primitive"
Cohesion: 0.08
Nodes (97): new_member(), distance_to_segment(), Edit, Primitive, Node, Relation, Way, Way (+89 more)

### Community 14 - "net.rs"
Cohesion: 0.07
Nodes (21): change_counts(), ConflictState, geometry_signature(), Net, NetMessage, Conflict, Downloaded, LoggedIn (+13 more)

### Community 15 - "App"
Cohesion: 0.07
Nodes (17): action_icon(), App, Clip, CustomSourceForm, file_name(), format_coordinate(), Layer, list_row() (+9 more)

### Community 17 - "2D Tile Renderer"
Cohesion: 0.13
Nodes (24): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+16 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.09
Nodes (22): CachedBuilding, every_shape_meshes(), gabled_roof(), GROUND, ground(), house(), LINE_STRIDE, MAX_PRIMITIVES (+14 more)

### Community 19 - "DataSet"
Cohesion: 0.23
Nodes (16): is_selected(), signature(), areas_in(), building_relations(), contains(), hidden(), inner(), is_area() (+8 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (42): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+34 more)

### Community 21 - "sync.rs"
Cohesion: 0.14
Nodes (15): Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), node_coordinates(), osc_and_diff_roundtrip(), sample(), upload_action() (+7 more)

### Community 22 - "map.rs"
Cohesion: 0.13
Nodes (18): attribution(), centroid(), DIRECTION_ARROW_SPACING, hatching_skips_downloaded_spans(), in_visible_fill(), NODE_PICK_RADIUS, pick(), pick_with() (+10 more)

### Community 23 - "read_osm"
Cohesion: 0.27
Nodes (16): mercator_to_latlon(), Node, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), pending_changeset_survives_a_save(), read_osm() (+8 more)

### Community 24 - ".layer"
Cohesion: 0.17
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "Primitive"
Cohesion: 0.18
Nodes (19): courtyard_and_heights(), build(), centre(), EDGE, EDGE_SELECTED, footprints(), heights(), hint() (+11 more)

### Community 26 - "style.rs"
Cohesion: 0.17
Nodes (22): ACTIVE_THEME, carto_way_style(), Cascade, cascade(), CASING, condition_holds(), josm_way_style(), kv_style() (+14 more)

### Community 27 - "join_areas.rs"
Cohesion: 0.11
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 29 - "rosm"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 33 - "measurement.rs"
Cohesion: 0.16
Nodes (15): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+7 more)

### Community 34 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.17
Nodes (13): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+5 more)

### Community 37 - "Roof"
Cohesion: 0.13
Nodes (15): Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped, Hipped (+7 more)

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "PanelId"
Cohesion: 0.08
Nodes (27): button_bar(), detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left (+19 more)

### Community 40 - "carto_style.rs"
Cohesion: 0.20
Nodes (11): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Kind (+3 more)

### Community 41 - ".merge"
Cohesion: 0.19
Nodes (7): Meta, Relation, merge_keeps_local_edits(), merge_layer_carries_edits_and_renumbers_new_objects(), MergeReport, merging_a_cut_way_blocks_the_upload(), small_merge_updates_the_index()

### Community 42 - "preview.rs"
Cohesion: 0.21
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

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
Cohesion: 0.08
Nodes (43): alert(), BG, body(), BOX_LINE, button(), button_key(), ButtonKind, Danger (+35 more)

### Community 47 - "Tags"
Cohesion: 0.27
Nodes (3): Strings, Symbol, Tags

### Community 48 - "View"
Cohesion: 0.19
Nodes (5): MAX_STEP, METRES_PER_POINT_AT_STEP_0, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 49 - "Pos2"
Cohesion: 0.38
Nodes (7): draw_direction_arrows(), draw_plus(), extrude_preview(), hatch_outside_downloaded(), overlays(), segment_under(), way_screen_points()

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "two_node_way"
Cohesion: 0.33
Nodes (3): merge_drag(), two_node_way(), undo_redo_and_index()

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
Cohesion: 0.13
Nodes (14): answers_over_http(), App, ChangesetTags, parse(), parse_object(), parse_objects(), parses_josm_commands(), parses_objects_and_urls() (+6 more)

### Community 71 - "TagsState"
Cohesion: 0.15
Nodes (7): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), TagRow, TagsState

### Community 72 - "panels.rs"
Cohesion: 0.13
Nodes (36): describe(), apply_changes(), body_font(), bottom_band(), build_tag_vocabulary(), column(), column_inner(), common_tag_value() (+28 more)

### Community 73 - "Mode"
Cohesion: 0.20
Nodes (9): Mode, Building, BuildingPart, Draw, Extrude, Lasso, Measure, Select (+1 more)

### Community 74 - "Test"
Cohesion: 0.17
Nodes (16): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+8 more)

### Community 75 - "download.rs"
Cohesion: 0.26
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "script.rs"
Cohesion: 0.18
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 78 - "osm/src/lib.rs"
Cohesion: 0.12
Nodes (10): bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, latlon_to_mercator(), MAX_MERCATOR_LATITUDE, merc_roundtrip() (+2 more)

### Community 79 - "relations.rs"
Cohesion: 0.14
Nodes (11): button(), button_at(), icon!, paint(), paint_with(), App, bar(), live_members() (+3 more)

### Community 80 - "map_ui"
Cohesion: 0.33
Nodes (6): extrude_mode(), map_ui(), scale_bar(), segment_ends(), zoom_mode(), zoom_with_wheel()

### Community 81 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 82 - "Map2d"
Cohesion: 0.13
Nodes (5): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileDraw

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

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
Cohesion: 0.33
Nodes (9): agent(), download(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), status_and_body(), success_body() (+1 more)

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 97 - "theme"
Cohesion: 0.24
Nodes (8): App, chosen_theme(), set_theme(), Theme, Carto, theme(), Josm, wireframe()

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 102 - "Server"
Cohesion: 0.25
Nodes (7): entry(), forget(), load(), login_rejects_a_wrong_state(), mock_server(), save(), Server

### Community 103 - "Drag"
Cohesion: 0.14
Nodes (9): Drag, Extrude, Move, None, Rotate, RubberBand, Scale, ZoomBox (+1 more)

### Community 105 - "draw_target"
Cohesion: 0.52
Nodes (7): draw_mode(), draw_target(), DrawTarget, Empty, Node, Segment, node_visible()

### Community 106 - "Kind"
Cohesion: 0.13
Nodes (11): Conflict, Unknown, Command, Area, Imagery, Import, LoadObjects, Kind (+3 more)

## Knowledge Gaps
- **242 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+237 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 634 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `validate.rs`, `Primitive`, `net.rs`, `.layer`, `splash.rs`, `map.rs`, `Keymap`, `.layer`, `measurement.rs`, `PanelId`, `tools_ui.rs`, `dialog.rs`, `View`, `Pos2`, `Kind`, `TagsState`, `panels.rs`, `Mode`, `download.rs`, `script.rs`, `relations.rs`, `map_ui`, `Map2d`, `prim_row_label`, `Drag`, `.run`, `draw_target`?**
  _High betweenness centrality (0.202) - this node is a cross-community bridge._
- **Are the 59 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 59 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _242 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.058738738738738736 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `DataSet` to `labels.rs`, `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `validate.rs`, `.update`, `Primitive`, `net.rs`, `App`, `2D Tile Renderer`, `3D Scene Builder`, `sync.rs`, `map.rs`, `read_osm`, `Primitive`, `style.rs`, `join_areas.rs`, `measurement.rs`, `review.rs`, `.merge`, `Tags`, `Pos2`, `two_node_way`, `panels.rs`, `Test`, `osm/src/lib.rs`, `relations.rs`, `map_ui`, `prim_row_label`, `fetch`, `theme`, `.run`, `draw_target`?**
  _High betweenness centrality (0.178) - this node is a cross-community bridge._
- **Are the 54 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 54 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.023529411764705882 - nodes in this community are weakly interconnected._