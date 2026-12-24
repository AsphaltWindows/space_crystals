# Task MV1: every unit plans its way back; the way-back test

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
A unit pushed off its route by more than the tolerance rejoins it further ahead. A wheeled, tracked or hover vehicle plans its way back to the rejoin point with its own planner. A walker heads straight for the point, checked on the thin line from its centre. Two design decisions change that:
1. **Walkers plan their way back too**, with their own planner. The straight leg and the centre-line check go for every unit.
2. **The "close by" test**: a unit re-paths in full when its planned way back is more than 1.5 × the expected way and at least 1 grid unit longer. The expected way is the straight line back to where it left its route, plus the route from there to the rejoin point. This replaces the code's bound of 2 × the straight distance to the rejoin point plus 1 grid unit.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the deviation and rejoin tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1f37d3d64ad0833c/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock sh -c 'cargo test --workspace --lib -- paths::checks rejoin deviation way_back 2>&1; cargo test --workspace --test sim_movement --no-fail-fast -- rejoin deviation way_back 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/mv1_base.txt`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`, under Small (rejoin), about 10 lines:
- the rejoin point, 2 grid units ahead, chosen once and chosen again when pushed off again;
- Vehicles plan their way back;
- **Walkers too**: every unit plans its way back with its own locomotion's planner. The straight leg and the centre's-line check are superseded for all units; the rejoin point still applies.
- **"Close by": the way-back test**: the 1.5 × and the 1 grid unit (both placeholders in the design), the expected way, and the search stopping as soon as no path within the limit is left. Units don't count.

Also `systems/units.md > What pathfinding knows`: every search plans on terrain and the structures the player knows.

## The map
- **The check**: `crates/sim/src/paths/checks.rs`: `deviation_check` (its doc comment lists the rules as built), `WayBack` and `WayBack::plan` (the bound you replace), `rejoin_point` (the route's index where the unit left, `left_from`), `from_route`, `Deviation`.
- **Who gets a way back**: `crates/sim/src/paths/serve.rs`, where the deviation check is called. `vehicle.then_some(WayBack { .. })` gives walkers none, and `half` is every unit's Silhouette half extents.
- **The mover**: `crates/sim/src/mover.rs` (`Mover::rejoin`, `rejoin_at`, `rejoin_ahead`, `planned_route`, `deviation_repath`), its hash and save (`mover/hash.rs`, and the save format follows any field you add).
- **The bound's search**: `nav::find_path_bounded` (`max_cost` in orthogonal steps of `Paths::step_cost`).
- **The numbers**: `crates/sim/src/tuning/movement.rs`: `way_back_stretch` and `way_back_slack_gu` (yours to replace), `rejoin_ahead_gu`, `deviation_tolerance_su`, `deviation_repath_gu`.
- **The tests**: `crates/sim/src/paths/checks/tests.rs`. Among them, `terrain_across_the_line_from_the_centre_to_the_rejoin_point_means_a_new_path` and `a_vehicle_off_its_route_plans_its_way_back_round_a_corner_where_a_walker_heads_straight_back` rest on the rule that goes.
- **The docs**: `docs/movement.md` 5.6.

## Your goals, in this order (one commit of your own, `MV1: every unit plans its way back; the way-back test`, amended after each)
1. **The base**: your first command's list.
2. **Every unit plans its way back**:
   - walkers get their way back from their own planner, as their path requests are planned, through `WayBack`;
   - the straight leg and the centre-line check go;
   - the tests that rest on them are re-derived from the rule, their names and comments saying what they check.
   - An air unit has no grid and no deviation check: unchanged.
3. **The way-back test**:
   - **The point where the unit left its route**: the point of its planned route nearest it when it is first found off its route. It is noted on the mover, hashed and saved. It is kept while the unit is still off its route (a rejoin chosen again keeps it), and dropped when the unit is back within the tolerance of its route or plans a new path.
   - **The expected way**: the straight line from the unit to that point, plus the route's length from that point to the rejoin point.
   - **The limit**: the way back is close by unless it is more than `way_back_ratio` (1.5) × the expected way **and** at least `way_back_slack_gu` (1 grid unit) longer than it. So the longest way back allowed is the larger of 1.5 × the expected way and the expected way plus 1 grid unit. The search is capped at that limit (`max_cost`), so a search with no way within it stops there. Over it: a new path at once, as a cut line does.
   - **The numbers**: `way_back_stretch` goes. The two numbers are marked `Placeholder (the design's)`, as the design calls them.
4. **The design's checks** as sim tests (`crates/sim/tests/`, beside the rejoin tests):
   - a Peacekeeper pushed sideways off its route beside a building's corner walks a planned way back round the corner to its route, and never walks into the corner;
   - a unit nudged off its route plans a short way back and rejoins it;
   - a unit shoved by a crowd to the far side of a building finds its way back over the limit and re-paths in full from where it stands.
   - In each, assert what the design says, and name the numbers you measure in the comment.
5. **Every test your change moves**: settle each from its cause (below). Then the golden games, the client's replay, and `docs/playtest/placeholders.md`:
   - record the goldens with `SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the one that rests on the old rule (say which; never open a `.json`);
   - record the client's replay (`crates/game/tests/replay.rs`, `golden_games_play_back_in_the_client`) again the way its test says;
   - regenerate `docs/playtest/placeholders.md` with `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs::`.
6. **The docs**: `docs/movement.md` 5.6 (the way back for every unit, and the test), and the tuning values' doc comments.
7. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## How a test your change moves is settled
- A test that rests on the straight leg, the centre-line check or the old bound: re-derive it from the new rule, and say so in its comment.
- A bound that is the test's own measure: measure it again, pin it with its margin, and say in its doc comment that it is a measure.
- Any other failure: find its cause. List one that your change doesn't explain, and don't paper over it.

## Running beside you
Other agents work on master in their own worktrees: the Cults' energy numbers and Suppress (`defs/cults/`, `suppress.rs`, the cast paths, the HUD's ability buttons), recipes' Alloys cost (`Recipe` and every recipe literal, `sim/producers.rs`, `economy/price.rs`, the HUD's cost hint), and the Artillery Rig's numbers (`defs/gdo/units/artillery_rig.rs`, `combat/damage`), being merged. The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal. Its message lists the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: the rejoin point, the tolerance, the 1-grid-unit full re-path, the re-routes on discovery, the stuck rule, the AI, the design. A golden game changes only by its recording (goal 5), never its script.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines:
- the base;
- the walkers' way back, as built;
- the test: where the point is noted, the expected way, the cap;
- the design's checks and their measures;
- every test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- anything listed;
- the checks;
- your commit's hash.
