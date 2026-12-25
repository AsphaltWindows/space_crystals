# Task TP1: vehicles brake in time for every corner

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The speed plan of the tracked pathfinding approach (`systems/units.md > SpeedTurnRadiusMovement`, its "Tracked pathfinding approach", the **Speed plan** bullet; read the whole approach and the Consequence bullet after it). One pass along the whole path, so the vehicle brakes in time for **every** corner, not only the next, and accelerates as its law allows. Each corner's speed is the corner choice's, already built (`movement/tracked/corner.rs`, `corner_speed`; the Corners bullet). What the plan adds is the speed at every point on the way to each corner: never above what braking by Deceleration can bring down to the corner's speed by the time it gets there, over any number of corners ahead.

**Why now.** A blocked turn is pushed clear, and every pushed tick leaves the vehicle at rest (`systems/units.md > UnitCollision > Collision Response (Un-sticking)`). A vehicle that reaches a corner faster than its arc fits is therefore slowed to a crawl round it. Two tests still stall that way, each `#[ignore]`d with its traced cause:
- `golden_gdo_vehicles_all_fall` (`sim_golden`): from tick 2800 Raptor 12's nose is on the parked Twister 13's corner, and it makes about 0.14 su a pushed tick until 3120. The Raptor is wheeled (FixedTurnRadiusMovement): goal 3;
- `vehicles::scrape::the_bastion_scrapes_round_a_structures_corner` (`sim_movement`): tracked. Its spin at rest swings its left side 0.32 su into the Grease Pit's corner, more than the push clears. Find out whether it reaches that corner faster than its arc fits; if it arrives slow and still can't spin, it is the tight-spot task's.

The plan must fix those that come from a corner taken too fast, and only those. The others (a vehicle's real shape at a corner, a moving unit in its way) belong to the tight-spot task after this one.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the two ignored tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aea7d2d8c36776dda/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --test sim_movement -- --ignored vehicles::scrape 2>&1; cargo test --workspace --test sim_golden -- --ignored golden_gdo_vehicles_all_fall 2>&1' | grep -E '^error|^test |^test result' > target/tp1_base.txt`

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`. Find the program holding a test module with `grep -n 'mod <name>' crates/sim/tests/sim_*.rs`.
- `docs/movement.md`: 5 (pathfinding: 5.4 smoothing, 5.6 repaths), 6.3 (one unit's step, arrival and braking), 6.11 and 6.12 (turns, the Reverse order). Read these first; they describe what is built.
- `crates/sim/src/movement/`: `tracked.rs` (the tread law; `approach` ~154 brakes for the goal only; `rate`, `reaching`), `tracked/corner.rs` (`corner_speed`), `turns.rs` (the turn waypoints at each corner), `wheeled.rs` (`approach` ~171), `follow.rs` (steering along the path), `model.rs` (`Model::approach`), `drag.rs` (`approach_speed`, `braking_approach`; the hover planner brakes along its remaining path already, 6.7: read how before you build yours).
- `crates/sim/src/mover.rs`: the path and its turn fields (`turn_end`, `turn_speed`, `planned_left`, ~350 to 390).
- Floats: the methods `crates/sim/clippy.toml` disallows have deterministic twins in `crate::math`.

## Your goals, in this order (one commit of your own, `TP1: vehicles brake in time for every corner`, amended after each)
1. **The base**: your first command's output, and for each of the two, in one line, where and why it stalls (each attribute traces it; check the trace against a run).
2. **The speed plan** for SpeedTurnRadiusMovement (tracked): computed with the path and its turns, again with every new path, detour, rejoin or repath, never per tick over the whole path. Built from the last corner backwards: each point's cap is the lowest of its own corner's speed and what Deceleration brings down to each corner ahead; the step drives at the lowest of that cap, the goal's approach and what Acceleration reaches. Keep it deterministic and cheap. The Reverse order plans backwards (6.12): give its legs the same plan at reverse speeds, or say why it needs none.
3. **Wheeled and hover vehicles**: the Bike is wheeled (FixedTurnRadiusMovement, `systems/units.md`). Find out whether its stalls come from its speed at the corner. If braking in time fixes them and the wheeled model's design allows it, give it the same plan; if not, say what they need, and don't change the wheeled law. Hover vehicles keep their own planner (DragMovement's one algorithm).
4. **Tests** from the approach's Verification and what you built:
   - two corners closer together than a Rig's braking distance from full speed: it takes both at no more than each corner's speed (measure the speed at each);
   - out of a corner it speeds up at its Acceleration, as far as the next corner's cap allows;
   - a path with one corner: the vehicle drives it exactly as before your change (pin a measurement).
5. **The two**: run each. Un-ignore those that pass, each with a check that it reaches its goal, and for the rest update its attribute's cause to what stops it now, and say which task it belongs to (the real shape at a corner, a moving unit, other). Change no scene to make one pass.
6. **Every test your change moves**: settle each from its cause, and list any your change doesn't explain. Then the goldens:
   - record them with `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then run them again without it, green;
   - make sure each golden's scene checks hold, or re-derive the one that rests on the old driving (say which; never open a `.json`);
   - then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
7. **The docs**: `docs/movement.md` where it describes braking and corners (6.3, 6.11, 6.12 and what else names it); `docs/architecture/` where it does.
8. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` (cargo-nextest runs every program's tests in parallel) and `cargo test --workspace --doc`: no failure;
   - `cargo test -p sc_sim --release --test perf`: within its bounds, and say how the path planning's time moved;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: RI1 (infantry become round: collision, sidesteps and crowd steering in `crates/sim/src/movement/` for infantry, and it re-records every golden). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the test programs your change touches** (`--test sim_movement`, `--test sim_golden`, a filter), not the whole suite: each full run holds the one lane for minutes and other agents wait behind it. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 4, and amend after each goal after it. Its message names the plan as built, the tests un-ignored and those left with their causes, the goldens recorded and each scene check that moved, with its cause. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond the speed plan**: the tight-spot search, turn costs in the route search, the scrape rule, the corner choice's own speeds, the turning laws, other units' numbers, the design. A corner whose arc doesn't fit even at the speed the plan gives is the tight-spot task's: leave it ignored with its cause.
- **Automatic reversing**, anywhere: reversing is the player's alone.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines:
- the base, one line for each of the two;
- the plan as built (where it is computed, what it stores, the Reverse order's legs), and what you found for the wheeled Bike;
- the tests and their measurements;
- the two: un-ignored, or left with their causes and the task each belongs to;
- every other test that moved, its cause and what you did;
- the goldens recorded and their scene checks;
- the checks, with the perf test's numbers;
- your commit's hash.
