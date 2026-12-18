# Task M17-T1c: the sim library's own tests at 32 frames a second, continued again

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch and the work in progress of M17-T1 and T1b (one commit: `defs` and `sim::` re-timed), seed your build cache from T1b's worktree (built at its code; its `target/t/` holds the scripts below) and run the sim library's tests, in the background:
`git cherry-pick 23c492b63 e58dc1267 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a954679fbcd7f92c5/target target && cargo test --workspace --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`), so a test that checks a time checks the same seconds at 32.

## What you do
Your tests: the list `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m17t/T1c.txt` (170 tests, one a line: `<test target> <module path>::<test>`), the sim crate's unit tests, in `crates/sim/src/` (`#[cfg(test)]` modules and `tests.rs` files). Each was written at 16 frames a second and fails at 32. Re-time each so it checks the same thing in the same seconds:
- **Ticks that mean time double**: `run_until(40)` becomes `run_until(80)`, `at(10, ..)` becomes `at(20, ..)`, an expected tick or a duration in ticks doubles. Where a test means seconds, write it through `secs(..)` or `TICKS_PER_SECOND` (`sc_sim::units`, beside `per_sec` and `per_sec2`), so it holds at any rate. A literal meaning one tick (the next tick, a tick later) stays 1.
- **Per-tick quantities**: a speed in su a tick halves, an acceleration in su a tick² quarters, an amount a tick halves; written per second (`per_sec`, `per_sec2`) they hold at any rate.
- **Expectations**: a duration doubles exactly; an arrival, a hit or a turn can land a tick either side of double (each step moves half as far). Check each new value from the rule the test checks, not by copying what the run prints. Never loosen a test to pass it: no tolerance wider than a tick, no assert dropped.
- **Patterns**: where a module's tests share one pattern (a table of expected ticks, one helper's tick literals), re-time them together (a script over the file is fine), then run and check each.
- **Not timing**: a test that still fails once re-timed, for a reason other than its ticks (a unit that no longer arrives, another winner, a panic in the sim's or the client's code), stays as re-timed, gets `#[ignore = "fails at 32 frames a second: <what differs>"]`, and goes in your report. Never change the code under test.
- **Helpers**: a module's own helpers (its folder's `main.rs`, a `fn` beside its tests) are yours to re-time with it. The shared ones (`crates/sim/src/testing.rs` and `crates/sim/src/testing/`, the client's test harness) are not: a test needing one changed goes in your report.
Work module by module, largest first: `movement` 35, `combat` 21, `orders` 15, `testing` 10, `regeneration_aura` 7, `tech` 7, `construction` 5, `disable` 5, `patches` 5, `shroud` 5, `kept_reloads` 4, `popup` 4, `buffs` 3, `energy` 3, `landing` 3, `mover` 3, `transform` 3, `vision` 3, `network` 2, `pool` 2, `relay` 2, `paths` 2, `riot_shield` 2, `ruleset` 2, `scenario` 2, `thrust` 2, `augmentation` 1, `conversion` 1, `deploy` 1, `economy` 1, `hp_restoration` 1, `overcharge` 1, `production` 1, `shields` 1, `stock` 1, `surge` 1, `tunnel` 1, `units` 1, `vehicle_deploy` 1. Panics in the first run by place: `crates/sim/src/defs/cults/tests.rs:59` 3; `crates/sim/src/defs/colonists/tests.rs:71` 2; `crates/sim/src/sim/aircraft/tests.rs:218` 2; `crates/sim/src/tech/tests.rs:113` 2; `crates/sim/src/testing/invariants/edits.rs:62` 2; `crates/sim/src/tech/tests/losing.rs:70` 2; `crates/sim/src/augmentation/tests.rs:98` 1; `crates/sim/src/buffs/tests.rs:161` 1.

## What M17-T1 and T1b left you
- **Green**: `defs` (T1's, 112 of the list) and `sim::` (T1b's, 208 of its 209 tests pass): out of your list. T1b set test-private def times (`REARM`, `DOOR`, `DELAY`, `TIME`) through `secs(..)`, and halved per-tick regeneration and heal rates, speeds, turn rates and momentum. No shared helper needed a change; nothing was `#[ignore]`d.
- **The one `sim::` test failing**: `sim::aircraft::tests::a_shadebringer_and_the_specter_share_the_vaults_slots_in_arrival_order` (`crates/sim/src/sim/aircraft/tests.rs` about 356, "it walks in", its limit already 800 ticks): the Shadebringer (a fixed turn radius, spawned 100 su before the Tunnel's entry) never enters. Not timing as far as T1b found: give it `#[ignore = "fails at 32 frames a second: the Shadebringer never enters the Tunnel"]` (goal 2); the Director looks into it.
- **The scripts in `target/t/`** (git-ignored, copied with the cache): `dbl.py FILE START-END` doubles the tick-count literals of a line range (review the diff after); `fix.py <cargo output>` rewrites an expected literal off by exactly ×2, ×1/2 or ×1/4, only right for a value that is itself a time or a rate (run it once per fresh output, then move the output aside; `audit.py` after each round); `fix3.py` the asserts with a message about frames, ticks or speed.
- **Where those scripts are wrong**: in a test that runs the sim, an amount (HP, damage, distance, a count of shots or units) that came out ×1/2 means the test ran half as long: re-time the run (its `run_until`, `at`, step counts), never the amount.
- **Names and messages**: some test names and assert messages still give the old values (`with_charge_accelerators_a_talon_is_charged_in_80_ticks`; in `defs`, `10° a tick` beside a value now 5, `top speed 9 su/tick` beside 4.5): make each match its value (goal 3).
- **Not yours**: the client's unit tests (`hud`, `command_ui`, `combat_effects`, `patches_view`, `editor` in `crates/game/src/`); your list holds the sim crate's only. The panics left to look at: `tech/tests.rs:113`, `testing/invariants/edits.rs:62`, `tech/tests/losing.rs:70`, `augmentation/tests.rs:98`, `buffs/tests.rs:161`.

## Goals, in this order (amend your commit after each module)
1. **Each module of your list green**, largest first.
2. **The Shadebringer test** `#[ignore]`d with its reason.
3. **Names and messages** giving old values, each matching its value (`defs`, `sim::` and yours).
4. **The checks**, once each at the end: your targets' whole run (`cargo test --workspace --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no test fails but those you `#[ignore]`d; your list's tests only, nothing else of these targets may change); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another phase of this switch re-times another target's tests in its own worktree, on the same switch: edit no file outside your targets. The goldens (`crates/sim/tests/golden/`, `sim_golden`) are a later phase's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, T1b's (cherry-picked: amend it, never the switch's), its subject `M17-T1: the sim library's own tests at 32 frames a second` (no `WIP`). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent: the modules green, the module in progress (its tests done and not), the modules not started.

## Don't
- **Code under test**: `#[cfg(test)]` modules, `tests.rs` files and tests folders under `crates/sim/src/` are yours; the code they test is not. **The defs**, any number in them. **The goldens.** **Tests outside your list.**
- **The design.** A gap goes in your report. No question numbers, change-entry numbers or phase names in code or comments: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the modules green (tests re-timed of your list); each test `#[ignore]`d and what differs; any shared helper that needs a change; the checks, each green or not.
