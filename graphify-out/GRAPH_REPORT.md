# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 79 files · ~212,313 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 2066 nodes · 5039 edges · 105 communities (81 shown, 24 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 411 edges (avg confidence: 0.68)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d9a64813`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- NetMessage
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
- ops.rs
- Network UI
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
- View
- Script Input
- review.rs
- S3DB Tag Parsing
- labels.rs
- map_ui
- CI Workflow
- PanelId
- Primitive
- tools.rs
- .run
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- OpenPrimitive
- ButtonKind
- .ui
- JOSM
- panels.rs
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
- remote.rs
- TagsState
- Drag
- draw_target
- Test
- download.rs
- attributes
- .merge
- osm/src/lib.rs
- relations.rs
- upload
- IssueCode
- Pos2
- Language
- .validate_layer
- rasterize
- suggestion.yml
- Meta
- screen_rect
- prim_row_label
- Contributing to rosm
- Resolve
- fetch
- hex_color
- contact_links
- icons.rs
- MainWindow
- Ui
- window_proc
- Kind
- Remote
- Cell

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 199 edges
2. `Primitive` - 167 edges
3. `App` - 131 edges
4. `Action` - 98 edges
5. `Edit` - 76 edges
6. `EditResult` - 36 edges
7. `Point2` - 33 edges
8. `Kind` - 32 edges
9. `read_osm()` - 29 edges
10. `Roof` - 28 edges

## Surprising Connections (you probably didn't know these)
- `WAYS_0_1` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `App` --references--> `ToolDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/tools_ui.rs
- `prepare()` --references--> `DataSet`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs
- `prepare()` --references--> `Primitive`  [INFERRED]
  crates/osm/src/join_areas.rs → crates/osm/src/lib.rs

## Import Cycles
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 1-file cycle: `crates/app/src/net.rs -> crates/app/src/net.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/sync.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/xml.rs -> crates/osm/src/lib.rs`
- 2-file cycle: `crates/osm/src/formats.rs -> crates/osm/src/lib.rs -> crates/osm/src/formats.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/roofs.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (105 total, 24 thin omitted)

### Community 0 - "NetMessage"
Cohesion: 0.19
Nodes (10): App, NetMessage, Conflict, Downloaded, Failed, LoggedIn, Unknown, Uploaded (+2 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.03
Nodes (77): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+69 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (15): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+7 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (47): paint(), Choice, collect_chunks(), Field, Check, Combo, Key, Label (+39 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.05
Nodes (75): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+67 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.09
Nodes (18): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, entry(), forget(), load(), login(), MAX_AREA, OSM_CLIENT_ID (+10 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.05
Nodes (32): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+24 more)

### Community 9 - "validate.rs"
Cohesion: 0.13
Nodes (30): DataSet, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes() (+22 more)

### Community 10 - ".update"
Cohesion: 0.10
Nodes (10): bbox(), distinct_nodes(), Edit, merge_drag(), State, Node, Relation, Way (+2 more)

### Community 11 - "UI Theme"
Cohesion: 0.09
Nodes (34): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+26 more)

### Community 12 - "Point2"
Cohesion: 0.15
Nodes (24): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+16 more)

### Community 13 - "ops.rs"
Cohesion: 0.14
Nodes (34): Way, add_closed_way(), add_open_way(), centroid(), combine(), combine_refuses_to_reverse_a_oneway(), delete(), delete_removes_members_and_empty_relations() (+26 more)

### Community 14 - "Network UI"
Cohesion: 0.12
Nodes (9): change_counts(), ConflictState, geometry_signature(), Net, plural(), Review, Done, Fetching (+1 more)

### Community 15 - "App"
Cohesion: 0.07
Nodes (20): action_icon(), App, CustomSourceForm, format_coordinate(), list_row(), LoadedFile, Mode, Building (+12 more)

### Community 17 - "2D Tile Renderer"
Cohesion: 0.07
Nodes (29): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_FORMAT, DEPTH_ID_STEP, depth_of(), extend_bbox() (+21 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.10
Nodes (14): CachedBuilding, every_shape_meshes(), gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE (+6 more)

### Community 19 - "DataSet"
Cohesion: 0.21
Nodes (18): outline_hidden_by_a_partial_part_only_on_request(), sample_files(), signature(), union(), areas_in(), building_relations(), centre(), contains() (+10 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.16
Nodes (14): Counts, DataSet, diff_must_match_what_was_sent(), node_coordinates(), osc_and_diff_roundtrip(), sample(), upload_action(), upload_keeps_every_coordinate_of_the_file() (+6 more)

### Community 22 - "map.rs"
Cohesion: 0.13
Nodes (18): attribution(), centroid(), DIRECTION_ARROW_SPACING, hatching_skips_downloaded_spans(), in_visible_fill(), NODE_PICK_RADIUS, pick(), pick_with() (+10 more)

### Community 23 - "read_osm"
Cohesion: 0.21
Nodes (16): mercator_to_latlon(), Node, actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload(), pending_changeset_survives_a_save(), read_osm() (+8 more)

### Community 24 - ".layer"
Cohesion: 0.15
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "Primitive"
Cohesion: 0.13
Nodes (26): courtyard_and_heights(), Mesh, build(), corner(), EDGE, EDGE_SELECTED, emit(), emit_for_test() (+18 more)

### Community 26 - "style.rs"
Cohesion: 0.06
Nodes (57): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, carto_min_zoom(), carto_oneway_arrows() (+49 more)

### Community 27 - "join_areas.rs"
Cohesion: 0.10
Nodes (46): a_frame_makes_a_multipolygon_with_the_tags_on_the_relation(), add_member(), add_to_relations(), all_agreed_keys(), areas_that_neither_cross_nor_touch_are_refused(), dataset_from_xml(), differing_values_wait_for_a_decision(), DISCARDED_KEYS (+38 more)

### Community 29 - "rosm"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.24
Nodes (5): defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "View"
Cohesion: 0.19
Nodes (5): MAX_STEP, METRES_PER_POINT_AT_STEP_0, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 33 - "Script Input"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.17
Nodes (13): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+5 more)

### Community 37 - "map_ui"
Cohesion: 0.33
Nodes (6): extrude_mode(), map_ui(), scale_bar(), segment_ends(), zoom_mode(), zoom_with_wheel()

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "PanelId"
Cohesion: 0.09
Nodes (28): bottom_band(), column(), column_inner(), detached(), DISPLAY_ORDER, Dock, .ALL, Bottom (+20 more)

### Community 40 - "Primitive"
Cohesion: 0.18
Nodes (37): distance_to_segment(), Primitive, Node, Relation, Way, align_line(), circle(), EditResult (+29 more)

### Community 41 - "tools.rs"
Cohesion: 0.24
Nodes (24): align_way_nodes_between_two_selected_or_around_one(), building_corners(), crossing_ways_get_a_node(), dataset_from_xml(), distribute_spreads_evenly(), extract_and_disconnect(), extrude(), extrude_segment_into_rectangle_or_translate_it() (+16 more)

### Community 43 - "rosm"
Cohesion: 0.22
Nodes (9): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Third-party content, Translations, Useful options (+1 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.14
Nodes (11): parse_coords(), SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords (+3 more)

### Community 45 - "rosm"
Cohesion: 0.29
Nodes (6): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.14
Nodes (17): BG, BOX_LINE, DANGER, DialogHeader<'a>, FOOT, HEAD, HEAD_LINE, HINT (+9 more)

### Community 47 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 48 - "ButtonKind"
Cohesion: 0.50
Nodes (4): ButtonKind, Danger, Plain, Primary

### Community 49 - ".ui"
Cohesion: 0.14
Nodes (3): file_name(), Layer, write_atomic()

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "panels.rs"
Cohesion: 0.15
Nodes (29): describe(), apply_changes(), body_font(), build_tag_vocabulary(), common_tag_value(), completions(), fit_text(), form_label() (+21 more)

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

### Community 70 - "remote.rs"
Cohesion: 0.12
Nodes (22): Clip, answers_over_http(), ChangesetTags, Command, Area, Imagery, Import, LoadObjects (+14 more)

### Community 71 - "TagsState"
Cohesion: 0.14
Nodes (9): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), tag_cell(), tag_row(), TagRow (+1 more)

### Community 72 - "Drag"
Cohesion: 0.14
Nodes (9): Drag, Extrude, Move, None, Rotate, RubberBand, Scale, ZoomBox (+1 more)

### Community 73 - "draw_target"
Cohesion: 0.52
Nodes (7): draw_mode(), draw_target(), DrawTarget, Empty, Node, Segment, node_visible()

### Community 74 - "Test"
Cohesion: 0.17
Nodes (16): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+8 more)

### Community 75 - "download.rs"
Cohesion: 0.16
Nodes (6): App, area_square_degrees(), DownloadDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - ".merge"
Cohesion: 0.20
Nodes (7): latlon_to_mercator(), merc_roundtrip(), Relation, merge_keeps_local_edits(), MergeReport, merging_a_cut_way_blocks_the_upload(), small_merge_updates_the_index()

### Community 78 - "osm/src/lib.rs"
Cohesion: 0.14
Nodes (10): bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, MAX_MERCATOR_LATITUDE, multipolygon_rings(), Strings (+2 more)

### Community 79 - "relations.rs"
Cohesion: 0.15
Nodes (12): icon!, button_bar(), layers_bar(), prim_icon(), App, bar(), live_members(), new_member() (+4 more)

### Community 80 - "upload"
Cohesion: 0.29
Nodes (5): login_rejects_a_wrong_state(), mock_server(), Prepared, prepared_sets_changeset(), upload_errors_are_sorted()

### Community 81 - "IssueCode"
Cohesion: 0.13
Nodes (13): Results, IssueCode, CrossingBuildings, DuplicateNodes, HighwayThroughBuilding, LonelyNode, SelfIntersection, UnclosedArea (+5 more)

### Community 82 - "Pos2"
Cohesion: 0.44
Nodes (7): draw_direction_arrows(), draw_plus(), extrude_preview(), hatch_outside_downloaded(), overlays(), segment_under(), way_screen_points()

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - ".validate_layer"
Cohesion: 0.43
Nodes (4): App, count(), detail(), panel()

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
Cohesion: 0.32
Nodes (7): current_preset(), kind_count_label(), kind_with_id_label(), prim_row_label(), selection_count_label(), target(), title_detail()

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "Resolve"
Cohesion: 0.50
Nodes (4): Resolve, Later, Mine, Theirs

### Community 92 - "fetch"
Cohesion: 0.26
Nodes (11): agent(), download(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), Server, status_and_body() (+3 more)

### Community 93 - "hex_color"
Cohesion: 0.22
Nodes (13): body(), button(), button_key(), error_line(), footer(), hex_color(), hint(), label() (+5 more)

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "icons.rs"
Cohesion: 0.33
Nodes (4): button(), button_at(), paint(), paint_with()

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 100 - "Ui"
Cohesion: 0.31
Nodes (8): alert(), DialogHeader, frame(), header(), inside(), modal(), window(), semibold()

### Community 102 - "Kind"
Cohesion: 0.20
Nodes (7): Conflict, conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Unknown, Uploaded, DiffEntry

### Community 105 - "Remote"
Cohesion: 0.22
Nodes (3): App, App, Remote

## Knowledge Gaps
- **233 isolated node(s):** `Coords`, `Terrace`, `Search`, `JoinTags`, `Replace` (+228 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 623 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **24 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `Network UI`, `.layer`, `2D Tile Renderer`, `splash.rs`, `map.rs`, `Keymap`, `View`, `Script Input`, `map_ui`, `PanelId`, `Primitive`, `.run`, `tools_ui.rs`, `.ui`, `panels.rs`, `remote.rs`, `TagsState`, `Drag`, `draw_target`, `download.rs`, `relations.rs`, `IssueCode`, `Pos2`, `prim_row_label`, `Remote`?**
  _High betweenness centrality (0.211) - this node is a cross-community bridge._
- **Are the 59 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 59 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Coords`, `Terrace`, `Search` to the rest of the system?**
  _233 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.06142410015649452 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `validate.rs` to `NetMessage`, `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `.update`, `ops.rs`, `Network UI`, `App`, `2D Tile Renderer`, `3D Scene Builder`, `DataSet`, `sync.rs`, `map.rs`, `read_osm`, `Primitive`, `style.rs`, `join_areas.rs`, `review.rs`, `map_ui`, `Primitive`, `tools.rs`, `.run`, `.ui`, `panels.rs`, `draw_target`, `Test`, `.merge`, `osm/src/lib.rs`, `relations.rs`, `upload`, `Pos2`, `Meta`, `prim_row_label`, `fetch`?**
  _High betweenness centrality (0.160) - this node is a cross-community bridge._
- **Are the 54 inferred relationships involving `Primitive` (e.g. with `join()` and `join_areas()`) actually correct?**
  _`Primitive` has 54 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.02531645569620253 - nodes in this community are weakly interconnected._