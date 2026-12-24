# Task RV1: the Reverse order plans its way backwards

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The Reverse order (bases with CanReverse: WheeledVehicle, TrackedVehicle, the DrillUnit above ground) drives the forward planner's path tail first (`Mover::reverses`; `docs/movement.md` 6.12). The design makes reversing a player action only, with its own planning: the path to the target is planned **driven backwards the whole way**, with the vehicle's own locomotion in reverse (the turning law of a tracked vehicle, the turning radius of a wheeled one), never turning round to drive forwards; and no vehicle ever backs up by itself (`systems/controls/commands.md > Reverse`). The same rules apply as to forward planning: the route, the corners, the deviation and rejoin rules.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tests of the code you'll touch, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6fed1424b2e1f529/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- reverse wheeled tracked turns:: 2>&1; cargo test --workspace --test sim_movement --no-fail-fast -- reverse 2>&1' | grep -E '^error|^test .* FAILED|^test result' > target/rv1_base.txt`

## The design (cite locations, never quote)
- `systems/controls/commands.md > Reverse`; `systems/controls/command_behaviors.md > ReversingToLocation` (and `> MovingToLocation`, whose rules a Reverse shares: Failure, deviation, rejoin).
- `systems/units.md > SpeedTurnRadiusMovement` and `> FixedTurnRadiusMovement` (each law, its reverse speeds), the DrillUnit's above-ground locomotion.
- `docs/movement.md` 6.11 and 6.12 (the planned turns and corners; binding).

## The map
- `crates/sim/src/mover.rs` (`reverses`, `reverse`, the leg), `orders.rs` (`OrderKind::Reverse`), `sim/gate/orders.rs`.
- `crates/sim/src/movement/` (`wheeled.rs`, `tracked.rs`, `turns.rs`, `creep.rs`, `follow.rs`), `paths/` (`serve.rs`, `checks.rs`: the deviation and rejoin), `nav/` (the route search).
- `defs/units/movement_attrs.rs` (reverse speeds), `defs/units/bases.rs` (CanReverse).
- Tests: `crates/sim/tests/` (grep `Reverse`), the movement tests in `sim_movement`.

## Your goals, in this order (one commit of your own, `RV1: the Reverse order plans its way backwards`, amended after each)
1. **The base**: your first command's output; and where today's code could back a vehicle up without a Reverse order (grep the movement for any backing-up path: a collision response, a creep, a tight spot). Report them.
2. **The backward planner**: on a Reverse leg, the turn waypoints and the corner choice are planned for the vehicle driven backwards with its own law in reverse, its reverse speeds; tracked, wheeled and the DrillUnit above ground. The forward planner is unchanged for every other leg, and a forward leg never plans a backwards part. If goal 1 found a collision response or a creep that backs a vehicle up by itself, leave it as it is and report it: the Director decides.
3. **The Verification as tests**: a Rig driven into a dead end too narrow to turn in stays there facing in; a Reverse to a point behind the dead end's entrance backs it out along a planned path, turning as its law allows, never turning round (its facing never swings past 90° from where it started backing, say what you pin). Likewise for a wheeled vehicle (its turning radius).
4. **Deviation and rejoin on a Reverse leg**: MV1 is rewriting those rules for forward legs (`paths/checks.rs`, `paths/serve.rs`, `movement/follow.rs`, `turns.rs`). Before this goal, check `git log master --oneline -30 | grep MV1`. If it hasn't merged, commit, then send the Director a message (`SendMessage` to `main`: "RV1 at goal 4, waiting for MV1") and end your turn: the Director wakes you when it merges. Then rebase onto master (`git rebase master`, keeping both sides' rules) and make a Reverse leg follow the same deviation and rejoin rules, driven backwards, with a test.
5. **Every test your change moves**: settle each from its cause; list one your change doesn't explain. Then the goldens:
   - record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the one that rests on the old behaviour (say which; never open a `.json`);
   - if any golden moved, record the client's replay (`crates/game/tests/replay.rs`, `golden_games_play_back_in_the_client`) again, the way its test says.
6. **The docs**: `docs/movement.md` 6.12 (and any section that says a Reverse drives the forward path), `docs/architecture/` where it describes the Reverse.
7. **The checks**, once each at the end:
   - `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: MV1 (every unit's way back after a shove: the deviation and rejoin rules), RI1 (infantry round: shapes, yielding, collision), WT1 (the Warden's rounded trapezoid), DC1 (design citations in comments), and soon the Tunnel's path widths. The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master, and other agents' builds may hold a build lane for a while.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. Its message names the planner, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the Reverse**: the forward planner's rules, the whole-path speed plan (a later task), the units' numbers, the design.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base, and every place a vehicle could back up by itself;
- the backward planner as built (tracked, wheeled, drill);
- the Verification's tests;
- deviation and rejoin on a Reverse leg;
- every test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the docs;
- the checks;
- your commit's hash.
