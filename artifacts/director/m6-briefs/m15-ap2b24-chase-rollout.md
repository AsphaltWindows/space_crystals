# Task M15-AP2b24: the approach to a firing position: the chase's roll-out, weighed against the tiles

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at the code before its last edits) and build, in the background:
`git cherry-pick f1e8b9d3e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a87d30186f091e7fa/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position (a unit whose turret's arc is less than a full turn, gliders excepted, goes the fastest way to a position and heading from which its target is in Range, beyond MinRange and part of it inside its arc; it needn't face it squarely; turning in place is part of the same reckoning; a moving target the same, with Pursuit braking; full-arc turrets and infantry need none of it); `> AttackingObject > Can't aim from where it stands` (the fallback); `> AttackingLocation > Algorithm` (the same for a location); `> AttackingObject > GliderMovement exception` (gliders strafe, unchanged).

## Your calls, made (the Director's; technical)
- **Who plans**: a unit with a turret whose arc is less than a full turn (`combat::turret::full_turn` false), not a Glider.
- **When**: each tick its target isn't in Range and arc (step 2), with its centre within its Range plus `Orders::approach_reach_gu` (new, a placeholder: 8 grid units) of the target's shape; `within` the ticks it takes to drive twice that reach at its MaxSpeed, so a way round a short wall counts. Farther out, or with no plan: as today (MovingToObject; in range, the fallback).
- **Following a plan**, planned afresh each tick (a moving target re-plans): `to: None`: it stops and turns in place to the plan's heading; `to: Some(p)`: it drives to `p` (a move to the point, its goal set only when `p` changes, so the path isn't recomputed each tick). Once step 2 holds, step 3 as built (stop and lock; Pursuit braking as built). If plans made a tick apart flip between two ways (the unit dithering), keep the last plan's way while it is no slower than the new by more than a tick, and say so; else say in the doc why a plan per tick holds steady.
- The plan's `leash` is the behaviour's (an auto-acquired target's leash, as `aim::spot` takes it).

- **Steady plans** (the Director's call, made): the way the unit is on is kept while no slower than the soonest by more than a tick (`KEEP_TICKS`), the search knowing what that way takes from where the unit stands.

## Your calls, made (the Director's: the design leaves how the path and the heading are computed to him, the fastest way to a firing position the requirement)
- **A base that can't turn in place turns as it drives**: its plan prices every turn along the way, not only the first, at the radius it turns on (`turn_rate_driving`, `orders/approach.rs` about 367: MaxSpeed over MinimumTurnRadius). The search runs over a tile and a heading, one of eight. A step may change the heading by at most what that radius turns over the step's length; where that is less than 45°, the change waits until enough steps have passed. It arrives with its last heading, and a band tile counts only if part of the target is in its arc from there. Bases that turn in place keep today's search.
- **A moving target is planned for where it will be**: each candidate is judged against the target where it will be when the unit gets there (its own arrival ticks), with the target moved on by its velocity (a walker's by its pace). A target standing still is planned as today. While the target is in Range and arc, Pursuit braking runs as built.

- `systems/controls/command_behaviors.md > AttackingLocation`: the same as AttackingObject, except that the target is the location (it stays put), the move is MovingToLocation's, the Range and arc check is against the location, and the turret locks no unit. Can't aim from where it stands and Target inside MinRange apply to the location too.

## What is done (commit `f1e8b9d3e`, WIP)
- **The planner** (`orders/approach.rs`) searches over tiles (with a heading and the turn carried, for a base that can't turn in place), each judged at its own time (`judged`, about 394; `sees`). A walker's pace feeds the prediction. Stops, turns and a moving start are priced at what they take. The sight limit (`sees`) is marked as a choice the design leaves open; keep that mark.
- **A stop against a moving target is judged with Pursuit braking's margin**: `in_range` in `search` (about 349) wants a moving target within Range less `Base::margin` (about 134), the margin factored out of Pursuit braking as `engage::margin` (`engage.rs` about 273). Its lib test is `a_moving_unit_doesn_t_stop_for_a_target_moving_away_beyond_range_less_the_margin_at_its_turn_s_end` (`approach/tests.rs` about 625). `--lib orders::approach::` passes (19, 1 ignored); **all 9 `sim_combat approach::` scenes pass**.
- **The Hand of Heaven after a Demolisher driving away** (`tests/approach.rs`: the per-tick log `Chase` about 515, the test `a_hand_of_heaven_after_a_fleeing_vehicle_aims_from_each_stop_and_fires_once_it_follows_without_stopping` about 541) passes, asserting what it does, which is a **stop-start chase**:
  - it stands in ticks 43 to 45, 90 to 92 and 134 to 136; each turn ends with the Demolisher 5 to 7 su inside Range and in arc, its Aim begins, and the Demolisher, pulling away at about 3.4 su a tick while the Hand of Heaven sets off from rest at 0.5 su a tick per tick, is out of Range a tick or two later; it fires from none of them;
  - it has the Demolisher in Range and arc to stay only from tick 164, and launches in ticks 213, 363 and 513.
  - (Before the margin: one such stop, steady from tick 72, launches from 121.)
- **The cause**: every candidate the planner weighs ends in a stop, and no stop holds a target fleeing faster than the unit can set off again. Driving the target into the arc without stopping, which Pursuit braking's own reasoning argues for, is never weighed.
- **A location's approach is a later phase's.**
- **The chase is started** (the last phase, never compiled): an open-ground tick for each movement model, for the roll-out to call, each a copy of its own `drive` with no collisions:
  - `Tracked::open` (`movement/tracked.rs`, after `along`): the corner choice's speed through `soonest` (every arc clear), `next_speed`, the turn at `rate(speed)`, and the move along the heading halfway through the turn;
  - `Wheeled::open` (`wheeled.rs`, after `along`): `steer`, `next_speed`, and the turn at speed over radius;
  - `Drag::open` (`drag.rs`, after `along`): the turn at TurnRate, then `thrust` toward the approach step;
  - `Model::open` (`model.rs`) dispatches to them.
- **The last phase's map for the rest of the roll-out**:
  - `pub(crate) fn drive_open` in `movement.rs` after `stopping` (about 227): it builds `Model::of` from `Mover { speed_factor, ..Mover::default() }` and `terms_at`. A unit with no model turns at `turn_rate` first and steps at MaxSpeed once it faces the point.
  - In `orders/approach.rs`: `Base` (about 113) gets `momentum` and `speed_factor` (the test helper `base()` in `approach/tests.rs` about 22 too); `Base::on` becomes `enum On { Standing, To(Vec2), Chasing(ObjectId), Other }` (used in `Base::of` about 141, and in `search`'s `kept_tile` and `candidate`); `Target` (about 183) gets `id: Option<ObjectId>` (`Some` in `engage.rs` about 191, `None` in `attack_ground.rs`); `Plan` (about 205) gets `chase: bool`.
  - The roll-out goes in `search` after `start_rate` (about 424) and seeds `best`, so it is weighed before the early returns of a base that can't turn in place. Tick k steers at `target.ahead(k - 1)` (where the sim's move aims) and checks `ahead(k)`. Each point must be on an open tile, pass `sees`, and have `nav::los(grid, silhouette / 2, point, the target's centre)`. It is done at the first `reaches` and `turret::in_arc`, with no margin, within `within` ticks. `kept` is the `On::Chasing(id)` match.
  - Lib tests likely to move: `a_moving_unit_that_would_lose_range_while_it_stops_drives_nearer_first` and `a_moving_unit_doesn_t_stop_for_a_target_moving_away_beyond_range_less_the_margin_at_its_turn_s_end` (`approach/tests.rs` about 585 and 625): in both the target is in Range and 4° out of arc, so a short chase may beat the tile they assert. If so, give each a target that a chase can't win against (say a wall), keeping what it tests.
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |




















## Your calls, made (the Director's: the fastest way to a firing position, the design's requirement; how it is found, his)
- **A moving target is also chased.** Beside the tile candidates, the planner weighs a **chase**: the unit drives at the target and turns toward where it will be, every tick, as its movement turns on the move, until the target is in its Range and arc. The chase is priced by a roll-out tick by tick: turn toward `target.ahead(k)` at the rate its movement turns at that speed (a tracked unit's slows with speed; a base that can't turn in place turns on its radius; a HoverVehicle turns as it slides), its speed as its movement takes it (a tracked unit slows for a turn, as its corner choice does), and done at the first tick the target is in Range (Range itself: the unit doesn't stop, and Pursuit braking takes over from there) and part of it in its arc. Each tick's point must be on open ground, see the target (`sees`), and have a clear line to it (`nav::los`); a chase that leaves the open is not a candidate. Weigh it against the tile plan by ticks, with `KEEP_TICKS` for the way the unit is on.
- **A chase is followed as the fallback follows** (MovingToObject at the target: `MoveGoal::Object { id, reach: 0.0 }`, `*state.chasing = true`, as `engage.rs` about 205 to 215 does), its goal set only when it changes. Once the target is in Range and arc, step 3 with Pursuit braking, as built.
- The last phases' map for it (a suggestion): an enum `On { Standing, To(Vec2), Chase, Other }` for `Base::on`, `Target` an `id: Option<ObjectId>` so `Base::of` can tell its chase, `Plan.chase: bool`, the roll-out in `search` after `start_rate`, seeding `best`; `engage::follow` (about 326) checks the chase first.
- A target standing still is planned as today (no chase).

## Goals (amend the commit when done; stop at the end of goal 1: the following and the scenes are the next phase's)
1. **The chase weighed.** Build the open ticks; then `drive_open`, the roll-out in `search` and the types, as mapped above. Lib tests:
   - the Hand of Heaven (5 su a tick), its target ahead and moving away at 3.5 su a tick, just out of Range and 4° out of arc: it chases, priced within a tick of a scene's (drive the scene with a move at the target, as the following will);
   - the same with a wall across the chase: it doesn't chase.
   - The module docs say how a chase is priced and weighed.
   - `cargo test --workspace --lib orders::approach::` passes; a test that moves does so only with its reason.
   - `cargo clippy --workspace --all-targets -- -D warnings` (dead code allowed nowhere: the roll-out uses the open ticks).

## Running beside you
**M18-R2b11** (round infantry: the collision sees a circle: `movement/space*`, `movement/collide*`, `movement/scratch.rs`, `shape.rs`, the defs, `paths/misplaced.rs`, and test files across `crates/sim/tests/`). Edit none of those; yours is the approach and the following of a handed way. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-AP2b: ...` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The 9 moved tests** (a later phase), **Pursuit braking** and **the back-off** (as built), **the strafing runs**, **any other path's following**, **the contact step**, **damage**, **a unit's numbers** (some are settled: never changed for a test), **the client**, **the computer players**, **re-recording a golden**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the chase's roll-out (how each model's open tick is used, how close the price comes to the scene's), its tests, and the lib tests that moved and why; any gap.
