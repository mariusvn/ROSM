# Graph Report - rosm-private-server  (2026-12-22)

## Corpus Check
- 64 files · ~216,757 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 11 file(s) not represented in the graph (top: (none) 6, .osm 2, .hbs 1)

## Summary
- 1913 nodes · 4684 edges · 79 communities (60 shown, 19 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 176 edges (avg confidence: 0.75)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `b9ab19db`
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
- Local
- lean.rs
- Ui
- crate app (fenêtre, modes, panneaux, style.rs, render.rs)
- Face
- roofs.rs
- building3d.rs
- net.rs
- .error
- render.rs
- ToolDialog
- filters.rs
- splash.rs
- french.rs
- src/map.rs
- Filter
- b3d_presets.rs
- edit3d.rs
- b3d/src/lib.rs
- building_3d.rs
- main
- import_josm_style.py
- Keymap
- measurement.rs
- dialogs.rs
- french/main.rs
- MockOsmHandler
- french/map.rs
- TagsState
- PanelId
- viewport
- Gesture
- <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm
- app.rs
- rosm
- french/panels.rs
- DataSet
- Roof
- crate osm (modèle, XML, commandes, undo, index spatial)
- App
- Plan: Principles
- crate api (OAuth2, download, upload, conflits)
- Plan: 3D Buildings
- rosm
- Carto Symbols
- Plan: glam
- Plan: Remote Control
- remote.rs
- paint_text_fit
- polygons.rs
- Ui
- connection.rs
- attributes
- relations.rs
- Map2d
- Point2
- suggestion.yml
- Stroke
- Contributing to rosm
- spec
- Primitive
- quick.rs
- validation.rs
- Cibles chiffrées de performance
- mesher.rs
- src/panels.rs
- notes.rs

## God Nodes (most connected - your core abstractions)
1. `App` - 179 edges
2. `Action` - 119 edges
3. `Point2` - 82 edges
4. `viewport()` - 50 edges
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

## Communities (79 total, 19 thin omitted)

### Community 0 - "style.rs"
Cohesion: 0.05
Nodes (62): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, carto_min_zoom(), carto_oneway_arrows() (+54 more)

### Community 1 - "render3d.rs"
Cohesion: 0.05
Nodes (46): AO_FORMAT, BLUR_WGSL, COLOR_FORMAT, cross(), DEPTH_FORMAT, DEPTH_HELPERS_WGSL, dot(), GpuMesh (+38 more)

### Community 2 - "Action Enum"
Cohesion: 0.02
Nodes (95): Action, AddIntersections, AddNode, AddSource, AlignLine, AlignWayNodes, BuildingShapeCircle, BuildingShapeRectangle (+87 more)

### Community 4 - "presets/src/lib.rs"
Cohesion: 0.06
Nodes (46): Choice, collect_chunks(), Field, Check, Combo, Key, Label, Link (+38 more)

### Community 6 - "imagery_sources.rs"
Cohesion: 0.06
Nodes (30): App, download_text(), ImageryIndex, Failed, Loaded, Loading, NotLoaded, index_keeps_tms_and_mercator_wms_covering_the_point() (+22 more)

### Community 7 - "Local"
Cohesion: 0.21
Nodes (7): metres_value(), NodeBank, Piece, piece_tags(), VolumePlan, write_plan(), Local

### Community 8 - "lean.rs"
Cohesion: 0.12
Nodes (12): draw(), GHOST, height_follows_the_lean_and_refuses_what_goes_across_it(), height_tag(), known_wall_top(), Lean, map_input(), MIN_SHIFT_METRES (+4 more)

### Community 9 - "Ui"
Cohesion: 0.33
Nodes (13): bottom_band(), button_bar(), command_stack(), footer_height(), layers_bar(), list_row(), message(), panel_body() (+5 more)

### Community 10 - "crate app (fenêtre, modes, panneaux, style.rs, render.rs)"
Cohesion: 0.14
Nodes (14): Interface au même agencement que JOSM, carto_style.rs (import_carto_style.py, openstreetmap-carto), tools/compare_osm.py (comparaison pixel avec tuiles OSM), crate app (fenêtre, modes, panneaux, style.rs, render.rs), egui, glyphon (cosmic-text), JOSM, josm_style.rs (import_josm_style.py) (+6 more)

### Community 11 - "Face"
Cohesion: 0.40
Nodes (5): Face, Bottom, Top, Vertex, Wall

### Community 12 - "roofs.rs"
Cohesion: 0.11
Nodes (24): courtyard_and_heights(), hint(), area(), ccw(), centroid(), clip(), convex(), deepest() (+16 more)

### Community 13 - "building3d.rs"
Cohesion: 0.08
Nodes (54): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+46 more)

### Community 14 - "net.rs"
Cohesion: 0.05
Nodes (40): version(), App, change_counts(), changeset_hashtags(), ConflictState, differing_tag_keys(), geometry_signature(), geometry_summary() (+32 more)

### Community 17 - "render.rs"
Cohesion: 0.13
Nodes (27): greyed(), area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox() (+19 more)

### Community 18 - "ToolDialog"
Cohesion: 0.18
Nodes (10): SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords, JoinTags (+2 more)

### Community 19 - "filters.rs"
Cohesion: 0.15
Nodes (14): Active, ACTIVE, ANY_ACTIVE, level_includes(), levels(), levels_and_ranges(), own_visibility(), selectable() (+6 more)

### Community 20 - "splash.rs"
Cohesion: 0.11
Nodes (5): LOGO, Splash, Start, Recover, Run

### Community 22 - "src/map.rs"
Cohesion: 0.08
Nodes (52): attribution(), centroid(), describe(), DIRECTION_ARROW_SPACING, Drag, drag_and_release(), Extrude, Move (+44 more)

### Community 23 - "Filter"
Cohesion: 0.25
Nodes (4): App, Filter, panel(), set()

### Community 26 - "edit3d.rs"
Cohesion: 0.07
Nodes (37): CARVE_COLOUR, CONTEXT_MARGIN_METRES, DEFAULT_CEILING, done_button(), ENVELOPE, ENVELOPE_COLOUR, exit_dialog(), fit() (+29 more)

### Community 27 - "b3d/src/lib.rs"
Cohesion: 0.12
Nodes (18): CachedBuilding, data_signature(), every_shape_meshes(), gabled_roof(), GROUND, ground(), ground_square(), house() (+10 more)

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
Cohesion: 0.05
Nodes (32): App, draw(), GpxLayer, MAX_TRACE_PAGES, osm_data_as_an_overlay(), parse(), Parsed, read() (+24 more)

### Community 38 - "TagsState"
Cohesion: 0.14
Nodes (9): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), row_clicks_select_like_a_list(), tag_cell(), tag_row(), TagRow (+1 more)

### Community 39 - "PanelId"
Cohesion: 0.08
Nodes (27): column(), column_inner(), detached(), DISPLAY_ORDER, Dock, .ALL, Bottom, Float (+19 more)

### Community 41 - "viewport"
Cohesion: 0.25
Nodes (14): a_corner_on_a_wall_edge_belongs_to_the_wall(), floor_at(), height_on_the_vertical(), hover_at(), Projection, snap_on_wall(), snapped_height(), snapped_point() (+6 more)

### Community 42 - "Gesture"
Cohesion: 0.12
Nodes (19): apply(), Effects, Gesture, Footprint, FootprintTop, Height, Vertex, Wall (+11 more)

### Community 43 - "<img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm"
Cohesion: 0.18
Nodes (11): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Making 3D buildings has never been easier, Shared crates, Third-party content (+3 more)

### Community 44 - "app.rs"
Cohesion: 0.06
Nodes (19): Clip, CustomSourceForm, format_coordinate(), Loaded, Data, Gpx, LoadedFile, Mode (+11 more)

### Community 45 - "rosm"
Cohesion: 0.25
Nodes (7): Branches: work on a branch, fast-forward main, Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm, Shared crates: Casing

### Community 47 - "DataSet"
Cohesion: 0.33
Nodes (17): areas_in(), building_relations(), centre(), contains(), footprints(), hidden(), inner(), is_area() (+9 more)

### Community 49 - "Roof"
Cohesion: 0.13
Nodes (15): Roof, Cone, Dome, Flat, Gabled, Gambrel, HalfHipped, Hipped (+7 more)

### Community 50 - "crate osm (modèle, XML, commandes, undo, index spatial)"
Cohesion: 0.22
Nodes (8): crate osm (modèle, XML, commandes, undo, index spatial), crate presets (parseur XML JOSM), Formats ouverts (.osm.gz/bz2/xz, .pbf, GeoJSON), Panneau « Bâtiment 3D », Presets XML JOSM (defaultpresets.xml), quick-xml, rstar (index spatial), Saisie rapide 3D (QuickInput)

### Community 51 - "App"
Cohesion: 0.10
Nodes (7): App, file_name(), Layer, time_ago(), write_atomic(), take_keys(), splash_ui()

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

### Community 70 - "remote.rs"
Cohesion: 0.07
Nodes (27): answers_over_http(), ChangesetTags, Command, Area, Connect, Imagery, Import, LoadObjects (+19 more)

### Community 71 - "paint_text_fit"
Cohesion: 0.20
Nodes (13): body_font(), fit_text(), imagery_row(), layers(), paint_text_fit(), paint_visibility_checkbox(), shown_layer_row(), shown_layers() (+5 more)

### Community 73 - "polygons.rs"
Cohesion: 0.08
Nodes (39): area(), centroid(), difference(), difference_keeps_the_nodes_on_straight_sides(), holes_are_cut_away(), intersection(), overlay(), Point (+31 more)

### Community 74 - "Ui"
Cohesion: 0.16
Nodes (7): action_icon(), list_row(), menu_icon(), Row, Action, Preset, search_window()

### Community 75 - "connection.rs"
Cohesion: 0.05
Nodes (36): App, choices_survive_a_restart(), ConnectionRequest, error_text(), layers_only_take_data_of_their_server(), may_mix(), origin_name(), OSM_CLIENT_ID (+28 more)

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 79 - "relations.rs"
Cohesion: 0.17
Nodes (8): prim_icon(), App, bar(), live_members(), new_member(), panel(), RelationEditor, selected_relation()

### Community 82 - "Map2d"
Cohesion: 0.17
Nodes (4): DEPTH_FORMAT, Map2d, MapCallback, Pipelines

### Community 84 - "Point2"
Cohesion: 0.12
Nodes (38): bounds_2d(), corners_of_the_outline(), coverage(), coverage_and_hatch(), crosses_itself(), crossings(), distance_to_segment(), drawn_ring_refusal() (+30 more)

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 89 - "Stroke"
Cohesion: 0.16
Nodes (12): draw_box(), draw_neighbours(), draw_plan(), draw_snap(), map_neighbours(), SnapKind, Crossing, Direction (+4 more)

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 92 - "spec"
Cohesion: 0.18
Nodes (18): Over, spec(), tag(), colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF (+10 more)

### Community 96 - "Primitive"
Cohesion: 0.13
Nodes (32): a_missed_wall_leaves_no_strip(), adding_keeps_the_empty_space_inside_the_footprint(), area_ways(), build_model(), building(), building_axis(), building_relations(), carving_along_shared_walls_leaves_the_neighbours() (+24 more)

### Community 105 - "quick.rs"
Cohesion: 0.23
Nodes (14): COMPASS_POINTS, expand_hex_colour(), fmt(), FRENCH_SHAPE_WORDS, MATERIAL_WORDS, parse(), parse_colour(), parse_levels() (+6 more)

### Community 109 - "validation.rs"
Cohesion: 0.19
Nodes (5): App, count(), detail(), panel(), Results

### Community 112 - "Cibles chiffrées de performance"
Cohesion: 0.22
Nodes (5): Mode --bench et overlay F12, Cache de maillage par bâtiment, Cibles chiffrées de performance, OAuth 2.0 PKCE avec redirection loopback, Risques (libellés, conflits, macOS, perf, OAuth2)

### Community 113 - "mesher.rs"
Cohesion: 0.18
Nodes (17): Mesh, build(), EDGE, EDGE_SELECTED, emit(), emit_for_test(), heights(), mix() (+9 more)

### Community 117 - "src/panels.rs"
Cohesion: 0.14
Nodes (23): apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), group_path(), kind_count_label() (+15 more)

### Community 123 - "notes.rs"
Cohesion: 0.12
Nodes (15): Note, a_note_read_again_replaces_the_one_held(), action_label(), App, CLOSED_COLOUR, draw(), hover_text(), map_input() (+7 more)

## Knowledge Gaps
- **269 isolated node(s):** `Select`, `Draw`, `Zoom`, `Building`, `Extrude` (+264 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 603 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `App` connect `App` to `style.rs`, `render3d.rs`, `Action Enum`, `.run`, `imagery_sources.rs`, `lean.rs`, `Ui`, `building3d.rs`, `net.rs`, `.error`, `ToolDialog`, `filters.rs`, `splash.rs`, `src/map.rs`, `Filter`, `edit3d.rs`, `Keymap`, `measurement.rs`, `TagsState`, `PanelId`, `viewport`, `Gesture`, `app.rs`, `remote.rs`, `paint_text_fit`, `Ui`, `connection.rs`, `relations.rs`, `Map2d`, `Primitive`, `validation.rs`, `src/panels.rs`, `notes.rs`?**
  _High betweenness centrality (0.462) - this node is a cross-community bridge._
- **Are the 23 inferred relationships involving `App` (e.g. with `Editor` and `ConnectionRequest`) actually correct?**
  _`App` has 23 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Select`, `Draw`, `Zoom` to the rest of the system?**
  _269 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `style.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05016797312430011 - nodes in this community are weakly interconnected._
- **Why does `Action` connect `Action Enum` to `.run`, `.error`, `ToolDialog`, `splash.rs`, `Keymap`, `app.rs`, `App`, `Ui`?**
  _High betweenness centrality (0.096) - this node is a cross-community bridge._
- **Are the 4 inferred relationships involving `viewport()` (e.g. with `metres_value()` and `look_at()`) actually correct?**
  _`viewport()` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Should `render3d.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05378151260504202 - nodes in this community are weakly interconnected._