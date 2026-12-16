# Task M15-AP2b16: the approach to a firing position: a walker's pace, and a moving target in the open chased (the Hand of Heaven after a Demolisher)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at that code) and build, in the background:
`git cherry-pick 18f45a9af && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a895c02d60b836125/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `18f45a9af`, WIP; the last phase added nothing to it)
- **The planner** (`orders/approach.rs`):
  - For a base that can't turn in place, `headings` searches over a tile, one of eight headings, and the turn carried. A sight limit (`sees`) is marked as a choice the design leaves open; keep that mark.
  - **A moving target is planned for where it will be**: `Target` carries its motion. `plan` searches again against the target moved on by the plan's ticks until they settle, at most 3 more times.
  - **A moving unit's turn in place is priced with its stop**: `movement::stopping` (`movement.rs`, after `braking_step`), `Base::stopping` (`approach.rs` about 117), and in `search` (about 392) the turn where it stands, judged from where the stop leaves it and against the target when the turn ends. Lib test `a_moving_unit_that_would_lose_range_while_it_stops_drives_nearer_first`; `--lib approach` 23 passed, 1 ignored.
- **A regression**: `approach::a_target_walking_across_its_band_the_lancer_s_way_never_flips_back` flips 15 times. **The last phase found the cause.**
  - Neither the stop's price nor the judgement at the turn's end is to blame: with both as they were, the 15 flips remain.
  - Infantry walk in strides (`systems/units.md > StrideMovement`). `View::motion` (`Mover::velocity`, one tick's step) runs 6.4, 6.4, 1.6, 1.6 su against a mean of 4, so `Target::ahead` moves the predicted band by more than two tiles every two ticks, and the planned tile flips with it.
- **The Hand of Heaven after a Demolisher driving away** (`tests/approach.rs` about 551) makes no launch by tick 700.
  - It brakes to turn in place, the target leaves Range while it stops, and it drives again. It averages the target's speed and never closes in.
  - The target is 3.4° to 3.6° out of its arc.
- **A tracked unit turns on the move** (`movement/tracked.rs` docs; it follows the corner choice in `movement/tracked/corner.rs`). From full speed the Hand of Heaven takes a 15° turn at 4.5 su a tick, so a 4° turn needs no stop.
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |












## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **A walker's pace.**
   - `View` gets `pace` (`orders/world.rs` about 52; built at about 333 in `World::new`). For a StrideMovement walker it is its stride's mean velocity: its step's direction at its MaxSpeed × `Mover::speed_factor`, research included. Research is set after `World::new` (`with_research`, `sim/phase.rs` about 139), so if `World::new` can't see it, fill `pace` with a builder after that. For anything else, `pace` is its velocity.
   - `engage.rs` (about 174) builds the approach's `motion` from `pace`. Pursuit braking keeps reading what it reads as built.
   - The Lancer's test passes. Add a lib test: a striding walker's `pace` holds steady over a stride while its step changes.
2. **A moving target in the open is chased** (the Director's call: the way and heading are computed as the Director decides).
   - When the target moves and the straight line to where it will be is clear (the tiles between, and `sees`), one candidate is the chase. The unit heads at the target, turning on the move as its model allows, and drives straight at it at full speed.
   - Driving at the target puts it in the arc. Pursuit braking (as built) takes over once it is in Range and arc.
   - Follow it as the MovingToObject fallback does (`engage.rs` about 205 to 215: `MoveGoal::Object { id, reach: 0.0 }` with `*state.chasing = true`), so `steers_at` holds.
   - `Base::on` (`approach.rs` about 132) needs a mark for a unit on its chase, so the chase is kept within `KEEP_TICKS`.
   - The chase's price is the ticks to bring the target into Range and arc that way: a tick-by-tick roll-out bounded by `within`. The planner takes whichever is faster, the chase or its tile plan. A target standing still is planned as today.
   - Lib test: the Hand of Heaven at 5 su a tick, the target 3.5 su a tick ahead and away, just out of Range and 4° out of its arc, chases. A target behind a wall isn't chased.
3. **The Hand of Heaven's scene.** Run it with `-- --nocapture`.
   - If it launches, assert what it shows, as measured, against the design (Moving targets, Pursuit braking):
     - the launches by tick 700;
     - that once the target is first in its Range and arc it follows without stopping (its speed above a share of its top speed);
     - that it launches whenever its Aim completes with the target in Range and arc.
     Its doc gives its scene, its ticks and why, citing the design.
   - Then delete `measure` and `trace`, and anything only they use.
   - If it doesn't launch, report its trace's last 15 ticks and stop.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_combat approach::` (all green); `cargo test --workspace --lib approach`; `cargo test --workspace --test sim_movement` (176 passed); `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M18-R2b5** (round infantry: the collision sees a circle: `movement/space*`, `movement/collide*`, `movement/scratch.rs`, `shape.rs`, the defs, `paths/misplaced.rs`, and test files across `crates/sim/tests/`). Edit none of those; yours is the approach and the following of a handed way. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-AP2b: ...` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The 9 moved tests** (a later phase), **a location's approach** (`attack_ground.rs`), **Pursuit braking** and **the back-off** (as built), **the strafing runs**, **any other path's following**, **the contact step**, **damage**, **a unit's numbers** (some are settled: never changed for a test), **the client**, **the computer players**, **re-recording a golden**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the walker's pace and the Lancer's test; the chase, its price and its test; the Hand of Heaven's scene (its launches, its speed, its ticks) and its asserts; the checks (each, green or not); any gap.
