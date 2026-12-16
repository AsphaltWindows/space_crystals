# Task M15-AP2b2: the approach to a firing position: steady plans, the docs, the design's checks as tests (finishing M15-AP2b's first part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phase's commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick c1d562c6f && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a63f14ace8f0fc650/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position (a unit whose turret's arc is less than a full turn, gliders excepted, goes the fastest way to a position and heading from which its target is in Range, beyond MinRange and part of it inside its arc; it needn't face it squarely; turning in place is part of the same reckoning; a moving target the same, with Pursuit braking; full-arc turrets and infantry need none of it); `> AttackingObject > Can't aim from where it stands` (the fallback); `> AttackingLocation > Algorithm` (the same for a location); `> AttackingObject > GliderMovement exception` (gliders strafe, unchanged).

## Your calls, made (the Director's; technical)
- **Who plans**: a unit with a turret whose arc is less than a full turn (`combat::turret::full_turn` false), not a Glider.
- **When**: each tick its target isn't in Range and arc (step 2), with its centre within its Range plus `Orders::approach_reach_gu` (new, a placeholder: 8 grid units) of the target's shape; `within` the ticks it takes to drive twice that reach at its MaxSpeed, so a way round a short wall counts. Farther out, or with no plan: as today (MovingToObject; in range, the fallback).
- **Following a plan**, planned afresh each tick (a moving target re-plans): `to: None`: it stops and turns in place to the plan's heading; `to: Some(p)`: it drives to `p` (a move to the point, its goal set only when `p` changes, so the path isn't recomputed each tick). Once step 2 holds, step 3 as built (stop and lock; Pursuit braking as built). If plans made a tick apart flip between two ways (the unit dithering), keep the last plan's way while it is no slower than the new by more than a tick, and say so; else say in the doc why a plan per tick holds steady.
- The plan's `leash` is the behaviour's (an auto-acquired target's leash, as `aim::spot` takes it).

## What is done (commit `c1d562c6f`, WIP; it builds; nothing run yet)
- `crates/sim/src/orders/approach.rs`: `plans(def)` (about 125: a turret of less than a full turn, not a Glider); `way(unit, attack, &Target, leash, world)` (about 134: only with the unit's centre within its Range plus `Orders::approach_reach_gu`, 8 grid units, of the target's shape; `within` the ticks to drive twice that reach at its MaxSpeed); the `expect(dead_code)` gone.
- `crates/sim/src/orders/engage.rs` `close_in`: step 3 (in Range and arc, and `rests_in_arc`: halt and lock); then `way` (about 171) and `follow` (about 323): `to: None`: halt, lock, `Unit::turn_hull(heading)` (`orders/world.rs` about 249, by `Mover::turn_to`), or, if `aim::stuck`, a move to `aim::spot`; `to: Some(p)`: `MoveGoal::Point(p)`, set only when the goal changes or the move has ended; a wheeled unit that would coast out of its arc drives on.
- Gone: `combat::turret::turns_hull_to_aim`, `Unit::takes_aim`, `Unit::aim_hull`; `aim::stuck` and `aim::spot` use `turns_to_aim` (`orders/aim.rs` about 241: plans and turns in place); **the wheeled branch of `aim::stuck` and `aim::spot` (by `brakes_into_arc`) stays as the fallback where there is no plan** (the Director's call: `> Can't aim from where it stands` serves every limited-arc unit); a location keeps the stand-in alone, a private `turns_hull_to_aim` in `orders/attack_ground.rs` (about 164), until a later phase plans it too.

## Goal, in this order (amend the commit after each; stop at the end of goal 4)
1. **It runs**: the build clean (warnings too); the planner's lib tests (`cargo test --workspace --lib approach`) and the Lancer's, the Hand of Heaven's and the Laser Battery's test files green or each failure read: a failure from the plan's way (the unit drives or turns where it stood and turned before) is goal 4's to list, not to fix here; a panic or a unit that never fires where it fired before is a fault: fix it.
2. **Steady plans**: a test where plans a tick apart could flip between two ways (a target moving across the band, or a unit between two near-equal ways round a wall): the unit's way holds (no goal flipping back and forth, counted over the approach); if it flips, keep the last plan's way while it is no slower than the new by more than a tick, and say so in `close_in`'s doc.
3. **The docs** that still name what went: `defs/cults/units/hand_of_heaven.rs` (about 14), `movement.rs` (about 572), `mover.rs` (about 355), `orders/tests/pursuit.rs` (about 320, 329), `tests/hand_of_heaven/hull.rs` (about 4), `docs/architecture/combat.md` (about 521 to 539), `docs/movement.md` (about 1067): each says what is built now, citing the design.
4. **The design's checks as tests**, in a new `crates/sim/tests/approach.rs` registered in `tests/sim_combat.rs`, with the helpers the Lancer's and the Hand of Heaven's tests use:
   - a Laser Battery driving past a Factory, ordered to attack it: it curves or turns only as far as brings part of the Factory into its arc, then fires; it never parks alongside it and gives up;
   - a Lancer with a target in Range straight out of its side: it turns on the spot until the target is in its arc, and fires; it never drives a loop;
   - a Hand of Heaven attacking a slow vehicle driving away: it follows without stopping and starting, and fires whenever its Aim completes with the target in Range and arc;
   - the choice: a Lancer whose target is out of Range ahead and to one side drives to the band and turns there only until part of the target is in its arc (its heading as it first fires not square to the target); a target in Range behind a unit that turns in place: it turns where it stands.
   - a unit that can't turn in place (the Assault Bike, its arc 40°): a target in Range beside it: it drives round to where the target is in its arc and fires (on master it loops some 285 su out and back and doesn't fire in 110 ticks); after a back-off from a target behind it (the Bike at (400, 400) facing east, the target at (350, 400)), standing with the target just outside its arc: it comes round and fires (on master it stands, the target about 5° out of its arc, and never fires again).

## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_combat approach`; `cargo test --workspace --lib approach`;
- `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (the new placeholder joins the list: commit the list);
- the full run, last: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED target/full_run.txt`, `grep -c 'test result' target/full_run.txt`, `grep FAILED target/full_run.txt`: don't fix what fails (a later phase works through it), list it.

## Running beside you
**M15-CS1d** (the contact step and the tests it moves: `movement/collide/contact.rs` and tests of crowds, gathering, tunnels and corridors). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the approach: `orders/engage.rs`'s approach, `orders/aim.rs`, `orders/approach.rs`, `orders/world.rs`'s hull turn, their tests and docs.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-AP2b: ...` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The planner's search** (change it only if the wiring needs it, and say why), **a location's approach** (`attack_ground.rs`, a later phase), **Pursuit braking** and **the back-off** (as built), **the strafing runs**, **the contact step**, **damage**, **the client**, **the computer players**, **re-recording a golden**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: what goal 1 found (each fault, fixed); the plans steady or the hysteresis; the docs; your tests (each, green or not); the checks (each, green or not); the full run's failures (how many in each test program, the goldens by name); any gap.
