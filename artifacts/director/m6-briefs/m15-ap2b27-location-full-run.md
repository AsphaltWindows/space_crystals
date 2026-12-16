# Task M15-AP2b27: the approach to a firing position: a location's approach, and the full run

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at that code) and build, in the background:
`git cherry-pick 8c716a5b5 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a98453789baf9a4e7/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position (a unit whose turret's arc is less than a full turn, gliders excepted, goes the fastest way to a position and heading from which its target is in Range, beyond MinRange and part of it inside its arc; it needn't face it squarely; turning in place is part of the same reckoning; a moving target the same, with Pursuit braking; full-arc turrets and infantry need none of it); `> AttackingObject > Can't aim from where it stands` (the fallback); `> AttackingLocation > Algorithm` (the same for a location); `> AttackingObject > GliderMovement exception` (gliders strafe, unchanged).
- `systems/controls/command_behaviors.md > AttackingLocation`: the same as AttackingObject, except that the target is the location (it stays put), the move is MovingToLocation's, the Range and arc check is against the location, and the turret locks no unit. Can't aim from where it stands and Target inside MinRange apply to the location too.

## What is done (commit `8c716a5b5`, WIP)
- **The planner** (`orders/approach.rs`) searches over tiles (with a heading and the turn carried, for a base that can't turn in place), each judged at its own time (`judged`; `sees`), against a moving target where it will be. Stops, turns and a moving start are priced at what they take; a stop against a moving target wants it within Range less Pursuit braking's margin (`Base::margin`, `engage::margin`). The sight limit (`sees`) is marked as a choice the design leaves open; keep that mark.
- **The chase** (`Plan.chase`, `On::Chasing`, `CHASE_TILE`, `CHASE_TICKS`; its roll-out in `search` about 470 to 510 over `movement::drive_open`) is weighed beside the tiles, its sight and line checked at its end, and **followed** at the start of `engage::follow` (`engage.rs` about 336): a move at the target (`MoveGoal::Object { id, reach: 0.0 }`, `*state.chasing = true`), its goal set only when it changes.
- **Green**: `--lib orders::approach::` (21, 1 ignored), the orders' lib tests (104, 1 ignored), **the 9 `sim_combat approach::` scenes**, clippy and fmt. The Hand of Heaven's scene (`tests/approach.rs`, `a_hand_of_heaven_after_a_fleeing_vehicle_follows_it_without_stopping_and_launches_each_time_its_aim_completes`) chases: driving from tick 7 without a stop, steady from tick 18, launching in ticks 67, 217 and 367.
- **A location is not planned yet**: `orders/attack_ground.rs` `run` (about 53) stops in range and turns the hull (`turns_hull_to_aim`, about 164; used about 114 and 125) as a stand-in.
- **9 tests the plan's way moved** (found in an earlier full run, each still firing; not moved yet): the Lancer's two (`tests/lancer.rs`) and seven of the Hand of Heaven's hull tests (`tests/hand_of_heaven/`).
- **Not run since the chase**: the full `cargo test --workspace` and the seed sweep.

- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |

## Your calls, made (the Director's; technical)
- **Who plans**: a unit with a turret whose arc is less than a full turn (`combat::turret::full_turn` false), not a Glider.
- **When**: each tick its target isn't in Range and arc (step 2), with its centre within its Range plus `Orders::approach_reach_gu` (new, a placeholder: 8 grid units) of the target's shape; `within` the ticks it takes to drive twice that reach at its MaxSpeed, so a way round a short wall counts. Farther out, or with no plan: as today (MovingToObject; in range, the fallback).
- **Following a plan**, planned afresh each tick (a moving target re-plans): `to: None`: it stops and turns in place to the plan's heading; `to: Some(p)`: it drives to `p` (a move to the point, its goal set only when `p` changes, so the path isn't recomputed each tick). Once step 2 holds, step 3 as built (stop and lock; Pursuit braking as built). If plans made a tick apart flip between two ways (the unit dithering), keep the last plan's way while it is no slower than the new by more than a tick, and say so; else say in the doc why a plan per tick holds steady.
- The plan's `leash` is the behaviour's (an auto-acquired target's leash, as `aim::spot` takes it).

- **Steady plans** (the Director's call, made): the way the unit is on is kept while no slower than the soonest by more than a tick (`KEEP_TICKS`), the search knowing what that way takes from where the unit stands.

## Your calls, made (the Director's: the design leaves how the path and the heading are computed to him, the fastest way to a firing position the requirement)
- **A base that can't turn in place turns as it drives**: its plan prices every turn along the way, not only the first, at the radius it turns on (`turn_rate_driving`, `orders/approach.rs` about 367: MaxSpeed over MinimumTurnRadius). The search runs over a tile and a heading, one of eight. A step may change the heading by at most what that radius turns over the step's length; where that is less than 45°, the change waits until enough steps have passed. It arrives with its last heading, and a band tile counts only if part of the target is in its arc from there. Bases that turn in place keep today's search.
- **A moving target is planned for where it will be**: each candidate is judged against the target where it will be when the unit gets there (its own arrival ticks), with the target moved on by its velocity (a walker's by its pace). A target standing still is planned as today. While the target is in Range and arc, Pursuit braking runs as built.

## Your calls, made (the Director's: the fastest way to a firing position, the design's requirement; how it is found, his)
- **A moving target is also chased.** Beside the tile candidates, the planner weighs a **chase**: the unit drives at the target and turns toward where it will be, every tick, as its movement turns on the move, until the target is in its Range and arc. The chase is priced by a roll-out tick by tick: turn toward `target.ahead(k)` at the rate its movement turns at that speed (a tracked unit's slows with speed; a base that can't turn in place turns on its radius; a HoverVehicle turns as it slides), its speed as its movement takes it (a tracked unit slows for a turn, as its corner choice does), and done at the first tick the target is in Range (Range itself: the unit doesn't stop, and Pursuit braking takes over from there) and part of it in its arc. Each tick's point must be on open ground (a chase that leaves the open is not a candidate); **the sight and line checks are at the chase's end**, where it has the target in Range and arc (`sees_from` and `nav::los` from that point). Weigh it against the tile plan by ticks, with `KEEP_TICKS` for the way the unit is on.
- **A chase is followed as the fallback follows** (MovingToObject at the target: `MoveGoal::Object { id, reach: 0.0 }`, `*state.chasing = true`, as `engage.rs` about 205 to 215 does), its goal set only when it changes. Once the target is in Range and arc, step 3 with Pursuit braking, as built.
- A target standing still is planned as today (no chase).
- **Where sight is checked**: a drive to a tile is checked along its way (`sees` as the search expands a tile): a way that turns from the target may lose it from the owner's vision, which ends the Attack (`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 6), and the search finds another; a chase only at its end: it heads at the target the whole way, so what it may lose on the way the target's speed takes, not the way. The module docs' chase paragraph says so.
- **A location is a target standing still**: a point (`Shape::point`, `shape.rs` about 89) with zero motion, planned through `approach::way` as an object is (no chase: it stands still), its plan followed as `engage::follow` follows one (`to: None`: stop and turn the hull to the plan's heading; `to: Some(p)`: a move to `p`, its goal set only when `p` changes) in place of `turns_hull_to_aim`. Can't aim from where it stands, Target inside MinRange (its back-off, the turret staying on the location) and the repeated attack stay as built.

## Goals, in this order (amend the commit after each; stop at the end of goal 2)
1. **A location's approach** (`orders/attack_ground.rs`; the design above), and the docs' sentence on where sight is checked.
   - Tests in `tests/approach.rs`, each with its doc:
     - a Lancer ordered to attack a location beside it turns where it stands and fires;
     - a Laser Battery ordered to attack a location round a building drives to a firing position and fires.
   - Then `cargo test --workspace --lib orders::`, `cargo test --workspace --test sim_combat approach::` and `cargo test --workspace --test sim_combat attack_ground` (a test that moves does so only with its reason in its doc) and `cargo clippy --workspace --all-targets -- -D warnings`.
2. **The full run**: `cargo test --workspace --no-fail-fast > target/full_out.txt 2>&1`, regrouped with `python3 /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/group_failures.py target/full_out.txt > target/groups.txt`; then `cargo test --workspace -- --ignored seed_sweep`. Report the count by program and each failing test: the 9 above by name, each other with its site and, where a short run shows it, whether it is stuck, slower or elsewhere and why. Move none of them.

## Running beside you
**M18-R2b14** (round infantry: the collision sees a circle: `movement/space*`, `movement/collide*`, `movement/scratch.rs`, `shape.rs`, the defs, `sim/spot_work*`, `paths/misplaced.rs`, and test files across `crates/sim/tests/`). Edit none of those (`Shape::point` you call, not change); yours is the approach, the following of a handed way, and `orders/attack_ground.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-AP2b: ...` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Moving a test the full run finds** (the next phase), **Pursuit braking** and **the back-off** (as built), **the strafing runs**, **any other path's following**, **the contact step**, **damage**, **a unit's numbers** (some are settled: never changed for a test), **the client**, **the computer players**, **re-recording a golden**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: a location's approach (its following, its two tests, what else moved and why); the docs; the full run's count by program; each failing test, the 9 named, any other with its cause if you found it (stuck, slower or elsewhere); any gap.
