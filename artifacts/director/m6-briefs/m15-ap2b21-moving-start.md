# Task M15-AP2b21: the approach to a firing position: a moving start compiled and asserted, the scenes, and the Hand of Heaven's scene

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at the code before its last edits) and build, in the background:
`git cherry-pick 979b3756d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afe3209b01fc81a8f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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
- **A moving target is planned for where it will be**: the band is worked out round the target moved on by its current velocity over the plan's ticks. The plan is made again against that point until its ticks settle within a tick, at most three times. A target standing still is planned as today. While the target is in Range and arc, Pursuit braking runs as built.

- `systems/controls/command_behaviors.md > AttackingLocation`: the same as AttackingObject, except that the target is the location (it stays put), the move is MovingToLocation's, the Range and arc check is against the location, and the turret locks no unit. Can't aim from where it stands and Target inside MinRange apply to the location too.

## What is done (commit `979b3756d`, WIP; its last edits to `orders/approach.rs` were never compiled)
- **The planner** (`orders/approach.rs`) searches over tiles (with a heading and the turn carried, for a base that can't turn in place). Each tile is judged at its own time (`judged`, `sees`). A walker's pace (`View::pace`) feeds the prediction. The sight limit (`sees`) is marked as a choice the design leaves open; keep that mark.
- **A stop and a turn are priced at what they take**: `movement::stopping` returns a `Stop { ticks, drift, turns_sliding }`; turns in whole ticks (`turning`); a HoverVehicle turns as it slides.
- **A drive from a moving start, measured** in the Lancer half of `a_moving_unit_s_stop_and_turn_are_priced_at_the_ticks_a_scene_takes_for_them` (`approach/tests.rs` about 622), as the time until it stands at rest facing the plan's heading:
  - **Stopping and turning in place**: 11 ticks in the scene, priced at 12. Its stop (12 ticks, 34.6 su of drift) is reckoned facing the way it slides, but turning as it slides brings its thrust to bear and stops it a tick sooner.
  - **The drive the planner picked** (to (800, 1120), priced at 9.32): **35 ticks** in the scene. The price is far off.
  - Both ways first have the target in Range and arc at tick 3: the Lancer turns as it slides.
  - The Hand of Heaven half: 11 priced, 11 in the scene.
- **The fix, written but not compiled**: a moving start sheds its stop once, whichever way it goes. This covers bases that turn in place; the wheeled `headings` search is unchanged.
  - A drive along its motion (within 22.5° of where its stop takes it) drives on and brakes into the end of its way.
  - A drive any other way stops first, turns after the stop (alongside it, for a hover), and drives from where the stop left it.
  - The last phase's hand estimate: the stand wins (12, against about 17.7 for driving on east and about 20 for the old drive north).
  - The map: `approach.rs` about 424 to 467, the closure `setting_off(to) -> (ticks, heading)` and the flag `moving`; the way it is on, inside its own tile, is priced by it at about 469; the first step's cost at about 557 to 566 uses it (`start_turn` is unchanged at rest).
  - The test has an `at_top_speed` scene builder and a `ready` closure that measures both ways. A debug `eprintln!("MEASURE …")` at about 693 must go, and line 663 is 132 columns.
- **Not run since the price changed**: the 9 `sim_combat approach::` scenes, and the Hand of Heaven's scene (`tests/approach.rs`: `after_a_demolisher` about 494, its test about 523), whose asserts still start at tick 180.
- **A location's approach is a later phase's.**
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |

















## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **The moving start compiled and asserted.**
   - Build, then `cargo test --workspace --lib orders::approach::`. Fix what doesn't compile.
   - The Lancer half asserts the stand, its price within a tick of the scene's (12 against 11), and its doc gives the measured ticks of both ways. Or model the turn inside `movement::stopping` if that makes the price exact without much code.
   - The module docs' drive paragraph (about lines 9 to 24) says how a moving start is priced. The MEASURE print goes.
   - Tests that move (likely `a_moving_unit_that_would_lose_range_while_it_stops_drives_nearer_first`; the bike tests should hold, the wheeled pricing being unchanged): each moves only with its reason, and a price that differs from its scene by more than a tick is the planner's to fix.
2. **The scenes**: `cargo test --workspace --test sim_combat approach::`, all 9 green. One that fails: find its cause and fix it in the planner (a test moves only with its reason).
3. **The Hand of Heaven's scene**:
   - Report its stops after the price is fixed: each with its tick, and whether it fires from it (its Aim begins with the target in Range and arc at the turn's end).
   - Move the asserts to the design's words: from the tick its first Aim is cut, it follows; **every stop it makes to turn ends with the target in its Range and arc**; once it has the target in Range and arc to stay, its speed stays above a third of its top speed. Keep the launches.
   - A stop that still loses the target is the planner's: find its cause, or report it with its numbers and leave the assert failing.


## Running beside you
**M18-R2b10** (round infantry: the collision sees a circle: `movement/space*`, `movement/collide*`, `movement/scratch.rs`, `shape.rs`, the defs, `paths/misplaced.rs`, and test files across `crates/sim/tests/`). Edit none of those; yours is the approach and the following of a handed way. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-AP2b: ...` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The 9 moved tests** (a later phase), **a chase** (not needed: the scenes pass without one), **Pursuit braking** and **the back-off** (as built), **the strafing runs**, **any other path's following**, **the contact step**, **damage**, **a unit's numbers** (some are settled: never changed for a test), **the client**, **the computer players**, **re-recording a golden**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the moving start (what the lib tests show, and what moved and why); the 9 scenes; the Hand of Heaven's stops (each, with its tick and whether it fired from it) and the scene's asserts; any gap.
