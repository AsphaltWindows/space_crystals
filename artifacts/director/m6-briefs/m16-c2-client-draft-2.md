# Task M16-C2: the client at the contract's draft 2: the glow, the walk on the stride's clock, the fixtures at 64 px

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); grep a run's output, never read it whole. **Run every cargo command and every Blender run with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. Blender always with `--threads 2` and `--samples 8`. If the system stops a run for low memory, don't start it again: report at once. While a run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at master's code, the client included) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-abbbdc07f949ad7cc/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design and the contract (cite locations, never quote)
- `core/art_direction.md > Native Pixel Scale` (64 native px a grid unit); `systems/units.md > StrideMovement` (the walk drawn in step with the stride; StridePattern, StrideCycle).
- The asset contract, draft 2 (the Director's): `artifacts/director/art/contract.md` (grep `TeamColorGlow`, `stride`, `mask.png`, `sprite.json`: four short passages). The files and `sprite.json`'s schema: `docs/architecture/art-pipeline.md > The outputs` and `> sprite.json` (each animation's `clock`; the mask's blue). Its client section: `> In the client`.

## The map
- `crates/game/src/sprites/format.rs`: `CONTRACT` (11), the file's `px_per_gu` (22), `Animation` (49: `fps`, `looping`), `nearest_row` (75), `frame_at` (85: the time clock, a looping animation from its own phase, `phase_of` 98), `turret_offset` (104), its tests (from 139).
- `crates/game/src/sprites/draw.rs`: `SpriteSet::of` (93), `spawn_parts` (100), `place_sprite_parts` (246: each frame, the row and the frame chosen). The refusals at load (a kind keeps its placeholder, a warning naming the asset): `grep -n warn`.
- `crates/game/src/sprites/material.rs` (`SpriteMaterial::colour` 40, `shadow` 56; the params as the shader reads them, 24) and `sprite.wesl` (the tint by the mask's red, the shadow by its green: about 40 lines).
- The sim's stride: `Mover::stride` (`crates/sim/src/mover.rs` 272: where the unit is in its cycle, a share from 0 up to 1, back to 0 whenever it stands); a kind's pattern, `StridePattern` (`crates/sim/src/defs/units/movement_attrs.rs` 199, its parts; `DEFAULT_STRIDE_PATTERN` 248, 4 parts), through the unit def's movement attributes (`grep -n stride_pattern`).
- The fixtures: `crates/game/tests/fixtures/sprites/raptor/` (the render tool's `test_tank` rendered as a Raptor at 4 facings, at 32 px). The tool: `docs/architecture/art-pipeline.md > Running the tool`; its test assets `tools/render/tests/assets/test_tank` and `test_figure` (an infantry of boxes, its `move` on the stride clock, 2 frames); the tests' stage `tools/render/tests/stage.toml` (always pass `--stage`).

## Goals, in this order (amend your commit after each)
1. **The format** (`format.rs`): each animation's `clock` read: `"time"` when absent (a draft-1 file still loads), `"stride"`, any other refused at load naming the asset. A stride animation's frame picked from a stride phase (a pure function beside `frame_at`: the cycle's share times the frame count, wrapping; the first frame at 0). At load, a stride animation whose frame count isn't a multiple of its kind's StridePattern's parts is refused, naming the asset (the contract's rule). Tests for each.
2. **The walk on the stride's clock** (`draw.rs`): a unit's stride animation follows its `Mover::stride`, smoothed between ticks as its position is (wrapping at 1, not running back through the cycle); its time animations as before.
3. **The glow** (`sprite.wesl`, `material.rs` if its params need it): the owner's colour mixed in at full brightness by the mask's blue share, unshaded, whatever the light; a pixel with no blue as before. The shader can't run in a headless test: keep the change to the lines the contract asks for, and say in your report how it mixes.
4. **The fixtures at 64 px** (Blender, `--threads 2`, `--samples 8`): the Raptor re-rendered from `test_tank` at the tool's 64 px, over the old files; a walker fixture for the stride clock, an infantry kind of your choice with a 4-part pattern, from a source of its own under `crates/game/tests/fixtures/` (`test_figure`'s model, its `move` 4 frames on the stride clock), rendered at 4 facings. The client's tests that read the fixtures brought to 64 px; new app tests: the walker's frame follows its stride as it walks and is the first frame when it stands; a stride sheet whose frame count breaks the pattern leaves the kind its placeholder, with the warning.
5. **The docs**: `docs/architecture/art-pipeline.md > In the client` (the clock, the stride's frame and its refusal, the glow, the fixtures at 64 px and the walker's source).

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
At most 10 lines: the clock and the stride's frame (how it smooths between ticks); the refusal; the glow's mix; the fixtures (sizes, render times); the tests (each group, green or not); the checks (each, green or not); any gap in the contract or the design.
