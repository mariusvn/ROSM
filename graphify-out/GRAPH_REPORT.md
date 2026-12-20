# Graph Report - rosm  (2026-12-20)

## Corpus Check
- 72 files · ~145,400 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 6 file(s) not represented in the graph (top: (none) 3, .osm 2, .xml 1)

## Summary
- 1895 nodes · 4667 edges · 110 communities (87 shown, 23 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 326 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0f1fe1f2`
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
- DataSet Index and Lookup
- UI Theme
- Point2
- Prim
- Network UI
- style.rs
- .layer
- 2D Tile Renderer
- 3D Scene Builder
- relations.rs
- splash.rs
- sync.rs
- Map View UI
- read_osm
- .layer
- .command_palette_ui
- osm/src/lib.rs
- mesher.rs
- splash_native.rs
- rosm
- import_josm_style.py
- Keymap
- View Transform
- Script Input
- solids
- S3DB Tag Parsing
- labels.rs
- Map2d
- CI Workflow
- Mode
- App
- labels.rs
- Map Drag Modes
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- OpenPrimitive
- draw_target
- Plan: Performance
- Plan: Core Crates
- panels.rs
- crate app (fenêtre, modes, panneaux, style.rs, render.rs)
- Plan: Principles
- app_3d.rs
- Plan: Upload and API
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
- .receive
- quick.rs
- Tags
- Test
- carto_style.rs
- welcome_card
- Roof
- Dock
- paint
- Theme
- Item
- Pos2
- Language
- paint_text_fit
- rasterize
- Server
- .ui
- screen_rect
- Ui
- Kind
- upload
- fetch
- tag_cell
- Remote
- Target
- download.rs
- Field
- DialogHeader
- Match
- tr
- row
- Type
- Choice
- node_style
- .fmt
- Cell

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 181 edges
2. `Primitive` - 157 edges
3. `App` - 131 edges
4. `Action` - 90 edges
5. `Edit` - 60 edges
6. `Point2` - 33 edges
7. `EditResult` - 32 edges
8. `Roof` - 28 edges
9. `Kind` - 27 edges
10. `panel()` - 26 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `login()` --calls--> `reply()`  [INFERRED]
  crates/api/src/lib.rs → crates/app/src/remote.rs
- `App` --references--> `Net`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/net.rs
- `App` --references--> `Remote`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/remote.rs
- `SceneKey` --references--> `Tags`  [INFERRED]
  crates/app/src/view3d.rs → crates/app/src/building3d.rs

## Import Cycles
- 1-file cycle: `crates/app/src/net.rs -> crates/app/src/net.rs`
- 1-file cycle: `crates/app/src/splash_native.rs -> crates/app/src/splash_native.rs`
- 1-file cycle: `crates/app/src/icons.rs -> crates/app/src/icons.rs`
- 2-file cycle: `crates/osm/src/lib.rs -> crates/osm/src/sync.rs -> crates/osm/src/lib.rs`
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

## Communities (110 total, 23 thin omitted)

### Community 0 - "Ui"
Cohesion: 0.16
Nodes (21): bottom_band(), button_bar(), column(), column_inner(), DISPLAY_ORDER, footer_height(), layers_bar(), panel_body() (+13 more)

### Community 1 - "3D GPU Renderer"
Cohesion: 0.06
Nodes (41): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+33 more)

### Community 2 - "Action Enum"
Cohesion: 0.03
Nodes (69): Action, AddIntersections, AddNode, AddSource, AlignLine, Circle, CircleArc, CloseLayer (+61 more)

### Community 3 - "formats.rs"
Cohesion: 0.11
Nodes (17): add_geometry(), add_node(), add_way(), collect_geometries(), geojson_features(), new_object_meta(), OwnedTags, parse_position() (+9 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.20
Nodes (11): Choice, collect_chunks(), Menu, Group, Item, Separator, parse_dom(), ParseContext (+3 more)

### Community 6 - "Building 3D Panel"
Cohesion: 0.10
Nodes (44): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+36 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.11
Nodes (13): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, login(), MAX_AREA, OSM_CLIENT_ID, pkce_challenge(), pkce_rfc7636_vector(), query_param() (+5 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.08
Nodes (25): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+17 more)

### Community 9 - "validate.rs"
Cohesion: 0.08
Nodes (41): Results, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M, find_crossing_ways(), find_duplicate_nodes() (+33 more)

### Community 10 - "DataSet Index and Lookup"
Cohesion: 0.14
Nodes (7): bbox(), distinct_nodes(), State, Node, Relation, Way, union()

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.12
Nodes (33): courtyard_and_heights(), every_shape_meshes(), corner(), emit(), emit_for_test(), normalize(), onion(), Solid (+25 more)

### Community 13 - "Prim"
Cohesion: 0.09
Nodes (82): distance_to_segment(), Edit, point_in_ring(), Primitive, Node, Relation, Way, Way (+74 more)

### Community 14 - "Network UI"
Cohesion: 0.08
Nodes (20): App, change_counts(), ConflictState, geometry_signature(), Net, NetMessage, Conflict, Downloaded (+12 more)

### Community 15 - "style.rs"
Cohesion: 0.19
Nodes (20): ACTIVE_THEME, background(), carto_way_style(), Cascade, cascade(), CASING, condition_holds(), HOVER (+12 more)

### Community 16 - ".layer"
Cohesion: 0.17
Nodes (3): App, App, panel()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.14
Nodes (23): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+15 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.11
Nodes (15): CachedBuilding, gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE, MAX_PRIMITIVES (+7 more)

### Community 19 - "relations.rs"
Cohesion: 0.19
Nodes (12): message(), prim_icon(), prim_row_label(), selection(), App, bar(), live_members(), new_member() (+4 more)

### Community 20 - "splash.rs"
Cohesion: 0.11
Nodes (22): BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, FOOTER_BG, FOOTER_HEIGHT, HEADER_HEIGHT, ITEM_ICON (+14 more)

### Community 21 - "sync.rs"
Cohesion: 0.10
Nodes (14): Meta, Relation, Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), merge_keeps_local_edits(), MergeReport (+6 more)

### Community 22 - "Map View UI"
Cohesion: 0.14
Nodes (20): attribution(), centroid(), DIRECTION_ARROW_SPACING, extrude_mode(), in_visible_fill(), map_ui(), NODE_PICK_RADIUS, pick() (+12 more)

### Community 23 - "read_osm"
Cohesion: 0.21
Nodes (20): latlon_to_mercator(), merc_roundtrip(), mercator_to_latlon(), Node, osc_and_diff_roundtrip(), small_merge_updates_the_index(), actions_and_escaping(), escape_xml() (+12 more)

### Community 24 - ".layer"
Cohesion: 0.17
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - ".command_palette_ui"
Cohesion: 0.16
Nodes (7): action_icon(), list_row(), Row, Action, Preset, search_window(), group_path()

### Community 26 - "osm/src/lib.rs"
Cohesion: 0.13
Nodes (10): bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, MAX_MERCATOR_LATITUDE, merge_drag(), multipolygon_rings() (+2 more)

### Community 27 - "mesher.rs"
Cohesion: 0.21
Nodes (20): signature(), areas_in(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+12 more)

### Community 28 - "splash_native.rs"
Cohesion: 0.04
Nodes (4): MainWindow, show(), wide(), window_proc()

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
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "solids"
Cohesion: 0.19
Nodes (12): build(), heights(), Hint, hint(), Local, local_for(), mix(), Over (+4 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.20
Nodes (16): spec(), colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS (+8 more)

### Community 37 - "Map2d"
Cohesion: 0.16
Nodes (6): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileBuffers, TileDraw

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "Mode"
Cohesion: 0.25
Nodes (6): Mode, Building, Draw, Extrude, Select, Zoom

### Community 40 - "App"
Cohesion: 0.11
Nodes (9): App, Clip, CustomSourceForm, file_name(), Layer, LoadedFile, PaletteState, time_ago() (+1 more)

### Community 41 - "labels.rs"
Cohesion: 0.16
Nodes (17): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+9 more)

### Community 42 - "Map Drag Modes"
Cohesion: 0.14
Nodes (9): Drag, Extrude, Move, None, Rotate, RubberBand, Scale, ZoomBox (+1 more)

### Community 43 - "rosm"
Cohesion: 0.25
Nodes (8): AI-assisted development, Building and running, Licence, rosm, Third-party content, Translations, Useful options, What it does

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

### Community 49 - "Plan: Performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 50 - "Plan: Core Crates"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 51 - "panels.rs"
Cohesion: 0.13
Nodes (21): icon!, describe(), apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label() (+13 more)

### Community 53 - "crate app (fenêtre, modes, panneaux, style.rs, render.rs)"
Cohesion: 0.15
Nodes (13): Interface au même agencement que JOSM, carto_style.rs (import_carto_style.py, openstreetmap-carto), tools/compare_osm.py (comparaison pixel avec tuiles OSM), crate app (fenêtre, modes, panneaux, style.rs, render.rs), egui, glyphon (cosmic-text), JOSM, josm_style.rs (import_josm_style.py) (+5 more)

### Community 54 - "Plan: Principles"
Cohesion: 0.25
Nodes (5): Sauvegarde automatique et restauration après crash, Imagerie de fond XYZ/TMS avec cache disque, Plan par étapes 0–10, rosm — éditeur OSM en Rust inspiré de JOSM, Zoom par paliers comme JOSM

### Community 56 - "Plan: Upload and API"
Cohesion: 0.33
Nodes (7): Gestion des conflits 409 (mien / leur), crate api (OAuth2, download, upload, conflits), keyring (Credential Manager / Keychain), tools/mock_osm.py (faux serveur OSM local), Upload changeset osmChange, ureq sur threads dédiés, Validation avant upload (osm::validate)

### Community 58 - "Plan: 3D Buildings"
Cohesion: 0.40
Nodes (6): crate b3d (maillage 3D sans GPU), earcutr, josm-3d-buildings plugin, Simple 3D Buildings (toits par minimum de plans), Vue 3D (port de josm-3d-buildings), wgpu (Vulkan Windows / Metal macOS)

### Community 59 - "Workspace Crates"
Cohesion: 0.73
Nodes (6): api, b3d, i18n, osm, presets, rosm

### Community 70 - "remote.rs"
Cohesion: 0.21
Nodes (11): answers_over_http(), ChangesetTags, parse(), parse_object(), parse_objects(), parses_josm_commands(), percent_decode(), PORT (+3 more)

### Community 71 - ".receive"
Cohesion: 0.27
Nodes (5): Args, bench(), main(), parse_args(), START_MAXIMIZED

### Community 72 - "quick.rs"
Cohesion: 0.25
Nodes (13): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+5 more)

### Community 73 - "Tags"
Cohesion: 0.20
Nodes (3): Strings, Symbol, Tags

### Community 74 - "Test"
Cohesion: 0.17
Nodes (16): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+8 more)

### Community 75 - "carto_style.rs"
Cohesion: 0.20
Nodes (11): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, Kind (+3 more)

### Community 76 - "welcome_card"
Cohesion: 0.19
Nodes (11): age_label(), backdrop(), column_heading(), file_name(), folders_are_shortened_in_the_middle(), item(), loading_card(), short_folder() (+3 more)

### Community 77 - "Roof"
Cohesion: 0.12
Nodes (16): SHAPES, Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped (+8 more)

### Community 78 - "Dock"
Cohesion: 0.13
Nodes (11): detached(), Dock, .ALL, Bottom, Float, Left, Right, Separate (+3 more)

### Community 79 - "paint"
Cohesion: 0.18
Nodes (6): button(), button_at(), paint(), paint_with(), count(), detail()

### Community 80 - "Theme"
Cohesion: 0.50
Nodes (4): set_theme(), Theme, Carto, Josm

### Community 82 - "Pos2"
Cohesion: 0.31
Nodes (8): draw_direction_arrows(), draw_plus(), extrude_preview(), overlays(), scale_bar(), segment_ends(), segment_under(), way_screen_points()

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 84 - "paint_text_fit"
Cohesion: 0.29
Nodes (9): body_font(), fit_text(), imagery_row(), layers(), list_row(), paint_text_fit(), paint_visibility_checkbox(), preset_panel() (+1 more)

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "Server"
Cohesion: 0.25
Nodes (7): entry(), forget(), load(), login_rejects_a_wrong_state(), mock_server(), save(), Server

### Community 88 - "screen_rect"
Cohesion: 0.25
Nodes (6): card_rect(), close(), screen_rect(), State, STATE, splash_ui()

### Community 89 - "Ui"
Cohesion: 0.21
Nodes (14): alert(), body(), button(), button_key(), error_line(), footer(), hex_color(), hint() (+6 more)

### Community 90 - "Kind"
Cohesion: 0.20
Nodes (9): Command, Area, Imagery, Import, LoadObjects, Kind, Node, Relation (+1 more)

### Community 91 - "upload"
Cohesion: 0.24
Nodes (10): Conflict, conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Prepared, prepared_sets_changeset(), upload(), upload_errors_are_sorted() (+2 more)

### Community 92 - "fetch"
Cohesion: 0.33
Nodes (8): agent(), download(), fetch(), fetch_objects(), fetch_url(), status_and_body(), success_body(), user_name()

### Community 93 - "tag_cell"
Cohesion: 0.39
Nodes (5): cell_id(), tag_cell(), tag_row(), TagRow, TagsState

### Community 94 - "Remote"
Cohesion: 0.22
Nodes (3): App, App, Remote

### Community 96 - "Target"
Cohesion: 0.18
Nodes (10): josm(), matches_tags(), parses_josm_defaults(), Presets, Target, ClosedWay, Multipolygon, Node (+2 more)

### Community 97 - "download.rs"
Cohesion: 0.23
Nodes (6): App, area_square_degrees(), DownloadDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 99 - "Field"
Cohesion: 0.21
Nodes (11): Field, Check, Combo, Key, Label, Link, Multi, Optional (+3 more)

### Community 100 - "DialogHeader"
Cohesion: 0.52
Nodes (6): DialogHeader, frame(), header(), inside(), modal(), window()

### Community 101 - "Match"
Cohesion: 0.29
Nodes (7): Match, Key, KeyRequired, KeyValue, KeyValueRequired, None, parse_match()

### Community 102 - "tr"
Cohesion: 0.33
Nodes (4): ButtonKind, Danger, Plain, Primary

### Community 104 - "Type"
Cohesion: 0.33
Nodes (6): Type, ClosedWay, Multipolygon, Node, Relation, Way

### Community 105 - "Choice"
Cohesion: 0.40
Nodes (5): Choice, Dismiss, OpenRecent, Recover, Run

### Community 106 - "node_style"
Cohesion: 0.40
Nodes (5): node_style(), NodeStyle, Shape, Circle, Square

## Knowledge Gaps
- **220 isolated node(s):** `LoggedIn`, `Downloaded`, `Uploaded`, `Unknown`, `Mine` (+215 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 559 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `Ui`, `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `validate.rs`, `Prim`, `Network UI`, `.layer`, `relations.rs`, `splash.rs`, `Map View UI`, `.command_palette_ui`, `Keymap`, `View Transform`, `Script Input`, `Map2d`, `Mode`, `Map Drag Modes`, `tools_ui.rs`, `draw_target`, `panels.rs`, `remote.rs`, `.receive`, `welcome_card`, `Dock`, `paint`, `Pos2`, `paint_text_fit`, `.ui`, `screen_rect`, `tag_cell`, `Remote`, `download.rs`, `.run`, `tr`?**
  _High betweenness centrality (0.193) - this node is a cross-community bridge._
- **Are the 43 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 43 INFERRED edges - model-reasoned connections that need verification._
- **What connects `LoggedIn`, `Downloaded`, `Uploaded` to the rest of the system?**
  _220 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.058738738738738736 - nodes in this community are weakly interconnected._
- **Why does `DataSet` connect `formats.rs` to `Building 3D Panel`, `api/src/lib.rs`, `validate.rs`, `DataSet Index and Lookup`, `Prim`, `Network UI`, `style.rs`, `2D Tile Renderer`, `3D Scene Builder`, `relations.rs`, `sync.rs`, `Map View UI`, `read_osm`, `osm/src/lib.rs`, `mesher.rs`, `solids`, `S3DB Tag Parsing`, `App`, `labels.rs`, `draw_target`, `panels.rs`, `Tags`, `Test`, `Pos2`, `upload`, `fetch`, `.run`?**
  _High betweenness centrality (0.189) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Primitive` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Primitive` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.028169014084507043 - nodes in this community are weakly interconnected._