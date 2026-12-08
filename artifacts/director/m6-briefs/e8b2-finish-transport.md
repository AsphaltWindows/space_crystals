# Task E8b-2: finish E8b, the Transport's minimap pick, shimmer and golden: run, bless, check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply. Don't read `ARCHITECTURE.md` or other briefs but E8b's (below). Keep tool output short (head, grep, cut, `-q`), and read files by the lines you need: the client's files are large.

## Your starting point
Your worktree starts at origin/master. Bring in the work: `git merge --ff-only worktree-agent-a7a98dd553bc6eb44`, one commit, `E8b: ... WIP` (`9224c36d`), whose author ran out of context. Its brief, for what was to be built and its acceptance: `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/e8b-transport-minimap-look-golden.md` (its Goal, Tests and Checks).

## What its author reported
- **The minimap pick:** `crates/game/src/hud/minimap/pick.rs` (`pick_unit(frame, ground, units, valid)`, `PICK_SLACK_TEXELS = 1.0`: a unit is touched when the click's texel is within `dot_texels/2 + slack` of its dot's centre on both axes; the nearest that `valid` takes, ties to the lower id), called from `command_ui/systems.rs::minimap_pick` in `click_targets`' minimap branch for `PanelCommand::CastOn` only; the candidates are the player's own units with a dot (`raster::dot_at`); `valid` is `resolution::cast_on_target` on the new `MapTarget::on_object`; nothing picked falls back to `on_ground` (the invalid-target feedback).
- **The shimmer:** `crates/game/src/combat_effects/shimmers.rs` (`shimmers`, `shimmer_shape`), drawn from `draw.rs` before the buff marks: a pale cyan ring round the unit's body pulsing 3 times a second by sim time (a placeholder), for every unit in a Transport's delay the viewer sees.
- **Tests:** `cargo test -p space_crystals --test game transporter_ui` passes, 11 of 11 (5 new: a lone unit, a clump, the ground and an enemy, a click with no cast awaited, the shimmer for both players until the arrival).
- **Not run:** `pick.rs`'s unit tests (`cargo test -p space_crystals --lib pick`).
- **The golden, written, never run nor blessed:** `colonists::transporter` at the end of `crates/sim/tests/golden/colonists.rs`; registered in `golden/main.rs` (fifty-four, "the Colonists' nine") and `crates/game/tests/replay.rs` (`played` 54); described in `docs/architecture/replays-and-golden-hashes.md`. Its ticks are a guess: the Transporter (id 7) out about tick 403 with 50 energy, regaining 0.75 a second; moved at 600; the Lancer's Transport (50 energy) Shift-queued at 601; the Drone's (25) at 1040; the end at 1200.
- **Docs:** done (`client-architecture-command-ui.md`, `client-architecture-visuals.md`).

## Goal
1. **`pick.rs`'s unit tests** pass (fix the test or the code; say which).
2. **The golden:** make it do what E8b's brief asks (a Transporter trained at a Robo Portal with a Relay Array transports a Drone and a Lancer, one of them Shift-queued): check that both transports happen (each a `SimEvent::Transported`, or the units' positions beside the Transporter afterwards), moving its ticks until they do; then bless it once as the replays doc says, and see it pass.
3. **The checks**, once each, at the end:
   - `cargo test --workspace --no-fail-fast` to the end (only your new golden may be new; none may move: one that does is a finding, report it, don't re-bless);
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - `cargo test --workspace --test sim_game design_citations` and `cargo test -p space_crystals --test game playtest_docs`.
   Fix what fails.
4. **The commit:** amend E8b's one commit and drop ` WIP` from its subject; its message keeps ending with:
   Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
   Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
   **Not run by you:** the seed sweep and the perf A/Bs. One cargo command at a time.

## Running beside you
- **M7a-3** (Stasis, frozen in time) in the sim: `shields.rs`, `energy.rs`, `buffs`, `regeneration_field.rs`, `patches`, `hp_restoration`, `stasis.rs`. Keep out of the sim.

## Don't
- **The design:** don't change its rules or numbers; no arrival effect.
- **Goldens:** re-bless none but your new one.
- **The placeholders list** (`docs/playtest/placeholders.md`): don't regenerate or commit it.
- **Paths:** don't write into the main checkout or any other worktree, or edit anything under `artifacts/`.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: `pick.rs`'s tests; the golden (its ticks, both transports seen, blessed); the checks and what you fixed; anything left.
