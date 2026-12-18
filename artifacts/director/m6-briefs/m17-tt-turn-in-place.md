# Task M17-TT: a turn in place, once begun, is finished in place

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master, with the simulation at 32 frames a second; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Seed your build cache and build the tests, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a1c8992763a0b2ba8/target target && cargo test --workspace --no-run 2>&1 | grep -E '^error|^warning' | head -5; echo built`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules`, Turning: the fastest sequence, its Details and the sub-rule that a turn in place, once begun, is finished in place: an infantry unit still takes the quicker of walking the curve and turning in place, but a unit that starts turning in place keeps turning in place until it faces its way, then steps (in that frame, as the Details say), even where the curve would become quicker partway; a turn that starts as a curve is walked as before; a new order or destination makes a new choice. `core/scale.md`: a behaviour must not change with the simulation's rate. The TurnRate is the Placeholder's 1440 degrees a second (45 a tick).

## The code
`crates/sim/src/movement/stride.rs` (`walks_curve`, the choice by the two sequences' times; `walk_to`, the unordered moves' walk), `crates/sim/src/movement/follow.rs` (about 250–280: each tick a StrideMovement unit whose turn falls short asks `stride::walks_curve` again: that re-made choice is what the rule ends), `crates/sim/src/movement/separate.rs` (about 92) and `crates/sim/src/movement/yielding.rs` (about 344), which walk through `stride::walk_to`. The tests pinning a turn on the spot, ignored as failing at 32: `crates/sim/tests/stride.rs` (three, about lines 119, 177 and 402) and `crates/sim/tests/movement_collision/passing.rs` (about line 9).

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
One commit of your own (`M17-TT: a turn in place, once begun, is finished in place`), made once the rule works, amended as you go (`git commit --amend`; never a second commit). Its message ends with:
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
