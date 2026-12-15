# Task M15-SM1: infantry walk in strides: the movement model, the defs, the tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Make the defs' edits with a script** (python: an exact old/new per value, asserting each matches once), never one tool call per def. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a48cd83d752ef3ac1/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`/home/iv/dev/space_crystals/artifacts/designer/design/systems/units.md > StrideMovement` (lines 98 to 125: its attributes StrideCycle, StridePattern, MaxSpeed, TurnRate, its Rules and the Placeholder; read it in full), `> LightInfantry`, `> HeavyInfantry` (their MovementModel); `systems/combat.md > LocomotionOrientationConstraints[StrideMovement]`; the infantry stat blocks (their TurnRate and stride lines). **The start jitter in the Rules is not yours** (it comes after the move to 32 frames a second).

## The rules, in short (the design is the spec)
Every Light and Heavy infantry type moves by a stride (Mechs keep TurnRateMovement): a cycle of StrideCycle seconds divided into equal parts, each covering its share of the cycle's distance (MaxSpeed × StrideCycle); the unit's position advances frame by frame by the stride's steps, so it walks in pulses averaging MaxSpeed. No acceleration: the first step on the first frame of moving, the stride starting at its first step. A speed change (Urgency, a Metabolism percentage: the mover's speed factor) plays the cycle faster or slower, the steps the same length. It stops at once, mid-stride, a last step that would pass the goal trimmed to end on it; stopping to attack likewise. Turning, it always walks the curve: each frame it turns toward where it must go by at most TurnRate, then steps along its new facing; standing, it turns in place at TurnRate. Collisions as every ground unit: the blocked part of a step is dropped, the rhythm runs on. **The placeholder**: every infantry type uses the default stride (0.5 s, 40/10/40/10) and TurnRate 1440° a second; MaxSpeed unchanged.

## The Director's calls (technical)
- **A new `MovementAttrs::Stride`** (`max_speed`, `turn_rate`, `stride_cycle`, `stride_pattern`), not a flag on `TurnRate`: the Mechs keep `TurnRate`. StrideCycle in **`f32` seconds** (a cycle needn't be whole ticks, so not `secs`), StridePattern as fixed shares (`&'static [f32]` or an array), one default const for the placeholder, every infantry def using it; TurnRate `per_sec(8.0 * PI)` (90° a tick at 16).
- **The stride's phase is state**: a field on `Mover` (where in the cycle the unit is, as a share of the cycle), saved and hashed (`mover/hash.rs`), reset to the cycle's start when the unit sets off from standing. Each tick the phase advances by `speed_factor / cycle_ticks`, `cycle_ticks = stride_cycle × TICKS_PER_SECOND`, and the step is the stride's distance over that span of the phase (the shares are piecewise constant: integrate across a part's boundary), so the tempo follows the speed factor and the steps keep their lengths at any rate. Deterministic `f32` only.
- **The client**: no change in this phase (the walk animation comes with the sprites); the phase on `Mover` is what it will read.

## The map (line numbers on master, approximate)
- `crates/sim/src/defs/units/movement_attrs.rs`: `MovementAttrs` (line 12; `TurnRate` at 14, `FixedTurnRadius` 23, `SpeedTurnRadius` 34, `Drag` 46, `Glider` 54).
- `crates/sim/src/movement.rs`: `turn_rate` (107), `step` (175: one unit's tick; a `TurnRate` unit has no momentum model and stops within the tick), `turn_in_place` (572), `stand` (645), `wait` (653). `crates/sim/src/movement/model.rs`: `Model` (the momentum models; `Model::of` returns `None` for a unit that stops within the tick). Pursuit braking (`movement::braking_step`, `Mover::brake`) is the vehicles': infantry don't take it.
- `crates/sim/src/mover.rs`: `Mover` (`speed_factor`, the goal and path, `status`); `crates/sim/src/mover/hash.rs` (what the hash covers).
- Every `MovementAttrs::TurnRate` outside the defs: `crates/sim/src/augmentation/stats.rs` (209, 230: max speed scaled), `crates/sim/src/combat/turret/testing.rs` (62); `grep -rn 'MovementAttrs::TurnRate' crates/ | grep -v '/defs/'` for the rest (the client and the computer players included).
- The infantry defs: `grep -rln 'UnitBase::\(Light\|Heavy\)Infantry' crates/sim/src/defs` (GDO Peacekeeper, Field Engineer, Rocketman, Drone Operator; Syndicate Agent, Guard, Grenadier; Cults Recruit, Militant, Gunner, Disciple; Colonists Sabre and Rifle Legionnaires, Slinger, Psion; any other). Each holds `MovementAttrs::TurnRate { turn_rate: per_sec(16.0 * PI), acceleration: None, deceleration: None, max_speed: .. }`.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The model**: `MovementAttrs::Stride`, the phase on `Mover`, the stride's step in `movement::step` (start, tempo, trimmed stop, walking the curve, turning in place, collisions), every match on `MovementAttrs` handling it.
2. **The defs**: every Light and Heavy infantry def on `Stride` with the default stride and TurnRate; the Mechs untouched.
3. **Tests, as the change entry's Verification**, each checking every tick: a Peacekeeper walking a straight line advances in the stride's rhythm (two quick pushes a half-second), averaging its MaxSpeed over whole cycles; under Urgency (+20%) its steps come faster, not longer (the same step lengths, a shorter cycle); ordered to a point it stops exactly on it, even mid-stride; ordered to reverse it walks a small loop (2 ticks of turning) rather than snapping round; a blocked step drops its blocked part and the rhythm runs on; stopping to attack is at once; a Mech moves as before; a save and load mid-stride plays on as without it.
4. **The goldens**: run them (`cargo test --workspace --test sim_golden`) and **list which move**, with the first differing tick of each and whether an infantry unit is moving there; **don't re-record them** (the next phase proves and re-records them).

## Checks, once each at the end
- your tests by name;
- `cargo test --workspace --no-fail-fast` (the goldens expected to fail: list them; nothing else may);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
No other phase builds beside you; the Director's merge gates aside. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`): not yours, and nothing of yours.

## Commit
One commit, `M15-SM1: infantry walk in strides: the movement model, the defs, the tests`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The start jitter**, **the vehicles' movement**, **pursuit braking**, **the client**, **the computer players** (but a match on `MovementAttrs` that must compile).
- **Any golden** (none re-recorded in this phase).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the model (where, the phase, the step); the defs (how many); the tests (each, green or not); the goldens that move (each, its first differing tick, an infantry unit moving there or not); the checks (each, green or not); any gap.
