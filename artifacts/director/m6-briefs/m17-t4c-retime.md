# Task M17-T4c: the Syndicate's sim tests at 32 frames a second, continued again

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch and the work so far (five commits: the switch, the sim at 32 frames a second; two test targets re-timed, not yours; the values the switch missed, converted; M17-T4 and T4b's work in progress, yours to amend), seed your build cache from M17-T4b's worktree (built at all five) and run your target, in the background:
`git cherry-pick 23c492b63 bca4da538 cace9ef9a f99aed1c9 a20879b66 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a13268748a6171617/target target && cargo test --workspace --test sim_syndicate --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`), so a test that checks a time checks the same seconds at 32.

## What you do
Your tests: the list `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m17t/T4c.txt` (56 tests, one a line: `<test target> <module path>::<test>`), the `sim_syndicate` target (`crates/sim/tests/sim_syndicate.rs`, each module a folder or file beside it). Each was written at 16 frames a second and fails at 32. Your first run is the truth: the list was made on the switch alone, and your base adds the converted values (a test of the list now passing is done; a failing test of the target not on it, the modules T4 made green among them, is yours too). Re-time each so it checks the same thing in the same seconds:
- **Ticks that mean time double**: `run_until(40)` becomes `run_until(80)`, `at(10, ..)` becomes `at(20, ..)`, an expected tick or a duration in ticks doubles. Where a test means seconds, write it through `secs(..)` or `TICKS_PER_SECOND` (`sc_sim::units`, beside `per_sec` and `per_sec2`), so it holds at any rate. A literal meaning one tick (the next tick, a tick later) stays 1.
- **Per-tick quantities**: a speed in su a tick halves, an acceleration in su a tick² quarters, an amount a tick halves; written per second (`per_sec`, `per_sec2`) they hold at any rate.
- **Expectations**: a duration doubles exactly; an arrival, a hit or a turn can land a tick either side of double (each step moves half as far). Check each new value from the rule the test checks, not by copying what the run prints. Never loosen a test to pass it: no tolerance wider than a tick, no assert dropped.
- **Amounts**: in a test that runs the sim, an amount (HP, damage, distance, a count of shots or units) that comes out ×1/2 means the test ran half as long: re-time the run (its `run_until`, `at`, step counts), never the amount. A script rewriting expected literals from a run's output is only for values that are themselves times or rates (a duration in ticks, a speed or an acceleration per tick), each rewrite checked.
- **Patterns**: where a module's tests share one pattern (a table of expected ticks, one helper's tick literals), re-time them together (a script over the file is fine), then run and check each.
- **Not timing**: a test that still fails once re-timed, for a reason other than its ticks (a unit that no longer arrives, another winner, a panic in the sim's or the client's code), stays as re-timed, gets `#[ignore = "fails at 32 frames a second: <what differs>"]`, and goes in your report. Never change the code under test.
- **Values the switch missed** are converted in your base (its fourth commit: the drone's battery, the Demolisher's ramp, the Pilgrim's paradrop, the approach planner's horizons, the stride's rollout, each through `secs`). Should you find another def or constant still counting ticks at 16 (a bare number where the rest go through `secs`, `per_sec`), never re-time a test to it: `#[ignore = "fails at 32 frames a second: <the def or constant> still at 16"]`, and report it.
- **Helpers**: a module's own helpers (its folder's `main.rs`, a `fn` beside its tests) are yours to re-time with it. The shared ones (`crates/sim/src/testing.rs` and `crates/sim/src/testing/`, the client's test harness) are not: a test needing one changed goes in your report.
Run the three edited and not yet run first (below), then module by module, largest first: `sonic_grenade` 9, `laser_battery` 8, `refract` 6, `emp_grenade` 6, `builds` 6, `smoke` 5, `expansions` 5, `relay` 4, `grenadier` 4, `syndicate_research` 3.

## What M17-T4 and T4b left you
- **Green** (out of your list): `null_chamber`, `sludge`, `prism`, `tunnel_network`, `popup`, `upgrades`, `syndicate` (8 of 8). Edited and not yet run: `syndicate_line`, `syndicate_kinds`, `upgrades/costs.rs` (the random wait `rng.below(192)`): run them first.
- **Ignored, for the Director** (leave them ignored unless your base makes them pass): `null_chamber::buff::a_buffed_guard_on_attack_move_sees_farther_but_engages_where_an_unbuffed_one_does`, `sludge::slow::the_shadebringer_is_slowed_backing_up_over_its_own_trail`, `tunnel_network::eject::ten_guards_stream_out_of_the_exit_path` (a gap of 69 ticks against the old bound doubled, 40; a crowd at the rally point), `popup::blocking::it_waits_for_a_walker_crossing_it` (the walker ends at x 609.19, not 608.0).
- **Found**: the Agent's first hit lands in tick 9 (2 + its aim 6 + 1), then every 40; the Laser Turret's first shot at raised + aim 8 + 2 (rise 16, retract 16, idle 64, shots every 48).
- **`sonic_grenade`, mapped** (`crates/sim/tests/sonic_grenade/main.rs`): `SLOW` 80 to 160; the cycle 40 to 80, slowed 60 to 120; the launch 8 ticks at 32 su a tick becomes 16 ticks at 16 su; the burst 10 to 18; the `until_burst` bound 200; the second throw 42 to 82; `again > first + 30`; in `concussive_charges...` the tech's ticks (2, 6) and the throw's (3, 2); `t.run(10)`; `vault.rs`' `REARM` (about line 87); `spared.rs:76` (expected 110, the run 190).
- **Others' panics**: `relay/main.rs:117`, `syndicate_research/main.rs:178` (its tunnel tier tests).
- **One commit**: T4's, cherry-picked last in your first command. Amend it (`git commit --amend`); never amend the four below it, never a new commit.

## Goals, in this order (amend your one commit after each module: `git commit --amend`, never a new commit)
1. **Each module of your list green**, largest first.
2. **Names and messages** giving old values (a test's name such as `takes_960_frames`, an assert's message, a doc comment's ticks at 16), each matching its value: `grep -rnE '[0-9]+_(frames|ticks)|[0-9]+ (frames|ticks)'` over your modules, each hit checked.
3. **The checks**, once each at the end: your targets' whole run (`cargo test --workspace --test sim_syndicate --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no test fails but those you `#[ignore]`d; your list's tests only, nothing else of these targets may change); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another phase of this switch re-times another target's tests in its own worktree, on the same switch: edit no file outside your targets. The goldens (`crates/sim/tests/golden/`, `sim_golden`) are a later phase's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, subject `M17-T4: the Syndicate's sim tests at 32 frames a second`, on top of the switch's (never amend the switch's own commit). Its message ends with:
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
