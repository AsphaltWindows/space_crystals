# Task EN1: two walkers at a door both get in

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
`crates/sim/tests/holding/saves.rs`' `a_game_with_units_inside_goes_on_alike_after_a_save_and_in_a_replay` is ignored. Its reason: two Recruits walking into the Armory meet side by side at its door and block each other. The stuck rule's occupied-target arrival (`crates/sim/src/movement/stuck.rs`, `target_is_occupied`) then ends one Recruit's Enter outside the building. A unit ordered to enter a building should get in. Two units ordered in together must not leave one of them standing outside for good.

Find how the design resolves two walkers who block each other at the place where they enter, and build that.
- `systems/controls/command_behaviors.md > MovingToObject`: its Blocked near the target bullet, "blocked by units that aren't moving".
- `systems/mechanics/carrying.md`: Enter, and how a unit gets into a building or carrier.
- `systems/units.md > UnitCollision`: the make-way and push-apart rules for infantry.

The readings you may find:
- one walker waits for the other and goes in after it;
- the stuck rule doesn't count a walker that is itself entering as a unit "that isn't moving";
- the arrival enters where the building takes it.

**If the docs settle it, build it. If they don't, stop before building and report the gap with the options and their consequences.** The Director takes design gaps to the Designer. Don't pick one yourself.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the ignored test as it is, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a717fdb59d23929f4/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo test --workspace --test sim_air holding::saves -- --include-ignored 2>&1 | grep -E '^error|FAILED|panicked|^test result' -A5 > target/en1_base.txt`
(If `holding` isn't in `sim_air`, find its program with `grep -n 'mod holding' crates/sim/tests/sim_*.rs` and use that.)

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`.
- The stuck rule: `crates/sim/src/movement/stuck.rs` (~197 `target_is_occupied`, and what calls it).
- The Enter order: `crates/sim/src/orders/enter.rs`; boarding and entering: `Sim::board` (`grep -rn 'fn board' crates/sim/src/sim`), a building's entry point (`grep -rn 'fn entrance\|fn door' crates/sim/src | head`).
- Yielding and make-way: `crates/sim/src/movement/yielding.rs`.
- `docs/movement.md`: the stuck rule as built (`grep -n -i 'stuck\|occupied' docs/movement.md`).
- Floats: the methods `crates/sim/clippy.toml` disallows have deterministic twins in `crate::math`.

## Your goals, in this order (one commit of your own, `EN1: two walkers at a door both get in`, amended after each)
1. **The base**: run the ignored test. Trace the two Recruits from a run: the tick they meet, their positions and the door's, each one's state, and the tick and rule that end one's Enter outside.
2. **The design's rule**: the docs' lines that settle it, or the gap reported (then stop and hand back).
3. **The fix** in the sim, with a focused test that fails without it: two units ordered into one building together, arriving side by side at its entrance, both end inside. Make it a building test and a carrier test if the rule covers both.
4. **The saves test** un-ignored and green.
5. **Anything the fix moves**: settle each failing test from its cause, and list it. Record the goldens if any move: `SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then again without it, green, scene checks held or re-derived and named. Then run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
6. **The docs**: `docs/movement.md` (or the doc that describes the stuck rule as built) brought into line.
7. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: **PR2** (the Prospector's Outpost orientation: `vehicle_deploy`, `economy/army.rs`, the client's placement ghost) and **EC1** (tests and docs: two Agents at a flush patch, the Drone figures). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch** (by name or module filter), not the whole suite: each full run holds the one lane for minutes and other agents wait behind it. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 3, and amend after each goal after it. Its message names the cause, the rule from the design, the fix and where it lives, the new tests, the tests moved and the goldens if recorded. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Beyond this case**: the stuck rule for other orders, the approach planner, vehicles' movement, the design.
- **Automatic reversing**, anywhere: reversing is the player's alone.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base: the trace;
- the design's rule (or the gap, with options);
- the fix and its tests;
- anything else that moved; the goldens if recorded;
- the checks.
