# Task TP3: turns cost time in the tracked vehicles' route search

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The last part of the tracked vehicles' pathfinding approach (`systems/units.md > SpeedTurnRadiusMovement`, the paragraph "Tracked pathfinding approach": read it whole, and the Pathfinding note above it). Built so far: the route on the width grid with a cost for tiles with little room to turn (`docs/movement.md > 5.3`, Room to turn), the corners' arcs, the whole-path speed plan (`movement/tracked/plan.rs`) and the tight-spot check and manoeuvres (`movement/tracked/tight.rs`, `paths/serve.rs`).

What's left is the **Route** bullet's second half: **turns cost time in the route search too (from the turning law)**, so a slightly longer route beats one with several stop-and-spins.

The technical approach is yours. Keep these in mind:
- **Only real turns count.** The tile path is smoothed into straight legs (`docs/movement.md > 5.4`), so a staircase of tile steps that smooths into one leg turns nothing. Penalising each change of tile direction would push routes off the diagonals for no reason. Price the turns the vehicle will drive: the corners of the smoothed legs, at the time the turning law gives (the corner's arc speed against the leg speed, down to a stop and spin; `movement/turns.rs`, `tracked/corner.rs`).
- **The budget.** The route search counts node expansions against `Paths::path_budget` (`docs/movement.md > 5.5`). A search over tile and heading multiplies its states. Measure what your approach costs on the largest map in the tests, and keep a request within the budget, as now.
- **Who it applies to.** The approach is for **tracked** vehicles. Wheeled vehicles keep their route as built (their creep is `docs/movement.md > 6.11`), and so do all other units.
- **Deterministic**, by the float rules (`docs/movement.md > 7`).

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the tracked and path tests as they are, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a913baee1d9b749f7/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none -E 'binary(sim_movement) | test(/paths|nav|tracked|route/)' > target/tp3_base.txt 2>&1`

## The map
- **The route search**: `crates/sim/src/paths/` (`serve.rs`, which TP2 extended to close a corner and search again), `crates/sim/src/nav*` (`nav::search`, `nav::turning_room`, smoothing `nav::smooth_avoiding`, `nav::los`).
- **The turning law and corners**: `crates/sim/src/movement/turns.rs`, `crates/sim/src/movement/tracked/` (`corner.rs`, `plan.rs`, `tight.rs`).
- **Docs**: `docs/movement.md` 5.3 to 5.5 and 6.12.
- **Tests**: `crates/sim/tests/` (`autotests = false`; the tracked scenes in `sim_movement`'s `tracked` module, `crates/sim/tests/tracked/`); `perf` for the cost of a search. Goldens in `sim_golden`: re-record one your change moves with `SC_BLESS=1`, check it green without, and check its scene checks still hold.

## Your goals, in this order (one commit of your own, `TP3: turns cost time in the tracked vehicles' route search`, amended after each)
1. **The base**: your first command's output.
2. **Turn costs**, by your approach, with tests:
   - (a) a tracked vehicle offered two routes, one with two stop-and-spins and one slightly longer with gentle bends, takes the longer one; given a much longer alternative it keeps the short one (say what "slightly" came to in time);
   - (b) on a diagonal staircase that smooths into one leg it takes the same path as before;
   - (c) a wheeled vehicle and an infantry unit route exactly as before on (a)'s map;
   - (d) the search cost: node expansions on the largest map in the tests before and after, every request within the path budget.
3. **What moved**: re-stage the tests and goldens your change moves, keeping each claim.
4. **Docs**: `docs/movement.md` 5.3 (or a new subsection) and 6.12.
5. **The checks**, once each at the end:
   - `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters. Measure it: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` must print no comment or doc line;
   - `git diff HEAD~1 -- crates docs | grep '^+' | grep -nE '\bQ[0-9]{4}\b|\bslices? [A-Z][0-9]'` finds nothing.

## Running beside you
Other agents work on master in their own worktrees: CH1 (the Supply Chopper's numbers, weighted cargo, landing and the free one at the cap), RM2 (the corner-first Drone's set-aside gathering tests), DM1-I (an investigation of the DragMovement planner, no commits). The Director merges, and re-records a golden that both you and another merge move. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch**, not the whole suite. `cargo fmt` runs at once, without the lane.

## Commit
Keep one commit of your own and amend it as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each later goal. The message gives:
- the approach (what is priced, where, and at what cost);
- the tests added and the measured search cost;
- what was re-staged;
- the goldens re-recorded.

If the Director asks you to stop, amend what you have, start the subject with `WIP `, and report what is left.

## Don't
- **Out of scope**: the tight-spot search and the corners' arcs except as your costs need them; wheeled vehicles' and other units' routes; the Reverse order; DragMovement; the design, `artifacts/`, `art/`.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included. Redirect output only into your worktree's `target/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave runs going when you report.

## Report
At most 8 lines:
- the base;
- the approach;
- the measured choice and search cost;
- the tests added;
- what moved and the goldens;
- the checks.
