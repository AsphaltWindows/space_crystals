# Task L4: the line's infantry and client tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is a chain of commits on master's `80ef6f056`, not yet merged: the movement rules for 32 frames a second, the light vehicles' silhouettes, the slices that settled each test program to those rules, and two fix passes, one for the walkers and one for the vehicles. Two agents beside you fix the vehicles' last faults. You settle **every other failing test** on the line: the infantry's, the client's and the rest. It is **tests only**: no code under `crates/*/src` changes. The goldens and recorded hashes are recorded once, after you, by the line's final pass: never re-record one.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the vehicles' pass, then list what fails in the whole workspace, in the background:
`git cherry-pick 80ef6f056..fa0a898cd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7fc8dd1939884655/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --no-fail-fast 2>&1 | grep -E '^ +Running|^test .* FAILED|^test result' > target/l4_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.)

## The line (`git log --oneline 80ef6f056..HEAD`; each commit's message and `docs/movement.md` say what it does)
- `M17-TR3`, `ST0` to `ST5`: a waiter's take-over of a blocker's progress; the infantry tiers, strides and turns between strides; re-planning on deviation (the tolerance, the rejoin point 2 grid units along the route, the full re-path); vehicles' turn waypoints (`movement::turns`) and braking.
- `WIP VS1b`: the light vehicles' silhouettes as polygons; paths planned by a unit's width; a turning silhouette's back-off from a contact (`World::back_off_turn`), then the rest of its tick's move; the cut turn's heading as progress for the stuck clock while terrain or a structure cuts it.
- `L1a`, `L2a`, `L1b`, `L2b`, `L3`: each test program settled to the line's rules.
- `LF-I` `d3f58d456`: I3 allows a stride's carried share; a deviation re-path keeps an AttackMove's PathReference (`Mover::strayed`); an object goal's ties go to the point nearest the unit (`nav::reachable_point_from`).
- `LF-V` `fa0a898cd`: a vehicle's way back to its rejoin point, planned by its own planner (`paths::checks::WayBack`, `nav::find_path_bounded`) and bounded at twice the straight distance plus 1 grid unit (`way_back_stretch`, `way_back_slack_gu`), else a full re-path; `from_route` also measures from the legs still ahead; a turn's end waypoint handed over once; a pressed unit keeps its way back's waypoints; a tracked unit's speed for a goal inside its turning circle (`Tracked::reaching`); the parking exclusion at the door reverted.
- Master, under the line, has objects seen by their edge (`core/vision.md > Visible > Objects seen by their edge`).
## Not yours (leave these tests as they are)
- **The vehicles' movement pass**: the lib's `movement::follow::tests::a_drone_creeping_along_a_wall_makes_progress_and_never_gives_up` and `sim::stasis::tests::untouched::a_crusher_driving_into_light_infantry_in_stasis_crushes_nothing`; `sim_movement`'s `movement_deviation::a_raptor_driving_an_s_bend_turns_on_its_arcs_with_no_rejoin_and_no_new_path`, `vehicles::crowds::eight_seekers_cross_a_field_of_idle_own_infantry`, `vehicles::gaps::the_bike_and_the_lancer_turn_into_a_one_tile_gap_round_a_right_angle` and `oriented::soak::seekers_among_other_units_under_random_orders_keep_the_invariants`; `sim_combat`'s `approach::` (three); `sim_construction`'s `cults_research::last_resort` and `production::stalls`.
- **The vehicles' aiming and carrier pass**: the lib's `orders::turret::tests::` (two); `sim_cults`' `hand_of_heaven::hull::` (four) and `bastion::ride::infantry_board_it_while_it_drives`; `sim_gdo_colonists`' `factory::raptor::` (two); `sim_air`'s `transport::boarding::a_guard_walks_after_a_transport_driving_away_and_boards_it_on_its_way` and `transport::surfacing::` (three).
- **The final pass**: every golden and recorded hash: the `sim_golden` program, the lib's `combat::projectiles::golden::golden_area_attacks_with_test_throwers`, `sim_combat`'s `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash`, the client's `replay::golden_games_play_back_in_the_client` (`crates/game/tests/replay.rs`), and any other test that compares a recorded hash or replays a recording.
- The vehicles' ignored tests (in `vehicles/gaps.rs`, `approach.rs`, `orders/approach/tests.rs`, `oriented/soak.rs`).

## Your tests
1. **Every test your first command lists that isn't above**, each settled by the method below. These are known by name:
   - **The client's `fog_memory`** (`crates/game/tests/game.rs`' module). Its comments describe the Lancer as 48 × 32 su with its edge 0.375 GU out, but the line's Lancer has the def's Silhouette (`defs/units`, its unit doc's UnitBaseAttributes). Its comments, and any value derived from that edge, must follow the def.
   - **`recruit_gathering::crowds::recruits_mining_a_patch_facing_a_long_side…`** (`sim_economy`), if it fails: six Recruits on a face with 3 lanes.
     - When more Recruits work a face than it has lanes, the design accepts that they block each other head-on for a long time (`factions/cults/units/recruit.md > Gathering`, Crowding). So no assertion may ask the Recruits beyond the lanes to keep delivering. Recruits 5 and 7 meeting head-on from about tick 5204 is the design's own.
     - Settle it one of two ways: re-stage it to as many Recruits as lanes, each asserted to deliver; or keep six and assert the face's income as a measure, pinned with its margin and the doc comment saying so.
     - `recruit_gathering/jam.rs` already tests the starving on an overloaded face: don't duplicate it.
2. **`movement_yield/yielding.rs`' ignored `a_unit_stopped_on_its_sidestep_by_an_idle_one_asks_that_one_on`**: a scene problem.
   - Unit 2 sidesteps 11 su north, and the walker steps south by itself, so it passes at once and unit 3 is never asked.
   - Re-stage the scene (tests only) so that the walker is stopped on its sidestep by an idle unit, as the name says. Then settle it and un-ignore it.
3. **Stay ignored** (ignored now; each reason says what fails and why, in the present tense; rewrite it only if it doesn't):
   - `agent_gathering/jam.rs`' `the_income_never_stops_and_no_agent_goes_a_minute_without_delivering`: six Agents 1 grid unit to the side lock up in a 2 × 2 block at the hatch, an open design question;
   - `gathering_soak.rs`' `the_soak_of_24_drones_keeps_every_drone_delivering`: a Drone loses every free-up to lower-id waiters, and the waiters' order changes after the merge.

## How each test is settled
1. Run it alone, read its assertion and its doc comment, and find which of the line's rules moved its value (`--nocapture`, the test's own prints, or temporary prints you remove).
2. **Re-derive** the expected value from its terms: the arithmetic in the doc comment, updated to the line's rules (a stride's length and time, a turn's frames, a trip's legs). The new value follows from it. Never paste an observed number without its derivation.
3. **A bound that is the test's own measure** (a soak's rate, how long a jam waits, a band measured at 16 frames a second): first find its source.
   - If no design doc gives it, measure it again at 32 and pin it with its margin, the doc comment saying it is a measure.
   - If a design doc gives it (cite where), a miss is not re-pinned: list it.
   - A target whose design section is closed (it says the Director measures nothing more against it) gives no bound: re-pin it as a measure, citing that section.
4. **A fault is listed, not fixed** (no code under `crates/*/src` changes): a unit that stalls, circles, walks the wrong way or never arrives, or a value no rule of the line explains. Give the test, what happens, and what your trace shows.
5. **Ignores**: an ignored test that passes is un-ignored, and so is one settled by 2 or 3. One that still fails keeps its `#[ignore]`, its reason saying what fails and why (present tense, no history words).

## Your goals, in this order (one commit of your own on top of the line, `L4: the line's infantry and client tests`, amended after each)
1. **The base**: your first command's list.
2. **The tests by name** (1's list), each settled.
3. **The rest of the base list** that is yours, and 2's re-staged test, each settled.
4. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: only the tests that aren't yours and the faults you list fail;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
The two vehicles' passes change code under `crates/sim/src` and their own tests, in their own worktrees. Your cargo runs wait for the build lock while theirs run.

## Commit
One commit of your own on top of the line, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Never amend the line's commits. Commit as soon as your first test is settled, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond tests**: no code under `crates/*/src`, no defs, no docs except a test's own comments; no golden or recorded hash.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines:
- the base count, and the failures in it that are yours;
- for each program: the tests re-derived (by name, one clause each: the rule that moved it), re-measured (its bound's old and new value), un-ignored;
- the faults listed (test, what happens, your trace);
- the tests left failing or ignored, and why;
- the checks;
- your commit's hash.
