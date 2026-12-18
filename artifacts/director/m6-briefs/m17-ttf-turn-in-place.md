# Task M17-TTf: a turn in place, once begun, is finished in place (the sixth part: its tests run, the nudge and sidestep tests, the crowd test, the goldens' list, the checks)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **The map below is checked against the code: every line number and name in it was checked by the agent before you. Don't verify it and don't survey: open only the lines you change (about 15 around each), and the `Mover` struct once. Work from your first calls: the agent before you trusted its map and finished all its goals.** Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

**Hand back only when every goal of yours is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master, which has the infantry's start jitter merged; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take the work so far, rebased by the Director onto that master (one commit, yours to amend; its two conflicts, in `Mover::stop` and `mover/hash.rs`, resolved by keeping both sides; not yet built), and seed your build cache; then build the tests, in the background:
`git cherry-pick 0b1985fa4 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3131067560df867c/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --no-run 2>&1 | grep -E '^error|^warning' -A5 | head -40; echo built`
A compile error from the rebase is yours to fix first.

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules`, Turning: the fastest sequence, its Details and the sub-rule that a turn in place, once begun, is finished in place: an infantry unit still takes the quicker of walking the curve and turning in place, but a unit that starts turning in place keeps turning in place until it faces its way, then steps (in that frame, as the Details say), even where the curve would become quicker partway; a turn that starts as a curve is walked as before; a new order or destination makes a new choice. `core/scale.md`: a behaviour must not change with the simulation's rate. The TurnRate is the Placeholder's 1440 degrees a second (45 a tick).
**When the choice is made again**: the design names a new order and a new destination, nothing else. A new path to the same destination (a repath after a teleport or a change of the map, a detour, a chase re-aiming at the same object) and an attack's hold are neither: the unit goes on turning in place until it faces its way, whatever its way is now. (The briefs before yours said "a new path" for a new destination: that was the Director's gloss, not the design.)

## The code
`crates/sim/src/movement/stride.rs` (`walks_curve`, the choice by the two sequences' times; `walk_to`, the unordered moves' walk), `crates/sim/src/movement/follow.rs` (about 250–280: each tick a StrideMovement unit whose turn falls short asks `stride::walks_curve` again: that re-made choice is what the rule ends), `crates/sim/src/movement/separate.rs` (about 92) and `crates/sim/src/movement/yielding.rs` (about 344), which walk through `stride::walk_to`. The tests pinning a turn on the spot, ignored as failing at 32: `crates/sim/tests/stride.rs` (three, about lines 119, 177 and 402) and `crates/sim/tests/movement_collision/passing.rs` (about line 9).

## What the commit has (checked, unless marked)
- **The state**: `Mover::turns_in_place: Option<MoveGoal>`, the destination the turn in place began for (`crates/sim/src/mover.rs`, about 279–291), saved and hashed (tag 23 with the destination, `mover/hash.rs`) only while set; `Mover::goes_on_turning_in_place(destination)` (just after `go_to`) ends a turn begun for another destination. The ordered walk uses it with `mover.goal` (`movement/follow.rs`, about 264–292; `Some(mover.goal)` about 325); `stride::walk_to` with `MoveGoal::Point(to)` (`movement/stride.rs`, about 178–196). Every other place that ends the state sets it to `None`: where an order starts (`crates/sim/src/orders/run.rs`, in `update_unit`, "A new order makes its turn's choice afresh"), `stop()`, an attack's hold cancelling a sidestep, a nudge coming clear, a sidestep starting or ending. The docs, `docs/architecture/movement-and-collision.md` about 241–252.
- **Tests changed, not run** (run them first): `mover::tests::` (the goal test covers the same object chased; `an_unordered_turn_in_place_ends_with_a_new_spot` new), `--test sim_movement stride::` and `passing::` (their asserts on the state use `.is_some()` and `.is_none()`).
- **The start jitter, merged on master**: a redirected unit's old walk is stashed in its `Jitter` and stepped in its place during its wait (`crates/sim/src/jitter.rs`: `snapshot`, `swap_in`, `swap_back` about 107). The stashed walk keeps its own `turns_in_place` (the old walk's turn goes on during the wait); `swap_back` copies the walk's physical state to the unit's own `Mover` and must not copy `turns_in_place` (the new order chooses afresh): check it doesn't.

## Your goals (amend your commit after each that builds)
1. **The build and the changed tests**: the workspace builds without warnings; `mover::tests::`, `stride::` and `passing::` green (a failure: your fault or a check to derive again from its cause).
2. **Two tests of goal 1's rule** (in `crates/sim/tests/stride.rs` or the module of the setup you use):
   - **a sidestep keeps its turn in place**: the setup of `an_idle_peacekeeper_making_way_turns_and_strides_aside` (`crates/sim/tests/movement_yield/yielding.rs`) with `t.face(2, 3π/4)` after `t.run(1)`: the sidestep's spot is (416.97, 283.03); unit 2 stands turning in place in ticks 38 to 40, its state `Some(Point(spot))` in each (the previous agent's run; check it as you write it);
   - **a nudge chooses again each tick**: units stacked with `DebugCommand::SetPosition` after spawning apart (a second spawn onto an overlapping point makes no unit), one walked through the other so the nudged one's way changes each tick; find one tick where it walks a curve it would not have with the state kept: the tick before, its state is `Some(Point(old))`; in it, its orientation is `Turning(new)` with new not old, it moved, and its facing isn't the way from its old place to new. If no such tick exists in a short game, test what does hold (its state never outlives a change of its way) and say so.
3. **`movement_crowds::eighteen_walk_through_eighteen_idle`** (`crates/sim/tests/movement_crowds.rs`): its bounds back to farthest 96 and mean 40 (about 167; the previous agents raised them to 120 and 48), its doc's numbers (about 134) from your run. If it still goes past them, report the two numbers and their cause (which units, which turns), and leave the bounds at 96 and 40.
4. **The goldens that move**: `cargo test --workspace --test sim_golden --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: list each that fails (for two or three of them, the first checkpoint that differs and the unit that turns differently). Don't re-record them: a question to the Designer decides one more rule first.
5. **The checks**, once each at the end: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (green but the goldens of goal 4, and the crowd test if goal 3 says why); comment lines at most 120 columns.

Then amend: the subject without `WIP` if goals 1, 2, 3 and 5 are green, else with it; and report.

## Running beside you
No other agent works on the movement now. The Designer's and the Art Director's sessions commit their own files to master.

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
