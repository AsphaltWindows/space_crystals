# Task M15-AP2b26: the approach to a firing position: the chase's checks at its end, its following, and the scenes

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at that code) and build, in the background:
`git cherry-pick d3177c9ac && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a810a64649a8877df/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `d3177c9ac`, WIP)
- **The planner** (`orders/approach.rs`) searches over tiles (with a heading and the turn carried, for a base that can't turn in place), each judged at its own time (`judged`, about 394; `sees`). A walker's pace feeds the prediction. Stops, turns and a moving start are priced at what they take. The sight limit (`sees`) is marked as a choice the design leaves open; keep that mark.
- **A stop against a moving target is judged with Pursuit braking's margin**: `in_range` in `search` (about 349) wants a moving target within Range less `Base::margin` (about 134), the margin factored out of Pursuit braking as `engage::margin` (`engage.rs` about 273). Its lib test is `a_moving_unit_doesn_t_stop_for_a_target_moving_away_beyond_range_less_the_margin_at_its_turn_s_end` (`approach/tests.rs` about 625). `--lib orders::approach::` passes (19, 1 ignored); **all 9 `sim_combat approach::` scenes pass**.
- **The Hand of Heaven after a Demolisher driving away** (`tests/approach.rs`: the per-tick log `Chase` about 515, the test `a_hand_of_heaven_after_a_fleeing_vehicle_aims_from_each_stop_and_fires_once_it_follows_without_stopping` about 541) passes, asserting what it does, which is a **stop-start chase**:
  - it stands in ticks 43 to 45, 90 to 92 and 134 to 136; each turn ends with the Demolisher 5 to 7 su inside Range and in arc, its Aim begins, and the Demolisher, pulling away at about 3.4 su a tick while the Hand of Heaven sets off from rest at 0.5 su a tick per tick, is out of Range a tick or two later; it fires from none of them;
  - it has the Demolisher in Range and arc to stay only from tick 164, and launches in ticks 213, 363 and 513.
  - (Before the margin: one such stop, steady from tick 72, launches from 121.)
- **The cause**: every candidate the planner weighs ends in a stop, and no stop holds a target fleeing faster than the unit can set off again. Driving the target into the arc without stopping, which Pursuit braking's own reasoning argues for, is never weighed.
- **A location's approach is a later phase's.**
- **The chase** (`orders/approach.rs`, the roll-out in `search` about 460 to 505; `Plan.chase`, `On::Chasing`, `CHASE_TILE`; `movement::drive_open` in `movement.rs` about 223, over each model's open tick) **is weighed and tested**: `--lib orders::approach::` passes (21, 1 ignored).
  - `a_unit_at_its_top_speed_chases_a_target_driving_away_and_has_it_in_range_and_arc_at_the_chase_s_price`: a chase, its price within a tick of the scene's (the scene moves the target to `ahead(k)` each tick and restarts the invariant checks after each move).
  - `a_unit_doesn_t_chase_a_target_across_a_wall`: a wall at column +3, rows −2 to +6.
  - `a_moving_unit_that_would_lose_range_while_it_stops_drives_nearer_first` and `a_moving_unit_doesn_t_stop_for_a_target_moving_away_beyond_range_less_the_margin_at_its_turn_s_end` picked a 4-tick chase, sooner than their plans: each now has a wall across the line to the target (column 17, rows 31 to 33), asserts no chase, and says why.
  - **What `sees` checks** (`sees_from`, about 395): the unit's own SightRange less a tile, without research, or no farther than it stands now. The roll-out checks it at every tick's point, so a Hand of Heaven (sight 7 GU, Range 14) chases only while the target gets no farther than now.
- **Left of the chase's goal**: a module-docs paragraph on how a chase is priced and weighed (after "A target that moves", about 56 to 67; "Steady plans", about 69, names `On::Chasing`); the docs of `CHASE_TICKS` and `CHASE_TILE` (about 301 to 306: technical numbers, what each bounds); clippy.
- **A chase is not followed yet** (the plan is made, `engage::follow` doesn't act on it).
- **Not run since the chase**: the 9 `sim_combat approach::` scenes, and the Hand of Heaven's scene (`tests/approach.rs` about 541; its asserts are the stop-start chase's: three stops, steady from tick 164, launches 213, 363 and 513).
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |






















## Your calls, made (the Director's: the fastest way to a firing position, the design's requirement; how it is found, his)
- **A moving target is also chased.** Beside the tile candidates, the planner weighs a **chase**: the unit drives at the target and turns toward where it will be, every tick, as its movement turns on the move, until the target is in its Range and arc. The chase is priced by a roll-out tick by tick: turn toward `target.ahead(k)` at the rate its movement turns at that speed (a tracked unit's slows with speed; a base that can't turn in place turns on its radius; a HoverVehicle turns as it slides), its speed as its movement takes it (a tracked unit slows for a turn, as its corner choice does), and done at the first tick the target is in Range (Range itself: the unit doesn't stop, and Pursuit braking takes over from there) and part of it in its arc. Each tick's point must be on open ground (a chase that leaves the open is not a candidate); **the sight and line checks are at the chase's end**, where it has the target in Range and arc (`sees_from` and `nav::los` from that point), as a tile candidate's are at its tile, not along its way. Weigh it against the tile plan by ticks, with `KEEP_TICKS` for the way the unit is on.
- **A chase is followed as the fallback follows** (MovingToObject at the target: `MoveGoal::Object { id, reach: 0.0 }`, `*state.chasing = true`, as `engage.rs` about 205 to 215 does), its goal set only when it changes. Once the target is in Range and arc, step 3 with Pursuit braking, as built.
- A target standing still is planned as today (no chase).

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **The chase's checks at its end, and its docs.** Move `sees_from` and `nav::los` to the chase's end point, as above; the module docs' paragraph and the constants' docs; `cargo test --workspace --lib orders::approach::` and `cargo clippy --workspace --all-targets -- -D warnings`.
2. **The chase followed**, in `engage::follow` (about 326): a chase plan moves at the target as the fallback does (about 205 to 215), its goal set only when it changes. Then `cargo test --workspace --test sim_combat approach::`: one that fails, find its cause and fix it in the planner; a test moves only with its reason.
3. **The Hand of Heaven's scene** after the chase: measure it, report whether it chases, its stops (if any, each with its ticks and whether it fires from it), its steady tick and its launches, and assert them as the design words them (it follows; its Aim completes whenever the Demolisher is in Range and arc; Pursuit braking from then). Name the test for what it asserts; its doc gives its ticks, citing the design.

## Running beside you
**M18-R2b13** (round infantry: the collision sees a circle: `movement/space*`, `movement/collide*`, `movement/scratch.rs`, `shape.rs`, the defs, `paths/misplaced.rs`, and test files across `crates/sim/tests/`). Edit none of those; yours is the approach and the following of a handed way. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 10 lines: the chase's checks at its end, and its docs; its following; the 9 scenes (what moved and why); the Hand of Heaven's scene (whether it chases, its stops if any, its steady tick, its launches) and its asserts; any gap.
