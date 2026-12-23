# Task L3: the 32 fps line's movement tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is seven commits of movement changes, not yet on master. They moved about 140 tests, which are re-derived once, in slices by test program, before the line merges. This slice is `sim_movement`, the program that tests movement itself. It is **tests only**: no code under `crates/*/src` changes.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line's eleven commits on it, seed your build cache from the vehicles' worktree, then list what fails, in the background:
`git cherry-pick 80ef6f056..e126a821f && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac47f71cad850aecf/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_movement --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/l3_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.)

## The line's rules (what moved the tests)
`docs/movement.md` describes all of them; each commit's own diff shows its code (`git show <sha> --stat`).
- `M17-TR3` (`2c949184a`): a waiter takes over a leading blocker's progress only if the blocker's leg began no later than its own last re-path (`movement/stuck.rs`).
- `ST0` (`a1c4a25c9`): the infantry tiers' speeds and strides, the Riot Shield, the Drone (its drag held a second), the Field Engineer and the Drone Operator, from their unit docs (`factions/*/units/*.md`, UnitBaseAttributes) and `systems/units.md > StrideMovement`.
- `ST1` (`cc6076ad3`): infantry turn only between strides, never on a curve: up to the TurnRate's worth a frame off a stride, then a straight stride (`systems/units.md > StrideMovement`).
- `ST2` (`731cea35e`): re-planning on deviation: within the tolerance the unit rejoins its plan, beyond 1 grid unit it re-paths (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`).
- `ST3` (`d89c757a9`): the rejoin point 2 grid units along the route.
- `ST4` (`97e956e89`) and `ST5` (`72dccd9a1`): vehicles' turns (waypoints along a wheeled or tracked unit's arc, its braking).
- `L1a`, `L2a`, `L1b` (`84840a3a9`, `0d4cbc2e2`, `e126a821f`): other programs' tests settled, tests only.
- `WIP VS1b` (`6f19664fc`): the light vehicles' silhouettes as polygons, paths planned by a unit's width (every ground unit plans as size 1), a turning silhouette's back-off from a contact followed by the rest of its tick's move. Walkers are round, so it reaches them only through the planning.
For the old scenes' analyses (never their numbers), these commits are references: `0174a26ce`, `d8db63342`.
Master, under the line, also has an object seen by its edge (`core/vision.md > Visible > Objects seen by their edge`: seen while an eye reaches its edge, and for the fog delay after): a fog test's values follow from both.

## Your tests
**Failing on the line** (your first command's list should also hold tests the line moves only together with the edge rule: settle those too):
- `group_destinations::` `a_single_unit_goes_to_the_click_as_before`, `a_mixed_group_strings_out_and_its_fast_units_arrive_first`; `queued_group_destinations::` `a_mixed_line_queued_north_and_back_turns_at_different_times_and_ends_in_its_line`, `a_unit_killed_mid_route_leaves_the_others_spots_unchanged`.
- `movement_collision::passing::` `a_blocked_agent_steps_fully_sideways_by_its_own_width`, `an_idle_unit_in_the_way_steps_aside_if_it_is_the_movers_own`; `movement_collision::paths::an_object_spawned_on_the_path_forces_exactly_one_repath`; `movement_collision::crowds::twenty_units_go_through_a_choke`; `movement_crowds::eighteen_walk_through_eighteen_idle`; `movement_separate::a_stack_of_idle_units_on_one_point_separates_within_the_bound`.
- `movement_drag::flight::` `a_drone_accelerates_to_eight_brakes_and_lands_on_its_goal`, `a_drone_gets_close_to_its_top_speed_in_a_second_and_a_quarter`, `a_drone_stopped_in_full_flight_brakes_to_a_stop`; `movement_drag::momentum::a_teleported_drone_starts_again_from_rest`; `movement_drag::terrain::` `a_drone_pressed_against_a_wall_creeps_away_along_it`, `a_drone_that_meets_a_wall_at_speed_loses_all_its_velocity`, `a_drone_crosses_rugged_terrain_at_half_speed`.
- `movement_yield::give_up::a_unit_blocked_for_less_than_the_stuck_time_carries_on_without_re_routing`; `movement_yield::yielding::` `a_shielded_unit_yields_at_its_speed_and_a_unit_that_cant_move_never_yields`, `an_idle_drone_making_way_slides_aside_without_a_stride`, `an_idle_peacekeeper_making_way_turns_and_strides_aside`, `a_unit_walks_through_its_own_idle_group`.
- `path_knowledge::collision::a_structure_appearing_in_front_of_a_unit_stops_it_at_once`; `unit_moves::` `a_straight_move_takes_ceil_distance_over_speed_ticks`, `queued_moves_are_visited_in_order`.
**Ignored as failing at 32 frames a second**: `movement_collision/passing.rs:9`, `movement_yield/yielding.rs:402`, `group_destinations.rs:120`. Run each by name with `-- --ignored`.
**Not yours** (a fix pass takes the vehicles on the line; leave them as they are): every test of a wheeled, tracked or hover vehicle, among them `movement_deviation`'s and the ignored oriented soak's Hands of Heaven (`oriented/soak.rs`). In a mixed group's test, settle the walkers' part and list what the vehicles do.
**Known faults** (the fix pass takes them; list a test of yours they reach, don't rework it): the I3 invariant fires when a walker's stride carries time into the next tick after a speed change, and when a fast walker turns round. **Never turn a test's invariant checks off.**

## How each test is settled
1. Run it alone, read its assertion and its doc comment, and find which of the line's rules moved its value (`--nocapture`, the test's own prints, or temporary prints you remove).
2. **Re-derive** the expected value from its terms: the arithmetic in the doc comment, updated to the line's rules (a stride's length and time, a turn's frames, a trip's legs), the new value following from it. Never paste an observed number without its derivation.
3. **A bound that is the test's own measure** (a soak's rate, how long a jam waits, a band measured at 16 frames a second): first find its source. If no design doc gives it, measure it again at 32 and pin it with its margin, the doc comment saying it is a measure. If a design doc gives it (cite where), a miss is not re-pinned: list it. A target whose design section is closed (it says the Director measures nothing more against it) gives no bound: re-pin it as a measure, citing that section.
4. **A fault is listed, not fixed** (no code under `crates/*/src` changes): a unit that stalls, circles, walks the wrong way or never arrives, or a value no rule of the line explains. Give the test, what happens, and what your trace shows.
5. An ignored test that passes is un-ignored. One settled by 2 or 3 is un-ignored. One that still fails keeps its `#[ignore]`, its reason rewritten to say what fails and why now (present tense, no history words).

## Your goals, in this order (one commit of your own on top of the seven, `L3: the line's movement tests`, amended after each)
1. **The base**: your first command's list.
2. **The failing tests of groups and collisions**, each settled.
3. **The Drone's, the yielding and the rest**, each settled.
4. **The three ignored tests**, each settled.
5. **The checks**, once each at the end: `cargo test --workspace --test sim_movement --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (only the tests that aren't yours, and the ones you list, fail); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates | grep '^+' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on the line's vehicles and its other slices, and gates run. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own on top of the seven, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Never amend the seven. Commit as soon as your first test is settled, and amend after each goal. If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond your tests**: no code under `crates/*/src`, no other program's tests, no goldens (they are recorded once at the end of the line), no defs, no docs except a test's own comments.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines: the base count; for each program, the tests re-derived (by name, one clause each: the rule that moved it), re-measured (its bound's old and new value), un-ignored; the faults listed (test, what happens, your trace); the tests left failing or ignored and why; the checks; your commit's hash.
