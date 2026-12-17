# Task M16-C2b: the client at the contract's draft 2 (finishing M16-C2: the fixture tests, the refusal fixture, the docs, the checks)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command and every Blender run with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. Blender always with `--threads 2` and `--samples 8`. If the system stops a run for low memory, don't start it again: report at once. While a run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the last phase's commit (its last edits never compiled), seed your build cache from its worktree (built at its code but for those edits) and build, in the background:
`git cherry-pick cdb40dd10 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aff084af43b51c8e1/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design and the contract (cite locations, never quote)
- `core/art_direction.md > Native Pixel Scale` (64 native px a grid unit); `systems/units.md > StrideMovement` (the walk drawn in step with the stride; StridePattern, StrideCycle).
- The asset contract, draft 2 (the Director's): `artifacts/director/art/contract.md` (grep `TeamColorGlow`, `stride`, `mask.png`, `sprite.json`: four short passages). The files and `sprite.json`'s schema: `docs/architecture/art-pipeline.md > The outputs` and `> sprite.json` (each animation's `clock`; the mask's blue). Its client section: `> In the client`.

## The map
- `crates/game/src/sprites/format.rs`: `CONTRACT` (11), the file's `px_per_gu` (22), `Animation` (49: `fps`, `looping`), `nearest_row` (75), `frame_at` (85: the time clock, a looping animation from its own phase, `phase_of` 98), `turret_offset` (104), its tests (from 139).
- `crates/game/src/sprites/draw.rs`: `SpriteSet::of` (93), `spawn_parts` (100), `place_sprite_parts` (246: each frame, the row and the frame chosen). The refusals at load (a kind keeps its placeholder, a warning naming the asset): `grep -n warn`.
- `crates/game/src/sprites/material.rs` (`SpriteMaterial::colour` 40, `shadow` 56; the params as the shader reads them, 24) and `sprite.wesl` (the tint by the mask's red, the shadow by its green: about 40 lines).
- The sim's stride: `Mover::stride` (`crates/sim/src/mover.rs` 272: where the unit is in its cycle, a share from 0 up to 1, back to 0 whenever it stands); a kind's pattern, `StridePattern` (`crates/sim/src/defs/units/movement_attrs.rs` 199, its parts; `DEFAULT_STRIDE_PATTERN` 248, 4 parts), through the unit def's movement attributes (`grep -n stride_pattern`).
- The fixtures: `crates/game/tests/fixtures/sprites/raptor/` (the render tool's `test_tank` rendered as a Raptor at 4 facings, at 32 px). The tool: `docs/architecture/art-pipeline.md > Running the tool`; its test assets `tools/render/tests/assets/test_tank` and `test_figure` (an infantry of boxes, its `move` on the stride clock, 2 frames); the tests' stage `tools/render/tests/stage.toml` (always pass `--stage`).

## What is done (commit `cdb40dd10`, WIP)
- **Goals 1 to 3 of the last brief, their 12 unit tests passing**: `format.rs`'s `Clock { Time (absent), Stride }`, any other value failing serde and the load warning naming the folder; `stride_frame(anim, stride)` (the stride wrapped into 0..1, times the frame count, floored); `draw.rs`'s `StrideTrack` (the last two ticks' `Mover::stride`, as `TurretTrack`; `at(alpha)` only forward, wrapping), `cells()` taking the smoothed stride; a stride `move` plays while the stride is non-zero (its rhythm runs on through a blocked step), a standing walker shows its idle; `sprites.rs`'s `parse_file` (split from `read_file`) and `stride_parts(kind)`: a stride animation whose frame count isn't a multiple of the pattern's parts is refused, as is one on a kind with no stride, each warning kept in `Sprites.refused`; the glow in `sprite.wesl` (`mix(rgb * tint, team.rgb, clamp(blue / alpha))`: the owner's colour as it is, unshaded), `clear_uncovered_tint` clearing blue under transparent pixels too.
- **The fixtures rendered at 64 px**: the Raptor from a copy of `test_tank` (cells 102 × 106 and 127 × 120); the walker, the Rifle Legionnaire, from `crates/game/tests/fixtures/sprite_sources/rifle_legionnaire/` (`move` frames 2 to 5 on the stride clock), 4 facings, 88 × 85.
- **Written, never compiled**: two app tests at the end of `tests/client/visuals/sprites.rs` (target `game`), `a_walker_s_frame_follows_its_stride` and `a_walk_that_breaks_the_stride_leaves_the_placeholder` (its `OrderKind::Stop` unconfirmed).

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **The tests**: `sprites.rs`'s `the_fixture_s_sprite_json_reads` at 64 px (`SU_PER_GU / 64.0`); the refusal fixture, `crates/game/tests/fixtures/sprites_refused/rifle_legionnaire/sprite.json` (the walker's, its `move`'s frames 3) and its sheets as the test needs them; the two app tests compiled and passing (`cargo test --workspace --test game sprites`): the walker's frame follows its stride as it walks, its idle when it stands; a stride sheet whose frame count breaks the pattern leaves the kind its placeholder, with the warning. Coded from this map: don't trace first; trace only what then fails.
2. **The docs**: `docs/architecture/art-pipeline.md > In the client` (about 169: the clock, the stride's frame and its refusal, the glow; about 189: blue cleared at the edges; about 177: the fixtures at 64 px and the walker's source).
3. **The checks** (below), and the subject without WIP.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
**M18-R2** (round infantry: the sim's movement, the Cults' units, sim tests), paused on its own branch. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`): not yours. Yours is the client's sprites (`crates/game/src/sprites*`, its tests and fixtures) and the doc above.

## Commit
One commit, `M16-C2: the client at the contract's draft 2: the glow, the stride's clock, 64 px`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The sim**, **the render tool** (`tools/render/`, its test assets included), **`art/`**, **the design**, **the contract**: a gap or contradiction in the contract or the design goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a run finish), and don't leave runs going when you report.

## Report
At most 10 lines: the tests (each, green or not); the docs; the checks (each, green or not); any gap.
