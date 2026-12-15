# Task M16-B1: the client draws a unit by its sprites: the facing, a turret over its hull, the team tint, the shadow (the first of two phases)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command and every Blender run with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. Blender always with `--threads 2` and `--samples 8`. If the system stops a run for low memory, don't start it again: report at once. While a run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code, the client included) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a48cd83d752ef3ac1/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design and the contract (cite locations, never quote)
- `core/art_direction.md > Unit Facings`, `> Native Pixel Scale` (the scaling method is the client's to choose), `> Projection`, `> Elevation Display` (an object drawn at the terrain height of its position).
- The asset contract (the Director's): `artifacts/director/art/contract.md > Parts, facings and orientations`, `> The model's names`, `> The sprites`. The files the render tool writes and `sprite.json`'s schema: `docs/architecture/art-pipeline.md > The outputs` and `> sprite.json` (read those two sections whole: they are short).

## The map
- `crates/game/src/object_render.rs`: `ObjectVisual` (80), `MeshKey` (105 to 195: what a visual is drawn as), `ObjectVisualAssets`, `ObjectVisuals`, the plugin (232), `object_height` (258), `draw_layer` (271), `object_transform` (281), `object_mesh` and `visual_mesh`, `player_color` (433).
- `object_render/systems.rs`: `sync_object_visuals` (24: spawns and despawns the visuals when the sim changes), `place_object_visuals` (219: every frame, the position and facing interpolated with `RenderAlpha`, placed by `object_transform`), `unfold_scale`.
- `object_render/look.rs` (`Look::of`), `object_render/turret.rs` (`TurretTrack`: a turret's facing between ticks, `at(alpha)`; `place_barrels`, 133), `object_render/refraction.rs` (Refract's look).
- `crates/game/src/coords.rs`: one world unit is one su (`SU_PER_GU` to a grid unit); `facing_to_rotation` (a sim facing: 0 east, clockwise on screen), `lerp_facing`, `DrawLayer` and `z_at` (the y-sort), `ground_translation`.
- `crates/game/src/cli.rs` (133 to 150): the flags.
- The render tool: `docs/architecture/art-pipeline.md > Running the tool`; its test tank `tools/render/tests/assets/test_tank` (a `hull` and a `turret`, `idle` and `move`); the tests' stage `tools/render/tests/stage.toml` (there is no `art/stage.toml` yet: always pass `--stage`).

## Goal, in this order (amend your commit after each)
1. **Loading** (a `sprites` module of the client's): at startup, every `<kind>/sprite.json` under the sprites folder, default `crates/game/assets/sprites/`, or the folder a new flag `--sprites <dir>` gives (for fixtures and checks; it may lie outside Bevy's asset root). Parsed with serde; a contract version other than 1, a missing sheet or a part the client can't draw: a warning, and that kind keeps its placeholder. The colour sheet sRGB, the mask linear data. No game kind has sprites yet, so the default folder may be missing: no warning then. A kind without sprites keeps today's look exactly.
2. **A unit drawn by its sprites**, in place of its placeholder mesh, for a ground unit whose kind has them (`body`, or `hull` and `turret`):
   - each part a quad, never rotated: its row is the facing nearest its interpolated heading (facing `i` of `N` is heading `i × 360° / N`; any `N` from `sprite.json`, 4 in the fixture);
   - the body or hull anchored at the object's drawn ground position (at its terrain height, as `object_transform` places it), a native pixel `SU_PER_GU / px_per_gu` su, read from `sprite.json`, never a constant (the scale may change);
   - the turret at its own interpolated heading (`TurretTrack`), its anchor at the hull's anchor plus the hull's `turret_pivot` `(dx, dy)` for the hull's row and column, drawn just above the hull;
   - the y-sort and layers as today's (`draw_layer`, `z_at`);
   - what the placeholder shows besides its mesh (selection, health, the facing tick if any, Refract's look, a stasis, the Disabled mark, the unfold) stays for a sprite-drawn unit; where a look changes the placeholder's own mesh or material, give the sprite the same, or list it in your report for the next phase.
3. **Animations**: `move` while the unit moves, `idle` otherwise (a part without `move` draws `idle`), each looping at its fps, a non-looping one holding its last frame. The clock is the sim's time (ticks plus the render alpha: a paused game holds its frames, a faster replay plays them faster), each object's frames offset by its id so a group doesn't step in time.
4. **The team tint**, in a 2D material and shader of the client's own: where the mask's red is above 0, the pixel's shading, rendered on the grey `team_grey`, carries the owner's colour (`player_color`) in the red's proportion; in linear light; the formula in the docs. Objects of one kind, part and owner share a material: don't make one per object or per frame.
5. **The shadow**: the mask's green drawn as a flat translucent dark, its opacity one value in the client's look tuning (`ClientTuning`'s look), its doc saying it is the Art Director's to tune; in a layer of its own, above the terrain and below every object.
6. **The scaling** (`core/art_direction.md > Native Pixel Scale`): crisp at any scale, 2.14× at 1920 px wide included, and while a sprite moves: each native pixel's edges antialiased over one screen pixel (linear sampling at the texel's centre, blended only within a screen pixel of its edges), never blurred, never shimmering as the sprite crosses screen pixels.
7. **The fixture**: the test tank rendered as `raptor` (copy `tools/render/tests/assets/test_tank` to a scratch folder inside your worktree named `raptor`, then `--facings 4 --samples 8 --threads 2 --stage tools/render/tests/stage.toml`) into `crates/game/tests/fixtures/sprites/raptor/`. A fixture is a test asset, never the game's look: nothing goes under `crates/game/assets/`.
8. **Tests**: the pure parts (the row nearest a heading for 4, 16 and 32 facings, across 0° and 360°; the turret's anchor from the pivot; the frame at a time for a looping and a non-looping animation, the offset by id; the fixture's `sprite.json` parsed); and the app (`--sprites` at the fixtures: a Raptor drawn by its sprites with no placeholder mesh, its hull's row after it turns, its turret's row after its turret turns, its shadow drawn; a GDO unit without sprites as today). Find how the client's tests build an app (`grep -rln 'App::new' crates/game/src crates/game/tests | head`).
9. **Docs**: `docs/architecture/art-pipeline.md`, a section "In the client": the folder and the flag, the parts and their rows, the anchors, the animations' clock, the tint's formula, the shadow, the scaling; `ARCHITECTURE.md`'s row for the module if its table lists modules.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
**M15-SM1** (infantry strides: `crates/sim/src/`, the sim's tests). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`): not yours. Yours is the client (`crates/game/src/`, `crates/game/tests/`) and the docs above.

## Commit
One commit, `M16-B1: the client draws a unit by its sprites`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Not this phase**: buildings (their orientations), remembered structures, construction sites, aircraft, muzzle flashes, `fire` and `death`: the next phase's.
- **The sim**, **the render tool** (`tools/render/`), **`art/`**, **the design**, **the contract**: a gap or contradiction in the contract or the design goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave runs going when you report.

## Report
At most 10 lines: the module and its parts; how the tint, the shadow and the scaling work (a line each); the looks of the placeholder carried over or left; the tests (each group, green or not); the checks (each, green or not); any gap in the contract or the design.
