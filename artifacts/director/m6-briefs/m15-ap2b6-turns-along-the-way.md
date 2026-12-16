# Task M15-AP2b6: the approach to a firing position: turns along the way, for a base that can't turn in place (finishing M15-AP2b's first part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick fe8ac4fbd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a76c2b86fc89b7104/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `fe8ac4fbd`, WIP)
- `orders/approach.rs`: `plans`, `way` (about 155), `plan` (about 130; `Plan` about 111, `Copy`), `search` (about 211; its neighbour loop about 337), `turn_rate_driving` (about 367), steady plans; `orders/engage.rs` `close_in` (about 104), `follow` (about 323 to 354).
- `crates/sim/tests/approach.rs`: the two steady-plan tests and four design-check scenes asserted and green (helpers `assert_part_in_arc` about 183, `fired`, `driven` about 190, `turned_one_way` about 202); **failing**: the Assault Bike's two scenes (about 452 and 461: "it fired by tick 200 / 300") and the Hand of Heaven's (about 490: "three launches by tick 700: []", a later phase's); the temporary helpers `measure` (about 274) and `trace` (about 300), still called in those three scenes.
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |


## How the last phase worked it out (yours to build)
- **The search**, for a base that can't turn in place only. In `search`, each node is a tile, one of eight headings, and the steps driven straight since its last heading change. A step of length L may turn the heading by `floor((steps × 64 + L) / (R × π/4))` eighths, where R is the radius it turns on (MaxSpeed over the rate of `turn_rate_driving`). The start node is the unit's tile, its facing's nearest eighth, and the steps since it last turned. Size the arrays to the tiles the `within` bound can reach, not the whole map. A band tile counts only with its arrival heading putting part of the target in the arc. The ticks are the way's length over MaxSpeed. Bases that turn in place keep today's search, unchanged.
  The Bike: R = 128 su at 12 su a tick, so 45° takes about 100 su and every heading change needs one straight step before it. That is 16 nodes a tile.
- **Driving it**: `follow` drives to `to` on the mover's own path, which ignores the heading it arrives with, so a searched way alone won't do. Keep the move's goal as the band tile, so that `Base::on` and steady plans still work. Right after `go_to`, hand the mover the plan's tile centres with `Mover::follow(path, planned_target, nav_version)` (`mover.rs` about 510; a `nav_version` at `orders/world.rs` about 306). Return the way beside the `Plan`, which is `Copy`; only `engage.rs` about 326 takes a `Plan` by value.

## Goal, in this order (amend the commit after each; stop at the end of goal 2)
1. **The search over tile and heading**, as above, with lib tests in `orders/approach/tests.rs`:
   - a Bike at tile (6, 6) facing east, a Drone at (6, 9): the plan's ticks are at least R times its arrival turn over its speed, and from its tile and heading the target is in its arc;
   - a Bike's way never turns more in a step than its radius allows.
   The planner's lib tests for bases that turn in place stay as they are, green.
2. **Driving it, and the Bike's scenes**: the way handed to the mover as above. The Bike's two scenes (`tests/approach.rs` about 452 and 461) then fire. Assert it: it drives round and fires, with the tick it fires and how far out it goes (as `driven`), each doc giving its scene, its ticks and why, citing the design. Drop the `measure` and `trace` calls from those two scenes; the Hand of Heaven's keeps its own for the next phase. The four other scenes and the steady-plan tests stay green.

## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_combat approach::` (all green but the Hand of Heaven's scene); `cargo test --workspace --lib approach`; `cargo test --workspace --test sim_game design_citations`.
- No full run (a later phase).

## Running beside you
**M19-A3** (the infantry's settled HP: golden scripts and the re-recording; it may merge before you). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the approach: `orders/approach.rs`, `orders/engage.rs`'s approach, their tests and docs.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-AP2b: ...` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Moving targets** (the next phase), **the 9 moved tests**, **a location's approach** (`attack_ground.rs`), **Pursuit braking** and **the back-off** (as built), **the strafing runs**, **the movement's own path following** (hand it a path; don't change how it follows one, and report it if it can't follow the way), **the contact step**, **damage**, **a unit's numbers** (some are settled: never changed for a test), **the client**, **the computer players**, **re-recording a golden**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the search (its nodes, what a Bike's way looks like); driving it (the mover takes the way, or what stops it); the Bike's two scenes (the tick each fires, how far out it goes); the checks (each, green or not); any gap.
