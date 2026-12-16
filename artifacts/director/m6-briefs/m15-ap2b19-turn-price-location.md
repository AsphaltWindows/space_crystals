# Task M15-AP2b19: the approach to a firing position: a turn in place priced at what it takes, and a location's approach

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at that code) and build, in the background:
`git cherry-pick c2b60f775 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9c9e80f18d5c2600/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `c2b60f775`, WIP)
- **The planner** (`orders/approach.rs`) searches over tiles (with a heading and the turn carried, for a base that can't turn in place).
  - **Each tile is judged at its own time.** The closure `judged` (about 381) checks the turn against the target where it will be when the unit gets there, and Range where it will be when the turn ends. `sees(tile, ticks)` (about 353) looks at the target at that tile's time.
  - A moving unit's turn in place is priced with its stop (`movement::stopping`, `Base::stopping`).
  - A walker's pace (`View::pace`) feeds the prediction.
  - The sight limit (`sees`) is marked as a choice the design leaves open; keep that mark.
- **All 9 `sim_combat approach::` scenes pass.**
- **The Hand of Heaven after a Demolisher driving away** (`tests/approach.rs`: the scene `after_a_demolisher` about 494, its test about 523) is asserted from tick 180: the target in Range and arc every tick, its speed above a third of its top speed (seen at about 2.06 of 5.0 su a tick), and launches at 229, 379 and 529, worked out from the def. `trace` and the MEASURE prints are gone.
- **But it stops 5 times before tick 180**, in ticks 31, 69, 100, 140 and 178, to turn where it stands, and each time the Demolisher is out of Range before the turn ends.
  - **The turn is priced at about 4.3 ticks but takes 6.** The price misses the tick at the end of the stop, while it is still braking from 1 su a tick to 0, and the turn in whole ticks.
  - Its steady follow only begins once `approach::way` returns None in tick 179 and MovingToObject steers at the target.
  - **This is a mispriced choice**, not the design's: the planner takes a turn in place it judges faster, and the price is wrong.
- **A location's approach is not started**: `orders/attack_ground.rs` `run` (about 53) still stops and turns the hull (`turns_hull_to_aim`, about 164).
- **None of the end checks has run.**
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |















## Goals, in this order (amend the commit after each; stop at the end of goal 2)
1. **A turn in place priced at what it takes.**
   - The price of a moving unit's stop and turn counts every tick the sim takes for them: the stop's last tick (braking to a standstill) and the turn in whole ticks, as `movement` steps them.
   - Add a lib test: a moving unit's stop and turn are priced at the ticks a sim takes for them (measure it in the test, from a scene, and compare).
   - Then the Hand of Heaven's scene:
     - Report its stops after the price is fixed: each with its tick, and whether it fires from it (its Aim begins with the target in Range and arc at the turn's end).
     - Move the asserts to the design's words: from the tick its first Aim is cut, it follows; **every stop it makes to turn ends with the target in its Range and arc**; once it has the target in Range and arc to stay, its speed stays above a third of its top speed. Keep the launches.
     - A stop that still loses the target is the planner's: find its cause, or report it with its numbers and leave the assert failing.
2. **A location's approach** (`orders/attack_ground.rs`; the design above).
   - A limited-arc unit ordered to attack a location plans its approach the same way, the location taken as a target standing still (a point).
     The last phase's map: `run` goes through `super::approach::way` with a `Target` whose shape is the point (`Shape::point`) and whose motion is zero, and a follow modelled on `engage::follow` (`engage.rs` about 326), in place of `turns_hull_to_aim`.
   - Can't aim from where it stands, Target inside MinRange (its back-off, the turret staying on the location) and the repeated attack stay as built.
   - Tests in `tests/approach.rs`, each with its doc:
     - a Lancer ordered to attack a location beside it turns where it stands and fires;
     - a Laser Battery ordered to attack a location round a building drives to a firing position and fires.

## Running beside you
**M18-R2b8** (round infantry: the collision sees a circle: `movement/space*`, `movement/collide*`, `movement/scratch.rs`, `shape.rs`, the defs, `paths/misplaced.rs`, and test files across `crates/sim/tests/`). Edit none of those; yours is the approach and the following of a handed way. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 10 lines: the turn's price (what it missed, what it counts now) and the Hand of Heaven's stops after it (each, with its tick and whether it fired from it); the scene's asserts; the location's approach and its tests; any gap.
