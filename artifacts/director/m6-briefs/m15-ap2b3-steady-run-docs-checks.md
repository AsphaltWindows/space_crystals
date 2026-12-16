# Task M15-AP2b3: the approach to a firing position: steady plans run, the docs, the design's checks as tests (finishing M15-AP2b's first part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code but for the last edit) and build, in the background:
`git cherry-pick b7786f4ff && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad122ddb50686d793/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position (a unit whose turret's arc is less than a full turn, gliders excepted, goes the fastest way to a position and heading from which its target is in Range, beyond MinRange and part of it inside its arc; it needn't face it squarely; turning in place is part of the same reckoning; a moving target the same, with Pursuit braking; full-arc turrets and infantry need none of it); `> AttackingObject > Can't aim from where it stands` (the fallback); `> AttackingLocation > Algorithm` (the same for a location); `> AttackingObject > GliderMovement exception` (gliders strafe, unchanged).

## Your calls, made (the Director's; technical)
- **Who plans**: a unit with a turret whose arc is less than a full turn (`combat::turret::full_turn` false), not a Glider.
- **When**: each tick its target isn't in Range and arc (step 2), with its centre within its Range plus `Orders::approach_reach_gu` (new, a placeholder: 8 grid units) of the target's shape; `within` the ticks it takes to drive twice that reach at its MaxSpeed, so a way round a short wall counts. Farther out, or with no plan: as today (MovingToObject; in range, the fallback).
- **Following a plan**, planned afresh each tick (a moving target re-plans): `to: None`: it stops and turns in place to the plan's heading; `to: Some(p)`: it drives to `p` (a move to the point, its goal set only when `p` changes, so the path isn't recomputed each tick). Once step 2 holds, step 3 as built (stop and lock; Pursuit braking as built). If plans made a tick apart flip between two ways (the unit dithering), keep the last plan's way while it is no slower than the new by more than a tick, and say so; else say in the doc why a plan per tick holds steady.
- The plan's `leash` is the behaviour's (an auto-acquired target's leash, as `aim::spot` takes it).

- **Steady plans** (the Director's call, made): the way the unit is on is kept while no slower than the soonest by more than a tick (`KEEP_TICKS`), the search knowing what that way takes from where the unit stands.

## What is done (commit `b7786f4ff`, WIP)
- `orders/approach.rs`: `plans`, `way` (as before); **steady plans, built but not yet compiled or run**: `Base::on` (about 70, from the mover: standing, or driving to a point), `KEEP_TICKS` and `Candidate::kept` with `score` and `beats` (about 150), in `search` the kept tile and the stop bound widened by a tick until that tile is expanded; the module docs' "Steady plans"; `close_in`'s doc (`orders/engage.rs` about 70).
- `crates/sim/tests/approach.rs` (registered first in `tests/sim_combat.rs`; helpers `first_shot`, `approach`, `runs`, `flips`): `between_two_equal_ways_round_a_wall_the_lancer_keeps_to_one` (green before the last edit); `a_target_walking_across_its_band_the_lancer_s_way_never_flips_back` (2 flips before the last edit, the goal back to tiles (10, 6) and (11, 7)).
- The build clean before the last edit; `--lib approach` (16), the orders lib tests (92) and the Laser Battery's (23) green; **9 tests moved by the plan's way, the unit firing in each** (a later phase moves them; don't): the Lancer's `a_target_outside_its_arc_turns_its_hull_then_it_fires` and `an_attack_from_afar_stops_in_range_and_hits_for_3`; seven in `tests/hand_of_heaven/hull.rs`.

## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **Steady plans run**: build; `cargo test --workspace --test sim_combat approach::` and `cargo test --workspace --lib approach`: the wall test green, the walking target's way never flipping back. If it still flips, find why with a throwaway print of the plan each tick (the goal tile, its ticks, the kept one's) and fix it; the planner's lib tests stay green.
2. **The docs** that still name what went, each to say what is built now, citing the design: `defs/cults/units/hand_of_heaven.rs` (about 14), `movement.rs` (about 572), `mover.rs` (about 355), `orders/tests/pursuit.rs` (about 320, 329), `tests/hand_of_heaven/hull.rs` (about 4), `orders/engage.rs` (about 375, `Unit::takes_aim`), `docs/architecture/combat.md` (about 521 to 528), `docs/movement.md` (about 1067 to 1077). `grep -rn 'takes_aim\|aim_hull\|turns_hull_to_aim' crates docs` then finds only `attack_ground.rs`'s own.
3. **The design's checks as tests**, in `crates/sim/tests/approach.rs`:
   - a Laser Battery driving past a Factory, ordered to attack it: it curves or turns only as far as brings part of the Factory into its arc, then fires; it never parks alongside it and gives up;
   - a Lancer with a target in Range straight out of its side: it turns on the spot until the target is in its arc, and fires; it never drives a loop;
   - a Hand of Heaven attacking a slow vehicle driving away: it follows without stopping and starting, and fires whenever its Aim completes with the target in Range and arc;
   - the choice: a Lancer whose target is out of Range ahead and to one side drives to the band and turns there only until part of the target is in its arc (its heading as it first fires not square to the target); a target in Range behind a unit that turns in place: it turns where it stands.
   - a unit that can't turn in place (the Assault Bike, its arc 40°): a target in Range beside it: it drives round to where the target is in its arc and fires (on master it loops some 285 su out and back and doesn't fire in 110 ticks); after a back-off from a target behind it (the Bike at (400, 400) facing east, the target at (350, 400)), standing with the target just outside its arc: it comes round and fires (on master it stands, the target about 5° out of its arc, and never fires again).


## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_combat approach::`; `cargo test --workspace --lib approach`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (a new placeholder joins the list: commit the list).
- No full run (a later phase).

## Running beside you
**M15-CS1e** (the contact step: `movement/collide/contact.rs` and tests of crowds, gathering, tunnels and corridors). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the approach: `orders/engage.rs`'s approach, `orders/aim.rs`, `orders/approach.rs`, `orders/world.rs`'s hull turn, their tests and docs.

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
At most 10 lines: steady plans (green, or what you fixed); the docs; your tests (each, green or not, and what each shows: the ticks, the heading as it first fires); the checks (each, green or not); any gap.
