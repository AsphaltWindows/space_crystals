# Task M15-AP2b8: the approach to a firing position: a wheeled unit drives the way it is handed; the Bike's scenes (finishing M15-AP2b's first part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit (it applies cleanly), seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick f1aa7188c && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afdae62311031b277/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `f1aa7188c`, WIP)
- **The planner** (`orders/approach.rs`). For a base that can't turn in place, `search` (about 357) calls `headings`, a search over a tile, one of eight headings and the straight steps since the last turn. It returns `Way { plan, tiles }` from `plan` and `way`. `Base.rest` (filled in `Base::of`, about 104) holds the length left of the path the mover drives and its last stretch's heading. The way the unit is on is kept while its end is still a firing position, priced at that length over MaxSpeed, and planned again only when its end stops firing or its move ends. The module docs (lines 43 to 57) say so. The lib tests are green, `a_bike_mid_curve_on_its_way_keeps_it` among them (`approach/tests.rs`, after line 281).
- **The handing** (`orders/engage.rs` `follow`, about 353). Right after `go_to`, a way with tiles is handed to the mover as `[pos, the tile centres past its own]` with `Mover::follow(path, to, world.knowledge_version(unit.owner))`, even when it goes to the same tile.
- **The Bike's scenes still fail** (`tests/approach.rs` about 452 and 461; `cargo test --workspace --test sim_combat approach::an_assault_bike -- --nocapture` prints their TRACE and MEASURE lines). In the side scene it circles until its attack ends, about tick 180; after the back-off it doesn't fire by tick 300. **The movement doesn't drive the way it is handed**:
  - **It skips waypoints** (found by the Director). `movement/follow.rs`, about 195 to 205, passes every waypoint but the goal that lies inside a wheeled unit's turning circle (`Wheeled::inside`). The way was planned for that circle, but its tile-centre waypoints sit on it or just inside, so several are passed at once: the rest falls from 926 to 708 su between ticks 3 and 4.
  - **It replaces the way** (cause not found). At ticks 7, 16 and 24 the path becomes the mover's own straight one to the goal (346 su, heading 0.82). The suspects:
    - the stuck clock: `movement/stuck.rs` about 183 to 305 measures progress as the path length left, and `Mover::follow` (`mover.rs` 510) resets `best_remaining` but keeps the clock;
    - the knowledge version handed with the path;
    - a goal that `go_to` issues again.
  Then the plan's way is no longer the one driven, its end stops firing, a new way is planned, and the Bike circles.
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |




## Goals, in this order (amend the commit after each; stop at the end of goal 2)
1. **A way is driven as planned.** The movement's path following is the Director's call, and this is it.
   - **Baseline first.** Before you change the movement, run `cargo test --workspace --test sim_movement --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/movement_before.txt`.
   - **Find what replaces the way.** Use a throwaway print in `Mover::repath`, `stuck.rs`'s repath and `Mover::follow`, with the tick and the caller. Remove it before committing.
   - **Fix it for a handed way only.** A path handed by the approach planner carries a mark on the mover, set by a new `Mover::follow_way` (or a parameter of `follow`). Any other path, goal or stop clears it. For such a path:
     - the turning-circle skip doesn't apply: a waypoint is passed once the unit is within half a tile of it, or past it along the way;
     - what you found doesn't replace the way while the unit makes progress along it, counted as waypoints passed.
   - **Keep everything else.** If the mover's hash covers its state (`mover/hash.rs`), hash the mark only while it is set, so no other golden's bytes move.
   - **A lib test**: a Bike handed a way that loops round at its radius passes every waypoint in order, the length left falling, with no repath.
   - **Check.** Run the same movement run into `target/movement_after.txt`. There must be no failure that wasn't in the baseline.
2. **The Bike's two scenes asserted**: it drives round and fires. Record the tick it fires, how far out it goes (`driven`), and no more than a few heading reversals. Each doc gives its scene, its ticks and why, citing the design. Drop their `measure` and `trace` calls; the Hand of Heaven's scene keeps its own for a later phase. The four other scenes and the steady-plan tests stay green.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_combat approach::` (all green but the Hand of Heaven's scene); `cargo test --workspace --lib approach`; `cargo test --workspace --lib movement`; `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**MC-2a** (comments and string literals reworded across the codebase, none of your files but `docs/movement.md`'s line about 1134). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the approach and, for goal 1, the movement's following of a handed way.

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
At most 10 lines: what replaced the way, and the fix; the movement's runs before and after; the Bike's two scenes (the tick each fires, how far out it goes, its reversals); the checks (each, green or not); any gap.
