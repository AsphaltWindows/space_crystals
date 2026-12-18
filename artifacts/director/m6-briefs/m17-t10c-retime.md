# Task M17-T10c: the client's tests at 32 frames a second, the third part

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Take the switch and the work so far (five commits: the switch, the sim at 32 frames a second, so that every test written in ticks at 16 fails until re-timed; two test targets re-timed, not yours; the values the switch missed, converted; and M17-T10 and T10b's work in progress, the last, yours to amend), seed your build cache from T10b's worktree (it holds T10's notes, below) and build, in the background (T10b's last edits were never run):
`git cherry-pick 23c492b63 bca4da538 cace9ef9a 71c080a5e e7d7fa29b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3878d0e910c4f827/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^error' -A7 | head -40`
Once it builds, run your targets, in the background (this run is the truth; `--lib` runs the sim library's tests too: their failures are another agent's):
`cargo test --workspace --test game --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/first_run.txt; grep -c FAILED target/first_run.txt`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame`: the simulation runs at 32 frames a second, not 16. Every time in the design is in seconds and every rate per second (`> Units in the design docs`), so a test that checks a time checks the same seconds at 32.

## What you do
Your tests: those of the list `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/m17t/T10.txt` still failing in your first run (of 104 tests, one a line: `<test target> <module path>::<test>`), the client's `game` target (`crates/game/tests/`) and its unit tests (`crates/game/src/`, `#[cfg(test)]` modules). Each was written at 16 frames a second and fails at 32. The list was made before the missed values were converted: your first run is the truth (a test of the list now passing is done; a failing test not on it is yours too). Re-time each so it checks the same thing in the same seconds:
- **Ticks that mean time double**: `run_until(40)` becomes `run_until(80)`, `at(10, ..)` becomes `at(20, ..)`, an expected tick or a duration in ticks doubles. Where a test means seconds, write it through `secs(..)` or `TICKS_PER_SECOND` (`sc_sim::units`, beside `per_sec` and `per_sec2`), so it holds at any rate. A literal meaning one tick (the next tick, a tick later) stays 1.
- **Per-tick quantities**: a speed in su a tick halves, an acceleration in su a tick² quarters, an amount a tick halves; written per second (`per_sec`, `per_sec2`) they hold at any rate.
- **Expectations**: a duration doubles exactly; an arrival, a hit or a turn can land a tick either side of double (each step moves half as far). Check each new value from the rule the test checks, not by copying what the run prints. Never loosen a test to pass it: no tolerance wider than a tick, no assert dropped.
- **Amounts**: in a test that runs the sim, an amount (HP, damage, distance, a count of shots or units) that comes out ×1/2 means the test ran half as long: re-time the run (its `run_until`, `at`, step counts), never the amount. A script rewriting expected literals from a run's output is only for values that are themselves times or rates (a duration in ticks, a speed or an acceleration per tick), each rewrite checked.
- **Patterns**: where a module's tests share one pattern (a table of expected ticks, one helper's tick literals), re-time them together (a script over the file is fine), then run and check each.
- **Not timing**: a test that still fails once re-timed, for a reason other than its ticks (a unit that no longer arrives, another winner, a panic in the sim's or the client's code), stays as re-timed, gets `#[ignore = "fails at 32 frames a second: <what differs>"]`, and goes in your report. Never change the code under test.
- **Values the switch missed** are converted in your base (its fourth commit: the drone's battery, the Demolisher's ramp, the Pilgrim's paradrop, the approach planner's horizons, the stride's rollout, each through `secs`; and the un-sticking creep and the air push, kept at their rates a second). Should you find another def or constant still counting ticks at 16 (a bare number where the rest go through `secs`, `per_sec`), never re-time a test to it: `#[ignore = "fails at 32 frames a second: <the def or constant> still at 16"]`, and report it.
- **Helpers**: a module's own helpers (its folder's `main.rs`, a `fn` beside its tests) are yours to re-time with it. The shared ones (`crates/sim/src/testing.rs` and `crates/sim/src/testing/`, the client's test harness) are not: a test needing one changed goes in your report.
First the three edits never run, then the game target's seven (below); then goals 2 and 3. `target/mine_panics.txt` (T10's) has a line for each failing test of the list in T10's first run: module, test, panic place, message.

## What M17-T10 and T10b left you
- **Passing**: `commands`, and every test of the list in `crates/game/src/` (`hud`, `command_ui`, `combat_effects`, `patches_view`, `editor`) but three, edited after T10b's last run: `editor/ui/fields/tests.rs:134` (now 240), `hud/info_panel/activity/tests/armory.rs` (the training check at start + 31, the loop counting back to 80), `patches_view/tests.rs`'s `a_patch_shrinks_over_its_last_ticks` (`share(100, 1.0)`).
- **The game target** (`crates/game/tests/`): 24 of its 31 now pass; failing in T10b's last run:
  - `combat/main.rs:415`, `a_guards_laser_is_drawn_red`: the Agent's shot is not up at `spawned + 7`; `combat/main.rs:142`, `shots_hits_and_deaths_show_for_their_ticks`: no tracer at `first_shot` (`spawned + 5`), and the `guard_shot`, death and fraction checks under it unchecked. Derive each shot's tick from the Weapon's phases (Aim, Firing, Cooldown at 32: `systems/combat.md > AttackSpeed`) and the order's tick, never by trying ticks;
  - `client/visuals/objects.rs:165`, `a_kind_change_rebuilds_the_visual`: not complete after a loop of 640 ticks: find the change's time in its def; should it still count ticks at 16, the rule for values the switch missed;
  - `factions.rs:282`, `a_recorded_colonists_game_plays_back_with_its_factions`: 4 Drones, not 5, by `run_until(400)`: derive from the Drone's training time (320 ticks at 32);
  - `replay.rs:216`, `games_are_recorded_as_they_run_and_when_the_app_exits`: written at tick 160 reads 0: the autosave is every 10 s (`AUTOSAVE_TICKS`, 320 ticks now);
  - `replay.rs:413`, `leaving_the_fastest_pace_runs_no_burst_of_ticks`: 9 ticks in a frame against a limit of 5: find where the client caps a frame's ticks; a cap still counting ticks at 16 is a value the switch missed (the rule); else re-time the test's limit if it means a time;
  - `replay.rs:497`, `golden_games_play_back_in_the_client`: a golden, the goldens' phase's: leave it failing.
- **Guesses of T10b's to check against the rule**: the grenade's and the rocket's landing at + 10, the shield's regeneration at 0.125 a tick (`combat/main.rs:223`), the stride's values in `client/qa.rs`, the stasis at `at + 4`.
- Goals 2 and 3 not started.

## Goals, in this order (amend your one commit after each module: `git commit --amend`, never a new commit)
1. **Each module of your list green**, largest first.
2. **Names and messages** giving old values (a test's name such as `takes_960_frames`, an assert's message, a doc comment's ticks at 16), each matching its value: `grep -rnE '[0-9]+_(frames|ticks)|[0-9]+ (frames|ticks)'` over your modules, each hit checked.
3. **The checks**, once each at the end: your targets' whole run (`cargo test --workspace --test game --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`: no test fails but those you `#[ignore]`d; your list's tests only, nothing else of these targets may change); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Another phase of this switch re-times another target's tests in its own worktree, on the same switch: edit no file outside your targets. The goldens (`crates/sim/tests/golden/`, `sim_golden`) are a later phase's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
One commit of your own: your base's fifth, T10's (never amend the four under it), its subject `M17-T10: the client's tests at 32 frames a second` (drop `WIP ` once the checks are green), amended as you go (`git commit --amend`, never a new commit). Its message ends with:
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
