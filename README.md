# <img src="crates/app/assets/logo/rosm-128.png" alt="" width="40" align="top"> rosm

A desktop OpenStreetMap editor written in Rust, modelled on [JOSM](https://josm.openstreetmap.de/).
It keeps JOSM's layout and shortcuts, with GPU rendering and a built-in 3D view of buildings.
It runs on Windows and macOS, in English or French.

![rosm editing a city block, with the 3D view open](docs/screenshot.webp)

It is a personal work tool: it keeps the core of JOSM and leaves out MapCSS, plugins and scripting.
The project is young and nothing has been released as a stable version yet.

> [!WARNING]
> **rosm is not stable software.** It may contain bugs that corrupt data, including data uploaded to
> openstreetmap.org. You use it at your own risk: you alone are responsible for the edits you upload to any
> OpenStreetMap server, and the author accepts no liability for them or their consequences. Check every change
> before uploading it, and follow the [OSM contributor terms](https://osmfoundation.org/wiki/Licence/Contributor_Terms).

## What it does

- **Data**: opens and saves `.osm`, `.osm.gz`, `.osm.bz2`, `.osm.xz`, `.pbf` and GeoJSON.
  The whole layer is kept in memory in a compact form, with a spatial index.
- **Editing**: selection, drawing ways and buildings, extrude mode (X), moving, rotating and scaling.
  It also has the usual JOSM tools (orthogonalize, circle, merge, split, terraced houses,
  multipolygons…), with undo and redo.
- **Relations**: creating a relation from the selection, and a relation editor for members and roles.
- **Search** (Ctrl+F): JOSM's search syntax for the common cases (`highway=*`, `type:way`, `name:text`, `-`, `OR`).
- **Tags and presets**: tag editor, JOSM presets (`defaultpresets.xml`), preset search and
  command palette (Ctrl+K).
- **Rendering**: tiled GPU 2D map (wgpu), with two themes: one close to JOSM, one close to the
  openstreetmap.org map. It only renders when something changes.
- **Imagery**: XYZ/TMS backgrounds with a disk cache, custom sources and offset.
- **3D view**: buildings in the Simple 3D Buildings scheme, with 14 roof shapes, shadows and ambient occlusion.
  A "3D Building" panel edits height, roof, direction and slope.
- **3D building editing**: an "Edit in 3D" mode, SketchUp style, for a building's `building:part`s.
  - Parts are drawn as rectangles or polygons on the floor, on a top or on a wall, then pulled up to build or pushed
    in to carve.
  - Snapping goes to nodes, midpoints, edges and wall directions.
  - Additions are clipped to the building's footprint and to the free space.
  - There is also "Fill the rest" and merging of parts.
  - On leaving, it checks coverage, heights and overlaps.
- **OSM server**: OAuth 2.0 login (PKCE), downloading an area and uploading a changeset.
  Before uploading, rosm validates the changes, compares them with the server's current data (far moves,
  ways losing nodes, removed tags, deletions, objects changed meanwhile: each must be confirmed), fills the
  changeset's source with the imagery used, and handles
  conflicts; it refuses to upload the same changeset twice.
- **Private servers**: landleft or any other server with OSM's API 0.6, by its address (Edit → Preferences →
  Connection, no restart). Each layer stays tied to the server its data comes from, in saved files and autosaves too,
  and cannot be uploaded to another one. landleft's worlds are recognised wherever they are served.
  The download window shows the server's own map: landleft's by itself, another one from its XYZ address.
  The tags invented in a landleft world are offered as presets and while typing a tag.
- **Remote control**: the JOSM protocol on port 8111 (`load_and_zoom`, `zoom`, `load_object`, `imagery`, `import`,
  pre-filled changeset tags), so openstreetmap.org and HOT's Tasking Manager can open their work in rosm, and
  `landleft_connect`, with which landleft asks to be the server rosm works on (rosm asks you first).
  Off by default: Edit → Preferences.
- **Safety**: autosave, crash recovery and atomic saving.
- **Languages**: English (default) and French, chosen in Edit → Preferences (applied at
  the next start).

The design choices and stages are in [PLAN.md](PLAN.md).

### Making 3D buildings has never been easier

Select a building, click "Edit in 3D", draw a shape and pull it up. Draw on a wall or a roof and push to carve.
rosm writes the `building:part`s and their heights for you.

![Drawing, pulling up and carving building parts in the 3D editing mode](docs/edit-3d.gif)

## Building and running

It needs a recent stable Rust toolchain (edition 2024).

```
cargo run --release -p rosm -- data/sample.osm
```

`cargo test --workspace` runs the tests.

Installers are built with [cargo-packager](https://github.com/crabnebula-dev/cargo-packager)
(`cargo install cargo-packager --locked`), from `crates/app`: `cargo packager --release --formats wix` gives an
`.msi` on Windows, `--formats app,dmg` an `.app` and a `.dmg` on macOS (neither signed nor notarised), in
`target/packages/`. The CI builds them (macOS only for tags or on demand) and keeps them as artifacts. The package version is the one in
`crates/app/Cargo.toml`: keep it equal to `VERSION`. The repository is a workspace of three crates:

| Crate | Role |
|---|---|
| `presets` | reading JOSM presets |
| `b3d` | 3D meshing of buildings (no GPU) |
| `app` | the `rosm` application: window, map, panels, 2D and 3D rendering |

### Shared crates

Four more crates come from [Casing](https://github.com/mariusvn/Casing), the library rosm shares with its sibling
landleft: `osm` (data model, formats, editing operations, validation, osmChange), `api` (OAuth, download, upload to the
OSM API), `i18n` (translations) and `ui` (theme, icons, dialogs, splash, imagery). The root `Cargo.toml` pins them to
one commit. To change them and rosm together, clone Casing beside rosm and add this to `.cargo/config.toml` here,
without committing it:

```toml
[patch."https://github.com/mariusvn/Casing"]
api = { path = "../casing/crates/api" }
i18n = { path = "../casing/crates/i18n" }
osm = { path = "../casing/crates/osm" }
ui = { path = "../casing/crates/ui" }
```

`tools/` holds Python development scripts: importing the JOSM and openstreetmap-carto styles, comparing the
rendering with OSM tiles, and a local fake OSM server to test uploads without touching the real database.

### Useful options

- `--lang en|fr`: interface language for this run.
- `--theme carto`: theme close to openstreetmap.org.
- `--view lat,lon,zoom`: starting view.
- `--bench file.osm`: measures loading, indexing and tessellation without opening a window.
- `--screenshot out.png`, `--script "…"`: screenshots and simulated input for automated checks.
- `ROSM_SERVER=http://127.0.0.1:9077`: uses a local server (`python tools/mock_osm.py`) instead of
  openstreetmap.org, whatever the preferences say.

### Translations

Interface strings are written in English in the code and wrapped in `i18n::tr!("…")`; named placeholders carry
dynamic values (`tr!("{count} objects", count = n)`). The French text lives in `crates/app/src/french/`.
`cargo test -p rosm french` fails if a `tr!` string has no French translation.

## Third-party content

Also summed up in [NOTICE](NOTICE).


- Two files come from [JOSM](https://josm.openstreetmap.de/) and are under the GPL, version 2 or later
  ([licenses/GPL-2.0.txt](licenses/GPL-2.0.txt)), not under rosm's MIT licence:
  - `data/defaultpresets.xml`: JOSM's presets, unchanged apart from a licence comment at the top;
  - `crates/app/src/josm_style.rs`: generated by `tools/import_josm_style.py` from JOSM's `elemstyles.mapcss`.

  The tag rules of the validator, in Casing's `osm` crate, come from JOSM under the same licence.
- The symbols in `crates/app/assets/carto/` come
  from [openstreetmap-carto](https://github.com/openstreetmap-carto/openstreetmap-carto), under CC0.
- The `.osm` files in `data/` are OpenStreetMap extracts, © OpenStreetMap contributors,
  under the ODbL.

## AI-assisted development

Most of the code, tests and documentation in this repository were written by an AI
(Claude, by Anthropic, through Claude Code). The work followed the author's instructions, and the author
reviewed and tested the results. The repository also holds a code graph (`graphify-out/`) and a `CLAUDE.md` that
guide these agents.

As with any OSM editor, check your changes before uploading them.

## Contributing

Bug reports, suggestions and pull requests are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

rosm's own source code is under the [MIT licence](LICENSE): every file of this repository except the
third-party content listed above, which keeps its own licence. The licences of the Rust dependencies are in
[THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt), regenerated with
`cargo about generate about.hbs -o THIRD-PARTY-LICENSES.txt`.
The release binaries embed the JOSM presets and style rules, which are under the GPL (version 2 or
later): a binary as a whole is therefore distributed under the terms of the GPL, while rosm's code taken on its
own stays MIT.
