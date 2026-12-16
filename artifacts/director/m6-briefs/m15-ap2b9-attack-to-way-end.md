# Task M15-AP2b9: the approach to a firing position: the handed way checked, the Bike's attack kept to the end of its way, its scenes (finishing M15-AP2b's first part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit (it applies cleanly), seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick d92cb3164 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a0be7d8a17f53f20b/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `d92cb3164`, WIP)
- **The planner** (`orders/approach.rs`): a search over tile, heading and the straight steps since the last turn for a base that can't turn in place; the way it is on priced as the path it drives (`Base.rest`) and kept while its end still fires. Its lib tests are green.
- **A handed way driven as planned** (built, its tests not yet run):
  - `Mover::way: bool` (`mover.rs`, after `approach`) is set by `Mover::follow_way`, which `orders/engage.rs` calls at about 362. `follow`, `clear_path` (so `go_to`, `stop` and `repath`) and a detour in `go_round` (`mover/schedule.rs`) clear it. `mover/hash.rs` hashes it (tag 20) only while it is set.
  - In `movement/follow.rs` about 192, a waypoint is passed by `passed()` (at the file's end): within half a tile of it, or past the line through it square to the way. Each one passed sets `last_progress`. There is no turning-circle skip, and the forward loop is only at the way's end (`loops`, about 227).
  - `paths/checks.rs` `staggered_check` returns before its steering shortcut (step 2) while `way && !is_stuck`. That shortcut moved `next` to the farthest waypoint in sight every 4 ticks, and it was what replaced the way.
  - Toward a corner waypoint inside its turning circle the unit turns at full lock. The Director accepts that.
- **The movement's run before the change** (`sim_movement`): 176 passed, 0 failed, 2 ignored. The run after hasn't been made.
- **The Bike's scenes still fail** (`tests/approach.rs` about 452 and 461; `cargo test --workspace --test sim_combat approach::an_assault_bike -- --nocapture` prints their TRACE and MEASURE lines). The side scene now follows its way: east, left up to -55°, then right round. But at about tick 55 its move goal and its Attack become None, 476 su from the target, so it never fires. The cause isn't found. The suspects:
  - `engage.rs` about 193: a move that ends (`Arrived`, `Failed`, `Idle`) out of range or arc gives the target up (`Closing::GaveUp`);
  - `passed()` taking the way's end as passed too soon;
  - the stuck clock failing the move;
  - `approach::way` returning None.
  The back-off scene hasn't been looked at.
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |





## Goals, in this order (amend the commit after each; stop at the end of goal 4)
1. **The movement unchanged elsewhere.** Run `cargo test --workspace --test sim_movement --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/movement_after.txt`, and `cargo test --workspace --lib movement` and `--lib mover`. Each failure is a fault of the handed way's change: fix it so that no other path's following moves.
2. **The Bike's Attack kept to the end of its way.** Trace the side scene's ticks 50 to 56 with a throwaway print, removed before you commit. Print the mover's status, `way`, `next` and the path's length, and the `Closing` that `close_in` returns. Find what ends the Attack and fix it in the handed way's following or in the approach. The Failure rule (`systems/controls/command_behaviors.md > Failure`) stays: a unit driving along its way isn't stalled, and one whose way ended out of range gives up.
3. **A lib test** (`movement/follow/tests.rs` or beside the follow code's tests): a Bike handed a way that turns round at its radius keeps `way` set and its path unchanged, `next` rising by at most one a tick, the length left falling, and arrives.
4. **The Bike's two scenes asserted**: it drives round and fires. Record the tick it fires, how far out it goes (`driven`), and no more than a few heading reversals. Each doc gives its scene, its ticks and why, citing the design. Drop their `measure` and `trace` calls; the Hand of Heaven's scene keeps its own for a later phase. The four other scenes and the steady-plan tests stay green.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_combat approach::` (all green but the Hand of Heaven's scene); `cargo test --workspace --lib approach`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**MC-2b**, which retells the playtest guides and renames four tests and constants: `docs/playtest/`, `design_citations/`, `movement/drag/tests.rs`, `tests/movement_drag/`, one test's name in `mover/tests.rs`, `tests/builds/rules.rs`, and messages in other tests. Don't edit those. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the approach and the following of a handed way.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-AP2b: ...` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Moving targets** (a later phase), **the 9 moved tests**, **a location's approach** (`attack_ground.rs`), **Pursuit braking** and **the back-off** (as built), **the strafing runs**, **any other path's following** (only a handed way's), **the contact step**, **damage**, **a unit's numbers** (some are settled: never changed for a test), **the client**, **the computer players**, **re-recording a golden**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the movement's runs after (against 176 passed); what ended the Attack and the fix; the lib test; the Bike's two scenes (the tick each fires, how far out it goes, its reversals); the checks (each, green or not); any gap.
