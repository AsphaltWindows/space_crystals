# Task LF-M: the vehicles' movement faults left on the 32 fps line

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is a chain of commits on master's `80ef6f056`, not yet merged: the movement rules for 32 frames a second, the light vehicles' silhouettes, the slices that settled each test program to those rules, and two fix passes, one for the walkers and one for the vehicles. The vehicles' pass left vehicle tests failing: faults that only code fixes cure, and tests to re-derive. You take the ones about **movement and paths**: you fix the faults in the code, each with a test, and settle the tests. Beside you, another agent takes the vehicles' aiming and carrier tests, and a third the infantry and client tests. The goldens are recorded once, after all three: never re-record one.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the vehicles' pass, then list what fails in the lib and your three programs, in the background:
`git cherry-pick 80ef6f056..fa0a898cd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7fc8dd1939884655/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib --test sim_movement --test sim_combat --test sim_construction --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/lfm_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.) The list holds others' failures too (the goldens, the turret's locks): yours are below.

## The line (`git log --oneline 80ef6f056..HEAD`; each commit's message and `docs/movement.md` say what it does)
- `M17-TR3`, `ST0` to `ST5`: a waiter's take-over of a blocker's progress; the infantry tiers, strides and turns between strides; re-planning on deviation (the tolerance, the rejoin point 2 grid units along the route, the full re-path); vehicles' turn waypoints (`movement::turns`) and braking.
- `WIP VS1b`: the light vehicles' silhouettes as polygons; paths planned by a unit's width; a turning silhouette's back-off from a contact (`World::back_off_turn`), then the rest of its tick's move; the cut turn's heading as progress for the stuck clock while terrain or a structure cuts it.
- `L1a`, `L2a`, `L1b`, `L2b`, `L3`: each test program settled to the line's rules.
- `LF-I` `d3f58d456`: I3 allows a stride's carried share; a deviation re-path keeps an AttackMove's PathReference (`Mover::strayed`); an object goal's ties go to the point nearest the unit (`nav::reachable_point_from`).
- `LF-V` `fa0a898cd`: a vehicle's way back to its rejoin point, planned by its own planner (`paths::checks::WayBack`, `nav::find_path_bounded`) and bounded at twice the straight distance plus 1 grid unit (`way_back_stretch`, `way_back_slack_gu`), else a full re-path; `from_route` also measures from the legs still ahead; a turn's end waypoint handed over once; a pressed unit keeps its way back's waypoints; a tracked unit's speed for a goal inside its turning circle (`Tracked::reaching`); the parking exclusion at the door reverted.
- Master, under the line, has objects seen by their edge (`core/vision.md > Visible > Objects seen by their edge`).
## The design (cite locations, never quote)
- `systems/controls/command_behaviors.md > MovingToLocation`: the Algorithm (re-planning on deviation; Small (rejoin) and Vehicles plan their way back; each locomotion type's own pathing and the waypoints through a vehicle's turns); Failure (stuck, re-route attempts, give up); Occupied target location.
- `systems/controls/command_behaviors.md > AttackingObject` (Algorithm; Can't aim from where it stands; Target inside MinRange) and `> AttackingLocation`: the approach to a firing position.
- `systems/units.md > Ground Collision` (who yields: moving units never yield to each other; what pathfinding knows; vehicles through one-tile gaps) and `> Collision Response (Un-sticking)`.
- `systems/combat.md > LocomotionOrientationConstraints[...]`: what each movement model may do while stopping, starting and turning. Read the model's row before any movement decision.
- `core/entities.md > Object Type` item 7 (the default rally point and parking round it).

## Decided (the Director's and the design's; they stand)
- **After the line, as their own tasks (don't build them here)**: stuck as not advancing along the plan, with vehicles planning their creeping turn from a start pressed against terrain or a structure (it replaces the heading rule, `stuck::came_round`); walkers' planned way back; the way back's test against the route's own length. On the line, keep as they are: the heading rule, the stuck clock's progress measures (the scrape rule's approach, the heading), and the way back's bound. A case that fails **only** because a creep counts as progress, or because a vehicle starts pressed against terrain or a structure, is listed with its trace for that task, and its test ignored, its reason saying what fails and why.
- **Moving units never yield to each other** (`systems/units.md > Ground Collision`): a jam of moving vehicles is listed with its trace and counts, never re-pinned to pass.
- **Parking**: a released vehicle parks at the nearest free spot round its rally point where it fits, even one it reaches only by a forward loop from the door; a later vehicle stalling in the doorway because an earlier one stands in its loop is expected (`core/entities.md > Default rally point for vehicle buildings`).

## Your tests (traces from the vehicles' pass; positions in su, ticks at 32 a second)
1. **The S-bend, a fault** (`sim_movement`, `movement_deviation::a_raptor_driving_an_s_bend_turns_on_its_arcs_with_no_rejoin_and_no_new_path`): no turn waypoints are made at the double corner (288, 416) → (352, 480). The rule for a waypoint inside the turning circle skips (352, 480), which forces line-cut re-paths at ticks 50 and 51 and a rejoin at tick 56. Fix it in `movement::turns` so that the Raptor drives the bend on its arcs, as the test's name says.
2. **The Seekers' crowd** (`sim_movement`, `vehicles::crowds::eight_seekers_cross_a_field_of_idle_own_infantry`): it passes on the line without the vehicles' pass and fails with it. Seeker 4 is walled out by Seeker 3 parked on its line, 211 su from its spot. Find what the way back changed in this scene. A fault is fixed; the design's outcome (a unit at rest on another's line, `docs/movement.md` 6.5) reached by a chaotic difference is settled by re-staging the scene (tests only), so that the test still checks what its name says.
3. **The gap** (`sim_movement`, `vehicles::gaps::the_bike_and_the_lancer_turn_into_a_one_tile_gap_round_a_right_angle`): the Lancer reaches its goal 1 tick over its 290-tick bound, after 70 ticks pressed, creeping at a corner. Find the bound's source (the settle method, 3); a creep counting as progress is the after-the-line task's. The Raptor's and the Seeker's right angle (ignored, `vehicles/gaps.rs`) stays ignored unless it passes.
4. **The creeping Drone** (lib, `movement::follow::tests::a_drone_creeping_along_a_wall_makes_progress_and_never_gives_up`): a step of 1.2469 su against its bound of 1.2. Find the source of both.
5. **The stasis crusher** (lib, `sim::stasis::tests::untouched::a_crusher_driving_into_light_infantry_in_stasis_crushes_nothing`): not traced.
6. **The approaches** (`sim_combat`): `approach::a_lancer_with_a_target_ahead_and_aside_out_of_range_drives_straight_at_it_and_fires_facing_it`, `approach::a_hand_of_heaven_ordered_to_attack_the_ground_round_a_building_drives_to_a_firing_position_and_launches` and `approach::an_assault_bike_with_a_target_in_range_beside_it_drives_round_then_at_it_till_it_is_in_its_arc_and_fires`: not traced. The ignored Bike that turns one way (`approach.rs`) stays ignored unless it passes.
7. **The Seekers at the Storage** (`sim_construction`, `cults_research::last_resort`): all three Seekers path to the Storage's south tile and converge; Seeker 4 jams against Seeker 5 at tick 25. The same on the line without the vehicles' pass. Find whether the paths (each to one tile, for vehicles wider than a tile) break a rule of the line or of the design, or whether the scene asks for what the design doesn't promise. A fault is fixed; a scene problem is re-staged (tests only); a case the design leaves open is listed with its trace.
8. **Production's stalls** (`sim_construction`, `production::stalls`): 37 units produced, the same on the line without the vehicles' pass. Re-derive its count from the parking rule above if vehicles stalling in a doorway explain it; else trace it, and fix or list.
9. **The oriented soak** (`sim_movement`, `oriented::soak::seekers_among_other_units_under_random_orders_keep_the_invariants`, seed 1) fails. The vehicles' pass traced three cases:
   - Seeker #1 wedged nose-in between cliff and water at (482, 253) from about tick 112, no unit near; wheeled, it doesn't reverse;
   - Seekers #77 and #65, a one-tile jam of moving vehicles in the strip between the water tile (30, 13) and the east edge, at x 1996 (y 801 and 705), pressed from about tick 1270;
   - #37, #85, #25, #69 and #81, jammed with 8–9 moving units among cliff and water round (540–773, 599–1117), after the orders of ticks 2504–2582.

   After your fixes, trace what still fails. Find how the wedged Seeker got there (its path, its turn, a push): a path or a turn that takes it where no rule of the line gets it out is a fault, fixed; a wedge that only the creeping turn after the line cures, and jams of moving units, are listed with their traces and counts, and the test ignored with that reason. The ignored Hands of Heaven case stays ignored.

## How a test is settled
1. Run it alone, read its assertion and its doc comment, and find which of the line's rules moved its value (`--nocapture`, the test's own prints, or temporary prints you remove).
2. **Re-derive** the expected value from its terms: the arithmetic in the doc comment, updated to the line's rules (a turn's waypoints, a way back, a creep at 32 a second). The new value follows from it. Never paste an observed number without its derivation.
3. **A bound that is the test's own measure** (a soak's rate, how long a crossing takes, a band measured at 16 frames a second): first find its source.
   - If no design doc gives it, measure it again and pin it with its margin, the doc comment saying it is a measure.
   - If a design doc gives it (cite where), a miss is not re-pinned: it is a fault, or listed.
4. **A fault** (a unit that stalls, circles, wedges or never arrives where a rule of the line or of the design gets it there, or a value no rule explains) is fixed in the code, with a test that fails without the fix, and `docs/movement.md` updated where a rule changes. A fix that needs a design rule changed is stopped and listed.
5. **Ignores**: an ignored test that passes is un-ignored. One that still fails for a reason above keeps or gets its `#[ignore]`, the reason saying what fails and why (present tense, no history words).

## Your goals, in this order (one commit of your own on top of the line, `LF-M: the vehicles' movement faults on the line`, amended after each)
1. **The base**: your first command's list.
2. **The S-bend** (1), fixed.
3. **Tests 2 to 8**, each settled.
4. **The soak** (9).
5. **The checks**, once each at the end:
   - the lib and your three programs: `cargo test --workspace --lib --test sim_movement --test sim_combat --test sim_construction --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: only the others' tests and the ones you list fail;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | awk 'length > 121'` prints no comment line.

## Running beside you
- **LF-A** (the vehicles' aiming and carriers): `hand_of_heaven::hull`, `orders::turret`, `factory::raptor`, `transport::boarding`, `transport::surfacing` and `bastion::ride`. They aren't yours: leave their tests, and the turret, attack-phase and carrier code. If a fix of yours lies in the back-off (`World::back_off_turn`), keep it small and name it in your report.
- **L4** (the infantry and client tests): tests only, in other programs.
- Your cargo runs wait for the build lock while theirs run.

## Commit
One commit of your own on top of the line, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Never amend the line's commits. Commit as soon as your first fix passes, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: the walkers' code (strides, yielding), the defs' numbers, the goldens, the AI, the design, or the after-the-line tasks above.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines:
- the base count;
- each fault's fix (files, functions, the rule) and its test;
- each test settled (re-derived: the rule that moved it; re-measured: its bound's old and new value; fixed; un-ignored), or left and why;
- the soak's trace and counts;
- what you listed, with its trace;
- the checks;
- your commit's hash.
