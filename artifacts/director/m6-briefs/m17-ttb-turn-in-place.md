# Task M17-TTb: a turn in place, once begun, is finished in place (the second part)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master, with the simulation at 32 frames a second; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Take M17-TT's work in progress (one commit, yours to amend), seed your build cache from its worktree and build the tests, in the background:
`git cherry-pick 492089086 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aeefe0895ad2b1018/target target && cargo test --workspace --no-run 2>&1 | grep -E '^error|^warning' | head -5; echo built`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules`, Turning: the fastest sequence, its Details and the sub-rule that a turn in place, once begun, is finished in place: an infantry unit still takes the quicker of walking the curve and turning in place, but a unit that starts turning in place keeps turning in place until it faces its way, then steps (in that frame, as the Details say), even where the curve would become quicker partway; a turn that starts as a curve is walked as before; a new order or destination makes a new choice. `core/scale.md`: a behaviour must not change with the simulation's rate. The TurnRate is the Placeholder's 1440 degrees a second (45 a tick).

## The code
`crates/sim/src/movement/stride.rs` (`walks_curve`, the choice by the two sequences' times; `walk_to`, the unordered moves' walk), `crates/sim/src/movement/follow.rs` (about 250–280: each tick a StrideMovement unit whose turn falls short asks `stride::walks_curve` again: that re-made choice is what the rule ends), `crates/sim/src/movement/separate.rs` (about 92) and `crates/sim/src/movement/yielding.rs` (about 344), which walk through `stride::walk_to`. The tests pinning a turn on the spot, ignored as failing at 32: `crates/sim/tests/stride.rs` (three, about lines 119, 177 and 402) and `crates/sim/tests/movement_collision/passing.rs` (about line 9).

## What M17-TT left you (its commit)
M17-TT's commit (`WIP`) **has never compiled**: your first build shows what to fix first.
- **The rule, written**: `Mover::turns_in_place: bool` (`crates/sim/src/movement/mover.rs`, about 281), saved only while set, hashed only while set under tag 23 (`mover/hash.rs`). Cleared in `Mover::follow` (a new path), `clear_path` (so `go_to`, a stop or finish, a garrison, stasis, death), `repath` (a teleport, a change of the nav), and `wait()` (`movement.rs`, about 775: no goal, a path wanted, or held by its attack: the unit chooses afresh when released). The ordered walk (`follow.rs`, about 270–290): a set flag skips `walks_curve` and the unit stands turning; the in-place branch sets it, StrideMovement units only; the tick its turn is done clears it and steps; the branch of a near-zero curve step (about 320) sets it too. The unordered moves (`stride.rs::walk_to`, about 165–195): the same; also cleared when a nudge comes clear (`separate.rs`, about 109), when a sidestep starts (`yielding.rs`, about 331 and 481) and when one ends (about 413). `stride.rs`' module doc names the rule.
- **The four tests**: un-ignored (`tests/stride.rs` near 119, 177 and 402; `tests/movement_collision/passing.rs` near 9), never run. The one near 402 checks facing 0 (east) a tick after a U-turn order at 6/16 of its stride: at 45 degrees a tick a quarter turn takes two ticks, so if it fails, derive its check again from its cause.
- **The new tests, not written; their checks as M17-TT derived them** (check each as you write it):
  - Standing, sent straight behind: ticks 2 to 4 stand, facing +45 degrees a tick, the state set; tick 5 faces π, steps 205/64 su west, the state clear; it stays on y = 300.
  - Walking, at stride 0 after 16 ticks, sent behind: the same pattern.
  - At 8/16 of its stride, re-ordered to a goal 60 degrees to its left: it curves (facing −45 degrees in the order's tick), never stands, the state never set.
  - A new order mid-turn: ordered west, then in tick 3 to (150, 450) from (300, 300): it steps in tick 3 to (300, 300 + 205/64), facing π/2 (the curve 104.7 ticks against 107.1 in place).
  - Saved and replayed: a JSON save after tick 3, and `Replay::start` and `Replay::step` in lockstep: the hashes match, and it stands in tick 4 and steps in tick 5.
- **Left after the tests**: the measurement (goal 4: a temporary `eprintln!` in `follow.rs`' in-place branch when the state was unset and the last tick was moving and turning toward the same target, removed after), the tests ignored at 32 run `--ignored`, the goldens' list, the docs, the checks.

## What you build
1. **The rule**: a StrideMovement unit that starts a turn in place keeps it (a state of the unit's movement, saved and hashed with it) until it faces its way, then steps in that tick; the state ends on a new order or destination (a new path for it) and wherever else the unit's movement ends or is replaced (death, a garrison, a teleport: check each place that resets a unit's movement). A turn that starts as a curve: as before. Both the ordered walk (`follow.rs`) and the unordered moves (`walk_to`) follow it.
2. **The tests pinning a turn on the spot**: un-ignored, their checks as they are (their ticks are at 32 already); each green, or the cause of its failure found (a fault of yours, or a check whose tick is wrong at 32: re-derive it from its cause, its doc saying why).
3. **Tests of the rule** (each a check derived by hand): a standing Peacekeeper ordered to a point straight behind turns on the spot (four ticks of 45 degrees), steps in the tick it faces its way, and walks off with no sideways step; the same Peacekeeper sent behind mid-stride, walking: it stops, turns on the spot, then walks; a walking Peacekeeper given a slight change of direction curves without stopping; a new order mid-turn makes a new choice; the state saved and restored mid-turn (a replay and a load continue the turn alike).
4. **Measure**: does a turn that starts as a curve ever change to a turn in place partway (a rollout of the tests above and of a group's walks)? Report it with an example; don't change it.

## The rest
- **Every other test**: run the workspace; a test that moves with the rule: its check re-derived from its cause, never copied from a run. The tests ignored as failing at 32 (`git grep -n 'ignore = "fails at 32' crates`): run each (`--ignored`, by name) once the rule works; report each that now passes as it is (un-ignore it, its reason removed) and each that still fails (leave it ignored, its reason as it is).
- **The golden games** (`cargo test --workspace --test sim_golden --no-fail-fast`): list each that fails, and for each its first failing check or its first diverging checkpoint's tick. Don't record any; report the list (a later task re-records them).

## Docs
`docs/architecture/movement-and-collision.md`: the turn's choice and when it is made again.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: green but the goldens you list.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 columns.

## Running beside you
Other agents work in their own worktrees (one on the start jitter, in the same movement code: keep your change to the turn); the Designer's and the Art Director's sessions commit their own files to master (`artifacts/`, `art/`).

## Commit
Your one commit: M17-TT's (`M17-TT: a turn in place, once begun, is finished in place`), amended as you go (`git commit --amend`; never a second commit). Its message ends with:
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
At most 12 lines: the rule (where the state lives, where it ends); the four tests un-ignored (green or why not); the new tests; the measurement; the ignored tests that now pass; the goldens that fail (each with its first check or checkpoint); any gap in the design; the checks, each green or not; your commit's hash.
