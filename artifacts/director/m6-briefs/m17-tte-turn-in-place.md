# Task M17-TTe: a turn in place, once begun, is finished in place (the fifth part: the nudges' new destinations, the goldens' list, the checks)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The map below is checked against the code: every line number and name in it was checked by the agent before you. Don't verify it and don't survey: open only the lines you change (about 15 around each), and the `Mover` struct once. Work from your first calls: the agent before you trusted its map and finished all its goals.** Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the work so far (one commit, yours to amend) and seed your build cache from the last agent's worktree; no build yet:
`git cherry-pick 76f358e7b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a7c284e7bbd1cdf74/target target && echo seeded`
Then goal 1's edits, and their build.

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules`, Turning: the fastest sequence, its Details and the sub-rule that a turn in place, once begun, is finished in place: an infantry unit still takes the quicker of walking the curve and turning in place, but a unit that starts turning in place keeps turning in place until it faces its way, then steps (in that frame, as the Details say), even where the curve would become quicker partway; a turn that starts as a curve is walked as before; a new order or destination makes a new choice. `core/scale.md`: a behaviour must not change with the simulation's rate. The TurnRate is the Placeholder's 1440 degrees a second (45 a tick).
**When the choice is made again**: the design names a new order and a new destination, nothing else. A new path to the same destination (a repath after a teleport or a change of the map, a detour, a chase re-aiming at the same object) and an attack's hold are neither: the unit goes on turning in place until it faces its way, whatever its way is now. (The briefs before yours said "a new path" for a new destination: that was the Director's gloss, not the design.)

## The code
`crates/sim/src/movement/stride.rs` (`walks_curve`, the choice by the two sequences' times; `walk_to`, the unordered moves' walk), `crates/sim/src/movement/follow.rs` (about 250–280: each tick a StrideMovement unit whose turn falls short asks `stride::walks_curve` again: that re-made choice is what the rule ends), `crates/sim/src/movement/separate.rs` (about 92) and `crates/sim/src/movement/yielding.rs` (about 344), which walk through `stride::walk_to`. The tests pinning a turn on the spot, ignored as failing at 32: `crates/sim/tests/stride.rs` (three, about lines 119, 177 and 402) and `crates/sim/tests/movement_collision/passing.rs` (about line 9).

## What the commit has (checked)
- **The state**: `Mover::turns_in_place` (`crates/sim/src/mover.rs`, its doc about 279–285), saved and hashed (tag 23, `mover/hash.rs`) only while set. Set by the in-place branches of the ordered walk (`movement/follow.rs`) and of the unordered moves (`movement/stride.rs::walk_to`); cleared when the turn is done (the step), where an order starts (`crates/sim/src/orders/run.rs` 148–149, in `update_unit`: no order's start goes through `stop()`), in `Mover::go_to` when the goal changes (about 485), in `stop()`; where an attack's hold cancels a sidestep (`movement.rs`, about 446), a nudge comes clear or an idle unit overlaps nothing (`separate.rs` 52, 112), a sidestep starts or ends (`yielding.rs` 331, 413, 483). Kept on a new path to the same goal.
- **Tests green**: `stride::` and `passing::` 24 of 24 (with `a_new_order_to_the_same_goal_mid_turn_chooses_its_turn_afresh`), `mover::tests::` 13 of 13; `queued_group_destinations::a_mixed_line…` (504 to 505: the unit stands three ticks where it switched to the curve before). `docs/architecture/movement-and-collision.md` 236–249 written.
- **Measured**: a turn that starts as a curve sometimes becomes a turn in place partway (where the stride's step is short); a question is with the Designer: change nothing there.
- **The tests ignored at 32**: all 20 still fail; they are other tasks': leave them.

## Your goals (amend your commit after each that builds)
1. **A nudge's new destination makes a new choice.** An idle unit's push-apart nudge (`crates/sim/src/movement/separate.rs`) takes a way that changes each tick: each tick's is a new destination, and the design makes a new choice on a new destination. A sidestep's spot is set when it starts (`yielding.rs`): one destination, its turn in place kept. So the state ends when the unit's destination is not the one its turn in place began for: let the state remember that destination (for the ordered walk, the goal, the same object chased counting as the same; for the unordered moves, the walk's target point) and end it where the destination differs, replacing the separate goal comparison in `go_to` if that is simpler. Tests: a unit nudged by a moving neighbour chooses again each tick (derive one tick where it walks a curve it would not have walked with the state kept); a sidestep's turn in place is kept (an existing test, or one new).
2. **`movement_crowds::eighteen_walk_through_eighteen_idle`**: the previous agent raised its bounds (mean 40 to 48, farthest 96 to 120) when the idle block ended 41 su from its places on average and 102 at most. The bounds go back to 40 and 96: the test's goal is that the idle block parts and isn't shoved along. Run it with goal 1 made: its doc's numbers from the run, the bounds as they were. If it still goes past them, report the two numbers and their cause (which units, which turns), and leave the bounds at 40 and 96.
3. **The goldens that move**: `cargo test --workspace --test sim_golden --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: list each that fails (its name; for two or three, the first checkpoint that differs and the unit that turns differently). Don't re-record them.
4. **The checks**, once each at the end: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (green but the goldens of goal 3, and the crowd test if goal 2 says why); comment lines at most 120 columns.

Then amend: the subject without `WIP` if goals 1, 2 and 4 are green, else with it; and report.

## Running beside you
Another agent builds the infantry's start jitter in its own worktree: it adds a `jitter` field to `Mover` (tag 24 in `mover/hash.rs`) and edits `crates/sim/src/orders/run.rs` (`update_unit`: `fresh` set and cleared around `start()`), `orders/world.rs`, `sim/commands.rs`, `sim/phase.rs`, `crates/game/` (the Custom Game's launch, the order's marker) and `crates/sim/tests/start_jitter.rs`: keep to your lines. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
Your one commit: the one you take (`WIP M17-TT: a turn in place, once begun, is finished in place`), amended as you go (`git commit --amend`; never a second commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **Any value** (damage, phases, speeds, ranges, sight, HP, costs), **any rule but the turn's**, **the computer players' code**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs, and no phase names: cite design locations only, never quote them.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: each goal done and passing or not; the crowd test's numbers; the goldens that move; the checks; what is left.
