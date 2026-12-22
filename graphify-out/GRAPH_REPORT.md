# Graph Report - rosm-private-server  (2026-12-22)

## Corpus Check
- 64 files · ~217,224 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: (none) 6, .osm 2, .hbs 1)

## Summary
- 1918 nodes · 4690 edges · 85 communities (67 shown, 18 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 180 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7a20a7bb`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- style.rs
- render3d.rs
- Action Enum
- .run
- presets/src/lib.rs
- compare_osm.py
- imagery_sources.rs
- labels.rs
- lean.rs
- src/panels.rs
- crate app (fenêtre, modes, panneaux, style.rs, render.rs)
- Face
- roofs.rs
- building3d.rs
- net.rs
- gpx.rs
- .error
- render.rs
- ToolDialog
- filters.rs
- splash.rs
- french.rs
- src/map.rs
- download.rs
- b3d_presets.rs
- NetMessage
- edit3d.rs
- b3d/src/lib.rs
- building_3d.rs
- main
- import_josm_style.py
- Keymap
- measurement.rs
- .net_receive
- dialogs.rs
- french/main.rs
- MockOsmHandler
- french/map.rs
- TagsState
- PanelId
- script.rs
- viewport
- Gesture
- <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm
- Mode
- rosm
- french/panels.rs
- DataSet
- carto_style.rs
- Roof
- crate osm (modèle, XML, commandes, undo, index spatial)
- App
- VolumeOp
- Plan: Principles
- preview.rs
- crate api (OAuth2, download, upload, conflits)
- Stroke
- Plan: 3D Buildings
- rosm
- map_input
- Carto Symbols
- Plan: glam
- Plan: Remote Control
- remote.rs
- ShownLayerClick
- polygons.rs
- connection.rs
- attributes
- relations.rs
- Map2d
- Point2
- suggestion.yml
- SnapKind
- Contributing to rosm
- spec
- Primitive
- quick.rs
- validation.rs
- Cibles chiffrées de performance
- preset_form
- notes.rs

## God Nodes (most connected - your core abstractions)
1. `App` - 179 edges
2. `Action` - 119 edges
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

## Communities (85 total, 18 thin omitted)

### Community 0 - "style.rs"
Cohesion: 0.12
Nodes (27): ACTIVE_THEME, carto_way_style(), Cascade, cascade(), CASING, chosen_theme(), josm_way_style(), kv_style() (+19 more)

### Community 1 - "render3d.rs"
Cohesion: 0.05
Nodes (46): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+38 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (95): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+87 more)

### Community 3 - ".run"
Cohesion: 0.15
Nodes (6): clipboard_tags(), targets(), App, App, Failed, App

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "imagery_sources.rs"
Cohesion: 0.06
Nodes (30): App, download_text(), ImageryIndex, Failed, Loaded, Loading, NotLoaded, index_keeps_tms_and_mercator_wms_covering_the_point() (+22 more)

### Community 7 - "labels.rs"
Cohesion: 0.16
Nodes (17): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+9 more)

### Community 8 - "lean.rs"
Cohesion: 0.14
Nodes (11): draw(), GHOST, height_follows_the_lean_and_refuses_what_goes_across_it(), height_tag(), known_wall_top(), Lean, MIN_SHIFT_METRES, Picking (+3 more)

### Community 9 - "src/panels.rs"
Cohesion: 0.15
Nodes (30): body_font(), bottom_band(), button_bar(), column(), column_inner(), command_stack(), fit_text(), footer_height() (+22 more)

### Community 10 - "crate app (fenêtre, modes, panneaux, style.rs, render.rs)"
Cohesion: 0.14
Nodes (14): Interface au même agencement que JOSM, carto_style.rs (import_carto_style.py, openstreetmap-carto), tools/compare_osm.py (comparaison pixel avec tuiles OSM), crate app (fenêtre, modes, panneaux, style.rs, render.rs), egui, glyphon (cosmic-text), JOSM, josm_style.rs (import_josm_style.py) (+6 more)

### Community 11 - "Face"
Cohesion: 0.33
Nodes (6): Face, Bottom, Top, Vertex, Wall, Hover

### Community 12 - "roofs.rs"
Cohesion: 0.10
Nodes (34): LEFT, LEFT_HALF, corner(), emit(), emit_for_test(), normalize(), onion(), outline() (+26 more)

### Community 13 - "building3d.rs"
Cohesion: 0.08
Nodes (53): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+45 more)

### Community 14 - "net.rs"
Cohesion: 0.08
Nodes (21): change_counts(), changeset_hashtags(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary(), hashtags_come_from_the_field_and_the_comment(), Net (+13 more)

### Community 15 - "gpx.rs"
Cohesion: 0.14
Nodes (10): App, draw(), GpxLayer, MAX_TRACE_PAGES, osm_data_as_an_overlay(), parse(), Parsed, read() (+2 more)

### Community 17 - "render.rs"
Cohesion: 0.13
Nodes (25): greyed(), area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox() (+17 more)

### Community 18 - "ToolDialog"
Cohesion: 0.10
Nodes (11): parse_coords(), SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords (+3 more)

### Community 19 - "filters.rs"
Cohesion: 0.11
Nodes (18): Active, ACTIVE, ANY_ACTIVE, App, Filter, level_includes(), levels(), levels_and_ranges() (+10 more)

### Community 20 - "splash.rs"
Cohesion: 0.11
Nodes (6): LOGO, Splash, splash_ui(), Start, Recover, Run

### Community 22 - "src/map.rs"
Cohesion: 0.08
Nodes (52): attribution(), centroid(), describe(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move (+44 more)

### Community 23 - "download.rs"
Cohesion: 0.15
Nodes (7): App, area_square_degrees(), DownloadDialog, DownloadObjectDialog, map(), mercator_to_wgs84(), wgs84_to_mercator()

### Community 25 - "NetMessage"
Cohesion: 0.11
Nodes (18): version(), history_changes(), history_lists_what_changed(), HistoryWindow, NetMessage, Downloaded, GpsTraces, History (+10 more)

### Community 26 - "edit3d.rs"
Cohesion: 0.05
Nodes (42): CARVE_COLOUR, CONTEXT_MARGIN_METRES, coverage_and_hatch(), crosses_itself(), crossings(), DEFAULT_CEILING, drawn_ring_refusal(), ENVELOPE (+34 more)

### Community 27 - "b3d/src/lib.rs"
Cohesion: 0.10
Nodes (21): scene_heights(), CachedBuilding, courtyard_and_heights(), data_signature(), every_shape_meshes(), gabled_roof(), GROUND, ground() (+13 more)

### Community 29 - "main"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "measurement.rs"
Cohesion: 0.15
Nodes (15): a_100_metre_square_measures_400_m_and_10000_m2(), App, AREA_EARTH_RADIUS, area_text(), distance(), distance_text(), draw_path(), EARTH_RADIUS (+7 more)

### Community 33 - ".net_receive"
Cohesion: 0.22
Nodes (5): Note, a_note_read_again_replaces_the_one_held(), App, Notes, position()

### Community 38 - "TagsState"
Cohesion: 0.11
Nodes (16): apply_changes(), build_tag_vocabulary(), cell_id(), complete(), CompletionKeys, completions(), down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list() (+8 more)

### Community 39 - "PanelId"
Cohesion: 0.08
Nodes (23): detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float, Left, Right (+15 more)

### Community 40 - "script.rs"
Cohesion: 0.17
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 41 - "viewport"
Cohesion: 0.24
Nodes (15): a_corner_on_a_wall_edge_belongs_to_the_wall(), draw_snap(), floor_at(), height_on_the_vertical(), hover_at(), Projection, snap_on_wall(), snapped_height() (+7 more)

### Community 42 - "Gesture"
Cohesion: 0.17
Nodes (12): Effects, Gesture, Footprint, FootprintTop, Height, Vertex, Wall, WallDepth (+4 more)

### Community 43 - "<img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm"
Cohesion: 0.18
Nodes (11): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Making 3D buildings has never been easier, Shared crates, Third-party content (+3 more)

### Community 44 - "Mode"
Cohesion: 0.20
Nodes (10): Mode, Building, BuildingPart, Draw, Extrude, ImproveWay, Lasso, Measure (+2 more)

### Community 45 - "rosm"
Cohesion: 0.25
Nodes (7): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm, Shared crates: Casing

### Community 47 - "DataSet"
Cohesion: 0.22
Nodes (29): areas_in(), build(), building_relations(), centre(), contains(), EDGE, EDGE_SELECTED, footprints() (+21 more)

### Community 48 - "carto_style.rs"
Cohesion: 0.24
Nodes (10): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, Cond, condition_holds() (+2 more)

### Community 49 - "Roof"
Cohesion: 0.13
Nodes (15): Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped, Hipped (+7 more)

### Community 50 - "crate osm (modèle, XML, commandes, undo, index spatial)"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 51 - "App"
Cohesion: 0.06
Nodes (21): action_icon(), App, Clip, CustomSourceForm, file_name(), format_coordinate(), list_row(), Loaded (+13 more)

### Community 53 - "VolumeOp"
Cohesion: 0.21
Nodes (9): done_button(), map_slot(), status_box(), toolbar(), VolumeOp, Add, Carve, Fill (+1 more)

### Community 54 - "Plan: Principles"
Cohesion: 0.25
Nodes (5): Sauvegarde automatique et restauration après crash, Imagerie de fond XYZ/TMS avec cache disque, Plan par étapes 0–10, rosm — éditeur OSM en Rust inspiré de JOSM, Zoom par paliers comme JOSM

### Community 55 - "preview.rs"
Cohesion: 0.25
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

### Community 56 - "crate api (OAuth2, download, upload, conflits)"
Cohesion: 0.33
Nodes (7): Gestion des conflits 409 (mien / leur), crate api (OAuth2, download, upload, conflits), keyring (Credential Manager / Keychain), tools/mock_osm.py (faux serveur OSM local), Upload changeset osmChange, ureq sur threads dédiés, Validation avant upload (osm::validate)

### Community 57 - "Stroke"
Cohesion: 0.43
Nodes (4): draw_box(), draw_neighbours(), draw_plan(), map_neighbours()

### Community 58 - "Plan: 3D Buildings"
Cohesion: 0.50
Nodes (5): crate b3d (maillage 3D sans GPU), earcutr, josm-3d-buildings plugin, Simple 3D Buildings (toits par minimum de plans), Vue 3D (port de josm-3d-buildings)

### Community 59 - "rosm"
Cohesion: 0.67
Nodes (3): b3d, presets, rosm

### Community 70 - "remote.rs"
Cohesion: 0.06
Nodes (34): App, Section, .ALL, Connection, General, Imagery, Map, answers_over_http() (+26 more)

### Community 71 - "ShownLayerClick"
Cohesion: 0.50
Nodes (4): ShownLayerClick, Name, Remove, Visibility

### Community 73 - "polygons.rs"
Cohesion: 0.07
Nodes (39): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+31 more)

### Community 75 - "connection.rs"
Cohesion: 0.11
Nodes (23): App, choices_survive_a_restart(), ConnectionRequest, error_text(), is_openstreetmap(), layers_only_take_data_of_their_server(), mark_once_mixed(), may_mix() (+15 more)

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 79 - "relations.rs"
Cohesion: 0.16
Nodes (7): App, bar(), live_members(), new_member(), panel(), RelationEditor, selected_relation()

### Community 82 - "Map2d"
Cohesion: 0.12
Nodes (6): DEPTH_FORMAT, Map2d, MapCallback, Pipelines, TileBuffers, TileDraw

### Community 84 - "Point2"
Cohesion: 0.14
Nodes (25): bounds_2d(), corners_of_the_outline(), coverage(), distance_to_segment(), exit_issues(), frame_box(), in_footprints(), in_or_on_footprints() (+17 more)

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 89 - "SnapKind"
Cohesion: 0.25
Nodes (7): SnapKind, Crossing, Direction, Edge, FirstCorner, Free, Midpoint

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 92 - "spec"
Cohesion: 0.17
Nodes (15): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+7 more)

### Community 96 - "Primitive"
Cohesion: 0.12
Nodes (40): a_missed_wall_leaves_no_strip(), adding_keeps_the_empty_space_inside_the_footprint(), apply(), area_ways(), build_model(), building(), building_axis(), building_relations() (+32 more)

### Community 105 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 109 - "validation.rs"
Cohesion: 0.21
Nodes (5): App, count(), detail(), panel(), Results

### Community 112 - "Cibles chiffrées de performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 117 - "preset_form"
Cohesion: 0.21
Nodes (11): common_tag_value(), current_preset(), kind_count_label(), kind_with_id_label(), preset_form(), prim_icon(), prim_row_label(), selection_count_label() (+3 more)

### Community 123 - "notes.rs"
Cohesion: 0.13
Nodes (10): action_label(), CLOSED_COLOUR, draw(), hover_text(), map_input(), MARKER_RADIUS, NewNote, Placing (+2 more)

## Knowledge Gaps
- **268 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+263 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 606 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `render3d.rs`, `Action Enum`, `.run`, `imagery_sources.rs`, `labels.rs`, `lean.rs`, `src/panels.rs`, `building3d.rs`, `net.rs`, `gpx.rs`, `.error`, `ToolDialog`, `filters.rs`, `splash.rs`, `src/map.rs`, `download.rs`, `NetMessage`, `edit3d.rs`, `Keymap`, `measurement.rs`, `.net_receive`, `TagsState`, `PanelId`, `script.rs`, `viewport`, `Mode`, `VolumeOp`, `map_input`, `remote.rs`, `connection.rs`, `relations.rs`, `Map2d`, `Primitive`, `validation.rs`, `preset_form`, `notes.rs`?**
  _High betweenness centrality (0.393) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `App` (e.g. with `Editor` and `ConnectionRequest`) actually correct?**
  _`App` has 24 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _268 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `style.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12380952380952381 - nodes in this community are weakly interconnected._
- **Why does `Plan` connect `roofs.rs` to `DataSet`, `Roof`, `Plan: Principles`?**
  _High betweenness centrality (0.070) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `viewport()` (e.g. with `metres_value()` and `look_at()`) actually correct?**
  _`viewport()` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Should `render3d.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05378151260504202 - nodes in this community are weakly interconnected._