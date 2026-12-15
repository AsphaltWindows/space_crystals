# Task M16-B1b: the client draws a unit by its sprites: wire, build, fixture, tests (finishing M16-B1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The earlier phase spent its whole context reading: you have its map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Bevy's source:** only by grep, only `bevy_sprite_render-0.20.1/src/mesh2d/` (`color_material.rs` and `color_material.wesl` are the reference material and shader) under `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`. **Run every cargo command and every Blender run with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. Blender always with `--threads 2` and `--samples 8`. If the system stops a run for low memory, don't start it again: report at once. While a run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at master's code) and build, in the background:
`git cherry-pick fe9d4533c && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3006371ce0a2c2b7/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design and the contract (cite locations, never quote)
`core/art_direction.md > Unit Facings`, `> Native Pixel Scale` (the scaling method is the client's), `> Elevation Display`; `artifacts/director/art/contract.md > Parts, facings and orientations`, `> The sprites`; `sprite.json`'s schema: `docs/architecture/art-pipeline.md > sprite.json`.

## What is done (commit `fe9d4533c`, WIP, never compiled: the module isn't declared)
- `crates/game/src/sprites/format.rs`: `SpriteFile`, `PartFile`, `Animation` (serde); `nearest_row`, `frame_at`, `phase_of`, `turret_offset`, with unit tests.
- `crates/game/src/sprites.rs`: `SpritesPlugin { dir }` (registers the material, loads at Startup into `Sprites { by_kind }`; a kind it can't draw: a warning, its placeholder kept); `kind_named` (folder name to kind); the colour sheet sRGB with its transparent texels black, the mask linear; `default_dir()`; a test `the_fixture_s_sprite_json_reads` (its fixture not made yet).
- `crates/game/src/sprites/material.rs` and `sprite.wesl`: `SpriteMaterial` and its shader: the tint `rgb × mix(1, team / team_grey, red)`, the shadow `black × green × alpha`, crisp sampling with `fwidth`. In a headless app only the asset type is registered.
- `crates/game/src/sprites/draw.rs`: `SpriteDraw` (a `SystemParam`) with `spawn_parts`; `SpritedVisual`, `SpritePart`; `place_sprite_parts`; meshes cached per cell; `part_transform` (the visual still turns and each part undoes the turn).
- `crates/game/src/coords.rs`: `DrawLayer::Shadows` (base index 1.7).

## Goal, in this order (amend the commit after each)
1. **Declare and build**: `pub mod sprites` in `lib.rs`; `SpritesPlugin` added before `ObjectRenderPlugin`; an `AppConfig.sprites` field and the flag `--sprites <dir>` (`cli.rs` 133 to 175 and 368, `cli/usage.rs`). Build, fix what fails. The shader's imports: as `color_material.wesl`'s; `embedded_asset!`/`embedded_path!` as Bevy 0.20 has them (grep one use in `bevy_sprite_render`); the material only where the render sub-app exists. If the shader or the material still fails after a few tries, stop and report the errors; don't rewrite the approach.
2. **Wire it** (`object_render/systems.rs`, `sync_object_visuals`, line 24): a unit whose kind has sprites and whose key isn't underground is drawn by them: no `Mesh2d` on its visual (`Visibility::default()`), `spawn_parts`, no placeholder barrel when the kind has a `turret` part, no facing tick (the sprite shows its facing). The owner's colour: factor the colour match out of `visual_mesh` (`object_render.rs`, about 360) and use it for the tint. **Simplify the turn**: a sprited visual is placed unturned (facing 0 in `place_object_visuals` when it has `SpritedVisual`), and `part_transform` drops its undoing, so a part's offset is in screen axes as `sprite.json` gives it. Chain `place_sprite_parts` after `place_object_visuals` in the plugin (`object_render.rs`, about 240).
3. **The shadow's opacity**: `sprite_shadow_alpha` in `crates/game/src/tuning/look.rs` (grep how its other values are declared), its doc saying it is the Art Director's to tune.
4. **No dark fringe**: the colour sheet's transparent texels are black, so a sample at a silhouette's edge is premultiplied: blend it as premultiplied (or divide by its alpha) so an edge never darkens.
5. **The fixture**: copy `tools/render/tests/assets/test_tank` to `target/fixture_src/raptor` (the folder's name is the kind; `target/` is never committed), then `blender -b --factory-startup --python tools/render/render.py -- target/fixture_src/raptor crates/game/tests/fixtures/sprites/raptor --stage tools/render/tests/stage.toml --facings 4 --samples 8 --threads 2`. Commit the fixture (its sheets and `sprite.json`). Nothing goes under `crates/game/assets/`.
6. **Tests**: the unit tests of `format.rs` and `the_fixture_s_sprite_json_reads` green; app tests (find how the client's tests build an app: `grep -rln 'App::new' crates/game/src crates/game/tests | head -3`): with the fixtures as the sprites folder, a Raptor drawn by its sprites (its visual has no `Mesh2d`, a hull, a turret and a shadow part), its hull's row after it turns, its turret's row after its turret turns; a GDO unit of another kind drawn as today.
7. **Docs**: `docs/architecture/art-pipeline.md`, a section "In the client": the folder and the flag, the parts and their rows, the anchors, the animations' clock, the tint's formula, the edges, the shadow, the scaling.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
**M15-SM1** or its finisher (infantry strides: `crates/sim/src/`, the sim's tests). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the client (`crates/game/`) and the doc above.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M16-B1: the client draws a unit by its sprites`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Not this phase**: buildings, remembered structures, construction sites, aircraft, muzzle flashes, `fire` and `death`.
- **The sim**, **the render tool** (`tools/render/`), **`art/`**, **the design**, **the contract**: a gap goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave runs going when you report.

## Report
At most 10 lines: what built and what you fixed in the earlier code; the wiring; the edges; the fixture (its files and sizes); the tests (each group, green or not); the checks (each, green or not); any gap.
