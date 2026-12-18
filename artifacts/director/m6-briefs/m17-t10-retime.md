# Task M17-T10: the client's tests at 32 frames a second

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch (one commit: the sim at 32 frames a second; every test written in ticks at 16 fails until re-timed), seed your build cache from its worktree (built at its code) and run your targets, in the background:
`git cherry-pick 23c492b63 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab89d11ebaff153e0/target target && cargo test --workspace --test game --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`), so a test that checks a time checks the same seconds at 32.

## What you do
Your tests: the list `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m17t/T10.txt` (104 tests, one a line: `<test target> <module path>::<test>`), the client's `game` target (`crates/game/tests/`) and its unit tests (`crates/game/src/`, `#[cfg(test)]` modules). Each was written at 16 frames a second and fails at 32. Re-time each so it checks the same thing in the same seconds:
- **Ticks that mean time double**: `run_until(40)` becomes `run_until(80)`, `at(10, ..)` becomes `at(20, ..)`, an expected tick or a duration in ticks doubles. Where a test means seconds, write it through `secs(..)` or `TICKS_PER_SECOND` (`sc_sim::units`, beside `per_sec` and `per_sec2`), so it holds at any rate. A literal meaning one tick (the next tick, a tick later) stays 1.
- **Per-tick quantities**: a speed in su a tick halves, an acceleration in su a tick² quarters, an amount a tick halves; written per second (`per_sec`, `per_sec2`) they hold at any rate.
- **Expectations**: a duration doubles exactly; an arrival, a hit or a turn can land a tick either side of double (each step moves half as far). Check each new value from the rule the test checks, not by copying what the run prints. Never loosen a test to pass it: no tolerance wider than a tick, no assert dropped.
- **Amounts**: in a test that runs the sim, an amount (HP, damage, distance, a count of shots or units) that comes out ×1/2 means the test ran half as long: re-time the run (its `run_until`, `at`, step counts), never the amount. A script rewriting expected literals from a run's output is only for values that are themselves times or rates (a duration in ticks, a speed or an acceleration per tick), each rewrite checked.
- **Patterns**: where a module's tests share one pattern (a table of expected ticks, one helper's tick literals), re-time them together (a script over the file is fine), then run and check each.
- **Not timing**: a test that still fails once re-timed, for a reason other than its ticks (a unit that no longer arrives, another winner, a panic in the sim's or the client's code), stays as re-timed, gets `#[ignore = "fails at 32 frames a second: <what differs>"]`, and goes in your report. Never change the code under test.
- **A value the switch missed**: a def or the sim's code may still count a time in ticks at 16 or an amount a tick at 16 (a bare number where the rest go through `secs`, `per_sec`). Known: the Drone Operator's drone `battery: 320`, the Demolisher's ramp `time: 80`, `DRIVE_TICKS` in `crates/sim/src/orders/approach.rs` (how far the approach planner looks ahead). Another agent converts them now. Never re-time a test to such a value: a test failing because of one gets `#[ignore = "fails at 32 frames a second: <the def or constant> still at 16"]` and goes in your report.
- **Helpers**: a module's own helpers (its folder's `main.rs`, a `fn` beside its tests) are yours to re-time with it. The shared ones (`crates/sim/src/testing.rs` and `crates/sim/src/testing/`, the client's test harness) are not: a test needing one changed goes in your report.
Work module by module, largest first: `commands` 39, `hud` 19, `command_ui` 9, `combat` 7, `fog_memory` 6, `combat_effects` 5, `client` 5, `selection` 4, `patches_view` 3, `replay` 2, `editor` 1, `fog` 1, `factions` 1, `front_end` 1, `minimap_alerts` 1. Panics in the first run by place: `crates/game/tests/commands/armory.rs:109` 5; `crates/game/tests/commands/colonists.rs:183` 3; `crates/game/tests/fog_memory/shots.rs:194` 2; `crates/game/src/combat_effects/locks/tests.rs:59` 1; `crates/game/src/combat_effects/burrowing_tests.rs:62` 1; `crates/game/src/combat_effects/projectiles.rs:353` 1; `crates/game/src/command_ui/interface/tests/artillery_rig.rs:147` 1; `crates/game/src/command_ui/interface/tests/cathedral.rs:166` 1.

## Goals, in this order (amend your one commit after each module: `git commit --amend`, never a new commit)
1. **Each module of your list green**, largest first.
2. **Names and messages** giving old values (a test's name such as `takes_960_frames`, an assert's message, a doc comment's ticks at 16), each matching its value: `grep -rnE '[0-9]+_(frames|ticks)|[0-9]+ (frames|ticks)'` over your modules, each hit checked.
3. **The checks**, once each at the end: your targets' whole run (`cargo test --workspace --test game --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no test fails but those you `#[ignore]`d; your list's tests only, nothing else of these targets may change); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another phase of this switch re-times another target's tests in its own worktree, on the same switch: edit no file outside your targets. The goldens (`crates/sim/tests/golden/`, `sim_golden`) are a later phase's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M17-T10: the client's tests at 32 frames a second`, on top of the switch's (never amend the switch's own commit). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent: the modules green, the module in progress (its tests done and not), the modules not started.

## Don't
- **Code under test**: `#[cfg(test)]` modules under `crates/game/src/` and `crates/game/tests/` are yours; the client's code is not. **The defs**, any number in them. **The goldens.** **Tests outside your list.**
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the modules green (tests re-timed of your list); each test `#[ignore]`d and what differs; any shared helper that needs a change; the checks, each green or not.
