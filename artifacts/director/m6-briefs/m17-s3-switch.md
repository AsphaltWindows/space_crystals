# Task M17-S3: the simulation at 32 frames a second: the switch, and the list of every test and golden it moves (the third of M17-S's phases)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it (a write refused: check the path is inside it, then report at once if refused again). Seed your build cache from an idle one (built at master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aabbf374905659471/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame` (FramesPerSecond: 16 becoming 32; old replays refused with a clear message, the message the Director's) and `> Units in the design docs` (times in seconds, rates per second; a number a doc still gives in frames is at 16); `core/game_flow.md > Replays` (`> Load Replay`); `systems/units.md > DragMovement`; `systems/combat.md > AttackSpeed` (the minimums, times). After the switch every timing in seconds is unchanged: a 60 s research still takes 60 s.

## The map
- **The rate**: `TICKS_PER_SECOND` (`crates/sim/src/units.rs:11`, 16), with the `const fn` helpers beside it: `secs` (seconds to whole ticks, refusing at compile time a value that isn't a whole tick), `per_sec` (a rate per second to per tick), `per_sec2` (per second² to per tick²). Every def, tunable and named timing of the sim, the client and the computer players is written through them (exact at 16 and at 32: the rate is a power of two). Kept in ticks on purpose: `CHECKPOINT_INTERVAL` (`sim/src/replay.rs`), `AUTOSAVE_TICKS` (`game/src/replay/record.rs`), `KEEP_INTERVAL` (`game/src/replay/seek.rs`).
- **Done at 16 before you, each exact at 16 and at 32**: DragMovement's `drag_ratio` a rate per second through `per_sec` (`crates/sim/src/movement/drag.rs`); a replay records its rate (`Replay.ticks_per_second`; a file without it was recorded at 16; another rate refused with `ReplayError::Rate`, the client's list greying it); a map's Supply Delivery Station interval in seconds (`mapdef.rs`, format version 4; version 3 read at 16); the attack-speed minimums as times rounded to whole ticks, at least one (`tuning/combat.rs`, a rounding helper in `units.rs`); infantry's strides (`movement/stride.rs`: the cycle in seconds, the steps per tick from the distance covered).
- **Fixed point**: `pool::per_tick` (`crates/sim/src/pool.rs` about 39) goes through `per_sec` already; check its doc gives no 16.
- **The probe** (the switch tried on an older master): the build fails at one compile-time assert, `crates/sim/src/tuning/movement.rs:191` (`BUILTIN.give_up_ticks() == 104`, a count pinned at 16), and two test lines whose tick arithmetic overflows (`crates/sim/tests/riot_shield/toggle.rs:69`, `crates/sim/tests/riot_shield/main.rs:193`); then about 1500 tests fail, every golden among them.
- **Replays**: every golden (`crates/sim/tests/golden/*.json`) and the replay tests' recordings were recorded at 16: at 32 each is refused for its rate, as it should be. A later phase re-times their inputs and re-records them; don't touch them.

## Goal, in this order (amend the commit after each)
1. **The switch**: `TICKS_PER_SECOND` to 32. Build and fix what fails: the assert (write it so it holds at any rate, as the seconds it means), the two test lines (their arithmetic for any rate, nothing else in those tests). Then every other place outside the tests that still assumes 16 ticks a second: `grep -rnE '(/|\*) ?16(\.0)?\b|\b16(\.0)? ?(/|\*)' crates/sim/src crates/game/src crates/ai/src --include=*.rs` and doc comments giving ticks as seconds at 16 (`grep -rnE '16 (ticks|frames)|a sixteenth|ticks a second' crates/*/src docs/architecture`): each the rate (written through `TICKS_PER_SECOND`, `secs`, `per_sec`) or another 16 (left). `pool::per_tick`'s doc. The client's fixed clock follows the constant; check its interpolation and its game clock (`hud/results.rs`) assume no 16.
2. **The list for the next phases**: `cargo test --workspace --no-fail-fast` to the end, its output in `target/s3_full.txt`; every failing test, one a line as `<test target> <module path>::<test>`, in `target/s3_failures.txt`; commit neither (`target/` is never committed). Don't re-time any test or re-record any golden: the next phases do, from your list.
3. **Docs**: `docs/architecture/` where the rate or ticks as seconds at 16 appear (the grep above): the rate is 32 (DragMovement, the replays' rate and the maps' interval are documented already: check they give no 16 as the rate).

## Checks, once each at the end
- the full run of goal 2 (its failures expected: the tests written at 16 and every recording; any failure in the code you changed, or a panic outside a test's own assert: fix it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
**M21-D2** (the Arena's playtest guide, a client test and a QA script: `docs/playtest/`, `crates/game/tests/arena/`, `qa/menus/`) builds in its own worktree: edit none of those. **M18-R2** (round infantry) is paused on its own branch: edit none of its files. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the sim's, the client's and the computer players' code, the tests' build, `docs/architecture/`. Code merged since the probe (strides, pursuit braking, round infantry's first part, the Arena: `crates/sim/src/scenario/arena.rs`, `crates/sim/src/sim/arena.rs`, `crates/game/src/editor/arena/`) is covered by goal 1's greps.

## Commit
One commit, `M17-S3: the simulation at 32 frames a second: the switch`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Re-timing a test** (its ticks, its expectations) or **re-recording a golden**: the next phases'. **The start jitter** (after the switch, a phase of its own). **The computer players' behaviour.** **The design's numbers**: a def's value keeps its seconds.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the switch (each place fixed, each 16 left and why); the failing list (counts by test target and top-level module, and how many goldens); the docs; the checks (each, green or not); any gap.
