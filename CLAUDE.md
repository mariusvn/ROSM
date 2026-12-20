# rosm

Desktop OSM editor in Rust (egui/wgpu), modelled on JOSM. The plan and design choices are in `PLAN.md`.

## Language: everything is in English

All code, comments, identifiers, commit messages, docs and the software's own interface are written in English.
French exists only as a translation:

- Every user-visible string is written in English and wrapped in `i18n::tr!("…")` (a string literal; dynamic
  values go through named placeholders: `tr!("{count} objects", count = n)`, never `format!` around `tr!`).
  Labels stored in tables are translated where displayed with `i18n::translate(label)`.
- Each new or changed string gets its French translation in `crates/i18n/src/fr/<area>.rs`.
  `cargo test -p i18n` fails if a `tr!` string has no French entry or if placeholders differ.
- Use JOSM's English wording when JOSM has an equivalent.
- Not translated: logs, CLI errors, panics, OSM tag keys and values.
- The language is fixed at startup (View → Language, applied at the next start; `--lang en|fr` for one run).

## Naming and comments

Names say what a value is or does (`visible_bbox`, `selected_way_ids`, not `vb`, `s`): readers are often AI
agents that see one line at a time. Short names only for obvious idioms (`i`, `ui`, `ctx`, `x`/`y`).
Comments explain why, not what; no comment that restates the code.

## Finding the files to change: use graphify

The repository has a code graph in `graphify-out/` (symbols, calls, imports, communities). **Before searching
by hand (grep, opening files at random), query the graph** to learn which files and lines to touch, then read
only those.

- `graphify def NAME`: where `NAME` is defined (`file:line`).
- `graphify callers NAME` / `graphify callees NAME`: who calls it, what it calls. Use before changing a
  signature or shared behaviour.
- `graphify outline crates/app/src/net.rs`: the symbols of a file with their lines.
- `graphify chain A B`: the call path from A to B.
- `graphify tests NAME`: the tests that exercise it.
- `graphify query "question in the code's words"`: for a feature that spans several files
  (e.g. `graphify query "upload changeset conflict"`). Add `--budget 1500` if the answer is cut off.
- `graphify-out/GRAPH_REPORT.md`: overview (communities, central nodes).

The graph can lag behind the code: always confirm in the file what it says before editing.
After changing code, update it (AST extraction, no LLM, a few seconds):

```
graphify update .
```

`crates/app/assets/` (SVG icons) is excluded from the graph through `.graphifyignore`.
