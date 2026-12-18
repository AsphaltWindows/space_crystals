# Task M17-T2c: the GDO's and the Colonists' sim tests at 32 frames a second, continued again

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch and the work in progress of M17-T2 and T2b (five commits, applied as one), seed your build cache from T2b's worktree (built at its code; its `target/s/dbl.py` below) and run your target whole, in the background:
`git cherry-pick 23c492b63 && git cherry-pick -n 76d726553..37749fee1 && git commit -q -m "WIP M17-T2: the GDO's and the Colonists' sim tests at 32 frames a second" && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa944d4f915d13e4e/target target && cargo test --workspace --test sim_gdo_colonists --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`), so a test that checks a time checks the same seconds at 32.

## What you do
Your tests: the list `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m17t/T2c.txt` (101 tests, one a line: `<test target> <module path>::<test>`), the `sim_gdo_colonists` target (`crates/sim/tests/sim_gdo_colonists.rs`, each module a folder or file beside it). Each was written at 16 frames a second and fails at 32. Re-time each so it checks the same thing in the same seconds:
- **Ticks that mean time double**: `run_until(40)` becomes `run_until(80)`, `at(10, ..)` becomes `at(20, ..)`, an expected tick or a duration in ticks doubles. Where a test means seconds, write it through `secs(..)` or `TICKS_PER_SECOND` (`sc_sim::units`, beside `per_sec` and `per_sec2`), so it holds at any rate. A literal meaning one tick (the next tick, a tick later) stays 1.
- **Per-tick quantities**: a speed in su a tick halves, an acceleration in su a tick² quarters, an amount a tick halves; written per second (`per_sec`, `per_sec2`) they hold at any rate.
- **Expectations**: a duration doubles exactly; an arrival, a hit or a turn can land a tick either side of double (each step moves half as far). Check each new value from the rule the test checks, not by copying what the run prints. Never loosen a test to pass it: no tolerance wider than a tick, no assert dropped.
- **Amounts**: in a test that runs the sim, an amount (HP, damage, distance, a count of shots or units) that comes out ×1/2 means the test ran half as long: re-time the run (its `run_until`, `at`, step counts), never the amount. A script rewriting expected literals from a run's output is only for values that are themselves times or rates (a duration in ticks, a speed or an acceleration per tick), each rewrite checked.
- **Patterns**: where a module's tests share one pattern (a table of expected ticks, one helper's tick literals), re-time them together (a script over the file is fine), then run and check each.
- **Not timing**: a test that still fails once re-timed, for a reason other than its ticks (a unit that no longer arrives, another winner, a panic in the sim's or the client's code), stays as re-timed, gets `#[ignore = "fails at 32 frames a second: <what differs>"]`, and goes in your report. Never change the code under test.
- **Helpers**: a module's own helpers (its folder's `main.rs`, a `fn` beside its tests) are yours to re-time with it. The shared ones (`crates/sim/src/testing.rs` and `crates/sim/src/testing/`, the client's test harness) are not: a test needing one changed goes in your report.
Module by module, largest first: `colonists_research` 11, `factory` 10, `warden` 9, `defense_system` 7, `campus_research` 6, `deploy` 6, `lancer` 6, `mechanics_research` 5, `artillery_rig` 4, `colonists` 4, `conversion` 4, `mines` 4, `shield_battery` 4, `transporter` 4, `bunker` 3, `drone_operator` 3, `rocketman` 3, `deploy_gate` 2, `demolisher` 1, `field_engineer` 1, `heavy_portal` 1, `labs_research` 1, `outpost` 1, `tech_buildings` 1. Panics in the first run by place: `crates/sim/tests/arsenal_research/main.rs:162` 13; `crates/sim/tests/dragonfly/main.rs:345` 10; `crates/sim/tests/vehicle_deploy/main.rs:78` 6; `crates/sim/tests/carrier.rs:102` 5; `crates/sim/tests/colonists_research/main.rs:104` 5; `crates/sim/tests/mechanics_research/main.rs:123` 4; `crates/sim/tests/bunker/main.rs:136` 3; `crates/sim/tests/campus_research/mechanical_expertise.rs:218` 2.

## What M17-T2 and T2b left you
- **Green** (out of your list): T2's `carrier`, `vehicle_deploy`, `arsenal_research`; T2b's `riot_shield` (15), `warp_in`, `plasma_turret`, `skysling`, `slinger`, `psion`, `talon`, `observer` (its last edit, `observer.rs` about 122, never run) and `dragonfly` (14 of 15). Mostly doubling: warp-in and training durations (the `BUILDINGS` table's 640, 1280, 960; `FRAMES`, `LABS_FRAMES`), run bounds, loop bounds, attack gaps; per-tick speeds halved (the Talon's 11 to 5.5; the Dragonfly's `IDLE` 3.0, `MAX` 7.0, `ACCELERATION` 0.15, `REARM` 128, `LANDING` 32).
- **To check first**: your first command's run shows what is left; any test of a green module failing in it is yours to fix. T2b's calls not yet confirmed by a full run: in `riot_shield`, `target.rs`' two R presses kept one tick apart (14 and 15), `main.rs`' and `toggle.rs`' stride tables taken from a run after checking each cycle (a long step, then a short one), `toggle.rs`' shots a tick after double (9, 11, 13, 15).
- **`#[ignore]`d**: `dragonfly::separation::two_dragonflies_sent_to_one_point_end_48_su_apart` (`separation.rs` about 57: the pair ends 61.4 su apart after 60 s, not 48): the Director looks into it.
- **The script** `target/s/dbl.py FILE LINE[:i,j]` doubles the integer tokens of the lines given; grep the line numbers again after each edit.

## Goals, in this order (amend your commit after each module)
1. **Each module of your list green**, largest first.
2. **The checks**, once each at the end: your targets' whole run (`cargo test --workspace --test sim_gdo_colonists --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no test fails but those you `#[ignore]`d; your list's tests only, nothing else of these targets may change); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another phase of this switch re-times another target's tests in its own worktree, on the same switch: edit no file outside your targets. The goldens (`crates/sim/tests/golden/`, `sim_golden`) are a later phase's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit, the one your first command makes (amend it, never the switch's), its subject at the end `M17-T2: the GDO's and the Colonists' sim tests at 32 frames a second` (no `WIP`). Its message ends with:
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
