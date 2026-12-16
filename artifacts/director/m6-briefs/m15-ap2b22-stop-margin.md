# Task M15-AP2b22: the approach to a firing position: a stop against a moving target judged with Pursuit braking's margin, and the Hand of Heaven's scene asserted

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at that code) and build, in the background:
`git cherry-pick 2d2f66b4f && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6f32e662bdb53d0a/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `2d2f66b4f`, WIP)
- **The planner** (`orders/approach.rs`) searches over tiles (with a heading and the turn carried, for a base that can't turn in place). Each tile is judged at its own time (`judged`, about 385; `sees`). A walker's pace (`View::pace`) feeds the prediction. The sight limit (`sees`) is marked as a choice the design leaves open; keep that mark.
- **A stop, a turn and a moving start are priced at what they take**: `movement::stopping` returns a `Stop`; turns in whole ticks; a HoverVehicle turns as it slides; a moving start sheds its stop once (`setting_off`, about 437; the stand candidate about 392 to 400). `--lib orders::approach::` passes (18, 1 ignored), and the lib test about 622 asserts the price against the scene's ticks (the Lancer's stand 12 against 11, the Hand of Heaven's 11 and 11).
- **8 of the 9 `sim_combat approach::` scenes pass.** One moved with its reason: the Lancer with a target ahead and aside halts where its stop takes it into Range, sooner than braking onto the tile's centre, and first hits in tick 41 (46 to 48 before).
- **The Hand of Heaven after a Demolisher driving away** (`tests/approach.rs`: `after_a_demolisher` about 494, its test about 513) fails only on its `steady == 180`. It now has the Demolisher in Range and arc to stay from tick 72, and launches in ticks 121, 271 and 421, as the def's timings give from tick 72. From tick 72 its slowest speed is 2.25 su a tick.
  - Its first Aim begins in tick 1 as it turns where it stands, and is cut in tick 10.
  - **Its one stop**: in Range (884 su) but out of arc (−5.3°), it halts in tick 38, stands in 42 and turns in 43. The Demolisher is then in Range (895 of 896 su) and arc, and its Aim begins, but it is cut in tick 44 (898 su). It stands through 45 and sets off in 46, never firing from this stop.
  - The cause: a stop against a moving target is judged only at the turn's end, with 1 su of Range to spare against a target pulling away 3 to 4 su a tick.
- **A location's approach is a later phase's.**
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |


















## Your calls, made (the Director's, from the design)
- **A stop against a moving target is judged with Pursuit braking's margin.** Moving targets are approached "together with Pursuit braking" (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4), whose unit brakes only if the target would still be within Range minus its margin. So the planner takes a stop (a stand, or a drive that ends in a stop) against a moving target only if the target is within **Range minus that margin** at the turn's end. Use the margin as the code's Pursuit braking has it (`orders/engage.rs`). A target standing still is judged as today.

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **The stop judged with the margin**, in `judged` and wherever else a stop against a moving target is judged.
   - Add a lib test: a moving unit whose target, moving away, would be within Range but not within Range minus the margin at its turn's end doesn't stop for it.
   - `--lib orders::approach::` passes; a test that moves does so only with its reason.
2. **The scenes**: `cargo test --workspace --test sim_combat approach::`, the 8 still green. One that fails: find its cause and fix it in the planner; a test moves only with its reason.
3. **The Hand of Heaven's scene asserted**, as measured after goal 1:
   - Log each tick's speed, whether it stands, its Aim and its launches.
   - Assert: its first Aim is cut (its tick); **every stop it makes to turn ends with the Demolisher within its Range and arc, and its Aim begins there**; from the tick it has the Demolisher in Range and arc to stay, its speed stays above a third of its top speed; its launches, worked out from the def from that tick.
   - Name the test for what it asserts; its doc gives the scene's ticks, citing the design.
   - Report each stop: its ticks, and whether it fires from it. (A miss against a fleeing target is one the design accepts: Pursuit braking.)

## Running beside you
**M18-R2b11** (round infantry: the collision sees a circle: `movement/space*`, `movement/collide*`, `movement/scratch.rs`, `shape.rs`, the defs, `paths/misplaced.rs`, and test files across `crates/sim/tests/`). Edit none of those; yours is the approach and the following of a handed way. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 10 lines: the stop judged with the margin (its code and test, and what moved and why); the 9 scenes; the Hand of Heaven's stops (each, with its tick, and whether it fired from it) and the scene's asserts; any gap.
