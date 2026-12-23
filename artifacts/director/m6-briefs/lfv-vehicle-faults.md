# Task LF-V: the vehicles' faults on the 32 fps line

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop.**

## What this is
The 32 fps line is a branch not yet on master: seven commits of movement rules, three slices of tests settled to them, and the light vehicles' silhouettes (`WIP VS1b`). Combined, they leave vehicle faults that only code fixes cure. The agent before you traced each one; its traces are below. You fix them in the code, each with a test, and settle the vehicle tests that follow from the fixes. Other agents settle the walkers' tests and fix the walkers' faults beside you.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the vehicles' worktree, then list what fails in the lib and the vehicle programs, in the background:
`git cherry-pick 80ef6f056..e126a821f && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac47f71cad850aecf/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib --test sim_movement --test sim_combat --test sim_gdo_colonists --test sim_cults --test sim_air --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/lfv_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.) The list holds walkers' failures too: they are not yours.

## The line (what each commit does: `git show <sha> --stat`, `docs/movement.md`)
- `M17-TR3` `2c949184a` (the stuck rule's take-over), `ST0` `a1c4a25c9` and `ST1` `cc6076ad3` (walkers' numbers and strides), `ST2` `731cea35e` (re-planning on deviation: the tolerance, the rejoin, the full re-path), `ST3` `d89c757a9` (the rejoin point 2 grid units on), `ST4` `97e956e89` (waypoints along a wheeled or tracked unit's turns, `movement::turns`), `ST5` `72dccd9a1` (arrival before the loop; a braking FixedTurnRadius unit coasts straight).
- `L1a` `84840a3a9`, `L2a` `0d4cbc2e2`, `L1b` `e126a821f`: other programs' tests, tests only.
- `WIP VS1b` `6f19664fc`: the light vehicles' silhouettes as polygons; paths planned by a unit's width with a cramped-tile cost; a turning silhouette's back-off from a contact, then the rest of its tick's move; the cut turn's heading as progress for the stuck clock while terrain or a structure cuts it; parking spots outside the turning circles at the door.

## The design (cite locations, never quote)
- `systems/controls/command_behaviors.md > MovingToLocation`: the algorithm (re-planning on deviation; Small vs large deviations: the tolerance, the rejoin and its point, nothing solid between, the full re-path; each locomotion type's own pathing and the waypoints through a vehicle's turns); Stuck, Re-route attempts, Give up; Occupied target location.
- `systems/units.md > Collision Response (Un-sticking)`, `> Vehicles through one-tile gaps`, `> Moving units must pathfind around occupied space`.
- `systems/combat.md > LocomotionOrientationConstraints[...]`: what each movement model may do while stopping, starting and turning. Read the model's row before any movement decision.
- `core/entities.md > Object Type` item 7 (the default rally point and parking).

## Decided (the Director's, on open questions)
- **Q0329, proceeding on B**: a vehicle (wheeled, tracked or hover) checks its rejoin with **its body** along the leg, through its turn where it turns, not the centre's line. A leg its body can't drive counts as something solid between, and the vehicle re-paths in full. Walkers keep the centre's line. Mark the vehicles' rule `Placeholder (Q0329)` where it's decided in the code.
- **Q0326** (open, B narrowed): the heading's progress counts only while terrain or a structure cuts the turn. Keep it.
- **Q0327** (open, B): parking spots inside the turning circles at the door are left out. Keep it.

## The faults (the traces from the agent before you; positions in su, ticks at 32 a second)
1. **The rejoin sends a pressed wide vehicle into a corner** (Q0329's case):
   - `vehicles::gaps` (the Lancer's right angle): the rejoin aims at (800, 481.9) instead of the waypoint (800, 416); pressed on the Grease Pit's corner it slides at about 12% of its creep and is stuck at (803.7, 371.2) at its bound of 290.
   - The Raptor's and the Seeker's right angle (ignored; un-ignore it when it passes): pressed at the corner from tick 75, they rejoin, and deviation re-paths send them back to the corner while their cut turns slide them east (x 888.7 and 848.7 at 315).
   - `vehicles::scrape`'s cliff corner: the rejoin point (992, 663) instead of the waypoint (992, 608); pressed from tick 52 to 1012 it creeps 0.017 su a tick, which the scrape rule's approach and the heading rule count as progress, so it never re-plans; it frees itself about tick 1072 and is 216 su short at 1280.
2. **Every angle** (`vehicles::scrape`, the Bastion at 0°): a rejoin at tick 66 is followed by five near-identical turn waypoints at (843.2, 465.9); it drives its last leg 0.7 su off the line, heading held, passes 0.44 su beside the goal, then circles it at about 2 su (its turn radius at that speed), and three re-paths circle again; it fails at tick 890. Fix the duplicated waypoints, and the arrival: a unit whose model may turn on the spot (its row in `LocomotionOrientationConstraints`) turns to a goal inside its turning circle instead of circling it.
3. **The 4th vehicle out of a Factory or a Junkyard** (`factory::exit` Raptor 4, `junkyard::parking` Seeker 4; `factory::parking` stalls at tick 3041): on the line's turn arc out of the doorway it meets the parked 2nd (Raptor 8, Seeker 10); after 1.5 s, within 3 grid units of its spot and blocked by units at rest, the occupied-target rule marks it arrived about 130 su short of its spot, in front of the door ((1318, 786), (680, 699)); the 5th then presses on it in the doorway, re-plans three times in place and fails (ticks 2619 and 1103). The rule works as the design writes it; the fault is the route that skims a parked vehicle (`> Moving units must pathfind around occupied space`) or a spot that can't be reached without it. Fix it there; if the only fix you find changes a design rule, stop and report.
4. **Two lib failures of the line**: `movement::drag::tests::the_lancer_tops_out_at_320_su_a_second_forward_and_about_21_sideways` (306.3 against 305: re-derive or fix, whichever its terms say) and `movement::follow::tests::a_bike_handed_a_way_that_turns_round_at_its_radius_drives_it_as_planned_and_arrives` (the Bike passes two waypoints in one tick).

## Your goals, in this order (one commit of your own on top of the eleven, `LF-V: the vehicles' faults on the line`, amended after each)
1. **The base**: your first command's list.
2. **Fault 1** (the rejoin by the body), each case's test passing; the right-angle test un-ignored if it passes.
3. **Fault 2** (the duplicated waypoints; the arrival inside the turning circle).
4. **Fault 3** (the 4th vehicle at the door), the three tests passing.
5. **Fault 4**, both tests.
6. **The vehicle tests the fixes leave**, each settled (re-derived from its terms; a soak's bound re-measured only if no design doc gives it, the doc comment saying so): `hand_of_heaven::hull` (four), `sim_combat`'s `approach::` (the Lancer, the Hand of Heaven, the ignored Bike turning one way), `transport::surfacing` (three) and `transport::boarding`, `movement_deviation`'s S-bend, `bastion::ride`, `factory::raptor` (two), `orders::turret` (two), `sim::stasis`'s crusher, `movement::follow`'s creeping Drone, `airfield::braking`'s hover unit, and the mixed groups' vehicles if a walkers' agent lists them to you.
7. **The oriented soak** (`oriented/soak.rs`, seed 1 and the ignored Hands of Heaven): after the fixes, trace what still fails. A jam of moving vehicles in a one-tile passage (moving units never yield to each other) is reported with its trace and counts, never re-pinned to pass.
8. **The checks**, once each at the end: the six programs of your first command (only walkers' tests and the ones you list fail); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | awk 'length > 121'` prints no comment line; `docs/movement.md` updated where a rule changed.

## Running beside you
Other agents settle the walkers' tests on the line (the movement program, the client) and a second fix pass takes the walkers' faults (the stride's I3, crowds of workers, an AttackMove re-take): leave `movement/stride.rs`, `movement/yielding.rs` and the orders' reach code to it. Your cargo runs wait for the build lock while theirs run. The goldens are recorded once at the end of the line: never re-record one.

## Commit
One commit of your own on top of the eleven, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Never amend the eleven. Commit as soon as your first fix passes, and amend after each goal. If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: the walkers' code (strides, yielding), the orders' reach, the defs' numbers, the goldens, the AI, the design. A fix that needs a design rule changed is stopped and reported.
- **Comments**: no question numbers (but `Placeholder (Q0329)` and the marks you keep), change-entry numbers, phase or task names, commit hashes or history words ("now", "was", "before", "no longer", "at 16"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines: the base count; each fault's fix (files, functions, the rule) and its test; each test of goal 6 settled (re-derived, fixed, un-ignored) or left and why; the soak's trace and counts; the checks; your commit's hash.

## Decided later by message (these stand over anything above)
- **Q0326 is answered (D)**: stuck becomes not advancing along the plan, and vehicles' planners plan their creeping turn from a start pressed against terrain or a structure (`systems/controls/command_behaviors.md > MovingToLocation > Failure`). A separate task builds it after the line merges, replacing the heading rule (`stuck::came_round`, `best_bearing`). On the line: keep the heading rule working as it is, and change none of the stuck clock's progress measures (the scrape rule's approach, the heading). A case that still fails after the rejoin fix only because a creep counts as progress is listed with its trace for that task, not fixed.
- **Q0327 is answered (A, as written)**: a released vehicle parks at the nearest free spot round its rally point where it fits, even one it can reach only by a forward loop from the door (`core/entities.md > Default rally point for vehicle buildings`, Parking around a taken rally point). Revert the exclusion of spots inside the turning circles at the door (`sim/producers/park.rs`: `Parking::reaches` and the module doc's item ending `Placeholder (not in the design: a spot inside a vehicle's turning circles)`). A later vehicle stalling in the doorway because an earlier one stands in its loop is expected; the stuck and re-route rules apply as usual, and a test asserting every vehicle parks is re-derived to that (asserting the stall, or a layout where none happens), never forced. Fault 3's route skimming a parked vehicle stays yours. Its Verification as `factory::parking` (five Raptors and five Twisters to a Factory's default rally point): the vehicles take the nearest free spots, including the ones beside the exit lane.
