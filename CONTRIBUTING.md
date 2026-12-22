# Contributing to rosm

Thanks for your interest in rosm. It is a young, personal project, so contributions are welcome but reviewed
with care: the editor can upload to the real OpenStreetMap database, and a bug there damages other people's data.

## Reporting a bug or suggesting a feature

Use the issue templates on GitHub:

- **Bug report**: what you did, what you expected, what happened, your OS and rosm version. If the bug touches
  data, say whether anything was uploaded and give the changeset number.
- **Suggestion**: the problem you want solved first, then the solution you have in mind. Say how JOSM handles
  it if it does: rosm follows JOSM's behaviour and wording where it can.

Before opening an issue, search the existing ones. Report security problems privately to the maintainer instead
of in a public issue.

## Before you write code

For anything bigger than a small fix, open an issue first so we can agree on the approach. Read
[PLAN.md](PLAN.md): it holds the design choices, the stages and what is deliberately left out (MapCSS, plugins,
scripting). rosm is a work tool: no decorative effects, no inertia, zoom by steps as in JOSM.

## Building and testing

```
cargo run --release -p rosm -- data/sample.osm
cargo test --workspace
```

- Every change must keep `cargo test --workspace` green and build without warnings.
- New logic (a parser, an edit operation, anything that changes uploaded data) comes with a test.
- Check interface changes in the real app. `--script "…" --screenshot out.png` drives it with simulated input
  (see `crates/app/src/script.rs`).
- **Never test uploads against openstreetmap.org.** Run `python tools/mock_osm.py 9077 data/sample.osm` and
  start rosm with `ROSM_SERVER=http://127.0.0.1:9077` (and `ROSM_TOKEN=mock-token`). Automated runs refuse to
  upload anywhere but locally.

## Code guidelines

- **English everywhere**: code, comments, identifiers, commit messages, docs and the interface.
- **Interface strings** are written in English inside `i18n::tr!("…")`. Dynamic values go through named
  placeholders: `tr!("{count} objects", count = n)`, never `format!` around `tr!`. Every new or changed string
  gets its French translation in `crates/app/src/french/<area>.rs`; `cargo test -p rosm french` fails otherwise. Use
  JOSM's English wording when JOSM has an equivalent. Logs, CLI errors and OSM tag keys and values are not
  translated.
- **Names say what a value is or does** (`visible_bbox`, `selected_way_ids`, not `vb` or `s`). Short names only
  for obvious idioms (`i`, `ui`, `ctx`, `x`/`y`).
- **Comments explain why**, not what the code already says.
- Keep the structure that exists: data model and edits in `osm`, server access in `api`, interface in `app`. `osm`,
  `api`, `i18n` and `ui` are in the [Casing](https://github.com/mariusvn/Casing) repository, shared with landleft.
  Edits go through `osm::Edit` so that they can be undone and are uploaded correctly.
- Do not add a dependency for a few lines of code.
- When `Cargo.lock` changes, regenerate the dependency licences: `cargo about generate about.hbs -o THIRD-PARTY-LICENSES.txt`
  (`cargo install cargo-about --locked --features cli`).
- Run `cargo fmt` if you like, but do not reformat files you do not otherwise change.

## Pull requests

- One topic per pull request, with a description of what changes for the user and how you checked it.
- Write commit messages in English, in the imperative ("Add the relation editor"), with a body when the reason
  is not obvious.
- Update `README.md` or `PLAN.md` when your change affects what they describe.
- By contributing, you agree that your code is released under the [MIT licence](LICENSE).

## AI-assisted contributions

Much of rosm was written with an AI assistant (see the README). AI-assisted pull requests are accepted on the
same terms as any other: you are responsible for every line, you have read and tested it, and you can explain
it. The repository holds a code graph in `graphify-out/` and a `CLAUDE.md` with the rules above for agents.
