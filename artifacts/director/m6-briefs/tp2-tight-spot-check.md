# Task TP2: the tracked vehicles' tight-spot check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The tracked vehicles' **tight-spot check**: before a tracked vehicle drives a path, each corner is checked with its real shape. Where neither an arc nor a spin fits, a small local search finds a **forward-only** manoeuvre. Where none exists, that corner is closed to the vehicle and the route is searched again. The spec is `systems/units.md > SpeedTurnRadiusMovement` (its **Tracked pathfinding approach**: the Tight spots and Consequence bullets) and `systems/units.md > UnitCollision > Collision Response (Un-sticking)` (its Pathfinding bullet). Read both whole.

- **Built already**: the route search on tiles wide enough, smoothed into legs; the corner choice (the quickest speed whose arc fits, else a stop and spin: `movement/tracked/corner.rs`); the whole-path speed plan (`tracked/plan.rs`); arcs as waypoints (`movement/turns.rs`); the creeping turn for a vehicle that **starts** pressed against terrain or a structure (`movement/creep.rs`).
- **Missing**:
  - the **spin** is not checked with the real shape;
  - where neither an arc nor a spin fits, nothing searches for a manoeuvre: the corner "stays as it is" and the vehicle meets the wall, where the push catches it;
  - no corner is ever closed and re-routed round.
- **These planned turns touch nothing**: they don't count on the push. The push stays the safety net for what the plan didn't foresee. The one exception stays as built: a vehicle that starts pressed against an obstacle creeps round, counting on the push.
- **The local search** (the design's own sketch): straight moves, arcs at a few speeds, and spins by fixed angles, tested with the vehicle's swept Silhouette against the nav grid's blocked tiles. Swept shapes may be pre-computed per vehicle type. **Forward only**: no backing (Reverse is the player's alone). Keep it small and bounded (a fixed node budget per corner), deterministic (no hash-order iteration, f32 as the rest of the sim), and cheap enough that a route with several corners stays well within a tick's budget. The method beyond that is yours.
- **Closing a corner**: a corner with no manoeuvre is closed to that vehicle (to its size or type, as you judge) and the route is searched again. If no route remains, the vehicle stops short. Its destination is the exception: the planner may send a vehicle where it can't turn out forwards when that place is where it was told to go.
- **Units are out of scope**: the path grids leave units out on purpose, and the planner doesn't see them. Don't change that.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the movement program as it is, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3b922dc8d8dc8327/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none --run-ignored all -E 'binary(sim_movement) | test(/tracked|creep|turns|corner/)' > target/tp2_base.txt 2>&1`
(`--run-ignored all` includes the ignored stalls below, which are your gauges.)

## The map
- **The corner choice**: `crates/sim/src/movement/tracked/corner.rs` (`corner_speed` ~56, `arc_fits` ~97); the speed plan in `tracked/plan.rs` (`plan` ~27); `movement/tracked.rs`.
- **Arcs and their clearance**: `crates/sim/src/movement/turns.rs` (`arc_clear` ~176, `first` ~386; "With no clear arc by the corner, the corner stays as it is").
- **The creep**: `crates/sim/src/movement/creep.rs` (`plan` ~166): the start-pressed exception, which stays.
- **The push** (the safety net, not to be leaned on): `crates/sim/src/movement/collide/turn.rs` (`push_clear_turn` ~176).
- **Routes**: `crates/sim/src/paths/` (the tile search, smoothing, repaths, `paths::checks`); `crates/sim/src/mover.rs` (`Mover`, its plan and waypoints).
- **The technical design**: `docs/movement.md` §5 (Pathfinding) and §6 (6.11 wheeled vehicles, 6.12 tracked vehicles). Read only the sections you change.
- **Gauges** (ignored today):
  - `crates/sim/tests/vehicles/scrape.rs` ~270 `the_bastion_scrapes_round_a_structures_corner`: its first spin at rest swings into the Grease Pit's corner. It is a tracked vehicle, and the spin's check should catch this.
  - `crates/sim/tests/vehicles/gaps.rs` ~203 `the_raptor_and_the_seeker_turn_into_a_one_tile_gap_round_a_right_angle`: those two are not tracked. Un-ignore it only if your change fixes it as it stands; otherwise leave it and say why.
- **Tests**: `crates/sim/tests/tracked/` and `vehicles/` (both in `sim_movement`; `crates/sim/Cargo.toml` has `autotests = false`); the goldens in `sim_golden` (`gdo_vehicles` drives tracked vehicles): re-record one your change moves with `SC_BLESS=1`, check it green without, and check its scene checks still hold. Perf scenes are in the `perf` program (ignored by default).

## Your goals, in this order (one commit of your own, `TP2: the tracked vehicles' tight-spot check`, amended after each)
1. **The base**: your first command's output.
2. **The spin's check**: a stop-and-spin at a corner is tested with the real shape. A spin that doesn't fit is no longer chosen.
3. **The local search**: where neither an arc nor a spin fits, a forward-only manoeuvre, driven as waypoints like any planned turn.
4. **Closing a corner**: no manoeuvre means the corner is closed to the vehicle and the route searched again; with no route left, it stops short; the destination exception.
5. **Tests in the sim**, one each:
   - (a) the Bastion's corner gauge passes, un-ignored;
   - (b) a Hand of Heaven at an L-bend in a corridor too narrow to spin in, but wide enough for a manoeuvre, gets round with no blocked turn (count the pushes: none);
   - (c) a dead-end bend no manoeuvre gets round: the vehicle takes the longer way round instead, and never enters the bend;
   - (d) with the dead end its only way, it stops short of the bend; and told to go into the bend itself, it drives in (the destination exception);
   - (e) a corner with room for an arc is driven exactly as before (the corner choice unchanged);
   - (f) the search's cost is bounded: a measured node count per corner within its budget, on a map with several tight corners.
6. **What moved**: re-stage the tests and goldens your change moves, keeping each claim.
7. **Docs**: `docs/movement.md` where the tracked planner and its corners are described; the module docs you change.
8. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line;
   - `git diff HEAD~1 -- crates docs | grep '^+' | grep -nE '\bQ[0-9]{4}\b|\bslices? [A-Z][0-9]'` finds nothing.

## Running beside you
Other agents work on master in their own worktrees: RM1 (the Drone's, the Observer's and the Transporter's diamond Silhouettes; it is fixing how a turned diamond steps and turns against another unit in `movement/collide/contact.rs` and `movement.rs`). **Don't change `crates/sim/src/movement/collide/contact.rs` or the turn call in `crates/sim/src/movement.rs`**: RM1 is changing them. If your work needs a change there, stop and tell the Director what and why. The Director merges, and re-records a golden that both you and another merge move. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- how the spin is checked, how the search works and its budget, and how a corner is closed;
- the tests added, and the gauges un-ignored;
- what was re-staged;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**:
  - wheeled vehicles' planning (beyond what follows from shared code);
  - units in the path grids;
  - the push rule and the start-pressed creep;
  - the Reverse order's planner;
  - the DragMovement planner;
  - any unit's numbers;
  - the client, the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 12 lines:
- the base;
- the spin's check, the search and its budget, and how a corner is closed;
- the gauges;
- the tests added, and the measured pushes and node counts;
- what moved and the goldens;
- the checks.
