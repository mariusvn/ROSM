# Graph Report - rosm  (2026-12-23)

## Corpus Check
- 65 files · ~220,228 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 1977 nodes · 4836 edges · 87 communities (70 shown, 17 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 197 edges (avg confidence: 0.76)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `37631231`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- script.rs
- render3d.rs
- Action Enum
- .run
- presets/src/lib.rs
- compare_osm.py
- .update_index
- style.rs
- render.rs
- Mode
- crate app (fenêtre, modes, panneaux, style.rs, render.rs)
- Face
- Point2
- building3d.rs
- net.rs
- .paint
- .layer
- tessellate
- tools_ui.rs
- filters.rs
- splash.rs
- french.rs
- map.rs
- ShownLayerClick
- b3d_presets.rs
- .layer
- edit3d.rs
- b3d/src/lib.rs
- building_3d.rs
- rosm
- import_josm_style.py
- Keymap
- measurement.rs
- .net_receive
- dialogs.rs
- french/main.rs
- labels.rs
- french/map.rs
- TagsState
- App
- MapCallback
- viewport
- Gesture
- rosm
- Mode
- rosm
- french/panels.rs
- mesher.rs
- Filter
- Roof
- crate osm (modèle, XML, commandes, undo, index spatial)
- .ui
- Plan: Principles
- crate api (OAuth2, download, upload, conflits)
- Plan: 3D Buildings
- rosm
- .run
- Ui
- Carto Symbols
- Plan: glam
- Plan: Remote Control
- Mesh
- Field
- presets/src/lib.rs
- Kind
- Match
- polygons.rs
- download.rs
- attributes
- Item
- relations.rs
- Map2d
- viewport
- suggestion.yml
- Stroke
- Plan
- spec
- Primitive
- quick.rs
- validation.rs
- Cibles chiffrées de performance
- panels.rs
- notes.rs

## God Nodes (most connected - your core abstractions)
1. `App` - 181 edges
2. `Action` - 120 edges
3. `Point2` - 82 edges
4. `viewport()` - 49 edges
5. `panel()` - 31 edges
6. `Model` - 30 edges
7. `Roof` - 28 edges
8. `PanelId` - 27 edges
9. `map_ui()` - 27 edges
10. `NetMessage` - 25 edges

## Surprising Connections (you probably didn't know these)
- `parse()` --references--> `url`  [INFERRED]
  crates/app/src/remote.rs → .github/ISSUE_TEMPLATE/config.yml
- `rounding_leaves_no_needles_on_shared_sides()` --references--> `on`  [INFERRED]
  crates/app/src/polygons.rs → .github/workflows/ci.yml
- `App` --references--> `DownloadObjectDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `draw()` --references--> `Layer`  [INFERRED]
  crates/app/src/labels.rs → crates/app/src/app.rs

## Import Cycles
- 1-file cycle: `crates/app/src/panels.rs -> crates/app/src/panels.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/app.rs`
- 2-file cycle: `crates/app/src/connection.rs -> crates/app/src/net.rs -> crates/app/src/connection.rs`
- 3-file cycle: `crates/app/src/app.rs -> crates/app/src/panels.rs -> crates/app/src/map.rs -> crates/app/src/app.rs`
- 3-file cycle: `crates/b3d/src/lib.rs -> crates/b3d/src/roofs.rs -> crates/b3d/src/s3db.rs -> crates/b3d/src/lib.rs`

## Hyperedges (group relationships)
- **Comment tenir les cibles de performance** — plan_cibles_performance, plan_stockage_compact, plan_rendu_par_tuiles, plan_threads_de_travail, plan_rendu_a_la_demande [EXTRACTED 1.00]
- **Crates du workspace rosm** — plan_crate_osm, plan_crate_presets, plan_crate_app, plan_crate_api, plan_crate_b3d [EXTRACTED 1.00]
- **Flux d'envoi sûr vers l'API OSM** — plan_oauth2_pkce, plan_validation, plan_upload_changeset, plan_conflits_409, plan_command_pattern [INFERRED 0.85]

## Communities (87 total, 17 thin omitted)

### Community 0 - "script.rs"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 1 - "render3d.rs"
Cohesion: 0.05
Nodes (46): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+38 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (95): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+87 more)

### Community 3 - ".run"
Cohesion: 0.14
Nodes (10): App, area_square_degrees(), map(), mercator_to_wgs84(), App, Failed, App, Kind (+2 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.25
Nodes (10): Choice, collect_chunks(), Menu, Group, Item, Separator, ParseContext, ParseContext<'a> (+2 more)

### Community 6 - ".update_index"
Cohesion: 0.10
Nodes (22): App, download_text(), ImageryIndex, Failed, Loaded, Loading, NotLoaded, index_keeps_tms_and_mercator_wms_covering_the_point() (+14 more)

### Community 7 - "style.rs"
Cohesion: 0.05
Nodes (59): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, carto_min_zoom(), carto_oneway_arrows() (+51 more)

### Community 8 - "render.rs"
Cohesion: 0.19
Nodes (13): area_geometry(), AreaVertex, carto_depth(), DEPTH_ID_STEP, depth_of(), LineInstance, MarkerInstance, PARTIAL_FILL_BAND_POINTS (+5 more)

### Community 9 - "Mode"
Cohesion: 0.20
Nodes (10): Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso, Measure (+2 more)

### Community 10 - "crate app (fenêtre, modes, panneaux, style.rs, render.rs)"
Cohesion: 0.14
Nodes (14): Interface au même agencement que JOSM, carto_style.rs (import_carto_style.py, openstreetmap-carto), tools/compare_osm.py (comparaison pixel avec tuiles OSM), crate app (fenêtre, modes, panneaux, style.rs, render.rs), egui, glyphon (cosmic-text), JOSM, josm_style.rs (import_josm_style.py) (+6 more)

### Community 11 - "Face"
Cohesion: 0.40
Nodes (5): Face, Bottom, Top, Vertex, Wall

### Community 12 - "Point2"
Cohesion: 0.11
Nodes (24): courtyard_and_heights(), area(), ccw(), centroid(), clip(), convex(), deepest(), dist2() (+16 more)

### Community 13 - "building3d.rs"
Cohesion: 0.08
Nodes (54): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+46 more)

### Community 14 - "net.rs"
Cohesion: 0.06
Nodes (36): a_server_that_has_not_answered_does_not_close_a_layer_to_itself(), change_counts(), changeset_hashtags(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), hashtags_come_from_the_field_and_the_comment() (+28 more)

### Community 15 - ".paint"
Cohesion: 0.13
Nodes (10): App, draw(), GpxLayer, MAX_TRACE_PAGES, osm_data_as_an_overlay(), parse(), Parsed, read() (+2 more)

### Community 17 - "tessellate"
Cohesion: 0.23
Nodes (11): greyed(), version(), bench_tessellate(), extend_bbox(), filtered_style(), is_filled_multipolygon(), LayerGpu, relation_bbox() (+3 more)

### Community 18 - "tools_ui.rs"
Cohesion: 0.11
Nodes (11): parse_coords(), SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords (+3 more)

### Community 19 - "filters.rs"
Cohesion: 0.15
Nodes (14): Active, ACTIVE, ANY_ACTIVE, level_includes(), levels(), levels_and_ranges(), own_visibility(), selectable() (+6 more)

### Community 20 - "splash.rs"
Cohesion: 0.11
Nodes (6): LOGO, Splash, splash_ui(), Start, Recover, Run

### Community 22 - "map.rs"
Cohesion: 0.08
Nodes (51): attribution(), centroid(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move, None (+43 more)

### Community 23 - "ShownLayerClick"
Cohesion: 0.29
Nodes (4): bookmarks_to_string(), DownloadDialog, DownloadObjectDialog, wgs84_to_mercator()

### Community 25 - ".layer"
Cohesion: 0.11
Nodes (4): file_name(), Layer, search_window(), write_atomic()

### Community 26 - "edit3d.rs"
Cohesion: 0.06
Nodes (38): CARVE_COLOUR, CONTEXT_MARGIN_METRES, DEFAULT_CEILING, done_button(), ENVELOPE, ENVELOPE_COLOUR, exit_dialog(), fit() (+30 more)

### Community 27 - "b3d/src/lib.rs"
Cohesion: 0.14
Nodes (14): CachedBuilding, gabled_roof(), GROUND, ground(), ground_square(), house(), is_selected(), LINE_STRIDE (+6 more)

### Community 29 - "rosm"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "measurement.rs"
Cohesion: 0.06
Nodes (27): draw(), GHOST, height_follows_the_lean_and_refuses_what_goes_across_it(), height_tag(), known_wall_top(), Lean, map_input(), MIN_SHIFT_METRES (+19 more)

### Community 33 - ".net_receive"
Cohesion: 0.21
Nodes (5): Note, a_note_read_again_replaces_the_one_held(), App, Notes, position()

### Community 38 - "TagsState"
Cohesion: 0.11
Nodes (17): apply_changes(), cell_id(), complete(), CompletionKeys, completions(), down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), tag_cell() (+9 more)

### Community 39 - "App"
Cohesion: 0.08
Nodes (24): detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left, Right (+16 more)

### Community 40 - "MapCallback"
Cohesion: 0.22
Nodes (4): MapCallback, Tile, TileBuffers, TileDraw

### Community 41 - "viewport"
Cohesion: 0.22
Nodes (16): a_corner_on_a_wall_edge_belongs_to_the_wall(), floor_at(), height_on_the_vertical(), hover_at(), Projection, scene_heights(), snap_on_wall(), snapped_height() (+8 more)

### Community 42 - "Gesture"
Cohesion: 0.08
Nodes (28): apply(), Effects, Gesture, Footprint, FootprintTop, Height, Vertex, Wall (+20 more)

### Community 43 - "rosm"
Cohesion: 0.18
Nodes (11): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Making 3D buildings has never been easier, Shared crates, Third-party content (+3 more)

### Community 44 - "Mode"
Cohesion: 0.13
Nodes (9): bookmarks_from_string(), Args, bench(), logical_position(), main(), parse_args(), saved_maximized_inner_position(), START_MAXIMIZED (+1 more)

### Community 45 - "rosm"
Cohesion: 0.25
Nodes (7): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm, Shared crates: Casing

### Community 47 - "mesher.rs"
Cohesion: 0.19
Nodes (31): data_signature(), areas_in(), build(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED (+23 more)

### Community 48 - "Filter"
Cohesion: 0.25
Nodes (4): App, Filter, panel(), set()

### Community 49 - "Roof"
Cohesion: 0.13
Nodes (15): Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped, Hipped (+7 more)

### Community 50 - "crate osm (modèle, XML, commandes, undo, index spatial)"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 51 - ".ui"
Cohesion: 0.07
Nodes (17): action_icon(), App, Clip, CustomSourceForm, format_coordinate(), list_row(), Loaded, Data (+9 more)

### Community 54 - "Plan: Principles"
Cohesion: 0.25
Nodes (5): Sauvegarde automatique et restauration après crash, Imagerie de fond XYZ/TMS avec cache disque, Plan par étapes 0–10, rosm — éditeur OSM en Rust inspiré de JOSM, Zoom par paliers comme JOSM

### Community 56 - "crate api (OAuth2, download, upload, conflits)"
Cohesion: 0.33
Nodes (7): Gestion des conflits 409 (mien / leur), crate api (OAuth2, download, upload, conflits), keyring (Credential Manager / Keychain), tools/mock_osm.py (faux serveur OSM local), Upload changeset osmChange, ureq sur threads dédiés, Validation avant upload (osm::validate)

### Community 58 - "Plan: 3D Buildings"
Cohesion: 0.50
Nodes (5): crate b3d (maillage 3D sans GPU), earcutr, josm-3d-buildings plugin, Simple 3D Buildings (toits par minimum de plans), Vue 3D (port de josm-3d-buildings)

### Community 59 - "rosm"
Cohesion: 0.67
Nodes (3): b3d, presets, rosm

### Community 60 - ".run"
Cohesion: 0.18
Nodes (3): clipboard_tags(), App, App

### Community 61 - "Ui"
Cohesion: 0.17
Nodes (25): body_font(), bottom_band(), button_bar(), column(), column_inner(), command_stack(), fit_text(), footer_height() (+17 more)

### Community 65 - "Mesh"
Cohesion: 0.23
Nodes (9): every_shape_meshes(), Mesh, corner(), emit(), emit_for_test(), normalize(), onion(), outline() (+1 more)

### Community 67 - "Field"
Cohesion: 0.21
Nodes (11): Field, Check, Combo, Key, Label, Link, Multi, Optional (+3 more)

### Community 68 - "presets/src/lib.rs"
Cohesion: 0.19
Nodes (11): josm(), matches_tags(), parse_dom(), parses_josm_defaults(), Presets, Target, ClosedWay, Multipolygon (+3 more)

### Community 70 - "Kind"
Cohesion: 0.06
Nodes (35): App, Section, .ALL, Connection, General, Imagery, Map, answers_over_http() (+27 more)

### Community 72 - "Match"
Cohesion: 0.29
Nodes (7): Match, Key, KeyRequired, KeyValue, KeyValueRequired, None, parse_match()

### Community 73 - "polygons.rs"
Cohesion: 0.06
Nodes (48): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+40 more)

### Community 75 - "download.rs"
Cohesion: 0.05
Nodes (46): landleft(), Settings, TestApp, a_file_does_not_change_the_server(), a_layer_belongs_to_the_private_server_from_its_first_edit_there(), a_private_server_is_named_when_downloading_and_uploading(), a_request_does_nothing_without_a_click_and_lasts_until_rosm_closes(), an_unusable_private_server_is_announced() (+38 more)

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 77 - "Item"
Cohesion: 0.20
Nodes (7): Item, Type, ClosedWay, Multipolygon, Node, Relation, Way

### Community 79 - "relations.rs"
Cohesion: 0.20
Nodes (6): bar(), live_members(), new_member(), panel(), RelationEditor, selected_relation()

### Community 82 - "Map2d"
Cohesion: 0.18
Nodes (4): DEPTH_FORMAT, Map2d, Pipelines, tile_origin()

### Community 84 - "viewport"
Cohesion: 0.13
Nodes (35): bounds_2d(), building_axis(), corners_of_the_outline(), coverage(), coverage_and_hatch(), crosses_itself(), crossings(), distance_to_segment() (+27 more)

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 89 - "Stroke"
Cohesion: 0.16
Nodes (12): draw_box(), draw_neighbours(), draw_plan(), draw_snap(), map_neighbours(), SnapKind, Crossing, Direction (+4 more)

### Community 90 - "Plan"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 92 - "spec"
Cohesion: 0.20
Nodes (16): spec(), colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS (+8 more)

### Community 96 - "Primitive"
Cohesion: 0.12
Nodes (31): a_missed_wall_leaves_no_strip(), adding_keeps_the_empty_space_inside_the_footprint(), area_ways(), build_model(), building(), building_relations(), carving_along_shared_walls_leaves_the_neighbours(), carving_an_arcade() (+23 more)

### Community 105 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 109 - "validation.rs"
Cohesion: 0.21
Nodes (5): App, count(), detail(), panel(), Results

### Community 112 - "Cibles chiffrées de performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 117 - "panels.rs"
Cohesion: 0.13
Nodes (20): describe(), build_tag_vocabulary(), common_tag_value(), current_preset(), form_label(), kind_count_label(), kind_with_id_label(), MAP_IN_VIEW3D_PLACE (+12 more)

### Community 123 - "notes.rs"
Cohesion: 0.13
Nodes (10): action_label(), CLOSED_COLOUR, draw(), hover_text(), map_input(), MARKER_RADIUS, NewNote, Placing (+2 more)

## Knowledge Gaps
- **268 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+263 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 617 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `.ui` to `script.rs`, `render3d.rs`, `Action Enum`, `.update_index`, `style.rs`, `Mode`, `building3d.rs`, `net.rs`, `.paint`, `.layer`, `tools_ui.rs`, `filters.rs`, `splash.rs`, `map.rs`, `ShownLayerClick`, `.layer`, `edit3d.rs`, `Keymap`, `measurement.rs`, `.net_receive`, `TagsState`, `App`, `viewport`, `Gesture`, `Mode`, `Filter`, `.run`, `Ui`, `Kind`, `download.rs`, `relations.rs`, `Map2d`, `Primitive`, `validation.rs`, `panels.rs`, `notes.rs`?**
  _High betweenness centrality (0.447) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `App` (e.g. with `Editor` and `ConnectionRequest`) actually correct?**
  _`App` has 24 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _268 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `render3d.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05378151260504202 - nodes in this community are weakly interconnected._
- **Why does `Action` connect `Action Enum` to `.layer`, `tools_ui.rs`, `splash.rs`, `.layer`, `Keymap`, `.ui`, `.run`, `download.rs`?**
  _High betweenness centrality (0.084) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `viewport()` (e.g. with `metres_value()` and `look_at()`) actually correct?**
  _`viewport()` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.020618556701030927 - nodes in this community are weakly interconnected._