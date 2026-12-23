# Task LF-A: the vehicles' aiming and carrier faults left on the 32 fps line

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is a chain of commits on master's `80ef6f056`, not yet merged: the movement rules for 32 frames a second, the light vehicles' silhouettes, the slices that settled each test program to those rules, and two fix passes, one for the walkers and one for the vehicles. The vehicles' pass left vehicle tests failing: faults that only code fixes cure, and tests to re-derive. You take the ones about **aiming and carriers**: you fix the faults in the code, each with a test, and settle the tests. Beside you, another agent takes the vehicles' movement and path tests, and a third the infantry and client tests. The goldens are recorded once, after all three: never re-record one.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the vehicles' pass, then list what fails in the lib and your three programs, in the background:
`git cherry-pick 80ef6f056..fa0a898cd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7fc8dd1939884655/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib --test sim_cults --test sim_gdo_colonists --test sim_air --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/lfa_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.) The list holds others' failures too (the goldens, the creeping Drone, the stasis crusher): yours are below.

## The line (`git log --oneline 80ef6f056..HEAD`; each commit's message and `docs/movement.md` say what it does)
- `M17-TR3`, `ST0` to `ST5`: a waiter's take-over of a blocker's progress; the infantry tiers, strides and turns between strides; re-planning on deviation (the tolerance, the rejoin point 2 grid units along the route, the full re-path); vehicles' turn waypoints (`movement::turns`) and braking.
- `WIP VS1b`: the light vehicles' silhouettes as polygons; paths planned by a unit's width; a turning silhouette's back-off from a contact (`World::back_off_turn`), then the rest of its tick's move; the cut turn's heading as progress for the stuck clock while terrain or a structure cuts it.
- `L1a`, `L2a`, `L1b`, `L2b`, `L3`: each test program settled to the line's rules.
- `LF-I` `d3f58d456`: I3 allows a stride's carried share; a deviation re-path keeps an AttackMove's PathReference (`Mover::strayed`); an object goal's ties go to the point nearest the unit (`nav::reachable_point_from`).
- `LF-V` `fa0a898cd`: a vehicle's way back to its rejoin point, planned by its own planner (`paths::checks::WayBack`, `nav::find_path_bounded`) and bounded at twice the straight distance plus 1 grid unit (`way_back_stretch`, `way_back_slack_gu`), else a full re-path; `from_route` also measures from the legs still ahead; a turn's end waypoint handed over once; a pressed unit keeps its way back's waypoints; a tracked unit's speed for a goal inside its turning circle (`Tracked::reaching`); the parking exclusion at the door reverted.
- Master, under the line, has objects seen by their edge (`core/vision.md > Visible > Objects seen by their edge`).
## The design (cite locations, never quote)
- `systems/combat.md`: AttackAttributes (AimDuration, FiringDuration, CooldownDuration, ReloadDuration; Range Measurement); Aiming, Firing, Cooldown and Reloading (what a unit base, a turret and a turret's base may do in each); AttackSpeed; TurretSource; and `LocomotionOrientationConstraints[...]`, what each movement model may do while stopping, starting and turning. Read the model's row before any movement decision.
- `systems/controls/command_behaviors.md > AttackingObject` (Algorithm; Can't aim from where it stands; Blocked by its own side; Target inside MinRange) and `> AttackingLocation`.
- `systems/mechanics/carrying.md` (Loading; Passengers) and `factions/syndicate/units/subterranean_transport.md` (Surface; Burrowing and surfacing work like vehicle deploy; Entering the Tunnel Network loaded).
- The units' own docs: `factions/gdo/units/raptor.md`, `factions/cults/units/hand_of_heaven.md`, `factions/cults/units/bastion.md`.
- `systems/units.md > Ground Collision` and `> Collision Response (Un-sticking)`.

## Decided (the Director's and the design's; they stand)
- **After the line, as their own tasks (don't build them here)**: stuck as not advancing along the plan, with vehicles planning their creeping turn from a start pressed against terrain or a structure. On the line, keep the stuck clock and its progress measures as they are. A case that fails **only** because a creep counts as progress, or because a vehicle starts pressed against terrain or a structure, is listed with its trace for that task, and its test ignored, its reason saying what fails and why.
- **Moving units never yield to each other** (`systems/units.md > Ground Collision`): a jam of moving units is listed with its trace and counts, never re-pinned to pass.

## Your tests (traces from the vehicles' pass; positions in su, ticks at 32 a second)
1. **The Raptor** (`sim_gdo_colonists`): `factory::raptor::it_hits_a_running_peacekeeper_from_range_5_every_1_75_seconds` fires every 80 ticks, not 56; `factory::raptor::its_turret_holds_its_target_while_the_hull_drives_and_turns_under_it` is not traced. Check 56 against the Raptor's def (its attack's phases at 32 a second), then find what holds each shot back 24 ticks. A fault (a time still counted at 16 a second, an aim or a turn that no rule asks for) is fixed; a rule of the line that delays it re-derives the test.
2. **The Hand of Heaven's hull** (`sim_cults`, `hand_of_heaven::hull`, four): `a_unit_that_creeps_in_the_tick_its_owner_is_defeated_keeps_the_invariants`, `beside_a_wall_its_spin_is_cut_and_it_creeps_off_toward_the_target_then_fires`, `its_own_infantryman_in_the_way_of_its_hull_stops_it_then_steps_aside` and `only_a_unit_turning_to_its_aim_creeps_and_only_by_its_acceleration`. The line's back-off (`World::back_off_turn`: a turning silhouette backs off a contact, then makes the rest of its tick's move) replaces the straight creep these tests expect: in tick 3 the unit moves (−0.069, 0.199), not (0, 0.25), and it aims in tick 31, not 27. Re-derive each from the back-off, tick by tick; where a test's terms are a property (it creeps only while it turns to its aim, by no more than its acceleration), assert the property, not a position read off a run.
3. **The turret's locks** (lib): `orders::turret::tests::a_move_s_own_lock_is_dropped_the_tick_the_enemy_is_inside_min_range` and `orders::turret::tests::an_attack_s_lock_is_kept_through_the_back_off_from_its_target_and_another_enemy_in_reach_is_ignored`: not traced; the second names a back-off.
4. **The carriers**: `sim_air`'s `transport::boarding::a_guard_walks_after_a_transport_driving_away_and_boards_it_on_its_way` (it boards at 695, against at least 700), `transport::surfacing::an_enter_under_a_building_surfaces_at_the_first_open_ground_on_the_way_then_drives_in`, `transport::surfacing::a_spot_taken_before_it_surfaces_there_sends_it_on_to_the_next_one` and `transport::surfacing::while_it_surfaces_its_spot_holds_a_guard_back_until_it_is_up`; and `sim_cults`' `bastion::ride::infantry_board_it_while_it_drives`: not traced, but for the boarding's tick. Re-derive each from the boarding and surfacing rules at 32 a second, or fix a fault.

## How a test is settled
1. Run it alone, read its assertion and its doc comment, and find which of the line's rules moved its value (`--nocapture`, the test's own prints, or temporary prints you remove).
2. **Re-derive** the expected value from its terms: the arithmetic in the doc comment, updated to the line's rules (an attack's phases, a back-off, a walk or a drive at 32 a second). The new value follows from it. Never paste an observed number without its derivation.
3. **A bound that is the test's own measure** (a rate, how long a boarding takes, a band measured at 16 frames a second): first find its source.
   - If no design doc gives it, measure it again and pin it with its margin, the doc comment saying it is a measure.
   - If a design doc gives it (cite where), a miss is not re-pinned: it is a fault, or listed.
4. **A fault** (a shot held back, a unit that stalls, circles or never arrives where a rule of the line or of the design gets it there, or a value no rule explains) is fixed in the code, with a test that fails without the fix, and `docs/movement.md` or the module's architecture doc updated where a rule changes. A fix that needs a design rule changed is stopped and listed.
5. **Ignores**: an ignored test that passes is un-ignored. One that still fails for a reason above keeps or gets its `#[ignore]`, the reason saying what fails and why (present tense, no history words).

## Your goals, in this order (one commit of your own on top of the line, `LF-A: the vehicles' aiming and carrier faults on the line`, amended after each)
1. **The base**: your first command's list.
2. **The Raptor** (1): a fault there may move the others.
3. **The hull and the turret's locks** (2 and 3).
4. **The carriers** (4).
5. **The checks**, once each at the end:
   - the lib and your three programs: `cargo test --workspace --lib --test sim_cults --test sim_gdo_colonists --test sim_air --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: only the others' tests and the ones you list fail;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | awk 'length > 121'` prints no comment line.

## Running beside you
- **LF-M** (the vehicles' movement and paths): `movement_deviation`'s S-bend, `vehicles::crowds` and `vehicles::gaps`, the creeping Drone, the stasis crusher, `sim_combat`'s `approach::`, `cults_research::last_resort`, `production::stalls` and the oriented soak. They aren't yours: leave their tests, and `movement::turns`, `movement::follow`, `paths/` and `nav/`. If a fix of yours lies there, keep it small and name it in your report.
- **L4** (the infantry and client tests): tests only, in other programs.
- Your cargo runs wait for the build lock while theirs run.

## Commit
One commit of your own on top of the line, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Never amend the line's commits. Commit as soon as your first test is settled, and amend after each goal. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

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
- what you listed, with its trace;
- the checks;
- your commit's hash.

## Decided later by message (these stand over anything above)
- **The Raptor's chase is traced before it is re-derived** (2026-12-23 14:40): Pursuit braking (`systems/controls/command_behaviors.md > AttackingObject > Algorithm`, step 4) has a turreted chaser follow a fleeing target without stopping, its turret firing whenever the target is in Range and arc; a Raptor at 288 su/s losing a 144 su/s Peacekeeper every cycle is the stop-start chase the rule prevents. Trace one cycle tick by tick (the gap, its speed, the brake-or-thrust decision and its inputs: Range, the margin of one frame of its top speed, the target's velocity; when the aim starts or cancels). If the code brakes where the rule says it shouldn't, fix it with a test and keep the 1.75 seconds. If the rule as written brakes it to a stop (the one-frame look-ahead letting it slow below the Peacekeeper's speed deep inside Range), restore the test's name and its 1.75 seconds, ignore it with a reason saying what fails and why, and list it with the trace for the Designer.
