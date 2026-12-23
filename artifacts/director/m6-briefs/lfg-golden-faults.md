# Task LF-G: the golden games' two faults on the line

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is a chain of commits on master's `80ef6f056`, not yet merged: the movement rules for 32 frames a second, the light vehicles' silhouettes, the slices that settled each test program to those rules, and the fix and test passes that finished it. Its last pass recorded 66 of the 68 golden games. Two fail on faults it traced but didn't fix, and the client's replay of the golden games fails until they are recorded. This pass fixes those two faults, records their goldens and the client's replay, and runs the checks, so that the line can merge.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the line's last pass, then run the golden games, in the background:
`git cherry-pick 80ef6f056..f44fa760a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a9659cf4b647f9875/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_golden --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result|panicked' > target/lfg_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.)

## The line (`git log --oneline 80ef6f056..HEAD`; each commit's message and `docs/movement.md` say what it does)
- `M17-TR3`, `ST0` to `ST5`: a waiter's take-over of a blocker's progress; the infantry tiers, strides and turns between strides; re-planning on deviation (the tolerance, the rejoin point 2 grid units along the route, the full re-path); vehicles' turn waypoints (`movement::turns`) and braking.
- `WIP VS1b`: the light vehicles' silhouettes as polygons; paths planned by a unit's width; a turning silhouette's back-off from a contact (`World::back_off_turn`), then the rest of its tick's move; the cut turn's heading as progress for the stuck clock while terrain or a structure cuts it.
- `L1a`, `L2a`, `L1b`, `L2b`, `L3`: each test program settled to the line's rules.
- `LF-I` `d3f58d456`: I3 allows a stride's carried share; a deviation re-path keeps an AttackMove's PathReference (`Mover::strayed`); an object goal's ties go to the point nearest the unit (`nav::reachable_point_from`).
- `LF-V` `fa0a898cd`: a vehicle's way back to its rejoin point, planned by its own planner (`paths::checks::WayBack`, `nav::find_path_bounded`) and bounded at twice the straight distance plus 1 grid unit (`way_back_stretch`, `way_back_slack_gu`), else a full re-path; `from_route` also measures from the legs still ahead; a turn's end waypoint handed over once; a pressed unit keeps its way back's waypoints; a tracked unit's speed for a goal inside its turning circle (`Tracked::reaching`); the parking exclusion at the door reverted.
- Master, under the line, has objects seen by their edge (`core/vision.md > Visible > Objects seen by their edge`).
- `L4`, `L4b`: tests and docs only: the infantry's and the client's tests; the Agents' jam test re-scoped to the design's best effort (`agent_gathering/jam.rs`).
- `LF-A`: `Tracked::spin` returns the unit that cut a spin whether backing off freed the spin or not, so that an own idle unit in the way is asked to make way; the aiming and carrier tests re-derived.
- `LF-M`: a wheeled turn at a corner heads past the waypoints after it inside its turning circle (`movement::turns::begin`); a box over a tile wide heading for an object off its component makes for the tile whose centre is nearest the object's (`nav::los`, `nearest_centre`); a pressed unit that passes a waypoint its Silhouette covers begins its next leg where it stands (`movement::follow`); the vehicles' tests settled.
- `L5`: tests and goldens only: 66 of the 68 goldens recorded, their scene checks re-derived; the Raptor's chase tests to pursuit braking's accepted stop-start; the Agents' way-out test in the locking layouts.

## Your goals, in this order (one commit of your own on top of the line, `LF-G: the golden games' two faults on the line`, amended after each)
1. **The base**: your first command's list. `golden_syndicate_transport` and `golden_cults_prayer_mobile` (`crates/sim/tests/golden/main.rs`) fail, and nothing else.
2. **The transport golden's fault**: in tick 1720 the Subterranean Transport, standing at about (1700, 300), is given an Enter onto its owner's Tunnel at (896, 768). Two Guards of its owner, #6 and #7, stand 40 to 70 su off, at (1622, 381) and (1610, 220).
   - What happens: it moves about 20 su south-west, then backs north at 2.25 su a tick, its facing held at 114°, to (1690, 171) by tick 1836. It stands there, its order still the Enter, and never reaches the Tunnel.
   - The rules: a vehicle drives backwards only on the Reverse order (`systems/units.md > Ground Collision`); above ground the Transport plans as the tracked vehicles do (`systems/controls/command_behaviors.md > MovingToLocation`).
   - Trace it tick by tick: its path and plan, each tick's steering and spin, the back-offs (`World::back_off_turn`; `Tracked::spin`, which returns the unit that cut its spin whether backing off freed the spin or not, so that an own idle unit in the way is asked to make way), the yield requests to the Guards, and what drives it backwards.
   - Fix the cause in the code, with a test that fails without the fix: a sim test of the scene's essentials, or a unit test beside the code. Check that the scene then plays its story (the Transport enters the Tunnel).
3. **The prayer_mobile golden's fault**: a Move to (736, 224) ends at (736, 128), 96 su short. From tick 142 the idle Recruit #2 engages the enemy Temple (#6), about 350 su off and within its acquisition reach, in a loop of engaging and returning. #2 and #4 end at the Temple's wall, out of the Inspire, at tick 1601.
   - Find why the Move ends 96 su short, from its rules: the group's destinations, the arrival, a crowd at the point (`systems/controls/`, `docs/movement.md`).
   - If a rule of the line does it, and the scene's story no longer holds by it, stage the scene again so that the story holds (for instance, the Temple out of reach of where the group stands), keeping what the scene checks. Its doc comment says so, citing the rule.
   - If no rule explains it, it is a fault: fix it in the code, with a test that fails without the fix.
4. **The carrier golden's comment** (`crates/sim/tests/golden/colonists.rs`, the Raptor's HP): it says the first stream takes 112.25 of the Raptor's 125 HP and leaves it at 12.75. The line's Raptor has MaxHP 130 (`crates/sim/src/defs/gdo/units/raptor.rs`): re-derive what takes it from 130 to 12.75 (its missiles' hits, or an earlier hit), and make the comment say it.
5. **The goldens and the client's replay**:
   - Record every golden your fixes move, with `SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then run the target again without `SC_BLESS`: it must be green.
   - A scene check that moves is re-derived from its cause, never pasted from the run. Where `docs/architecture/replays-and-golden-hashes.md` states a tick or a time that moved, it follows.
   - Then the client's replay, `crates/game/tests/replay.rs`' `golden_games_play_back_in_the_client`, recorded again the way its own test says.
6. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | awk 'length > 121'` prints nothing that is a comment.

## A test your fix moves
Any other test your code change moves is yours. Run it alone, find which change moved its value, and re-derive the expected value from its terms (the arithmetic in its doc comment). A bound that is the test's own measure is measured again and pinned with its margin, its doc comment saying it is a measure. A bound a design doc gives is not re-pinned: a miss is a fault, listed. Never paste an observed number without its derivation.

## Stay ignored (each reason says what fails and why; leave them)
- `gathering_soak.rs`' `the_soak_of_24_drones_keeps_every_drone_delivering`;
- `cults_research/last_resort.rs`' `three_seekers_explode_on_the_wall_they_touch`;
- `oriented/soak.rs`' `seekers_among_other_units_under_random_orders_keep_the_invariants` and `seekers_among_other_units_under_random_orders_let_four_hands_of_heaven_arrive`;
- `vehicles/gaps.rs`' `the_raptor_and_the_seeker_turn_into_a_one_tile_gap_round_a_right_angle`;
- `agent_gathering/jam.rs`' `ordering_one_agent_away_frees_the_hatch_locked_by_five_facing_it` (with the Designer);
- every test ignored on master's `80ef6f056` that the line leaves as it is.

## Running beside you
Nothing else works on the line. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own on top of the line, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Never amend the line's commits. Commit as soon as your first fix is in, and amend after each goal. Its message gives each fault's cause and fix, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: code only for the two faults; no defs or design numbers; no test settled to a fault.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines:
- the base;
- each fault: its cause (the tick, the rule or code path), its fix and test, or the scene staged again and the rule;
- the carrier comment;
- the goldens recorded, each scene check that moved and its cause, and the client's replay;
- any other test your fixes moved, and how it was settled;
- the checks;
- your commit's hash.
