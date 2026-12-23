# Task ST5: the turn waypoints' loose ends, on the rebased line

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with six commits on top, none on master, each another agent's (never amend them): the stuck rule's fix, the units' numbers at 32 frames a second, the walker's tick between strides, re-planning on deviation, the rejoin further ahead, and the waypoints through vehicles' turns. Your work is one commit of your own on top. Cherry-pick the six one at a time, seed your build cache from the last agent's worktree, and record the line's failures on this base, in the background:
`git cherry-pick 366ab8797 && git cherry-pick c8b46b263 && git cherry-pick e70632073 && git cherry-pick 759c29ec9 && git cherry-pick 61be64ff4 && git cherry-pick bc507a820 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a607148e2d41ca18f/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result|^error' > target/st5_base_failures.txt; grep -c FAILED target/st5_base_failures.txt`

## The design (cite locations, never quote)
`systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (the deviation rules, each locomotion type's pathing); `systems/controls/command_behaviors.md > AttackingObject`, its Pursuit braking item (read it whole: a chaser chooses each frame between braking and full thrust by a Range check); `systems/combat.md > LocomotionOrientationConstraints[...]` (each model's rows: for FixedTurnRadiusMovement, Stopping + Turning is invalid); `systems/units.md > FixedTurnRadiusMovement` (a point inside the turning circle is reached by a forward loop: `systems/units.md > Ground Collision`, its Vehicles item).

## From the agent before you (its hand-over, checked by the Director)
The turn waypoints are in (`movement/turns.rs`: `due`, `begin`, `first`, `arc_clear`; `follow.rs::follow` calls them; `Mover::turn_end`, `Mover::turn_onto`, `Mover::planned_left`). It left these, which are yours:
1. **A goal a hair ahead is circled**: `Wheeled::steer` (`movement/wheeled.rs`) reports looping for a goal a hair inside the turning circle at under 1 su, so `arriving` never holds in `follow.rs` (in `vehicle_assembly::mortar::attacking_the_ground_out_of_its_arc_it_repositions_and_keeps_shelling_the_spot` the goal is 0.39 su ahead and 0.005 su off the heading).
2. **A braking chaser stops steering**: in the two `approach::an_assault_bike_…` tests (`sim_combat`), Pursuit braking (`orders/engage.rs`, `steers_at`) leaves the steering, so the Bike runs straight off the last 20° or so of its planned arc and its chase ends 11 and 2 ticks before the shot.
3. **A start turn on a rejoin leg ends the rejoin at once**: the rejoin's end test reads `path[next]` as the rejoin point (`paths/checks.rs`, `Mover::rejoin_at`), which a start turn's waypoints put after their own.
4. **Two hash tags used twice**: `mover/hash.rs` tags 25 and 26 each hash two fields (the stride's and `keeps_clock`/`rejoin`).
5. **A miscount**: `turns::first` also fires on legs the staggered check cuts, counted as turns onto a leg.
6. Left as they are, not yours: a target inside a wheeled unit's turning circle (the forward loop), a tracked unit from rest or stopping to spin, a tracked unit's turn waypoints in way mode.

## Decided (technical: the Director's)
1. **Arrival before the loop**: a goal within the arrival distance the follow step already uses is arrived at, whatever the turning-circle test says; the loop is only for a goal farther than that. A lib test with the mortar case's numbers.
2. **Braking steers as its model allows** (corrected by the Director 2026-12-23): a FixedTurnRadius chaser (the Bike, the Raptor, every wheeled vehicle) can't turn while braking (`systems/combat.md > LocomotionOrientationConstraints[FixedTurnRadiusMovement]`, Stopping + Turning invalid): it brakes straight along its facing, as `engage::coast` and `rests_in_arc` predict. Every other model keeps steering along its planned route while braking, its turn waypoints included, within its own turn law. Lib tests: a Bike braking on its arc holds its heading; one other model turns while braking. The two Bike approach tests: braking straight off its arc and resting before its shot is the design's behaviour, so their goals checks (`goals[10..]`, `goals[21..]`) end at the tick the chase ends, and the numbers that move (fire tick, out, way) are re-derived, each from its terms in the doc comment; `assert_part_in_arc`'s centre-outside check is taken at the tick its Aim began (restored to the shot if it passes there again); a fault in the run (it turns wide, stalls or circles) is fixed, with its test. The mortar test `it_fires_at_every_close_target_of_the_grid_beyond_its_own_blast` passes again (no MinRange added to the predictions).
3. **The rejoin ends at its point**: the rejoin is over when the unit passes the rejoin point, wherever the point sits in its path; a start turn's waypoints before it don't end it. A lib test.
4. **Every hash tag once**: each hashed field its own tag; a test that no tag is used twice if the hash's shape allows one cheaply, else a comment at the tags.
5. **Counted apart**: a cut leg's first turn is its own outcome in `MoveCounters::turn_waypoints`, printed by `movement_perf` beside the others.

## Your goals, in this order (one commit of your own, `ST5: the turn waypoints' loose ends`, amended after each)
1. **The base**: your first command's list, `target/st5_base_failures.txt` (the line's failures on this base, before you).
2. **Decisions 1 to 5**, each with its test.
3. **What moves**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/st5_failures.txt`, compared with the base (goal 1): the new failures and the ones gone, by target. The lib `disable::tests::an_order_given_to_a_disabled_unit_is_held_and_runs_after`: the agent before you traced it to the first Bike's forward loop crossing the disabled Bike's route; if that is the cause, re-derive its expected values (each from its terms, in the comment), else fix the fault. The golden games fail on this base and are recorded once at the end of the line: never re-record one. Up to 8 new movement failures spot-checked for a fault (a vehicle that turns wide, stalls or circles: fix it, with its test), the rest listed.
4. **Docs**: `docs/movement.md`, where decisions 1 to 3 change what it says.
5. **The checks**, once each at the end: the workspace (goal 3's command); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

Then amend, with no `WIP` in your subject (the line's own failures aren't yours), and report.

## Running beside you
Other agents work on master (the vehicles' silhouettes, the QA tool), and gates run. The silhouettes will land on master while you work: keep your base as it is (never rebase); the whole line is rebased at its end. Your cargo runs wait for the build lock while theirs run.

## Commit
One commit of your own on top of the six, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Never amend the six. Commit as soon as your first test passes, and amend after each goal. If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: the path searches and the smoothing (`nav/`), the walker's tick, the deviation thresholds, the stuck clock, the defs, the goldens, the AI, the design.
- **Comments**: no question numbers (but a `Placeholder (Qnnnn)` mark you keep), change-entry numbers, phase or task names or history words ("now", "was", "before", "no longer"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the base's failure count; decisions 1 to 5 (files, functions, tests); the new failures and the ones gone, by target, and the spot-checks; the disabled-Bike test; the docs; the checks; your commit's hash.
