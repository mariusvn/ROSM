# rosm: an OSM editor in Rust, modelled on JOSM, with a 3D view

Goal: **a personal JOSM, modern and very fast: a work tool, not a game**. The JOSM features used every day, the
3D view of the `josm-3d-buildings` plugin built in natively, on Windows and macOS.
Performance is a requirement, not a finishing touch: every stage is checked against the targets of section 0.
Performance serves productivity (responsiveness, large datasets, low resource use), not show.

Out of scope (on purpose): MapCSS, plugins, scripting, complex WMS, GPX/notes/traces at first,
multiple projections (Web Mercator only).

---

## 0. Principles: work tool, performance, modernity

### A work tool first
- **Never lose an edit**: continuous autosave, recovery after a crash, safe upload (no double upload, resume
  after a network failure), confirmation before any destructive action on the data.
- **Quiet when idle**: render on demand, only when an input or the data changes. A still map
  = ~0 % CPU/GPU, no continuous render loop. It runs all day on a laptop on battery.
- **Precise and predictable**: no animation that delays an action, no inertia, zoom centred on the cursor,
  exact snapping and coordinates, the same gestures as JOSM to keep muscle memory.
- **Keyboard first**: everything can be done without a mouse; JOSM shortcuts + command palette.
- **Dense and readable**: information density close to JOSM (compact tables, small sharp fonts),
  no big widgets; light and dark themes, sufficient contrast.
- **System conventions**: native file dialogs, system clipboard, Cmd on macOS, remembered window layout.
- **Runs on ordinary hardware**: a laptop's integrated GPU is enough; 3D is optional and never slows 2D down.
- **Clear errors**: understandable messages (API, network, conflict), a readable log, never a silent crash.


### Numeric targets (reference machine: yours, to be fixed at stage 0)
| Measure | Target |
|---|---|
| Startup to a usable window | < 0.5 s |
| Pan / zoom with 1 M nodes loaded | no stutter: frame < 8 ms |
| Still map, nothing happening | ~0 % CPU/GPU (no frame rendered) |
| Loading a 100 MB `.osm` (~1 M nodes) | < 3 s, window stays responsive while loading |
| Edit → display | in the next frame (only the touched tiles are rebuilt) |
| Click / hover / snap | < 1 ms (spatial index) |
| Undo an operation on 10,000 objects | instant (< 16 ms) |
| 3D meshing of 10,000 buildings | < 1 s, in parallel |
| Memory | ≤ 1/3 of JOSM for the same data |

### How we hold them
- **Nothing blocks the UI**: network, parsing, triangulation, 3D meshing and validation run on worker threads
  (rayon); the UI shows progress and stays usable.
- **Compact storage**: nodes in arrays (struct-of-arrays) indexed by `u32`, an `id → index` table,
  interned tag keys and values (a single copy of `highway`, `residential`…). This is where JOSM loses the most
  memory.
- **GPU everywhere**: geometry in per-tile buffers, instancing for nodes and lines, a single pass per primitive
  type, an atlas for icons and glyphs. The CPU only touches what changed.
- **Measured continuously**: `criterion` benchmarks (parsing, triangulation, meshing) on `sample.osm` and a large
  extract (e.g. a whole city), the `puffin` profiler built into the app (overlay toggled by a shortcut),
  a frame-time counter in the status bar in debug builds. A performance regression blocks the stage.

### What "modern" means here
- Zoom by steps like JOSM (one wheel notch = one step, instant, centred on the cursor),
  steps aligned on tile levels for sharp imagery; sharp rendering on HiDPI/Retina
- Command palette (Ctrl+K / Cmd+K): every action, preset and setting searchable from the keyboard,
  on top of the JOSM shortcuts
- No blocking dialogs for download/upload/validation: background tasks and discreet notifications
- Immediate preview: hovering a preset or a roof = 2D/3D preview before committing
- Light and dark themes, readable typography, consistent icons, no decorative effects

---

## 1. Feature list

Legend: **[MVP]** needed to edit and upload · **[V1]** comfort a JOSM user expects · **[+]** later

### 1.1 Data and files
- [MVP] OSM model: nodes, ways, relations, tags, versions, negative ids for new objects, modified/deleted state
- [MVP] Open / save `.osm` (XML API 0.6)
- [MVP] Several data layers, one active; layer merge
- [MVP] Autosave + recovery after a crash (no data loss)
- [V1] Open `.osc`, `.osm.pbf` read-only
- [+] Sessions (layers + imagery + view)

### 1.2 OSM account and API
- [MVP] OAuth 2.0 login (authorization code + PKCE, loopback redirect to `127.0.0.1`), token in the system
  keychain (Credential Manager / Keychain), server choice (prod / dev `master.apis.dev.openstreetmap.org`)
- [MVP] Download an area (bbox drawn on the map or current view), API size limit handled
- [MVP] Upload: changeset creation (comment, source, hashtags), osmChange upload, close,
  remapping of negative ids
- [MVP] Conflicts: 409 detection, object downloaded again, a simple "mine / theirs" dialog
- [V1] Download an object by id, incomplete relations (download members), object history (web link)
- [V1] Remote control (port 8111): "Edit with rosm" from openstreetmap.org (`load_and_zoom`, `zoom`, `load_object`)

### 1.3 2D rendering (reference: attached JOSM screenshot)
- [MVP] Dark background, ways coloured by type (roads by class, paths, railways, waterways, boundaries),
  buildings filled semi-transparent + outline
- [MVP] Partial area fill (inner band along the outline, as in JOSM) instead of a flat fill
- [MVP] Nodes: squares (untagged / tagged / junctions), crosses for virtual nodes in the middle of segments
- [MVP] Direction arrows (oneway and direction of the selected way)
- [MVP] Selection, hover, modified state visible; smooth zoom/pan on ~1 M nodes
- [V1] POI icons (texture atlas), labels along ways and at the centre of areas, collision avoidance
- [V1] Background imagery: TMS/XYZ (OSM, ESRI World Imagery, …), disk cache, opacity, offset
- [V1] Imagery list from the editor-layer-index filtered on the view
- [+] "Wireframe" style (Ctrl+W shortcut as in JOSM) (done)
- No MapCSS: the style is Rust code (a table of rules tag → colour/width/icon)

### 1.4 Editing (modes and actions)
- [MVP] Select mode: click, Ctrl/Shift+click, rectangle and lasso, Alt+click to cycle through overlapping objects,
  move, rotate (Shift+Ctrl+drag), scale (Alt+Ctrl+drag)
- [MVP] Draw mode: nodes, ways, close an area, continue a way, snap to nodes/segments
- [MVP] Delete, copy/paste, paste tags
- [MVP] Unlimited undo / redo (commands)
- [MVP] Actions: orthogonalize, align in circle, align in line, reverse, split, combine, merge
  nodes, join node to way, unglue, simplify
- [V1] Extrude mode, Improve Way Accuracy mode
- [V1] Relations: relation editor (members, roles, order), create a multipolygon
- [+] Zoom mode (rectangle), building tool (rectangle/circle in 2 clicks)

### 1.5 Tags and presets
- [MVP] Tags/properties panel: editable key/value table, multi-selection (differing values marked),
  key/value autocompletion from the loaded data, then from the presets (a new world has no tags of its own yet)
- [MVP] Presets in JOSM's XML format (`defaultpresets.xml` + personal files): `item`, `group`, `key`, `text`,
  `combo`, `multiselect`, `check`, `label`, `link`, `optional`, `chunk`/`reference`, `preset_link`
- [MVP] Preset search (F3), recent presets, preset detected for the selection
- [V1] Text tag editor (paste `key=value` in bulk)
- [+] iD presets (`id-tagging-schema`, JSON) as an import

### 1.6 Validation
- [MVP] Before upload: duplicate nodes, untagged ways, unclosed areas, self-intersecting ways,
  building/building and road/building crossings, unconnected nodes close to a road
- [V1] Results panel, zoom to the error, simple automatic fixes

### 1.7 3D view (port of `josm-3d-buildings`)
- [MVP] Dockable 3D window/panel synchronised with the selection and the 2D view
- [MVP] Simple 3D Buildings meshing: `height`, `min_height`, `building:levels`, `building:part`,
  multipolygons, roofs by minimum of planes (gabled, hipped, pyramidal, skillion, dome, …)
- [MVP] Per-building cache (signature of tags/geometry): editing a building only remeshes that building
- [MVP] Orbit camera, MSAA, sun shadows (PCF shadow map) and edges: useful to read roof shapes,
  can be turned off; 3D rendering on demand too
- [V1] Contextual 3D tag editor, quick input ("12m 4n gabled NE tile"), visual roof picker,
  hover preview before committing, colour picker on the imagery, 2D hints (ridge, slope)
- [V1] Click in 3D = selection in 2D
- [+] Ground textured with imagery; ambient occlusion done (stage 9), no bloom or decorative effects

### 1.8 Interface: same layout as JOSM (not the same style)

```
┌───────────────────────────────────────────────────────────────────────────────┐
│ File  Edit  View  Mode  Tools  Data  Selection  Presets  Imagery  …           │  menu bar
│ [open][save][↓][↑] [undo][redo] [zoom…] [favourite presets…]                  │  toolbar
├──┬──────────────────────────────────────────────────────────┬─────────────────┤
│S │ ├──┤ 20 m   (scale)                                      │▾ Layers         │
│A │ level: [0]  (level filter)                               │▾ Tags/Members   │
│Z │                                                          │▾ Selection      │
│X │                    MAP                                   │▾ Relations      │
│W │                                                          │▾ Validation     │
│… │                                                          │▸ Filters        │
│3D│                                                          │▸ 3D view        │
├──┴──────────────────────────────────────────────────────────┴─────────────────┤
│ lat  lon │ angle │ heading │ distance │ object under cursor │ active mode help │  status bar
└───────────────────────────────────────────────────────────────────────────────┘
```

- [MVP] **Menu bar**: File, Edit, View, Mode, Tools, Data, Selection, Presets, Imagery, Windows, Help
  (each entry shows its shortcut)
- [MVP] Horizontal **toolbar**: open, save, download, upload, undo/redo, zoom;
  [V1] favourite presets pinned on the right (like JOSM's building/road/restaurant icons)
- [MVP] **Vertical palette on the left**: one button per mode (select, draw, zoom, extrude, improve way…)
  then the panel toggles, and a 3D button at the bottom
- [MVP] **Map in the centre**: scale bar at the top left; [V1] level filter (`level:`) as an overlay
- [MVP] **Panel column on the right**, stacked vertically, resizable:
  - each panel header: collapse/expand, detach into a floating window, close
  - a button bar at the bottom of each panel (e.g. Tags: Add / Edit / Delete;
    Validation: Select / Fix / Ignore)
  - panels: Layers, Tags/Memberships, Selection, Relations, Validation, [V1] Filters, 3D view
  - JOSM's "Map Paint Styles" panel becomes a simple Normal / Wireframe choice in the View menu
- [MVP] **Status bar**: cursor lat/lon, angle, heading, distance while drawing, object under the cursor,
  help text of the active mode ("Drag to move; Shift to add…")
- [V1] The layout (open panels, sizes, detached windows) is saved between launches
- [MVP] JOSM shortcuts (below), editable keymap file
- [V1] Search (Ctrl+F): simple syntax `key=value`, `type:way`, `id:123`
- [V1] Preferences: server, imagery, style, shortcuts
- [V1] Light and dark themes
- Interface languages: English (default) and French, chosen in Edit → Preferences, applied at next start (done)

### 1.9 Main shortcuts (aligned on JOSM)

| Key | Action | Key | Action |
|---|---|---|---|
| S | Select mode | Q | Orthogonalize |
| A | Draw mode | O / Alt+O | Align in circle (even spacing) / fit to circle (keeps the spacing; also part of a way) |
| Z | Zoom mode | L | Align in line |
| X | Extrude mode | R | Reverse way |
| W | Improve way accuracy | P | Split way |
| Del | Delete | C | Combine ways |
| Ctrl+Z / Ctrl+Y | Undo / redo | M | Merge nodes |
| Ctrl+C / Ctrl+V | Copy / paste | J | Join node to way |
| Ctrl+Shift+V | Paste tags | G | Unglue |
| Ctrl+Shift+↓ | Download | Shift+Y | Simplify |
| Ctrl+Shift+↑ | Upload | Shift+V | Validate |
| F3 | Search presets | Ctrl+F | Search |
| Ctrl+A | Select all | Esc | Deselect / leave the mode |

Mouse: right-drag = pan the map, wheel = zoom, Ctrl+click = toggle selection,
Alt+click = cycle. On macOS, Ctrl → Cmd. To be checked one by one against the JOSM keymap in phase 3.

On a Mac, on top of JOSM's keys (`adapt_to_mac` in `keymap.rs`): ⌫ = delete, Cmd+Shift+H = history (macOS keeps
Cmd+H), Cmd+P = preset search, Cmd+, = preferences, Cmd+? = keyboard shortcuts.

Trackpad (`navigation.rs`): two fingers = move the map, pinch or Cmd+two fingers = zoom, continuously (a mouse wheel keeps its steps), double tap with two fingers
(macOS) = one zoom level closer. In 3D: two fingers = orbit, with Shift = pan, pinch = zoom, twist = turn, double tap = frame.

---

## 2. Technical choices

| Topic | Choice | Why |
|---|---|---|
| GPU | **wgpu** (Vulkan backend on Windows, Metal on macOS) | Vulkan does not exist natively on Mac (MoltenVK otherwise). wgpu gives Vulkan on Windows and Metal on Mac with a single WGSL code base. Alternative: `ash` + MoltenVK, much more code |
| Window / input | winit | standard, handles Cmd/Ctrl, HiDPI |
| UI (panels, dialogs) | egui | immediate mode, quick to write, integrates with wgpu. The right column is a `SidePanel` with stacked collapsible panels (the JOSM model), detached windows are egui viewports. egui_dock only if tabs are wanted later |
| Text on the map | glyphon (cosmic-text) | labels along ways, GPU rendering |
| Triangulation | earcutr | area fills and roofs |
| Spatial index | rstar | click, snap, view queries |
| OSM XML / presets | quick-xml | fast, streaming |
| HTTP | ureq on dedicated threads | no need for tokio; a thread pool for tiles |
| OAuth2 | `oauth2` crate + `webbrowser` + a small loopback server | standard PKCE flow for a desktop app |
| Secrets | keyring | Credential Manager / Keychain |
| File dialogs / clipboard | rfd / arboard | native dialogs, system clipboard |
| Maths | glam | vectors/matrices, f64 for coordinates |

Design points:
- **Precision**: f64 coordinates (Web Mercator), sent to the GPU as f32 relative to a tile origin.
- **Tiled 2D rendering**: the data is cut into spatial tiles, each tile has its own GPU buffers
  (lines as instanced quads with anti-aliasing in the shader, triangulated areas, instanced nodes).
  An edit only rebuilds the touched tiles. Selection/hover live in a small separate dynamic buffer.
- **Commands**: every change goes through a `Command` (do/undo); it is the basis of undo/redo,
  of the "modified" state and of the upload.
- **3D**: the Java geometry code (`Roofs`, `BuildingMesher`, `S3db`, `SceneBuilder`, ~1,800 lines) ports
  almost line by line to Rust in a crate without GPU, testable on its own. The rendering (`GLView`, `PostFx`) is
  rewritten in wgpu. Osm2World is not ported (Java).

### Workspace layout
```
rosm/
  crates/
    presets/    JOSM XML parser, preset ↔ tags matching, search                         [done]
    app/        binary: window, theme, modes, shortcuts, panels, map style (style.rs),
                tiled 2D rendering (render.rs)                                         [done]
    b3d/        Simple 3D Buildings meshing (Java port, no GPU)                         [done]
casing/         separate repository, shared with landleft (see README, "Shared crates")
  crates/
    osm/        model, XML, commands, undo, spatial index, operations (orthogonalize…)   [done]
    api/        OAuth2, download, upload, conflicts                                     [done]
    i18n/       interface translations (English source strings, French catalog)        [done]
    ui/         theme, icons, dialogs, splash, map view, imagery                        [done]
```
The style and the 2D rendering stay modules of `app` as long as they have a single user.

### Licences
- `i_overlay` (polygon booleans of the 3D building edit mode): MIT or Apache-2.0.
- Personal use: JOSM presets and icons (GPL) can be embedded as is. To be revisited only if rosm
  is ever distributed (switch to GPL or download those files at launch).

---

## 3. What is left (state on 2026-12-21, after 0.2.1)

Gaps found by comparing with JOSM and with the "Not done" notes of the stages below. Done since 0.2.1 and
no longer listed: Wireframe View, Lasso and Measurement modes, the six tools that were "Coming soon".

### Editing safely (missing compared with JOSM)
- **Update Data (Ctrl+U) and Update Selection (Ctrl+Alt+U)**: download again what the layer holds, so conflicts
  show before the upload, not during it.
- **Full conflict resolution**: today one "mine / theirs" choice per object; JOSM merges tag by tag, node by
  node and member by member (tags changed on the server while the geometry was changed here).
- **Richer validator**: about 400 lines of fixed checks. Missing: JOSM's tests (deprecated tags, misspelt keys,
  nodes almost on top of each other, way crossings by kind…) and its MapCSS tag checker rules, which could be
  read like the styles are.
- **Object history** (Ctrl+H): versions, authors, what changed; today only a link to the website.

### Daily comfort (missing compared with JOSM)
- **Filters panel** (Ctrl+Shift+F): hide or grey objects matching a search.
- **Download Object** (Ctrl+Shift+O) from the interface: `load_objects` (`net.rs`) already serves remote control.
- **Selection List** and **Command Stack** panels: see the undo history, go back several steps at once.
- **WMS imagery** (many national and regional orthophotos are WMS only).
- **WMTS imagery**: today only a GetTile URL written as an XYZ template (IGN); missing: reading GetCapabilities,
  choosing the layer, style and tile matrix set, other projections than Web Mercator.
- **More worldwide imagery**: look for free, worldwide sources whose licence allows tracing for OSM (check each
  against the OSM wiki's list of permitted sources and editor-layer-index), and add them to the built-in list.

### Planned MVP / V1 but not built
- **Merge layers** (MVP), still "coming soon" in the Layers panel.
- **Improve Way Accuracy mode** (W).
- **Favourite presets** pinned in the toolbar.
- **Level filter** (`level:`) over the map.
- **Download the members of an incomplete relation**.
- **Light theme**.
- **Imagery**: editor-layer-index list filtered on the view, area bookmarks, imagery and OSM server preferences.
- **Relations**: member sorting and JOSM's connectivity column.
- **Extrude**: dual align and new way modes.
- **Remote control**: HTTPS on 8112.
- [+] Sessions (layers + imagery + view), iD presets import.

### 3D (not ported from josm-3d-buildings, stages 8 and 9)
- Toggle for shadows in the 3D view (the code supports it; the edges toggle is done).
- Structure tools: split into parts, setback storey, "to parts".
- Colour picker on the imagery.
- Recent styles, alignment on the neighbours.
- 3D tag checks in the validator (parts outside their outline, part without `roof:shape`, height < min_height…).
- Ground textured with imagery.

### 3D building edit mode (stage 18, branch `feature/building-3d-edit`)

A SketchUp-like mode to model the `building:part`s of one building in 3D. Decided on 2026-12-21. The branch is not
merged into `main` until the whole feature is done and validated.

**Frame**
- The current 2D map and 3D view keep their behaviour. The mode has its own 3D viewport (camera, scene, render
  target, input) built on the same renderer; renderer additions are options off by default.
- Undo is unchanged: one gesture, one undo step.

**Entry and exit**
- "Edit in 3D" button in the 3D Building panel when the selection is a building outline (a selected part leads to
  its building).
- The main viewport shows the mode's 3D; the 2D map takes the place of the 3D View panel wherever it is docked
  (separate window included). A closed 3D View panel opens at its last place for the mode and closes at exit.
  The 2D view is framed on the building at entry and the previous view comes back at exit.
- Esc cancels the gesture, then the drawing, then leaves; a "Done" button; leaving is automatic when the building
  disappears or the layer changes.
- Exit check, shown only when something is wrong ("Back to the building" by default, "Leave anyway"): footprint not
  fully covered, no part reaching the outline height, outline without height, part outside the footprint,
  overlapping volumes, zero volume (< 0.1 m high or < 0.1 m²), aberrant levels (< 1.5 m or > 10 m per level),
  part above the ceiling.

**What can be edited**
- Building parts only. The mode never writes the outline: its tags are edited by hand (Tags panel), its footprint
  in the 2D map.
- The editable set is fixed at entry (outline, its parts, their nodes) plus what is created in the mode. Everything
  else is shown, inert and snappable; in 2D it is dimmed and cannot be selected, and a command that would change it
  is rolled back with a message.
- Party walls: shared nodes may move, the neighbour is highlighted during the gesture; a node added on a shared
  segment goes into both ways.
- In 2D the usual tools work on the building; a closed area drawn inside the footprint becomes a part from the
  ground to the ceiling; joining a node of another building is refused (party walls excepted).
- The Tags panel and the 3D Building panel stay on the right; roofs are set there, previewed in the mode viewport.

**Display**
- Envelope: footprint × outline `height` (else `building:levels` × 3 m, else 10 m), flat top, cyan edges only. It
  is the ceiling: parts cannot go above it (existing ones that do are red and can only be lowered).
- The outline is never drawn solid; existing parts are. The 98 % coverage rule does not apply in the mode: a
  coverage indicator in a corner (strict renderers vs OSM2World in its tooltip) and a hatched uncovered floor.
- Imagery on the ground by default, centred on the building, same source and offset as the map.
- Hidden lines (X), hide a part (H), show all (Alt+H).

**Camera**: middle drag (or Alt+left drag) orbits around the point under the pointer, with Shift it pans; wheel or
pinch zooms in steps; F frames the building.

**Tools** (digit keys over the 3D viewport; keys there take precedence over the global shortcuts)
- 1, contextual: top → `height` (apex of a pitched roof, `roof:height` kept), bottom → `min_height` (never above
  the top), wall → pushed (its nodes slide along the neighbouring walls), vertex → moved horizontally (a node on an
  outline edge slides along it, outline corners stay).
- 2, rectangle: three clicks (first side snapped to the walls, then the width), then the height with a click.
- 3, polygon.
- Drawing surfaces: the envelope floor, part tops and part walls (not the envelope walls). Pulling into empty
  space adds a part, pushing into matter carves; the ceiling stops. On a wall the rectangle's bottom and top give
  `min_height` and `height`.
- New part: `building:part=yes`, `height`, `min_height` (left out at 0); drawn on a part it takes that part's
  `building:colour` and `building:material`; added to the `type=building` relation when there is one.
- Delete removes the selected part. `building:levels` is never written, only shown ("≈ 4 levels").
- No typed values: precision comes from snapping or from the Tags panel.

**Snapping**: always on for vertices, midpoints, edges and faces of the parts, the envelope and the buildings
around, with inference lines in the building's axes; the ceiling is a strong snap. A button toggles 0.5 m height
steps; holding Ctrl turns all snapping off during a gesture. Snapping onto an existing node reuses it.

**Booleans** (milestone 3): `i_overlay` with collinear points kept; result points within 1 cm of a node reuse it.
Pieces of a cut part keep all its tags and relation membership, the largest keeps its id. Carving a part with a
pitched roof first splits it into a walls part and a roof part; carving into the roof is refused. A carve that
would leave a hole cuts the part into two closed ways. "Fill the rest" and merging parts with the same tags.

**Milestones** (each tried by the user before the next)
1. (done) Shell: entry, exit and check, view swap, envelope, existing parts, coverage, imagery, camera, hover and
   selection, 2D restricted, tool 1 on tops and bottoms, tool 2 on the floor and on tops (refused when it leaves
   the envelope or overlaps a part).
2. (done) Walls and vertices, polygon, rectangle on a part's wall (adding), delete, hidden lines and hiding, party
   walls. Walls with a node on the outline and corners of the outline are moved on the map; corners drawn on a side
   are inserted into every way of that side (`EditScope::linked` lets the neighbours take them).
3. (done) Booleans: clipping to the envelope, carving (floor, top, wall), "Fill the rest", merge. An addition keeps
   what is inside the footprint and free (`polygons`, on `i_overlay`); carving a pitched part first gives its roof a
   part of its own; Shift+click selects several parts to merge. Parts mapped as multipolygons are not cut yet.

### Roof lean (prototype, branch `feature/roof-lean`)

Buildings are mapped at their base, but imagery taken at an angle shows roofs shifted from it. The ground is
where it should be; what stands `height` metres up appears at `base + height × lean`, with one `lean` vector for
the whole picture. So the data is leaned like the picture, instead of straightening the picture, which would
need a height model.

- Buildings → Calibrate Roof Lean: one selected building with a height or levels, then two clicks (a roof
  corner, the same corner on the ground) give the vector. Kept with the settings, tied to the imagery source.
- Height from Roof Lean: the same two clicks on any building write its `height` (a pitched roof adds its own
  height). Clicks that go across or against the lean are refused: the sign of another picture of the mosaic.
- Move Roof Outline to Base: buildings traced on their roofs are moved to their base, each by its own height.
- The selected buildings show their roof, dashed, where the imagery has it (`lean.rs`).

To judge on real imagery before going further: precision (about 0.8 m of height per pixel at 20° and 30 cm
per pixel), how far a calibration holds (aerial mosaics change every few hundred metres), whether the clicks
should snap to nodes. Known limits: one calibration at a time, a node shared by two buildings follows the
first, multipolygon buildings are not moved.

### Development order

Each stage still ends with something that can be launched and tried.

| # | Stage | Content | Estimate |
|---|---|---|---|
| 11 | **Quick wins** (done) | Shadows toggle, Download Object dialog, download relation members, Merge layers | 3–4 d |
| 12 | **Edit safely** (done) | Update Data / Update Selection, conflict dialog tag by tag and node by node, object history | 2 wk |
| 13 | **Validation** (done) | JOSM's main tests, MapCSS tag checker rules, 3D tag checks, ignore list | 2 wk |
| 14 | **Daily comfort** (done) | Filters panel, favourite presets toolbar, Improve Way Accuracy, Selection List and Command Stack panels, level filter | 2 wk |
| 15 | **Imagery** (done) | WMS, WMTS (GetCapabilities), free worldwide sources allowed for OSM, editor-layer-index list, area bookmarks, imagery and server preferences | 1 wk |
| 16 | **3D tools 2** (done) | Structure tools, colour picker on the imagery, recent styles, alignment on neighbours, ground textured with imagery | 2 wk |
| 17 | **Later** | Relation sorting and connectivity, extrude modes, HTTPS 8112, light theme, sessions, iD presets | as needed |
| 18 | **3D building edit mode** (branch `feature/building-3d-edit`) | Model building parts in 3D, see above; three milestones | 3–4 wk |

Why this order: quick wins first; 12 and 13 next because they protect the data that gets uploaded; comfort and
3D come after, as they only save time.

## 4. Stages (history)

### GPX and notes (after 0.4.0): done
- GPX: File → Open reads `.gpx` files as layers that are only shown (`gpx.rs`): track segments, routes and
  waypoints drawn under the data, never edited nor uploaded. Layers panel: visibility, click to zoom, remove.
  Data → Download GPS Traces reads the public traces of the visible area (JOSM's "Raw GPS data"), up to
  100,000 points. Not done: compressed `.gpx`, converting a track to data, cutting the long jumps between
  the unordered points of private traces.
- Notes (`notes.rs`, `api`): Data → Download Notes reads the notes of the visible area (open, or closed in the
  last 7 days) and shows them as markers; in Select mode a click opens the thread to comment, close or reopen;
  Data → New Note places one with a click. Writing needs a login with the `write_notes` permission, which the
  rosm application registered on the server must allow. Not done: a notes list panel, search, the mock server
  does not serve notes (only the JSON reading is tested).
- The crosses at the middle of segments are 2 px thick and 8 px wide.

### Stage 16 (3D tools 2): done
- 3D Building panel, Structure: "To part" (a building:part on the outline takes its roof and appearance),
  "Split into parts" (building + two of its nodes: two parts cut between them; a split part is replaced),
  "Setback storey" (a one-level part on top, walls set back by the inset), `osm::parts`.
- "Match the neighbour": height, levels and roof shape copied from the building sharing the most nodes.
- Recent styles: the last six tag sets written (quick input, appearance, chips) as one-click buttons.
- Colour picker: the pipette next to the colours takes building:colour or roof:colour from the imagery under
  the next map click (5 × 5 pixels of the cached tile at the shown zoom).
- 3D view: "Imagery on the ground" button: the shown imagery assembled over the ground square (at most about
  2048 px, tiles from the cache or downloaded) and drawn on the ground, darkened in the shadows.

### Private servers (landleft): done
- Edit → Preferences → Connection (`connection.rs`): openstreetmap.org, its test server, or a private one by its
  address (`/api`, `/api/0.6` and landleft's personal addresses are understood). It is asked for its capabilities before
  it is used, and the change needs no restart. `ROSM_SERVER` wins and cannot be changed while rosm runs. The key of a
  personal address is kept in the system keychain, not in the settings, and never shown.
- **openstreetmap.org is the default**, and only the preferences choose another server for good. One accepted from the
  remote control lasts until rosm is closed. A saved address that cannot be read is announced, and rosm works on
  openstreetmap.org.
- **Data and server stay together**: `osm::DataSet::server` says who gave the data: the world for landleft (the
  `Landleft-World` header of the very answer that brought it), the address for the others. It is written in .osm files
  and autosaves as the `server` and `world` attributes of `<osm>` (JOSM ignores them, and loses them). Upload, update,
  history and merging refuse a layer of another server; a download into such a layer goes into a new one. A world served
  at another address is the same one.
- Requests made for a layer name its world: landleft refuses them (421) if it serves another one now, and any answer that
  does not come from that world is refused here. An upload to a private server first reads its capabilities so, before
  anything is written. Two answers of different worlds never end up in one layer.
- A layer with only new objects belongs to the private server on which it is first edited, so that an invented place can
  never go to openstreetmap.org; drawn on openstreetmap.org, it may go anywhere until its first upload. Objects copied from
  a private server are not pasted into data that may go to openstreetmap.org (tags copied as text are not followed). A file that does not say
  (JOSM, Overpass, earlier versions of rosm) is taken for openstreetmap.org's; a private server needs a box ticked in the
  upload form.
- The small map of the download dialog is the server's (`App::server_map`): `<address>/{z}/{x}/{y}.png` for landleft, with
  the login if its map needs one, or the XYZ address typed in the preferences, which wins. These tiles are not kept on
  disk, and are asked for again each time the dialog opens. OpenStreetMap's map otherwise.
- The tags invented in the world (`<address>/presets.xml`, `Net::fetch_presets`) join the presets, after rosm's own, and
  the completion of the tag table, before them. Read when rosm connects or logs in and after each download, so that a new
  tag arrives without a restart; they leave with the server. A failure is only logged.
- Changing server replaces the whole `Net`: tokens, logins and downloads in progress cannot end up on the other server.
- Limits (area of a download, nodes of a way, changes per changeset) come from the capabilities of private servers;
  openstreetmap.org is not asked, and a missing or odd answer gives its limits.
- Remote control: `/landleft_connect?address=<http or https address>&name=<name>` opens a question that shows the real
  address; no request is sent before "Connect" is clicked. Reply 200: the question was asked, not
  accepted. The caller sees the acceptance as a request for its capabilities.
- Known limit: a server that does not say its world is its address: when that changes, it is another one for rosm.

### Stage 15 (imagery): done
- WMS: templates with `{bbox}`, `{proj}`, `{width}`, `{height}`, drawn as 256 px tiles in EPSG:3857 (servers
  without EPSG:3857 are not usable). Imagery → "Add XYZ or WMS source…".
- WMTS: Imagery → "Add WMTS source…" reads GetCapabilities, lists the layers with a Web Mercator matrix set
  (identifiers numbered by zoom, plain or prefixed), styles, and adds a GetTile (KVP or REST) template. Other
  projections are left out; GetTile is asked at the capabilities address.
- Imagery → "Imagery for this area": editor-layer-index (cached a week) filtered on the view centre, best
  first; TMS and EPSG:3857 WMS, no overlays, nothing marked without OSM permission or needing a key.
- Built-in list: Esri World Imagery (Clarity) Beta added (in editor-layer-index, tracing allowed).
- Download dialog bookmarks: save the chosen area under a name, pick it again, right-click to delete.
- Preferences: OSM server (see "Private servers" above), empty the tile cache, reload the imagery list.

### Stage 14 (daily comfort): done
- Filters panel (Ctrl+Shift+F, toolbar funnel): searches in the Ctrl+F syntax that hide or grey out what they
  match (or the rest, inverted); greyed and hidden objects cannot be picked; kept between sessions. Untagged
  nodes follow their ways.
- Level filter over the map when the layer has `level` tags: one level shown, objects without a level kept.
- Favourite presets: right-click a preset in the Presets menu to pin it to the toolbar (its preview as icon).
- Improve Way Accuracy mode (W): click a way, then drag its nodes or the + of a segment, Ctrl+click a node to
  delete it.
- Command Stack panel: the undo history and what can be redone; a click goes back or forward to that point.
  The existing Selection panel is JOSM's Selection List (no selection history yet).

### Stage 13 (validation): done
- JOSM's tag checker rules: `tools/import_josm_validator.py` (in Casing) turns `deprecated.mapcss` into
  `crates/osm/src/tag_checks.rs` (452 rules with plain tag tests; regexes, eval() and child selectors left out),
  read by `osm::tag_checker` with JOSM's messages, alternatives and fixes (fixAdd, fixRemove, fixChangeKey).
- New checks: suspicious tags (spaces around keys or values, with a fix; spaces in keys; empty values), nodes
  of a way closer than 0.2 m (merge fix), crossings road/road, road/railway, road/waterway, railway/waterway
  on the same layer without bridge or tunnel.
- 3D checks: building parts outside their building (outline or building relation), roof tags without
  roof:shape, heights that are not numbers, height not above min_height.
- Ignore list: right-click an issue or a group to ignore it; kept between sessions, cleared from the panel.

### Stage 12 (edit safely): done
- Data → Update Data (Ctrl+U): the layer's areas downloaded again; Update Selection (Ctrl+Alt+U): the selected
  objects. Objects deleted on the server are skipped, not removed here (JOSM marks them deleted).
- Any download that brings a newer version of an object edited here opens the conflict dialog (one after the
  other), so conflicts show before the upload.
- Conflict dialog: a choice per differing tag and one for the geometry (position, node list or members as a
  whole, not node by node), applied as one undoable edit numbered as the server's version.
- Data → History (Ctrl+H): every version of the selected object with its date, user, changeset and what it
  changed (tags added, changed, removed; geometry), from the history API.

### Stage 11 (quick wins): done
- 3D view: "Hide shadows" button next to "Hide edges".
- Data → Download Object… (Ctrl+Shift+O): ids typed as `w123, n4, r5` or pasted as website links, relation
  members optional; the objects are selected and zoomed to once downloaded.
- Data → Download Members (selected relations) and a button in the relation editor when members are missing,
  into the relation's own layer.
- Layers panel: merge the active layer into another (`DataSet::merge_layer`): new objects get fresh ids, edits
  stay edits, an object edited in both layers keeps the target's version (reported). Not undoable, like JOSM.

### Upload safety (after stage 10)
- Pre-upload review (`osm::review`, run when the upload form opens): the modified and deleted objects are read
  from the server as they are now and compared with what would be sent. Reported: nodes moved more than 20 m,
  ways losing more than half their nodes, tags removed, tagged objects deleted, objects changed or deleted on the
  server meanwhile. Any warning blocks Upload until "I checked" is ticked; a failed check is shown, not blocking.
  Ways are read with their nodes up to 100 ways; past that their node counts are not compared.
- Changeset source, as in JOSM: "Obtain source automatically" (on by default, remembered) fills `source=` with
  the imagery shown while the layer was edited since its last upload (a remote control `changeset_source` wins);
  unticked, the field is typed by hand.
- Merging downloaded data with ways cut short (missing nodes) now blocks uploads of the layer, as reading such
  a file already did.
- Tests on `sample.osm`: every coordinate sent equals the file's to 1e-7°, a move sends exactly the moved nodes,
  undo leaves nothing to send, deleting a building deletes no node still in use. End to end against
  `tools/mock_osm.py`, which now answers the review's reads from the map file it serves.

### Stage 10 (V1 polish): done, .msi built locally, .dmg not tried (CI only)
- Relations: the Relations panel creates a relation from the selection (then selected, Tags panel ready for
  `type=`), opens the relation editor (double-click or Edit) and selects members. The editor lists the
  members with an editable role, moves them up and down, removes them and appends the map selection, each change
  one undo step. The relation's tags stay in the Tags panel. Multipolygons were already created and updated by
  Ctrl+B / Ctrl+Shift+B.
- Extrude mode (X): drag a way segment perpendicular to itself; on release two nodes are inserted (a lone
  segment becomes a closed rectangle). Ctrl+drag moves the segment instead. Distance shown in the status bar.
- Remote control (Edit → Preferences, off by default): `127.0.0.1:8111`, JOSM's protocol. `/version`,
  `/load_and_zoom` and `/zoom` (`select`, `new_layer`), `/load_object` (downloads and zooms), `/imagery` (an
  editor-layer-index `id`, or a TMS or WMS `url`, last), `/import` (an .osm file by http(s); with `upload_policy=never`
  or `layer_locked=true`, as the Tasking Manager's task boundary, it is shown like a GPX file: not edited nor uploaded);
  `changeset_comment`, `changeset_hashtags` and `changeset_source` fill the next upload form. CORS open as in
  JOSM. `/landleft_connect`: see "Private servers". Off in automated runs unless ticked there. Checked by unit tests and by replaying the Tasking Manager's requests.
- Search (Ctrl+F): `key=value`, `key=*`, `key:text`, `type:`, `id:`, `new`, `modified`, `untagged`, `closed`,
  words, quotes, `-` and `OR`; replace, add to, remove from or find in the selection. No parentheses or regexes.
- Preferences (Edit → Preferences…): language, map style, welcome card, remote control, where the keymap file is.
- Packages: `cargo packager --release` in `crates/app` (metadata in its `Cargo.toml`), run by CI: `.msi`
  (WiX) on Windows, `.app` + `.dmg` on macOS, ad-hoc signed and not notarised. The package version comes from
  `crates/app/Cargo.toml`, not from `VERSION`: bump both.
- Not done: relation sorting and JOSM's member-connectivity column, extrude modes beyond these two (dual align,
  new way), HTTPS on 8112.

### Stage 9 (3D tools): done
- "3D Building" panel (Windows, or Alt+Shift+B which opens quick input) on the selected buildings and parts,
  or those of a selected node. Every control previews on hover or while typing, in the 3D view and on the map,
  without writing anything; a click or Enter writes, in a single undo step.
- Quick input (port of QuickInput, French or English): "12m 4n gabled NE tile", "min3 t2.5 hipped slate
  roof#5e6570", "35°" (converted to roof:height for each building, capped to the room left under height).
- Volume (height, levels, base, ± level), 14 roofs as thumbnails drawn on the selected building,
  roof height and 15°/30°/45° slopes, orientation (along, across, auto) and slope direction,
  wall and roof materials and colours.
- Drag widgets (taken from the add-on): height gauge (base, top of walls, apex; 0.5 m steps,
  Shift 0.1 m), roof:direction compass snapped perpendicular to the walls that also shows the ridge and
  slopes in Auto mode, slope protractor (5° steps). Thumbnails of the 14 roofs rendered by the 3D engine
  (MSAA, edges, shadows, occlusion), 9 common shapes then "+ 5 shapes".
- 3D post-processing (view and thumbnails): SSAO ambient occlusion from depth (interleaved 4×4 kernel,
  silhouette-preserving blur) and highlight softening. No bloom: decorative effect.
- Skillion: roof:direction is always written (the guessed slope, perpendicular to the long side, if none is
  given); no "along / across / auto" for a skillion, a warning if one is missing in the data.
- Dockable panels: right column, left column, bottom strip (panels side by side, adjustable widths)
  or window. Drag the header (drop zones and insertion line shown) or right-click.
- 2D hints on the map for the selection: ridge (clipped to the outline), hips, slope arrow, apex of
  pointed roofs, label "15 m · Gabled".
- Not ported: colour picker on the imagery, structure tools (split into parts, setback storey,
  "to parts"), recent styles, alignment on neighbours, 3D tag checks.

### Stage 8 (3D): done
- `b3d` crate: port of josm-3d-buildings (S3db, Roofs, BuildingMesher, SceneBuilder). Roofs by minimum of planes
  (14 shapes, including dome, onion, cone, round), walls that follow the roof, parts that inherit their
  building's height, outline hidden when parts cover it, multipolygons with courtyards. Per-building cache.
- "3D View" panel (Windows): on-demand offscreen wgpu rendering, 4× MSAA, sun shadows (2048 PCF shadow map),
  edges. Drag: rotate; right-click, middle-click or Shift+drag: pan; wheel: zoom;
  click: selects the building in 2D; double-click: frames the selection. The scene contains the buildings of
  the 2D view, half a view more on each side, and those of the selection. Panning only moves the camera until the
  view leaves that area; what hides or shapes a building is worked out again only after an edit.
- Measured: `sample.osm` (153 buildings, 148 parts, 22,200 triangles) 14 ms the first time, 5 ms from the cache.
  `jaques coeur.osm` (744 buildings and parts) with the 3D View open, 2560×1369: 37 → 3 ms CPU per frame while panning.
- Not done: shadow and edge toggles in the interface (the code supports them), ground textured with imagery.

### Stage 7 (validation): done
- `osm::validate`: unclosed area, duplicate nodes, self-intersecting way, crossing buildings, road
  crossing a building, road end not connected within 3 m of another, untagged way, isolated node.
- "Validation Results" panel (Shift+V, Tools): groups by type, click = selection and zoom, "Fix"
  and "Fix all" (merging duplicates, deleting isolated nodes) in a single undo step.
- Upload: only the modifications are validated; if there are errors, the Upload button is blocked unless the
  "Upload despite errors" box is ticked; warnings are shown without blocking.

### Stage 6 (imagery + style): done
- XYZ/TMS imagery: OpenStreetMap, Esri World Imagery, IGN BD ORTHO, custom sources; disk cache
  (`<cache>/rosm/tiles`, 30 days) and memory cache (600 textures), parent tile shown while loading,
  opacity (menu or wheel on the layer row), east/north offset per source, attribution on the map.
- "Download…" window (Ctrl+Shift+↓): OSM map, area drawn with the mouse or typed, area in km² and
  API limit checked live; "Download visible area" keeps the old direct behaviour.
- Style: street names along roads, names and house numbers, openstreetmap-carto point-of-interest symbols
  (CC0, `tools/import_carto_symbols.py`), oneway arrows, filled multipolygons (assembled rings,
  holes, partial fill). 1 M nodes with labels: 2.1 ms CPU per frame.
- Not done: editor-layer-index imagery list, area bookmarks, Bing (key required).

### Formats opened (outside the initial plan)
- `.osm`, `.osm.gz`, `.osm.bz2`, `.osm.xz`, `.osm.pbf`, GeoJSON. A `.pbf` over 64 MB is only read inside the view
  (0.25 square degrees at most), complete ways, three parallel passes (Montpellier in the 259 MB
  Languedoc-Roussillon extract: 2.1 s). GeoJSON: new objects, layer marked "do not upload". Only a plain `.osm`
  is saved back to its file; the others go through "Save As".

### Stage 5 (OSM API): done, real upload not tried yet
- OAuth 2.0 PKCE login (public application, client id in `net.rs`, redirect
  `http://127.0.0.1:8113/oauth/callback`), token in the system keychain, one per server.
- Download of the visible area (into the active layer, a merge that keeps local modifications, or into a
  new layer). Checked for real on openstreetmap.org (read only).
- Upload: pre-upload checks (empty ways or > 2000 nodes, references to deleted objects, tags > 255
  characters), list of objects and export of the exact `.osc`, format aligned on JOSM's `OsmChangeBuilder`,
  server response fully checked before being applied, 409 conflict with "keep mine / take the
  server's", unknown outcome (disconnection, 502/503/504) that blocks any new upload until the changeset is checked.
- Tested end to end against `tools/mock_osm.py` (local fake server): upload, conflict, 504 failure.
  Automated runs (`--script`, `--screenshot`) can neither log in nor upload anywhere but locally.
- Not checked yet: real login on openstreetmap.org, token saved in the keychain, real upload.

### State on 2026-12-20: stages 0 to 4 done
- **Measured** on a 361 MB / 1,004,850 node file (sample.osm repeated 330 times): read + parse + index 2.2 s,
  GPU tiling 0.12 s, 1.5 ms CPU per frame in the overview, nothing redrawn when idle (`rosm --bench f.osm`).
- **Deviations from the plan**: no `puffin` or `criterion`; instead `--bench` and an F12 overlay (CPU frame time,
  rebuilt tiles). Multipolygons are not filled yet (stage 6). Preset labels in English
  (JOSM's translations are in a binary format, to be looked at later).
- **Automated tests**: 14 unit tests, and a `--script "click x y; key Q; …" --screenshot out.png` mode
  that injects fake events (without touching the real mouse) to check the interface.
- **Not checked**: the macOS build (GitHub CI ready in `.github/workflows/ci.yml`, not pushed yet) and the
  crash recovery dialog (autosave itself is checked).

Each stage ends with something that can be launched and tried.

| # | Stage | Deliverable | Estimate |
|---|---|---|---|
| 0 | **Skeleton** | Cargo workspace, winit + wgpu + egui window with the JOSM layout (menus, toolbar, left palette, empty panel column, status bar), GitHub Actions CI building Windows and macOS | 3–4 d |
| 1 | **Data + basic 2D rendering** | Compact storage + GPU tiles from the start. Open `sample.osm` and a large extract, pan/zoom by steps like JOSM, coloured ways/nodes/areas, click and rectangle selection, read-only tags panel, benchmarks + puffin overlay | 2–3 wk |
| 2 | **Editing** | Commands + undo/redo, select/draw modes, move, delete, tag editing, save `.osm`, autosave | 2 wk |
| 3 | **Actions + shortcuts** | Q/O/L/R/P/C/M/J/G/Shift+Y, copy/paste, JOSM keymap, command palette, status bar | 1–2 wk |
| 4 | **Presets** | JOSM XML parser, F3, preset form in the tags panel, autocompletion | 1–2 wk |
| 5 | **OSM API** | OAuth2 (dev server first), bbox download, changeset upload, simple conflicts | 1–2 wk |
| 6 | **Imagery + full style** | TMS tiles with cache, offset; icons, labels, partial fill, oneway arrows → rendering close to the screenshot | 2 wk |
| 7 | **Validation** | Validators of 1.6, results panel, block/warn before upload | 1 wk |
| 8 | **3D** | Geometry port (tests against `sample.osm`), orbit wgpu view with shadows, selection sync | 2–3 wk |
| 9 | **3D tools** (done) | 3D tag editor, quick input, roof picker, hover preview, 2D hints | 1–2 wk |
| 10 | **V1 polish** (done) | Relations/multipolygons, extrude, remote control 8111, search, preferences, `.msi` / signed `.app` packages | 2–3 wk |

Rough total: 4 to 6 months part time for a V1 usable every day.

The milestone that matters: **end of stage 5**, one can already download, edit, tag with presets and upload.

### Risks
- **Text/label rendering** on the map: the longest to get right (placement, collisions). Kept for stage 6.
- **Upload conflicts**: JOSM's dialog is rich; we start with "keep mine / take theirs" per object.
- **macOS**: for personal use, ad hoc signing is enough; signing + notarisation only for distribution.
  `tools/sign_macos_app.sh` gives every version the same identity (`io.github.rosm`), so that the keychain does not ask
  for the password again after each update. The price, accepted: a program of this Mac signed under that name can read the
  saved logins without a question. A paid certificate from Apple would avoid it. `cargo run` builds are not concerned:
  each one is a new program for the keychain.
- **Performance on large datasets**: tiling and compact storage must be in place from stage 1,
  or everything will have to be redone. It is the most expensive architecture decision to change.
- **OAuth2**: an application must be registered on openstreetmap.org (and on the dev server) with the
  loopback redirect URI.

## Styles (JOSM + OSM map preview)
- `crates/app/src/josm_style.rs`: generated by `tools/import_josm_style.py <elemstyles.mapcss>` (JOSM way/area rules, cascade in file order).
- `crates/app/src/carto_style.rs`: generated by `tools/import_carto_style.py <openstreetmap-carto checkout>` (colours from the .mss, z17 widths from line-widths.yaml).
- Theme chosen in View, remembered; `--theme carto` for screenshots; `sleep N` (seconds) in `--script`.
- Pixel comparison with OSM tiles: `python tools/compare_osm.py <file.osm> <lat> <lon> <zoom> <folder>` (options `--view`, `--imagery osm`, `--no-data`). On Port Marianne (up-to-date data): mean difference 11.0 → 7.5/255 at z18, 19.0 → 11.8 at z17; what remains is mostly text (font, placement).
