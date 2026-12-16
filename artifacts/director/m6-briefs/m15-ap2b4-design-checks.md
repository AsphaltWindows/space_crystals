# Task M15-AP2b4: the approach to a firing position: the design's checks as tests (finishing M15-AP2b's first part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick fb7988d52 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a59ece1b376ccb996/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > AttackingObject > Algorithm` 4, Approach to a firing position (a unit whose turret's arc is less than a full turn, gliders excepted, goes the fastest way to a position and heading from which its target is in Range, beyond MinRange and part of it inside its arc; it needn't face it squarely; turning in place is part of the same reckoning; a moving target the same, with Pursuit braking; full-arc turrets and infantry need none of it); `> AttackingObject > Can't aim from where it stands` (the fallback); `> AttackingLocation > Algorithm` (the same for a location); `> AttackingObject > GliderMovement exception` (gliders strafe, unchanged).

## Your calls, made (the Director's; technical)
- **Who plans**: a unit with a turret whose arc is less than a full turn (`combat::turret::full_turn` false), not a Glider.
- **When**: each tick its target isn't in Range and arc (step 2), with its centre within its Range plus `Orders::approach_reach_gu` (new, a placeholder: 8 grid units) of the target's shape; `within` the ticks it takes to drive twice that reach at its MaxSpeed, so a way round a short wall counts. Farther out, or with no plan: as today (MovingToObject; in range, the fallback).
- **Following a plan**, planned afresh each tick (a moving target re-plans): `to: None`: it stops and turns in place to the plan's heading; `to: Some(p)`: it drives to `p` (a move to the point, its goal set only when `p` changes, so the path isn't recomputed each tick). Once step 2 holds, step 3 as built (stop and lock; Pursuit braking as built). If plans made a tick apart flip between two ways (the unit dithering), keep the last plan's way while it is no slower than the new by more than a tick, and say so; else say in the doc why a plan per tick holds steady.
- The plan's `leash` is the behaviour's (an auto-acquired target's leash, as `aim::spot` takes it).

- **Steady plans** (the Director's call, made): the way the unit is on is kept while no slower than the soonest by more than a tick (`KEEP_TICKS`), the search knowing what that way takes from where the unit stands.

## What is done (commit `fb7988d52`, WIP)
- `orders/approach.rs`: `plans`, `way`, steady plans (the way the unit is on kept while no slower than the soonest by more than a tick; inside the tile it drives to, the rest of the drive to that tile's centre and the turn there, about 288); `orders/engage.rs` `close_in` and `follow`; the stand-in gone but in `attack_ground.rs`; the docs say what is built.
- `crates/sim/tests/approach.rs` (registered in `tests/sim_combat.rs`), green: `between_two_equal_ways_round_a_wall_the_lancer_keeps_to_one`, `a_target_walking_across_its_band_the_lancer_s_way_never_flips_back`. Its helpers: `first_shot`, `approach` (the move goals until the first shot), `runs`, `flips`, `centre`, `map`.
- From a test: `t.sim().object(ObjectId(n))` gives `.facing` and `.pos`; `Shape::of(obj)` gives `.corners()` and `.range_to()`; `sc_sim::math::{vector_angle, wrap_angle}`. `turret::in_arc` is crate-private: test "part of it in the arc" from the corners' angles.
- The units (16 ticks a second):

| Unit | Arc | Range | Speed | Turns in place |
|---|---|---|---|---|
| Laser Battery (`ObjectKind::LaserBattery`) | 30° | 8 grid units | 72 su/s | yes (tracked) |
| Lancer | 30° | 4 grid units | read it | yes (hover) |
| Hand of Heaven | 20° | 4 to 14 grid units | 80 su/s | yes (tracked); Aim 3 s, reload 6 s |
| Assault Bike | 40° | 1 to 5 grid units | 192 su/s | no (wheeled) |

- The GDO Factory is 3×3 tiles, spawned with `SpawnAt::Tile`; `orders/tests/pursuit.rs` (about 333) has a Laser Battery beside a Factory. The Bike's back-off scene (the Bike at (400, 400), an enemy Drone at (350, 400), the Attack at tick 2) is in `tests/assault_bike_min_range.rs` (about 145). For the Hand of Heaven's slow target, a vehicle under 80 su/s (the Laser Battery 72, the Demolisher 56).
- **9 tests moved by the plan's way, the unit firing in each** (a later phase moves them; don't): the Lancer's `a_target_outside_its_arc_turns_its_hull_then_it_fires` and `an_attack_from_afar_stops_in_range_and_hits_for_3`; seven in `tests/hand_of_heaven/hull.rs`.

## Goal (amend the commit after each test)
**The design's checks as tests**, in `crates/sim/tests/approach.rs`, each doc giving its scene, its ticks and why (citing the design):
   - a Laser Battery driving past a Factory, ordered to attack it: it curves or turns only as far as brings part of the Factory into its arc, then fires; it never parks alongside it and gives up;
   - a Lancer with a target in Range straight out of its side: it turns on the spot until the target is in its arc, and fires; it never drives a loop;
   - a Hand of Heaven attacking a slow vehicle driving away: it follows without stopping and starting, and fires whenever its Aim completes with the target in Range and arc;
   - the choice: a Lancer whose target is out of Range ahead and to one side drives to the band and turns there only until part of the target is in its arc (its heading as it first fires not square to the target); a target in Range behind a unit that turns in place: it turns where it stands.
   - a unit that can't turn in place (the Assault Bike, its arc 40°): a target in Range beside it: it drives round to where the target is in its arc and fires (on master it loops some 285 su out and back and doesn't fire in 110 ticks); after a back-off from a target behind it (the Bike at (400, 400) facing east, the target at (350, 400)), standing with the target just outside its arc: it comes round and fires (on master it stands, the target about 5° out of its arc, and never fires again).

## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_combat approach::`; `cargo test --workspace --lib approach`; `cargo test --workspace --test sim_game design_citations`; `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (a new placeholder joins the list: commit the list).
- No full run (a later phase).

## Running beside you
**M19-A** (the infantry's settled MaxHP, Shields and armour: the infantry defs, their tests, the goldens; it may merge before you: a Hand of Heaven's or a Lancer's infantry target may then take longer to kill). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the approach: `orders/engage.rs`'s approach, `orders/aim.rs`, `orders/approach.rs`, `orders/world.rs`'s hull turn, their tests and docs.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-AP2b: ...` (a later phase finishes it). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The 9 moved tests** (a later phase), **a location's approach** (`attack_ground.rs`, a later phase), **the planner's search** (change it only if a test shows a fault, and say why), **Pursuit braking** and **the back-off** (as built), **the strafing runs**, **the contact step**, **damage**, **a unit's numbers** (some are settled: never changed for a test), **the client**, **the computer players**, **re-recording a golden**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: your tests (each, green or not, and what each shows: the ticks, the heading as it first fires); a test that shows a fault (what and its cause); the checks (each, green or not); any gap.
