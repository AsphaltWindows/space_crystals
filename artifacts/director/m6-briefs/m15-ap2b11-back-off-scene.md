# Task M15-AP2b11: the approach to a firing position: the Bike's back-off scene mended, both its scenes asserted (finishing M15-AP2b's first part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick e93a6f282 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7defd6e40967e38a/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `e93a6f282`, WIP)
- **The planner** (`orders/approach.rs`): for a base that can't turn in place, `headings` (about 470 to 615) searches over a tile, one of eight headings, and the turn carried.
  - A step earns its length over R in quanta of an eighth of an eighth: 5 for an orthogonal step, 7 for a diagonal, for the Bike (R 128 su). It may turn k eighths once what it carries plus what it earns is at least 8k quanta.
  - The carry is capped at half an eighth. That was the last phase's call, accepted: with a full eighth the U-turn came out tighter than the radius.
  - There are 40 nodes a tile. The Bike's U-turn is 4 tiles across (2R).
  - A sight limit (`sees`, about 311) keeps only tiles from which the target stays within the unit's own SightRange less one tile, or no farther than the unit stands now. It is marked as a choice the design leaves open.
  - The way the unit is on is priced as the path it drives (`Base.rest`) and kept while its end still fires.
  - The lib tests are green (19 passed); three of them moved, each with its reason in its doc.
- **A handed way is driven as planned** (`Mover::way`, `Mover::follow_way`, `passed()` in `movement/follow.rs` about 491, the steering shortcut skipped in `paths/checks.rs`). `sim_movement`: 176 passed.
- **The Bike's scenes fire, but nothing is asserted** (`tests/approach.rs` about 452 and 461; the last phase's full trace is in its worktree's `target/bike.out`):
  - **the side scene** fires at tick 65, 335 su out at the farthest, with 1 heading reversal;
  - **the back-off scene** fires at tick 255, 396 su out, with **19 reversals**. Three things go wrong:
    1. Ticks 24 to 72: it overshoots its first way by about 2 tiles east (x 729 against the way's 608).
    2. Tick 78: it plans again. Once only the end waypoint is left, `Base::rest` (about 126) takes the last stretch's heading from the unit's own position, so that heading changes as it drives and the kept way's price moves.
    3. From tick 96: a goal at (288, 544) holds for 100 ticks, and it crawls along the map's west edge in ticks 126 to 150. This is probably the fallback that comes round from farther out (`aim::stuck`, `reposition`), but that isn't confirmed.
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |







## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **The last stretch's heading from the way itself.** `Base::rest` takes it from the way's own last two waypoints, the end and the one before it, whatever the unit's position. Add a lib test: a Bike on its last stretch keeps its way's price as it drives.
2. **The back-off scene mended.**
   - Add `AttackOrder::repositioning` (`orders/state.rs`) to the scene's `trace` (`tests/approach.rs` about 300).
   - Rerun it, and find the cause of the overshoot (1) and of the crawl along the edge (3), if they remain.
   - Fix each in the approach or the handed way's following. Turning at full lock toward a corner inside the circle is as accepted, and any other path's following stays as it is.
   - If a cause is in the movement itself (the Bike's steering or speed through a corner), report it with its ticks and leave it.
3. **Both scenes asserted.** For each, record the tick it fires, how far out it goes (`driven`) and its heading reversals, with bounds a little looser than measured. Each doc gives its scene, its ticks and why, citing the design. Drop their `measure` and `trace` calls; the Hand of Heaven's scene keeps its own. The four other scenes and the steady-plan tests stay green.

## Checks, once each at the end
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_combat approach::` (all green but the Hand of Heaven's scene); `cargo test --workspace --lib approach`; `cargo test --workspace --test sim_movement` (176 passed); `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M18-R2a2** (a circle in `Shape`: `crates/sim/src/shape.rs` and its tests only). Don't edit those. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the approach and the following of a handed way.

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
At most 10 lines: the last stretch's heading and its test; the back-off scene's causes and fixes, or what is left in the movement; both scenes (the tick each fires, how far out it goes, its reversals) and their asserts; the checks (each, green or not); any gap.
