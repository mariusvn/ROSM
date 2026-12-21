# Graph Report - rosm  (2026-12-21)

## Corpus Check
- 78 files · ~205,937 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: (none) 5, .osm 2, .hbs 1)

## Summary
- 1997 nodes · 4814 edges · 106 communities (83 shown, 23 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 353 edges (avg confidence: 0.69)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `432927f9`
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
- .update
- UI Theme
- Point2
- Edit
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
- App
- rosm
- import_josm_style.py
- Keymap
- preview.rs
- Script Input
- review.rs
- S3DB Tag Parsing
- labels.rs
- Map2d
- CI Workflow
- Dock
- Server
- labels.rs
- .run
- rosm
- tools_ui.rs
- rosm
- dialog.rs
- OpenPrimitive
- tr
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
- Tags
- Test
- download.rs
- attributes
- osm/src/lib.rs
- relations.rs
- upload
- paint_text_fit
- Mode
- Language
- rasterize
- suggestion.yml
- node_style
- screen_rect
- Contributing to rosm
- fetch
- hex_color
- contact_links
- icons.rs
- .relation_editor_ui
- MainWindow
- Ui
- window_proc
- Kind
- two_node_way
- PanelId
- Remote
- Mesh
- TagsState
- MapCallback
- row
- Cell
- Theme

## God Nodes (most connected - your core abstractions)
1. `DataSet` - 187 edges
2. `Primitive` - 157 edges
3. `App` - 131 edges
4. `Action` - 91 edges
5. `Edit` - 63 edges
6. `Point2` - 33 edges
7. `EditResult` - 32 edges
8. `Kind` - 30 edges
9. `Roof` - 28 edges
10. `read_osm()` - 28 edges

## Surprising Connections (you probably didn't know these)
- `App` --references--> `RelationEditor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/relations.rs
- `select_mode()` --calls--> `inside()`  [INFERRED]
  crates/app/src/map.rs → crates/app/src/dialog.rs
- `draw()` --calls--> `way_screen_points()`  [INFERRED]
  crates/app/src/labels.rs → crates/app/src/map.rs
- `App` --references--> `Editor`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/building3d.rs
- `App` --references--> `DownloadDialog`  [INFERRED]
  crates/app/src/app.rs → crates/app/src/download.rs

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

## Communities (106 total, 23 thin omitted)

### Community 0 - "Ui"
Cohesion: 0.32
Nodes (9): bottom_band(), button_bar(), drop_overlay(), layers_bar(), panel_body(), panel_footer(), tags_bar(), title_strip() (+1 more)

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
Cohesion: 0.05
Nodes (75): angle_difference(), appearance_row(), COMMON_SHAPE_COUNT, direction_compass(), direction_tag_value(), Editor, FieldInput, Commit (+67 more)

### Community 7 - "api/src/lib.rs"
Cohesion: 0.10
Nodes (17): CALLBACK_PAGE_HEADER, CHANGESET_PLACEHOLDER, login(), login_rejects_a_wrong_state(), MAX_AREA, mock_server(), OSM_CLIENT_ID, pkce_challenge() (+9 more)

### Community 8 - "Imagery Tiles"
Cohesion: 0.06
Nodes (32): builtin(), CACHE_MAX_AGE, decode_and_cache(), decode_tile(), fetch_tile(), Fetched, Error, Image (+24 more)

### Community 9 - "validate.rs"
Cohesion: 0.07
Nodes (44): count(), detail(), Results, mercator_scale_factor(), changed_scope(), dataset_from_xml(), distance_metres(), DUPLICATE_M (+36 more)

### Community 10 - ".update"
Cohesion: 0.15
Nodes (9): distinct_nodes(), Member, Meta, Node, Relation, State, Node, Relation (+1 more)

### Community 11 - "UI Theme"
Cohesion: 0.08
Nodes (35): ACCENT, APP_BG, apply(), BAR, BORDER, DISABLED, ERROR, FIELD (+27 more)

### Community 12 - "Point2"
Cohesion: 0.14
Nodes (25): area(), ccw(), centroid(), clip(), contains(), convex(), deepest(), dist2() (+17 more)

### Community 13 - "Edit"
Cohesion: 0.07
Nodes (90): new_member(), distance_to_segment(), Edit, point_in_ring(), Primitive, Node, Relation, Way (+82 more)

### Community 14 - "Network UI"
Cohesion: 0.08
Nodes (23): App, change_counts(), ConflictState, geometry_signature(), Net, NetMessage, Conflict, Downloaded (+15 more)

### Community 15 - "App"
Cohesion: 0.11
Nodes (9): App, Clip, CustomSourceForm, file_name(), Layer, LoadedFile, PaletteState, time_ago() (+1 more)

### Community 16 - ".layer"
Cohesion: 0.14
Nodes (3): App, App, panel()

### Community 17 - "2D Tile Renderer"
Cohesion: 0.13
Nodes (23): area_geometry(), AreaVertex, bench_tessellate(), carto_depth(), DEPTH_ID_STEP, depth_of(), extend_bbox(), is_filled_multipolygon() (+15 more)

### Community 18 - "3D Scene Builder"
Cohesion: 0.12
Nodes (17): CachedBuilding, courtyard_and_heights(), gabled_roof(), GROUND, ground(), house(), is_selected(), LINE_STRIDE (+9 more)

### Community 19 - "DataSet"
Cohesion: 0.26
Nodes (15): areas_in(), building_relations(), centre(), contains(), footprints(), hidden(), inner(), is_area() (+7 more)

### Community 20 - "splash.rs"
Cohesion: 0.07
Nodes (41): age_label(), backdrop(), BACKDROP_BG, BUILDINGS, CARD_BG, CARD_BORDER, card_rect(), Choice (+33 more)

### Community 21 - "sync.rs"
Cohesion: 0.12
Nodes (18): Counts, DataSet, diff_must_match_what_was_sent(), kind_label(), merge_keeps_local_edits(), MergeReport, merging_a_cut_way_blocks_the_upload(), node_coordinates() (+10 more)

### Community 22 - "map.rs"
Cohesion: 0.05
Nodes (52): attribution(), centroid(), DIRECTION_ARROW_SPACING, Drag, Extrude, Move, None, Rotate (+44 more)

### Community 23 - "read_osm"
Cohesion: 0.21
Nodes (19): latlon_to_mercator(), merc_roundtrip(), mercator_to_latlon(), small_merge_updates_the_index(), actions_and_escaping(), escape_xml(), for_each_attribute(), missing_nodes_block_upload() (+11 more)

### Community 24 - ".layer"
Cohesion: 0.16
Nodes (16): IMAGE, entries(), ACTIVE_LANGUAGE, every_ui_string_has_a_french_translation(), format_decimal(), FRENCH_CATALOG, french_entries_keep_placeholders_and_agree_on_duplicates(), group_digits() (+8 more)

### Community 25 - "Primitive"
Cohesion: 0.21
Nodes (16): build(), EDGE, EDGE_SELECTED, heights(), hint(), Local, local_for(), mix() (+8 more)

### Community 26 - "style.rs"
Cohesion: 0.13
Nodes (27): LAND, POI_MINZOOM, RULES, TREE, WIDTHS, RULES, ACTIVE_THEME, carto_way_style() (+19 more)

### Community 27 - "App"
Cohesion: 0.13
Nodes (6): action_icon(), list_row(), Row, Action, Preset, search_window()

### Community 29 - "rosm"
Cohesion: 0.13
Nodes (8): Colors, feature_blocks(), main(), number_variable(), road_class(), variable_width_table(), zoom_table(), split_feature()

### Community 30 - "import_josm_style.py"
Cohesion: 0.23
Nodes (6): main(), parse_color(), parse_condition(), parse_properties(), parse_selector(), unquote()

### Community 31 - "Keymap"
Cohesion: 0.22
Nodes (6): ALL, defaults(), Keymap, parse_shortcut(), parses_and_overrides(), shortcut()

### Community 32 - "preview.rs"
Cohesion: 0.21
Nodes (5): paint(), background(), HOVER, rgba_color(), SEL

### Community 33 - "Script Input"
Cohesion: 0.20
Nodes (7): parse_modifiers(), Script, Step, Dump, Events, Sleep, Until

### Community 34 - "review.rs"
Cohesion: 0.36
Nodes (10): dangerous_changes_are_reported(), deleted_on_server_is_reported(), distance_text(), FAR_MOVE_METRES, label(), layer_with(), objects_to_check(), review() (+2 more)

### Community 35 - "S3DB Tag Parsing"
Cohesion: 0.17
Nodes (13): colour(), COMPASS_POINTS, CSS_COLOUR_NAMES, DEFAULT_FLAT_ROOF, DEFAULT_PITCHED_ROOF, DEFAULT_WALL, DEFAULT_WALLS, direction() (+5 more)

### Community 37 - "Map2d"
Cohesion: 0.18
Nodes (4): DEPTH_FORMAT, Map2d, Pipelines, tile_origin()

### Community 38 - "CI Workflow"
Cohesion: 0.10
Nodes (19): runs-on, steps, strategy, jobs, build, os, name, on (+11 more)

### Community 39 - "Dock"
Cohesion: 0.16
Nodes (12): column(), column_inner(), detached(), Dock, .ALL, Bottom, Float, Left (+4 more)

### Community 40 - "Server"
Cohesion: 0.36
Nodes (5): entry(), forget(), load(), save(), Server

### Community 41 - "labels.rs"
Cohesion: 0.16
Nodes (17): carto_min_zoom(), carto_oneway_arrows(), draw(), draw_halo_text(), draw_wrapped_name(), HALO_OFFSETS, ICON_MAX_METRES_PER_POINT, LABEL_MAX_METRES_PER_POINT (+9 more)

### Community 43 - "rosm"
Cohesion: 0.22
Nodes (9): AI-assisted development, Building and running, Contributing, <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm, Licence, Third-party content, Translations, Useful options (+1 more)

### Community 44 - "tools_ui.rs"
Cohesion: 0.13
Nodes (10): parse_coords(), SearchMode, Add, Remove, Replace, Within, ToolDialog, Coords (+2 more)

### Community 45 - "rosm"
Cohesion: 0.33
Nodes (5): Bumping the version and publishing a release, Finding the files to change: use graphify, Language: everything is in English, Naming and comments, rosm

### Community 46 - "dialog.rs"
Cohesion: 0.19
Nodes (15): BG, BOX_LINE, DANGER, FOOT, HEAD, HEAD_LINE, HINT, ICON_BLUE (+7 more)

### Community 47 - "OpenPrimitive"
Cohesion: 0.40
Nodes (5): OpenPrimitive, Node, None, Relation, Way

### Community 48 - "tr"
Cohesion: 0.33
Nodes (4): ButtonKind, Danger, Plain, Primary

### Community 50 - "JOSM"
Cohesion: 0.25
Nodes (8): Interface au même agencement que JOSM, crate presets (parseur XML JOSM), JOSM, Palette de commandes (Ctrl+K), Presets XML JOSM (defaultpresets.xml), quick-xml, Raccourcis alignés sur JOSM, Remplissage partiel des aires

### Community 51 - "panels.rs"
Cohesion: 0.15
Nodes (22): apply_changes(), build_tag_vocabulary(), common_tag_value(), completions(), current_preset(), form_label(), group_path(), kind_count_label() (+14 more)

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
Cohesion: 0.21
Nodes (11): answers_over_http(), ChangesetTags, parse(), parse_object(), parse_objects(), parses_josm_commands(), percent_decode(), PORT (+3 more)

### Community 71 - "TagsState"
Cohesion: 0.26
Nodes (6): cell_id(), complete(), CompletionKeys, down_picks_and_right_accepts_a_suggestion(), tag_cell(), tag_row()

### Community 73 - "Tags"
Cohesion: 0.27
Nodes (3): Strings, Symbol, Tags

### Community 74 - "Test"
Cohesion: 0.17
Nodes (16): josm_search_terms(), parse_test(), Query, Term, Test, Closed, Id, KeyContains (+8 more)

### Community 75 - "download.rs"
Cohesion: 0.24
Nodes (5): App, area_square_degrees(), DownloadDialog, map(), mercator_to_wgs84()

### Community 76 - "attributes"
Cohesion: 0.12
Nodes (15): description, label, options, placeholder, value, body, attributes, id (+7 more)

### Community 78 - "osm/src/lib.rs"
Cohesion: 0.12
Nodes (9): bbox(), bbox_rectangle(), Change, Command, EARTH_RADIUS_METRES, IndexEntry, MAX_MERCATOR_LATITUDE, multipolygon_rings() (+1 more)

### Community 79 - "relations.rs"
Cohesion: 0.24
Nodes (5): icon!, bar(), live_members(), RelationEditor, selected_relation()

### Community 80 - "upload"
Cohesion: 0.29
Nodes (8): conflict_and_diff_parsing(), parse_conflict(), parse_diff(), Prepared, prepared_sets_changeset(), upload(), Uploaded, DiffEntry

### Community 81 - "paint_text_fit"
Cohesion: 0.32
Nodes (8): body_font(), fit_text(), imagery_row(), layers(), paint_text_fit(), paint_visibility_checkbox(), suggestion_line(), weak_message()

### Community 82 - "Mode"
Cohesion: 0.18
Nodes (8): format_coordinate(), Mode, Building, BuildingPart, Draw, Extrude, Select, Zoom

### Community 83 - "Language"
Cohesion: 0.29
Nodes (5): Language, .ALL, English, French, set_language()

### Community 85 - "rasterize"
Cohesion: 0.47
Nodes (3): rasterize(), render_loading_card(), sample()

### Community 86 - "suggestion.yml"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 87 - "node_style"
Cohesion: 0.40
Nodes (5): node_style(), NodeStyle, Shape, Circle, Square

### Community 88 - "screen_rect"
Cohesion: 0.40
Nodes (3): screen_rect(), State, STATE

### Community 90 - "Contributing to rosm"
Cohesion: 0.29
Nodes (7): AI-assisted contributions, Before you write code, Building and testing, Code guidelines, Contributing to rosm, Pull requests, Reporting a bug or suggesting a feature

### Community 92 - "fetch"
Cohesion: 0.33
Nodes (9): agent(), download(), fetch(), fetch_for_review(), fetch_objects(), fetch_url(), status_and_body(), success_body() (+1 more)

### Community 93 - "hex_color"
Cohesion: 0.20
Nodes (15): alert(), body(), button(), button_key(), footer(), hex_color(), hint(), label() (+7 more)

### Community 94 - "contact_links"
Cohesion: 0.33
Nodes (5): blank_issues_enabled, contact_links, about, name, url

### Community 96 - "icons.rs"
Cohesion: 0.30
Nodes (5): error_line(), button(), button_at(), paint(), paint_with()

### Community 97 - ".relation_editor_ui"
Cohesion: 0.21
Nodes (7): describe(), list_row(), message(), prim_icon(), selection(), App, panel()

### Community 99 - "MainWindow"
Cohesion: 0.40
Nodes (3): MainWindow, show(), wide()

### Community 100 - "Ui"
Cohesion: 0.52
Nodes (6): DialogHeader, frame(), header(), inside(), modal(), window()

### Community 102 - "Kind"
Cohesion: 0.13
Nodes (11): Conflict, Unknown, Command, Area, Imagery, Import, LoadObjects, Kind (+3 more)

### Community 103 - "two_node_way"
Cohesion: 0.39
Nodes (3): merge_drag(), two_node_way(), undo_redo_and_index()

### Community 104 - "PanelId"
Cohesion: 0.18
Nodes (11): DISPLAY_ORDER, footer_height(), PanelId, Building3d, Layers, Preset, Relations, Selection (+3 more)

### Community 105 - "Remote"
Cohesion: 0.22
Nodes (3): App, App, Remote

### Community 106 - "Mesh"
Cohesion: 0.23
Nodes (9): every_shape_meshes(), Mesh, corner(), emit(), emit_for_test(), normalize(), onion(), outline() (+1 more)

### Community 107 - "TagsState"
Cohesion: 0.29
Nodes (3): row_clicks_select_like_a_list(), TagRow, TagsState

### Community 112 - "Theme"
Cohesion: 0.50
Nodes (4): set_theme(), Theme, Carto, Josm

## Knowledge Gaps
- **222 isolated node(s):** `None`, `Move`, `Rotate`, `Scale`, `RubberBand` (+217 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 606 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DataSet` connect `DataSet` to `formats.rs`, `Building 3D Panel`, `api/src/lib.rs`, `validate.rs`, `.update`, `Edit`, `Network UI`, `App`, `2D Tile Renderer`, `3D Scene Builder`, `sync.rs`, `map.rs`, `read_osm`, `Primitive`, `style.rs`, `review.rs`, `Map2d`, `labels.rs`, `.run`, `panels.rs`, `Tags`, `Test`, `osm/src/lib.rs`, `relations.rs`, `upload`, `fetch`, `.relation_editor_ui`, `two_node_way`?**
  _High betweenness centrality (0.205) - this node is a cross-community bridge._
- **Are the 47 inferred relationships involving `DataSet` (e.g. with `add_geometry()` and `add_node()`) actually correct?**
  _`DataSet` has 47 INFERRED edges - model-reasoned connections that need verification._
- **What connects `None`, `Move`, `Rotate` to the rest of the system?**
  _222 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `3D GPU Renderer` be split into smaller, more focused modules?**
  _Cohesion score 0.05765765765765766 - nodes in this community are weakly interconnected._
- **Why does `App` connect `App` to `Ui`, `3D GPU Renderer`, `Action Enum`, `Building 3D Panel`, `Imagery Tiles`, `validate.rs`, `Edit`, `Network UI`, `.layer`, `splash.rs`, `map.rs`, `App`, `Keymap`, `Script Input`, `Map2d`, `Dock`, `.run`, `tools_ui.rs`, `tr`, `panels.rs`, `remote.rs`, `download.rs`, `relations.rs`, `paint_text_fit`, `Mode`, `.relation_editor_ui`, `Remote`, `TagsState`?**
  _High betweenness centrality (0.172) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `Primitive` (e.g. with `align_line()` and `circle()`) actually correct?**
  _`Primitive` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `Action Enum` be split into smaller, more focused modules?**
  _Cohesion score 0.027777777777777776 - nodes in this community are weakly interconnected._