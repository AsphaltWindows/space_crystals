# Task M17-U1: times in seconds: the helpers, the sim's tunables and constants, the computer players' timings

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Then read `/home/iv/dev/space_crystals/artifacts/director/m17-plan.md` (the inventory and the approach: it is your map). Don't read `ARCHITECTURE.md`, the plans or other briefs. Read only the lines each edit needs (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; make repetitive edits with a short script (python, an exact old/new per value, asserting each matches once) rather than one tool call per value; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`). One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one (built at nearly master's code) and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aa8f2784fade9ae73/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The simulation will later run at 32 frames a second instead of 16 (the user's decision). Before that switch, every time in the game is to be written in seconds (durations), per second (speeds, rates) and per second squared (accelerations), converted to ticks at the current rate by one set of helpers, so that the switch changes one constant and the values follow. **At 16, nothing changes: every value converts to the very number it has today**, every test and every recorded game (golden) passes unchanged. A golden that moves means a value changed: find it, don't re-bless.

## Goal, in this order (commit after the first passing step, amend after each)
1. **The helpers**, `const fn` in `crates/sim/src/units.rs` (the existing `seconds()` and `TICKS_PER_SECOND` stay; `pool::per_tick` stays where it is), each documented with its unit and citing `core/scale.md > SimulationFrame > FramesPerSecond`:
   - a duration in seconds to whole ticks, which **panics** (at compile time when used in a `const`) on a value that isn't a whole number of ticks at the current rate (compare the product with its truncation; no rounding);
   - a rate per second to per tick (÷ the rate), a rate per second squared to per tick squared (÷ the rate²), for `f32` speeds, accelerations and turn rates (division by a power of two is exact in `f32`, so the values stay bit-identical);
   - unit tests: exact values at 16 (0.25 s is 4 ticks, 80 su a second is 5 su a tick, 32 su a second² is 0.125 su a tick²), and the duration helper refusing 0.1 s (`#[should_panic]`).
2. **The sim's tunables** (`crates/sim/src/tuning/*.rs`, the `tunables!` structs): every time-based default written in seconds through the helpers (`avoid_commit_ticks: secs(1.0)` for 16 ticks), every speed or acceleration per second; the field names and types stay (a save or a tuning file still holds ticks). If the macro stringifies a default for a generated doc, regenerate that doc (find how: `grep -rn UPDATE_DOCS crates/sim/tests | head -3`).
3. **The sim's own timing constants** outside the defs (the inventory's named consts: `tunnels.rs` `DECAY_TICKS`, `deploy.rs` `DEPLOYMENT_FRAMES`, `supply_run.rs`'s `flight / 16`, and the other tick literals in `crates/sim/src/` outside `defs/`): in seconds through the helpers, or `TICKS_PER_SECOND` where a value is a rate. **Not** the replay and save intervals (`CHECKPOINT_INTERVAL` and the client's): they stay tick counts. Not `crates/sim/src/defs/` (the next phases).
4. **The computer players' timings** (`crates/ai/src/tuning.rs`, 12 consts): in seconds through the helpers.
5. **Docs:** `docs/tuning.md` and `docs/architecture/` where times and the tick rate are described (`grep -rln -E 'TICKS_PER_SECOND|ticks per second|per tick' docs/architecture docs/tuning.md`): the helpers, and that a time is written in seconds. Cite design locations; never quote them.

A value that isn't a whole number of ticks at 16 can't be written in seconds exactly: leave it in ticks with a one-line comment naming why, and list it in your report.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (every golden unchanged; the seed sweep is in it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
- **M12-C2b**, Refract in the client's checks (`crates/game` only: the panels, `fog/sight.rs`, `object_render`, `combat_effects/shimmers.rs`, the playtest docs).
- The Director's merge gates, one build at a time beside you.

## Commit
One commit, `M17-U1: times in seconds: the helpers, the sim's tunables and constants, the computer players' timings`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, marked WIP, and report what is left, as a map for the next agent.

## Don't
- **The defs** (`crates/sim/src/defs/`), **the client** (`crates/game/`), **the tests' tick literals** (they hold at 16), **the rate itself** (`TICKS_PER_SECOND` stays 16), **any golden** (none may move).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the helpers (names, signatures); the tunables (how many converted, any left in ticks and why); the constants; the computer players'; the docs; the checks (each, green or not; the goldens unchanged).
