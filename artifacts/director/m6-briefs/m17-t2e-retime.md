# Task M17-T2e: the GDO's and the Colonists' sim tests at 32 frames a second, finished

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch and the work in progress of M17-T2 to T2d (one commit), seed your build cache from T2d's worktree (built at its code; its `target/s/dbl.py` below) and run your target whole, in the background:
`git cherry-pick 23c492b63 73e10bd48 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a71d869bda142260a/target target && cargo test --workspace --test sim_gdo_colonists --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`), so a test that checks a time checks the same seconds at 32.

## What you do
Your tests: the list `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m17t/T2d.txt` (64 tests, one a line: `<test target> <module path>::<test>`), the `sim_gdo_colonists` target (`crates/sim/tests/sim_gdo_colonists.rs`, each module a folder or file beside it). Each was written at 16 frames a second and fails at 32. Re-time each so it checks the same thing in the same seconds:
- **Ticks that mean time double**: `run_until(40)` becomes `run_until(80)`, `at(10, ..)` becomes `at(20, ..)`, an expected tick or a duration in ticks doubles. Where a test means seconds, write it through `secs(..)` or `TICKS_PER_SECOND` (`sc_sim::units`, beside `per_sec` and `per_sec2`), so it holds at any rate. A literal meaning one tick (the next tick, a tick later) stays 1.
- **Per-tick quantities**: a speed in su a tick halves, an acceleration in su a tick² quarters, an amount a tick halves; written per second (`per_sec`, `per_sec2`) they hold at any rate.
- **Expectations**: a duration doubles exactly; an arrival, a hit or a turn can land a tick either side of double (each step moves half as far). Check each new value from the rule the test checks, not by copying what the run prints. Never loosen a test to pass it: no tolerance wider than a tick, no assert dropped.
- **Amounts**: in a test that runs the sim, an amount (HP, damage, distance, a count of shots or units) that comes out ×1/2 means the test ran half as long: re-time the run (its `run_until`, `at`, step counts), never the amount. A script rewriting expected literals from a run's output is only for values that are themselves times or rates (a duration in ticks, a speed or an acceleration per tick), each rewrite checked.
- **Patterns**: where a module's tests share one pattern (a table of expected ticks, one helper's tick literals), re-time them together (a script over the file is fine), then run and check each.
- **Not timing**: a test that still fails once re-timed, for a reason other than its ticks (a unit that no longer arrives, another winner, a panic in the sim's or the client's code), stays as re-timed, gets `#[ignore = "fails at 32 frames a second: <what differs>"]`, and goes in your report. Never change the code under test.
- **Helpers**: a module's own helpers (its folder's `main.rs`, a `fn` beside its tests) are yours to re-time with it. The shared ones (`crates/sim/src/testing.rs` and `crates/sim/src/testing/`, the client's test harness) are not: a test needing one changed goes in your report.
Your first run lists what is left: every failing test of the target is yours (each was on the list; the modules re-timed since the last run may need a fix), then the three modules not started (below).

## What M17-T2 to T2d left you
- **Confirmed green in a run**: T2 to T2c's modules (`carrier`, `vehicle_deploy`, `arsenal_research`, `riot_shield`, `warp_in`, `plasma_turret`, `skysling`, `slinger`, `psion`, `talon`, `observer`, `dragonfly`, `colonists_research`, `factory`, `warden`, `defense_system`) and T2d's `deploy`, `lancer`, `artillery_rig`, `bunker` and `colonists` (each but one test).
- **Edited by T2d after its last run** (your first run checks them): `bunker::garrison::four_peacekeepers_side_by_side_ordered_in_together_all_go_in` (walks 136, 136, 144, 312; 48 ticks a unit ahead, a grace of 4 + 4); `colonists::a_drone_accelerates…` (steps 0.3 and 0.5775, speed 3.96 to 4.0, from the drag rule, k 0.925); `mechanics_research` (`L1_FRAMES` `secs(60.0)`, the minelaying stop 16); `conversion` (`main.rs`, `mid_attack.rs`, `target.rs`); `demolisher.rs`; `heavy_portal.rs`; `drone_operator` (`DRONE_FRAMES`, `FRAMES` 320); `field_engineer` (320 ticks, rate 1.875, 80 and 40 ticks to restore); `labs_research` (`ONE_OFF_FRAMES`); `mines` (`lay.rs`, `trigger.rs`: the fuse 16, arrivals [159, 319, 479]); `tech_buildings.rs`; `outpost/train.rs` (959); `shield_battery.rs` (overcharge 640, regeneration over 8 ticks, stasis 256 frames at 2201).
- **Not started**: `rocketman` (`bursts.rs:69`, `min_range.rs:89`, `prerequisites.rs:154`: training 112 frames, now 224), `transporter.rs` (4: training, a delay of 16 now 32, two transporters; about lines 93, 163, 197, 257), `deploy_gate` (`pending.rs:133`'s bound; `fuzz.rs:175` expects a progress total of 48, now 96).
- **To review**: `factory/raptor.rs`' first-launch speed (0.75 su a tick) and hit ticks [91, 154, 219, 283, 347, 411] were taken from a run: derive each from the rule (the launch's speed and acceleration a tick at 32; each hit 77 or 78 ticks after its launch) and keep it only if the rule gives it.
- **`#[ignore]`d for the Director**: `dragonfly::separation::two_dragonflies_sent_to_one_point_end_48_su_apart`, `factory/parking.rs`' `five_raptors_and_five_twisters_park_round_the_default_rally_point`.
- **Names and messages**: renamed so far: `its_top_speed_is_5_su_a_frame`, `a_drone_accelerates_to_four_space_units_a_frame`, `advanced_minelaying_…by_16_ticks`, `shield_battery`'s `_960_frames`, `_640_frames`, `_256_frames`, `artillery_rig`'s `_960_frames`. Left: `lancer`'s `_240_frames` (480), `demolisher`'s `_560_`, `heavy_portal`'s docs, `conversion`'s `_four_ticks_`, `drone_operator`, `transporter` and any other name or message giving an old value (`grep -rnE '[0-9]+_(frames|ticks)|[0-9]+ (frames|ticks)' ` over your target's files, then check each against its value).
- **The script** `target/s/dbl.py FILE LINE[:i,j]` doubles the integer tokens of the lines given; grep the line numbers again after each edit.

## Goals, in this order (amend your commit after each module)
1. **Each module of your list green**, largest first.
2. **Names and messages** giving old values (test names such as `takes_960_frames`, assert messages), each matching its value.
3. **The checks**, once each at the end: your targets' whole run (`cargo test --workspace --test sim_gdo_colonists --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no test fails but those you `#[ignore]`d; your list's tests only, nothing else of these targets may change); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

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
