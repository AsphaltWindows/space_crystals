# Task M17-T8b: the air tests at 32 frames a second, the second part

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch and the work so far (five commits: the switch, the sim at 32 frames a second, so that every test written in ticks at 16 fails until re-timed; two test targets re-timed, not yours; the values the switch missed, converted; and M17-T8's work in progress, the last, yours to amend), seed your build cache from T8's worktree and run your targets, in the background (this run is the truth):
`git cherry-pick 23c492b63 bca4da538 cace9ef9a a6b299fe1 f12a02abf && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3f83d22fdf858ed9/target target && cargo test --workspace --test sim_air --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`), so a test that checks a time checks the same seconds at 32.

## What you do
Your tests: the list `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m17t/T8.txt` (89 tests, one a line: `<test target> <module path>::<test>`), the `sim_air` target (`crates/sim/tests/sim_air.rs`, each module a folder or file beside it). Each was written at 16 frames a second and fails at 32. The list was made before the missed values were converted: your first run is the truth (a test of the list now passing is done; a failing test not on it is yours too). Re-time each so it checks the same thing in the same seconds:
- **Ticks that mean time double**: `run_until(40)` becomes `run_until(80)`, `at(10, ..)` becomes `at(20, ..)`, an expected tick or a duration in ticks doubles. Where a test means seconds, write it through `secs(..)` or `TICKS_PER_SECOND` (`sc_sim::units`, beside `per_sec` and `per_sec2`), so it holds at any rate. A literal meaning one tick (the next tick, a tick later) stays 1.
- **Per-tick quantities**: a speed in su a tick halves, an acceleration in su a tick² quarters, an amount a tick halves; written per second (`per_sec`, `per_sec2`) they hold at any rate.
- **Expectations**: a duration doubles exactly; an arrival, a hit or a turn can land a tick either side of double (each step moves half as far). Check each new value from the rule the test checks, not by copying what the run prints. Never loosen a test to pass it: no tolerance wider than a tick, no assert dropped.
- **Amounts**: in a test that runs the sim, an amount (HP, damage, distance, a count of shots or units) that comes out ×1/2 means the test ran half as long: re-time the run (its `run_until`, `at`, step counts), never the amount. A script rewriting expected literals from a run's output is only for values that are themselves times or rates (a duration in ticks, a speed or an acceleration per tick), each rewrite checked.
- **Patterns**: where a module's tests share one pattern (a table of expected ticks, one helper's tick literals), re-time them together (a script over the file is fine), then run and check each.
- **Not timing**: a test that still fails once re-timed, for a reason other than its ticks (a unit that no longer arrives, another winner, a panic in the sim's or the client's code), stays as re-timed, gets `#[ignore = "fails at 32 frames a second: <what differs>"]`, and goes in your report. Never change the code under test.
- **Values the switch missed** are converted in your base (its fourth commit: the drone's battery, the Demolisher's ramp, the Pilgrim's paradrop, the approach planner's horizons, the stride's rollout, each through `secs`; the un-sticking creep and the air push, kept at their rates a second; and a turn completed when its remainder is over the tick's budget by a float's rounding only). Should you find another def or constant still counting ticks at 16 (a bare number where the rest go through `secs`, `per_sec`), never re-time a test to it: `#[ignore = "fails at 32 frames a second: <the def or constant> still at 16"]`, and report it.
- **Helpers**: a module's own helpers (its folder's `main.rs`, a `fn` beside its tests) are yours to re-time with it. The shared ones (`crates/sim/src/testing.rs` and `crates/sim/src/testing/`, the client's test harness) are not: a test needing one changed goes in your report.
Work module by module, in this order: `landing` 9, `airfield` 5, `garrison` 2, `pilgrim_entity` 1, `pilgrim_drop` 1 (a Pilgrim test may sit under another module's name: grep the failing names in your first run). A module of the same pattern throughout (a table of ticks, one helper's literals): re-time it whole, then run it once.

## What M17-T8 left you
- **Green**: `air_doors` (17), `air` (16), `transport` (14), `holding` (13), `airstrip` (11); none ignored.
- **`landing`**: `landing/main.rs` has `REARM: Tick = 32` and `LANDING: Tick = 16`: through `secs` (2 s and 1 s, from the defs they mirror: check each); T8's first run panicked at `landing/main.rs:192` in 5 tests.
- **`airfield`**: `airfield/main.rs` has `FRAMES: Tick = 320`: `secs(20.0)`, if the def it mirrors gives 20 s.
- **T8's patterns**: a bare `16 * N` meaning N seconds becomes `secs(N)`; speeds and accelerations go through `per_sec` and `per_sec2` (the Sparrow's idle speed 64 su a second, its top 160, its acceleration `per_sec2(128.0)`); timeout bounds, `run` and `at` ticks and expected ticks double; a literal meaning the next tick stays 1. `holding/main.rs` and `transport/main.rs` import `secs` and `per_sec` for their submodules (`use super::*`).
- **For goal 2**: `airstrip`'s doc comments and test names may still give ticks at 16; `transport/production.rs` has a leftover `"25 s",` assert message with a trailing comma (fmt).
- Goals 2 and 3 not started.

## Goals, in this order (amend your one commit after each module: `git commit --amend`, never a new commit)
1. **Each module of your list green**, largest first.
2. **Names and messages** giving old values (a test's name such as `takes_960_frames`, an assert's message, a doc comment's ticks at 16), each matching its value: `grep -rnE '[0-9]+_(frames|ticks)|[0-9]+ (frames|ticks)'` over your modules, each hit checked.
3. **The checks**, once each at the end: your targets' whole run (`cargo test --workspace --test sim_air --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no test fails but those you `#[ignore]`d; your list's tests only, nothing else of these targets may change); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another phase of this switch re-times another target's tests in its own worktree, on the same switch: edit no file outside your targets. The goldens (`crates/sim/tests/golden/`, `sim_golden`) are a later phase's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit of your own, subject `M17-T8: the air tests at 32 frames a second`, on top of the four commits of your base (never amend those): make it once your first module is green, then amend it after each module (`git commit --amend`: amending your own commit is allowed and expected; never a new commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent: the modules green, the module in progress (its tests done and not), the modules not started.

## Don't
- **Code under test**: your target's test files are yours; nothing under `crates/*/src/` is. **The defs**, any number in them. **The goldens.** **Tests outside your list.**
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the modules green (tests re-timed of your list); each test `#[ignore]`d and what differs; any shared helper that needs a change; the checks, each green or not.
