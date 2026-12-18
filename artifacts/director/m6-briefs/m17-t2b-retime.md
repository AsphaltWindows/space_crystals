# Task M17-T2b: the GDO's and the Colonists' sim tests at 32 frames a second, continued

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch and M17-T2's work in progress (four commits, applied as one), seed your build cache from its worktree (built at its code; its `target/s/dbl.py` below) and run the module it left half done, in the background:
`git cherry-pick 23c492b63 && git cherry-pick -n d046373b5..4455bc891 && git commit -q -m "WIP M17-T2: the GDO's and the Colonists' sim tests at 32 frames a second" && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac2d1121264218499/target target && cargo test --workspace --test sim_gdo_colonists riot_shield:: 2>&1 | grep -E '^test .* FAILED|^test result|panicked' -A3 | head -40`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`), so a test that checks a time checks the same seconds at 32.

## What you do
Your tests: the list `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m17t/T2b.txt` (162 tests, one a line: `<test target> <module path>::<test>`), the `sim_gdo_colonists` target (`crates/sim/tests/sim_gdo_colonists.rs`, each module a folder or file beside it). Each was written at 16 frames a second and fails at 32. Re-time each so it checks the same thing in the same seconds:
- **Ticks that mean time double**: `run_until(40)` becomes `run_until(80)`, `at(10, ..)` becomes `at(20, ..)`, an expected tick or a duration in ticks doubles. Where a test means seconds, write it through `secs(..)` or `TICKS_PER_SECOND` (`sc_sim::units`, beside `per_sec` and `per_sec2`), so it holds at any rate. A literal meaning one tick (the next tick, a tick later) stays 1.
- **Per-tick quantities**: a speed in su a tick halves, an acceleration in su a tick² quarters, an amount a tick halves; written per second (`per_sec`, `per_sec2`) they hold at any rate.
- **Expectations**: a duration doubles exactly; an arrival, a hit or a turn can land a tick either side of double (each step moves half as far). Check each new value from the rule the test checks, not by copying what the run prints. Never loosen a test to pass it: no tolerance wider than a tick, no assert dropped.
- **Amounts**: in a test that runs the sim, an amount (HP, damage, distance, a count of shots or units) that comes out ×1/2 means the test ran half as long: re-time the run (its `run_until`, `at`, step counts), never the amount. A script rewriting expected literals from a run's output is only for values that are themselves times or rates (a duration in ticks, a speed or an acceleration per tick), each rewrite checked.
- **Patterns**: where a module's tests share one pattern (a table of expected ticks, one helper's tick literals), re-time them together (a script over the file is fine), then run and check each.
- **Not timing**: a test that still fails once re-timed, for a reason other than its ticks (a unit that no longer arrives, another winner, a panic in the sim's or the client's code), stays as re-timed, gets `#[ignore = "fails at 32 frames a second: <what differs>"]`, and goes in your report. Never change the code under test.
- **Helpers**: a module's own helpers (its folder's `main.rs`, a `fn` beside its tests) are yours to re-time with it. The shared ones (`crates/sim/src/testing.rs` and `crates/sim/src/testing/`, the client's test harness) are not: a test needing one changed goes in your report.
Finish `riot_shield` first, then module by module, largest first: `warp_in` 14, `dragonfly` 13, `colonists_research` 11, `factory` 10, `warden` 9, `defense_system` 7, `campus_research` 6, `deploy` 6, `lancer` 6, `mechanics_research` 5, `talon` 5, `artillery_rig` 4, `colonists` 4, `conversion` 4, `mines` 4, `shield_battery` 4, `slinger` 4, `transporter` 4, `bunker` 3, `drone_operator` 3, `plasma_turret` 3, `psion` 3, `rocketman` 3, `deploy_gate` 2, `observer` 2, `skysling` 2, `demolisher` 1, `field_engineer` 1, `heavy_portal` 1, `labs_research` 1, `outpost` 1, `tech_buildings` 1. Panics in the first run by place: `crates/sim/tests/arsenal_research/main.rs:162` 13; `crates/sim/tests/dragonfly/main.rs:345` 10; `crates/sim/tests/vehicle_deploy/main.rs:78` 6; `crates/sim/tests/carrier.rs:102` 5; `crates/sim/tests/colonists_research/main.rs:104` 5; `crates/sim/tests/mechanics_research/main.rs:123` 4; `crates/sim/tests/bunker/main.rs:136` 3; `crates/sim/tests/campus_research/mechanical_expertise.rs:218` 2.

## What M17-T2 left you
- **Green**: `carrier`, `vehicle_deploy` (its `FRAMES` 96), `arsenal_research` (`L1_FRAMES` 1920; `done - 24` in `weapon_lines.rs`): 49 of the list, out of yours.
- **`riot_shield`, in progress** (its last edits committed, never run; 9 of its 15 failing before them): `main.rs`, `toggle.rs`, `orders_kept.rs` and `target.rs` re-timed (`T` now 12; speeds, strides, hit ticks, aim and cooldown doubled). Left or to recheck:
  - `main.rs` `a_raised_shield_halves_the_speed` (about 180 to 205): the stride table still at 16 (lowering at tick 24, `slow = 24 + T - 3`; each stride halved and repeated twice: a long step about 1.609375, a short one about 0.39 to 0.40, checked against a run);
  - `target.rs` `peacekeepers_mid_shot_r_then_r_again…` (30 to 90): not re-timed; as `toggle.rs`' `fighting_peacekeepers…` (orders at tick 2n+2, R at 14 and 16, hits at 8, 10, 12, 14, `up` and `T` doubled);
  - `target.rs` `raising_takes_no_attack…` (now `run_until(80)`), `toggle.rs` `the_type_switches_at_the_press`, `while_the_shield_goes_up_or_down…`, `fighting_peacekeepers…` (the fast-walk window 8 ticks, `3..=42`), `orders_kept.rs` `an_attack_behind_a_raised_shield…` (raises at 4 and 16, the hit expected at (7, 9.0): unverified), `main.rs` `raising_and_lowering…` (its later raise and lower moved to 40 and 42), `toggle.rs` `the_barracks_trains_the_peacekeeper` (waits to 224, raises at 225): each to check.
- **Its script** `target/s/dbl.py FILE LINE[:i,j]` doubles the integer tokens of the lines given (not floats, names or a bare `(0..6)`); line numbers move after each edit, so grep them again first.
- Nothing `#[ignore]`d; no shared helper needs a change so far.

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
