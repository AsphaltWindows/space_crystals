# Task M15-AP2b5: the approach to a firing position: turns along the way, moving targets, the design's checks asserted (finishing M15-AP2b's first part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick f249f4a9f && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a71b706285c395656/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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

## What is done (commit `f249f4a9f`, WIP)
- `orders/approach.rs`: `plans`, `way`, the search (its cost model in the module docs, 1 to 30: Dijkstra over tiles, the first step's turn priced, the turns along the path free, the end turn priced), steady plans; `orders/engage.rs` `close_in` (about 104) and `follow` (about 323).
- `crates/sim/tests/approach.rs`: the two steady-plan tests green; **seven design-check scenes (about 288 to 450), none asserting yet**, each printing `MEASURE`/`TRACE` lines through the temporary helpers `measure` (about 232) and `trace` (about 258):
  - **measured, as the design wants**:
    - the Laser Battery past a Factory (about 307): ordered at tick 39 at speed, it stops within 8 su and fires at tick 48, heading 17.6°, the Factory 1.0° into its arc, its centre 39.7° off;
    - the Lancer with a target out of its side (about 337): it turns on the spot and fires at tick 3, heading 72.2°, 1.0° into its arc, its centre 17.8° off, never moving;
    - the Lancer with a target ahead and aside, out of Range (about 345): it drives 320 su to (800, 480) and fires at tick 47, heading -31.3°, 1.0° in, its centre 17.3° off;
    - the Laser Battery with a target behind (about 354): it turns where it stands, one way only, and fires at tick 14, heading 163.8°;
  - **faults**:
    - the Assault Bike with a target beside it (about 385), and the Bike after the back-off (about 394): neither fires. Each plan picks a band tile one or two ahead whose arrival heading needs a sharp turn it can't make at speed. It drives straight east at full speed after a goal that keeps moving ahead, until its Attack ends (about tick 60 to 70, 540 to 575 su out);
    - the Hand of Heaven after a Demolisher driving away (about 423): no launch by tick 700. It drives parallel about 897 su off (Range 896), the target about 3.5° out of its arc. Its plans go to a band tile at Range's edge that keeps moving away, or turn in place while the target slips out of Range.
- Scene notes: a target farther than about 8 grid units needs a spotter of player 1, or the Attack ends at once (`lancer_and` spawns a Drone, id 4); `SpawnAt::Tile` is the top-left tile; the Lancer turns about 45° a tick.
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |

- **9 tests moved by the plan's way** (a later phase moves them; don't): the Lancer's two, seven in `tests/hand_of_heaven/hull.rs`.

## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **The four measured scenes asserted**: each asserts what it shows (its tick to fire within a tick or two, part of the target in its arc as it first fires and its centre not square, it never moving or driving a loop, as each scene's point), with a doc giving its scene, its ticks and why, citing the design.
2. **Turns along the way** (your call above), for a base that can't turn in place. A lib test in `orders/approach/tests.rs`: a Bike beside its target plans a way that arrives with it in its arc. The Bike's two scenes then fire, asserted: it drives round and fires, with the tick it fires and how far out it goes. The planner's lib tests and the four scenes stay green.
3. **Moving targets** (your call above). A lib test: a target moving away puts the plan's tile ahead of where it is now. The Hand of Heaven scene then fires, asserted: it follows without stopping and starting, and launches whenever its Aim completes with the target in Range and arc. Then delete `measure` and `trace`.

## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_combat approach::`; `cargo test --workspace --lib approach`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (commit the list if it moves).
- No full run (a later phase).

## Running beside you
**M19-A2** (the infantry's settled HP: its tests and the goldens; it may merge before you). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the approach: `orders/approach.rs`, `orders/engage.rs`'s approach, `orders/aim.rs`, their tests and docs.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-AP2b: ...` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The 9 moved tests** (a later phase), **a location's approach** (`attack_ground.rs`, a later phase), **Pursuit braking** and **the back-off** (as built), **the strafing runs**, **the contact step**, **damage**, **a unit's numbers** (some are settled: never changed for a test), **the client**, **the computer players**, **re-recording a golden**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the four scenes, each with what it asserts;
- turns along the way: the search, and the Bike's ticks to fire and how far out it goes;
- moving targets: the Hand of Heaven's launches;
- the checks, each green or not;
- any gap.
