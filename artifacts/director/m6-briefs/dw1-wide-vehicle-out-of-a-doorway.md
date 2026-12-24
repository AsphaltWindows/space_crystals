# Task DW1: a wide vehicle leaves a doorway past an idle friend

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Artillery Rig is 184 × 120 su. Released from the Factory's door with player 1's idle Peacekeeper 40 su out in front of the door's middle, it never leaves the doorway.

The test `sim::producers::tests::a_184_by_120_vehicle_drives_out_of_the_doorway_past_an_idle_peacekeeper` (`crates/sim/src/sim/producers/tests.rs`, ignored as a fault) shows it. With the Factory unturned (R0), at tick 601:
- the Peacekeeper has made way about 53 su across the Rig's way and 17 su along it, and stands Idle with its corner still about 19 su inside the Rig's lane;
- the Rig shows Moving, its goal the Factory's default rally point, `next 0/2`, `blocked 0`, `repaths left 3`, about 17 su out from where it was released.

So the Rig neither asks again, nor counts as stuck, nor re-routes. A unit standing by a Factory's door would block every Rig the Factory makes. Find the cause, fix it by the design, and un-ignore the test.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the ignored test, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a2c44b75c215afe59/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib -- --ignored --exact sim::producers::tests::a_184_by_120_vehicle_drives_out_of_the_doorway_past_an_idle_peacekeeper --nocapture > target/dw1_base.txt 2>&1`

## The design (cite locations, never quote)
- `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding: an idle unit of the mover's owner makes way with one short sidestep. Its distance is left to the implementation (the section's TBD). Own idle infantry yield to a moving vehicle.
- `core/entities.md > Structure Type > Exit Doorway`: how a unit leaves a building's door.
- `systems/controls/command_behaviors.md > MovingToLocation > Failure`: stuck, re-routes and giving up, measured as progress along the plan.

## The map
- **Yielding**: `crates/sim/src/movement/yielding.rs` (`ask`, `ask_ahead`, `sidestep`, `longest`, the lane, `apply`). A sidestep goes as far as takes the unit's box out of the mover's lane, at most `Movement::yield_sidestep_widths` of its own width, and a mover still blocked when the sidestep is over asks again.
- **The doorway**: `crates/sim/src/movement/doorway.rs`, `production::ExitDoor`, and the exception where moves are tested (`collide`, `World::door`). `paths/serve.rs` skips the deviation check while `mover.exit` is set.
- **The Rig's movement**: `crates/sim/src/movement/tracked.rs` (SpeedTurnRadiusMovement, its planned creeping turns), `movement/stuck.rs` (progress along the plan).
- **The scene**: `rig_beside_a_peacekeeper` in the test file. `TestSim::ascii` and `t.mover(id)` show the state.

## Your goals, in this order (one commit of your own, `DW1: a wide vehicle leaves a doorway past an idle friend`, amended after each)
1. **The base**: your first command's output.
2. **The trace**: from the Rig's release to the tick it stops for good, tick by tick where it matters:
   - what the Rig wants (its step, its turn, its speed);
   - whether and when it asks the Peacekeeper, and how far each sidestep goes and why it ends there;
   - why it stops asking, and why neither the stuck rule nor a re-route takes over.
   Name the rule that fails, with its file and line. Then check the other three rotations the same way: the same cause, or another.
3. **The fix**, by the design: the idle Peacekeeper makes way and the Rig drives out of the doorway. The fix holds for any mover wider than the unit that yields: a lib test beside the rule shows it with a mover of another size.
   - If the fix needs a sidestep distance the code doesn't have, its number is marked `Placeholder (not in the design: the sidestep's distance)`.
   - Un-ignore the test. It is green for all four rotations.
4. **Every test your change moves**: settle each from its cause. A bound that is the test's own measure is measured again and pinned with its margin. Any other failure: find its cause, and list one your change doesn't explain. Then the goldens:
   - record them with `SC_BLESS=1 flock …/build.lock cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the one that rests on the old behaviour (say which; never open a `.json`);
   - if any golden moved, record the client's replay (`crates/game/tests/replay.rs`, `golden_games_play_back_in_the_client`) again, the way its test says.
5. **The docs**: `docs/movement.md`, the section the fix changes (6.6 for yielding).
6. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: every unit's way back to its route (`paths/checks.rs`, `paths/serve.rs`, `mover.rs`, `tuning/movement.rs`), the Cults' energy numbers and Suppress (`defs/cults/`, `suppress.rs`, the cast paths), and recipes' Alloys cost (`Recipe`, `sim/producers.rs`, `economy/price.rs`). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold the build lock for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. Its message names the cause, the fix, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the fault**: the Rig's numbers, where a unit is released (`Sim::doorway_spot`), who yields, the deviation check and the way back, the design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base;
- the cause, with its file and line, and the other rotations;
- the fix and its lib test;
- every test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- anything listed;
- the checks;
- your commit's hash.
