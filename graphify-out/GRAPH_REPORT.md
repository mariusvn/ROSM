# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 78 files · ~203,517 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 1980 nodes · 4763 edges · 108 communities (82 shown, 26 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 339 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `30dcac3b`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Ui
- 3D GPU Renderer
- Action Enum
- formats.rs
- presets/src/lib.rs
- compare_osm.py
- Building 3D Panel
- api/src/lib.rs
- Imagery Tiles
- validate.rs
- osm/src/lib.rs
- UI Theme
- Point2
- Edit
- Network UI
- ops.rs
- .layer
- 2D Tile Renderer
- 3D Scene Builder
- osm/src/lib.rs
- splash.rs
- sync.rs
- map.rs
- read_osm
- .layer
- Primitive
- mesher.rs
- App
- rosm
- import_josm_style.py
- Keymap
- View Transform
- Script Input
- review.rs
- S3DB Tag Parsing
- labels.rs
- NetMessage
- CI Workflow
- tools.rs
- .ui
- style.rs
- Map Drag Modes
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- OpenPrimitive
- draw_target
- quick.rs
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
- Ui
- .run
- Tags
- Test
- prim_row_label
- attributes
- Roof
- Pos2
- relations.rs
- Conflict
- labels.rs
- Map2d
- Language
- download.rs
- rasterize
- suggestion.yml
- .command_palette_ui
- screen_rect
- hex_color
- Contributing to rosm
- preview.rs
- fetch
- icons.rs
- contact_links
- Ui
- validation.rs
- MainWindow
- Mode
- window_proc
- MapCallback
- row
- complete
- node_style
- Cell
- Theme

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 186 edges
2. `Primitive` - 157 edges
3. `App` - 131 edges
4. `Action` - 91 edges
5. `Edit` - 61 edges
6. `Point2` - 33 edges
7. `EditResult` - 32 edges
8. `Kind` - 30 edges
9. `Roof` - 28 edges
10. `read_osm()` - 28 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `App` --references--> `Editor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/building3d.rs
- `App` --references--> `DownloadDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `Imagery`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/imagery.rs
- `App` --references--> `Net`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/net.rs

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

## Communities (108 total, 26 thin omitted)

### Community 0 - "Ui"
Cohesion: 0.10
Nodes (28): bottom_band(), column(), column_inner(), detached(), DISPLAY_ORDER, Dock, .ALL, Bottom (+20 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.03
Nodes (70): Action, AddIntersections, AddNode, AddSource, AlignLine, Circle, CircleArc, CloseLayer (+62 more)

### Community 3 - "formats.rs"
Cohesion: 0.15
Nodes (14): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+6 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.09
Nodes (45): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+37 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.09
Nodes (24): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, conflict_and_diff_parsing(), login(), login_rejects_a_wrong_state(), MAX_AREA, mock_server(), OSM_CLIENT_ID (+16 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.06
Nodes (31): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+23 more)

### Community 9 - "validate.rs"
Cohesion: 0.08
Nodes (42): Results, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes() (+34 more)

### Community 10 - "osm/src/lib.rs"
Cohesion: 0.13
Nodes (12): new_member(), distinct_nodes(), Edit, Member, merge_drag(), Relation, State, Node (+4 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.12
Nodes (27): Solid, wall(), area(), ccw(), centroid(), clip(), contains(), convex() (+19 more)

### Community 13 - "Edit"
Cohesion: 0.13
Nodes (42): distance_to_segment(), point_in_ring(), Primitive, Node, Relation, Way, align_line(), centroid() (+34 more)

### Community 14 - "Network UI"
Cohesion: 0.09
Nodes (13): change_counts(), ConflictState, geometry_signature(), Net, Conflict, plural(), Resolve, Later (+5 more)

### Community 15 - "ops.rs"
Cohesion: 0.19
Nodes (25): Way, add_closed_way(), add_open_way(), combine(), combine_refuses_to_reverse_a_oneway(), delete(), delete_removes_members_and_empty_relations(), delete_way_takes_its_orphan_nodes() (+17 more)

### Community 16 - ".layer"
Cohesion: 0.14
Nodes (3): App, App, panel()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.13
Nodes (23): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+15 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.12
Nodes (17): CachedBuilding, courtyard_and_heights(), gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE (+9 more)

### Community 19 - "osm/src/lib.rs"
Cohesion: 0.09
Nodes (10): bbox(), bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, MAX_MERCATOR_LATITUDE, Meta (+2 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.12
Nodes (18): Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), merge_keeps_local_edits(), MergeReport, merging_a_cut_way_blocks_the_upload(), node_coordinates() (+10 more)

### Community 22 - "map.rs"
Cohesion: 0.14
Nodes (20): attribution(), centroid(), DIRECTION_ARROW_SPACING, extrude_mode(), in_visible_fill(), map_ui(), NODE_PICK_RADIUS, pick() (+12 more)

### Community 23 - "read_osm"
Cohesion: 0.19
Nodes (20): latlon_to_mercator(), merc_roundtrip(), mercator_to_latlon(), Node, small_merge_updates_the_index(), actions_and_escaping(), escape_xml(), for_each_attribute() (+12 more)

### Community 24 - ".layer"
Cohesion: 0.15
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "Primitive"
Cohesion: 0.16
Nodes (31): areas_in(), build(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+23 more)

### Community 26 - "mesher.rs"
Cohesion: 0.21
Nodes (9): every_shape_meshes(), Mesh, rgb(), corner(), emit(), emit_for_test(), normalize(), onion() (+1 more)

### Community 27 - "App"
Cohesion: 0.12
Nodes (10): App, Clip, CustomSourceForm, file_name(), Layer, LoadedFile, PaletteState, time_ago() (+2 more)

### Community 29 - "rosm"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "View Transform"
Cohesion: 0.19
Nodes (5): MAX_STEP, METRES_PER_POINT_AT_STEP_0, STEPS_PER_LEVEL, View, zoom_keeps_anchor()

### Community 33 - "Script Input"
Cohesion: 0.18
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.17
Nodes (13): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+5 more)

### Community 37 - "NetMessage"
Cohesion: 0.17
Nodes (10): App, NetMessage, Downloaded, Failed, LoggedIn, Unknown, Uploaded, UploadFailed (+2 more)

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "tools.rs"
Cohesion: 0.38
Nodes (15): crossing_ways_get_a_node(), dataset_from_xml(), distribute_spreads_evenly(), extract_and_disconnect(), extrude(), extrude_segment_into_rectangle_or_translate_it(), multipolygon_with_hole(), node_xml() (+7 more)

### Community 41 - "style.rs"
Cohesion: 0.13
Nodes (27): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, ACTIVE_THEME, carto_way_style() (+19 more)

### Community 42 - "Map Drag Modes"
Cohesion: 0.14
Nodes (9): Drag, Extrude, Move, None, Rotate, RubberBand, Scale, ZoomBox (+1 more)

### Community 43 - "rosm"
Cohesion: 0.22
Nodes (9): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Third-party content, Translations, Useful options (+1 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.13
Nodes (10): parse_coords(), SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords (+2 more)

### Community 45 - "rosm"
Cohesion: 0.40
Nodes (4): Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.19
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 47 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 48 - "draw_target"
Cohesion: 0.52
Nodes (7): draw_mode(), draw_target(), DrawTarget, Empty, Node, Segment, node_visible()

### Community 49 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "panels.rs"
Cohesion: 0.13
Nodes (19): apply_changes(), build_tag_vocabulary(), cell_id(), common_tag_value(), completions(), form_label(), group_path(), preset_form() (+11 more)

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
Cohesion: 0.09
Nodes (23): App, answers_over_http(), App, ChangesetTags, Command, Area, Imagery, Import (+15 more)

### Community 71 - "Ui"
Cohesion: 0.23
Nodes (15): describe(), body_font(), fit_text(), imagery_row(), layers(), list_row(), message(), paint_text_fit() (+7 more)

### Community 73 - "Tags"
Cohesion: 0.21
Nodes (3): Strings, Symbol, Tags

### Community 74 - "Test"
Cohesion: 0.19
Nodes (15): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+7 more)

### Community 75 - "prim_row_label"
Cohesion: 0.32
Nodes (7): current_preset(), kind_count_label(), kind_with_id_label(), prim_row_label(), selection_count_label(), target(), title_detail()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "Roof"
Cohesion: 0.13
Nodes (15): Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped, Hipped (+7 more)

### Community 78 - "Pos2"
Cohesion: 0.31
Nodes (8): draw_direction_arrows(), draw_plus(), extrude_preview(), overlays(), scale_bar(), segment_ends(), segment_under(), way_screen_points()

### Community 79 - "relations.rs"
Cohesion: 0.16
Nodes (10): icon!, button_bar(), layers_bar(), prim_icon(), App, bar(), live_members(), panel() (+2 more)

### Community 80 - "Conflict"
Cohesion: 0.33
Nodes (3): Conflict, parse_conflict(), Unknown

### Community 81 - "labels.rs"
Cohesion: 0.18
Nodes (16): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+8 more)

### Community 82 - "Map2d"
Cohesion: 0.18
Nodes (4): DEPTH_FORMAT, Map2d, Pipelines, tile_origin()

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "download.rs"
Cohesion: 0.21
Nodes (8): body(), footer(), App, area_square_degrees(), DownloadDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - ".command_palette_ui"
Cohesion: 0.20
Nodes (6): action_icon(), list_row(), Row, Action, Preset, search_window()

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 89 - "hex_color"
Cohesion: 0.19
Nodes (13): alert(), button(), button_key(), ButtonKind, Danger, Plain, Primary, hex_color() (+5 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 91 - "preview.rs"
Cohesion: 0.21
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

### Community 92 - "fetch"
Cohesion: 0.20
Nodes (14): agent(), download(), entry(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), forget() (+6 more)

### Community 93 - "icons.rs"
Cohesion: 0.33
Nodes (4): button(), button_at(), paint(), paint_with()

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "Ui"
Cohesion: 0.33
Nodes (9): DialogHeader, error_line(), frame(), header(), inside(), list_box(), modal(), spacer() (+1 more)

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 100 - "Mode"
Cohesion: 0.25
Nodes (7): Mode, Building, BuildingPart, Draw, Extrude, Select, Zoom

### Community 105 - "node_style"
Cohesion: 0.40
Nodes (5): node_style(), NodeStyle, Shape, Circle, Square

### Community 107 - "Theme"
Cohesion: 0.50
Nodes (4): set_theme(), Theme, Carto, Josm

## Knowledge Gaps
- **222 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+217 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 605 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **26 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `Ui`, `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `validate.rs`, `Edit`, `Network UI`, `.layer`, `splash.rs`, `map.rs`, `Keymap`, `View Transform`, `Script Input`, `.ui`, `Map Drag Modes`, `tools_ui.rs`, `draw_target`, `panels.rs`, `remote.rs`, `Ui`, `.run`, `prim_row_label`, `Pos2`, `relations.rs`, `Map2d`, `download.rs`, `.command_palette_ui`, `validation.rs`, `Mode`?**
  _High betweenness centrality (0.213) - this node is a cross-community bridge._
- **Are the 46 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 46 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _222 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Ui` be split into smaller, more focused modules?**
  _Cohesion score 0.1006006006006006 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `Primitive` to `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `validate.rs`, `osm/src/lib.rs`, `Edit`, `Network UI`, `ops.rs`, `.layer`, `2D Tile Renderer`, `3D Scene Builder`, `osm/src/lib.rs`, `sync.rs`, `map.rs`, `read_osm`, `App`, `review.rs`, `NetMessage`, `tools.rs`, `style.rs`, `draw_target`, `panels.rs`, `Ui`, `Tags`, `Test`, `prim_row_label`, `Pos2`, `relations.rs`, `labels.rs`, `Map2d`, `fetch`?**
  _High betweenness centrality (0.169) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Primitive` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Primitive` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.05765765765765766 - nodes in this community are weakly interconnected._