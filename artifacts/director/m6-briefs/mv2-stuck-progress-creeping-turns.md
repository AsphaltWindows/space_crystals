# Task MV2: stuck as progress along the plan; planned creeping turns

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
A unit that fails to make progress re-routes up to three times and then gives up its move. The design measures that progress against the unit's plan: a unit advancing along its planned route, or completing a planned step such as a turn, is making progress, even while that takes it away from its target. A vehicle that starts pressed against terrain or a structure gets its slow, creeping turn along it in its plan, so following that turn is progress. Read the design first: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (about 15 lines) and `systems/units.md > UnitCollision > Collision Response (Un-sticking)`.

The code measures progress as the remaining length along the path (`movement/stuck.rs`, `after_move`, `remaining`), with two stand-ins for the creep: a scraping vehicle's smaller gain (`SCRAPE_GAIN`), and a heading rule that counts a pressed vehicle's heading coming round toward its next waypoint (`stuck::came_round`, `Mover::best_bearing`, called from `movement.rs` near line 641). The turn planner (`movement/turns.rs`: `first`, `begin`, `arc_clear`, `Turn::waypoints`) puts waypoints through a vehicle's turn only when the turn's arc is clear; pressed against a wall, it plans nothing, and the vehicle meets the wall as a reaction. `docs/movement.md` 6.5 describes the stuck rules, 6.11 and 6.12 the two vehicle models' turns.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the movement tests, the ignored ones included, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a820a3607b869edd1/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock sh -c 'cargo test --workspace --test sim_movement --no-fail-fast -- --include-ignored 2>&1; cargo test --workspace --test sim_construction last_resort --no-fail-fast -- --include-ignored 2>&1' | grep -E '^test .* (FAILED|ignored)|^test result|panicked' > target/mv2_base.txt`

## The measure (the Director's decision)
- **Advancing along the plan** is the remaining length along the planned path beating its best by half the step the plan expects where the unit is: on a planned creep, the creep's step; elsewhere the unit's step, as now. Best-so-far, so a unit that goes back and forth runs out its clock.
- **A planned step completed is progress**: a planned turn in place (a tracked unit's spin at rest on its path, a planned creeping turn) counts its heading coming round toward the heading its plan gives, best-so-far. Only the plan's own steps count: a turn the plan didn't foresee is the unit falling behind its plan, which re-routes by the schedule and so plans its creep from where it stands.
- **Stuck** is `Movement::stuck_ticks` (1.5 s) without either. The re-route schedule and giving up are unchanged, and so are the other rules of 6.5 (the occupied target, the queue behind a slower unit, an object that moves).
- **Gone**: `stuck::came_round`, `Mover::best_bearing` (hashed and saved state: the save format follows), and `SCRAPE_GAIN` once the planned creep covers its cases.

## The creeping turn in the plan
A wheeled or tracked unit whose leg starts pressed against terrain or a structure, so that its turn's arc isn't clear (`turns::first`, `arc_clear`), gets the creeping turn in its plan:
- waypoints along what it is pressed against, at the creep's pace (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`: one frame's acceleration at the design's 16 frames a second, so as fast a second at any rate, as `crates/sim/tests/vehicles/walls.rs`' `CREEP_STEP` derives), turning as the creep turns it (a wheeled unit by its creep step over its turning radius; a tracked unit as its cut spin does: `docs/movement.md` 6.12), up to where the rest of its turn is clear;
- then the rest of its turn and leg, planned as they are now;
- counted in `MoveCounters` beside the turn waypoints.

A vehicle never drives backwards by itself (`systems/controls/commands.md > Reverse`): the planned creep is the forward creep with the collision response's back-off (`World::back_off`, `World::back_off_turn`: a few su at most, the turn's correction, not travel), never a leg driven tail first.

How the creep is modelled is yours: a planning pass over the collision code that makes the creep (`World::turn`, `World::back_off_turn`), or geometry. The planned creep must be what the unit then does: a unit that follows its plan doesn't fall behind it.

## Object goals at rectangular buildings
A box over a tile wide heading for an object whose tile is off its component makes for the component tile whose centre is nearest the object's centre (`nav::los`, `nearest_centre`; `docs/movement.md` 5.6). At a 3 × 2 Storage that is the middle of a long side, even for a unit coming at a short side: in `cults_research/last_resort.rs`, three Seekers charging a Storage from the west make for its north and south walls, and two converge and jam. Make such a box head for the component tile nearest the point of the object's shape nearest the unit, so that it comes at the side facing it. Check `systems/controls/command_behaviors.md > MovingToObject` for anything that says otherwise; if it does, keep the code as it is and list it.

## Your goals, in this order (one commit of your own, `MV2: stuck as progress along the plan; planned creeping turns`, amended after each)
1. **The base**: your first command's list.
2. **The measure** and the removals, with unit tests beside the code (`movement/stuck.rs`' tests, `mover/tests.rs`).
3. **The creeping turn in the plan**, with tests: the creep's waypoints in the plan of a Seeker that starts pressed, and of a tracked unit that does.
4. **The design's checks** as sim tests (`crates/sim/tests/vehicles/`):
   - a Seeker along a building's side, facing west, ordered to a point east (a turn of about 156° forward, its turn's arc cut by the wall): its plan has the creeping turn from the start; it completes it (about 11 s, a measure, pinned with its margin and its doc comment saying so) without ever being stuck (no re-route, no give-up) and drives to its target;
   - two vehicles jammed nose to tail, each ordered past the other: both are stuck 1.5 s after their last progress, then re-route and give up by the schedule.
5. **Object goals at rectangular buildings**, with a test: a unit over a tile wide coming at a 3 × 2 building's short side makes for that side.
6. **The ignored cases**: `cults_research/last_resort.rs`' `three_seekers_explode_on_the_wall_they_touch` and `oriented/soak.rs`' `seekers_among_other_units_under_random_orders_keep_the_invariants` and `seekers_among_other_units_under_random_orders_let_four_hands_of_heaven_arrive` (seed 1: Seeker #77 wedged at the mouth of a one-tile strip, three jammed behind it). Each passes and is un-ignored, or keeps its `#[ignore]` with a reason that says what fails and why, in the present tense.
7. **Every test your change moves**, settled by the method below; then the golden games (`SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then again without `SC_BLESS`, green), each scene check that moves re-derived from its cause, and the client's replay (`crates/game/tests/replay.rs`' `golden_games_play_back_in_the_client`) recorded again the way its test says.
8. **The docs**: `docs/movement.md` 6.5 (the measure; the heading rule's paragraph gone), the planner's creep in 6.11 and 6.12, and 5.6 for object goals.
9. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## How a test your change moves is settled
1. Run it alone, read its assertion and its doc comment, and find which part of your change moved its value.
2. **Re-derive** the expected value from its terms, the arithmetic in its doc comment updated to the rule. Never paste an observed number without its derivation.
3. **A bound that is the test's own measure**: if no design doc gives it, measure it again and pin it with its margin, the doc comment saying it is a measure. If a design doc gives it (cite where), a miss is a fault: list it.
4. **A fault is listed**, with what happens and your trace: a unit that stalls, circles or never arrives because of the change is yours to fix; one that did so before your change (the base list) is listed.

## Running beside you
Other agents work on master in their own worktrees: the numbers of the Twister, mines, Prayer-mobile, Warden, Seeker and Raptor (their defs, `Footprint`), and the Shadebringer (`defs/syndicate/`, its trail in `patches`); the Director merges. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit as soon as your first goal past the base is done, and amend after each goal. Its message says the measure, the planned creep, the object goals, the tests moved and how each was settled, and the goldens recorded with each scene check that moved. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: no defs or design numbers; no test settled to a fault.
- **Comments and docs**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines:
- the base;
- the measure as built, what was removed;
- the planned creep: how it is modelled, its tests;
- the design's two checks (the creep's time, the jam's stuck tick);
- the object goals;
- the ignored cases: un-ignored or why not;
- the other tests moved and how each was settled; the goldens and their scene checks; the client's replay;
- any fault listed;
- the checks;
- your commit's hash.
