# rosm

Desktop OSM editor in Rust (egui/wgpu), modelled on JOSM. The plan and design choices are in `PLAN.md`.

## Language: everything is in English

All code, comments, identifiers, commit messages, docs and the software's own interface are written in English.
French exists only as a translation:

- Every user-visible string is written in English and wrapped in `i18n::tr!("…")` (a string literal; dynamic
  values go through named placeholders: `tr!("{count} objects", count = n)`, never `format!` around `tr!`).
  Labels stored in tables are translated where displayed with `i18n::translate(label)`.
- Each new or changed string gets its French translation in `crates/app/src/french/<area>.rs`.
  `cargo test -p rosm french` fails if a `tr!` string has no French entry or if placeholders differ.
- Use JOSM's English wording when JOSM has an equivalent.
- Not translated: logs, CLI errors, panics, OSM tag keys and values.
- The language is fixed at startup (Edit → Preferences, applied at the next start; `--lang en|fr` for one run).

## Naming and comments

Names say what a value is or does (`visible_bbox`, `selected_way_ids`, not `vb`, `s`): readers are often AI
agents that see one line at a time. Short names only for obvious idioms (`i`, `ui`, `ctx`, `x`/`y`).
Comments explain why, not what; no comment that restates the code.

## Shared crates: Casing

`osm` (data model, edits, files), `api`, `i18n` and `ui` (theme, dialogs, icons, splash cards, map view, imagery) are
not here: they are in [Casing](https://github.com/mariusvn/Casing), shared with landleft, and pinned to one commit in
the root `Cargo.toml`. To change them:

1. Edit the clone beside this repository (`../casing`), with a `[patch]` in `.cargo/config.toml` here, not committed
   (see "Shared crates" in `README.md`). Nothing specific to rosm goes there; landleft must keep working.
2. Push Casing first, wait for its CI, then set the new commit on the four lines of the root `Cargo.toml` and run
   `cargo build` so that `Cargo.lock` follows. Never pin a commit that is only on a branch to be rebased.

A new icon also goes to Casing (`crates/ui/assets/icons`). The graph below does not cover Casing.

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

## Branches: work on a branch, fast-forward main

`main` only receives work that the user has validated. Never commit or push to `main` directly.

1. **Branch** from an up-to-date `main` before the first change: `git switch -c <kind>/<short-name>`
   (`fix/shared-segment-node`, `feature/hatch-downloaded-areas`). Commit there, one change per commit as usual.
2. **Push the branch** (`git push -u origin <branch>`): CI runs on every push, on Windows and Linux.
   macOS is built only for tags and on demand; **it is not needed to merge**. To ask for it:
   `gh workflow run ci.yml --ref <branch>` (add `-f runner=self-hosted` for our own Mac, if its runner is on).
3. **Merge only when both hold**: the user has tried the change and said it is good, and CI is green on the
   branch's last commit (`gh run list --branch <branch>`, `gh run watch <id> --exit-status`).
4. **Merge as a fast-forward, never a merge commit**: rebase the branch on `main` (`git fetch`,
   `git rebase origin/main`); if that moved it, push it again (`git push --force-with-lease`) and wait for
   CI once more. Then `git switch main`, `git merge --ff-only <branch>`, `git push`.
5. **Delete the branch** once merged: `git branch -d <branch>`, `git push origin --delete <branch>`.

## Bumping the version and publishing a release

Versions follow semver below 1.0: a patch (`0.2.0` → `0.2.1`) for fixes and small additions, a minor
(`0.2.x` → `0.3.0`) for a set of new features. When the requested number is unusual (a jump to `1.x`), ask.

1. **Set the version in every place**, all to the same number:
   - `VERSION` at the root: the version the app shows (welcome screen) and sends to OSM servers, read by
     `VERSION` in `crates/app/src/main.rs`. Easy to forget: the crates' versions are not shown anywhere.
   - `version = "…"` on line 3 of every `crates/*/Cargo.toml` (app, b3d, presets).
   - `Cargo.lock`: run `cargo build` so it follows.
2. **Commit** these files alone as `Version X.Y.Z`, on a branch merged into `main` like any change (see
   above); the tag goes on that commit once it is on `main`.
3. **Tag** that commit with an annotated tag: `git tag -a vX.Y.Z -m "rosm X.Y.Z"`, then push the branch and the
   tag (`git push`, `git push origin vX.Y.Z`). If the tag has to move to a later commit, `git tag -f -a` and
   `git push -f origin vX.Y.Z`.
4. **Wait for CI** on the tag (`.github/workflows/ci.yml` runs on every push): `gh run list`, then
   `gh run watch <id> --exit-status`. All three jobs (Windows, macOS, Linux) must pass; they build the installers. A
   macOS job "cancelled" had no Mac at GitHub: `gh run rerun <id> --failed`.
5. **Download the installers** of that run: `gh run download <id> -D <scratch folder>`. Only two files go in
   the release: `rosm_X.Y.Z_x64_en-US.msi` (Windows) and `rosm_X.Y.Z_aarch64.dmg` (macOS), not the bare
   binaries.
6. **Write the notes** in the format of the earlier releases (`gh release view v0.2.0` to see one):
   - one sentence saying what kind of release it is;
   - the same `> [!WARNING]` block on rosm not being stable software;
   - `## New` and/or `## Fixed`: user-facing changes since the previous tag (`git log vPREV..vX.Y.Z`), in
     the interface's words, platform-specific items prefixed with **Windows** / **macOS**;
   - `## Installers`: the two files, with the macOS note (ad-hoc signed, not notarised: open it once, then System Settings → Privacy & Security → Open Anyway);
   - a last line linking to the [0.1.0 notes](https://github.com/mariusvn/ROSM/releases/tag/v0.1.0) for the
     features.
7. **Publish**: `gh release create vX.Y.Z --verify-tag --title "rosm X.Y.Z" --notes-file notes.md <msi> <dmg>`.
   It becomes the latest release.
