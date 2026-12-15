# Task M17-S1: DragMovement's ratio per second and the replay's rate, at 16 with no change in play (before the switch to 32)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Seed your build cache from an idle one built at master's code and build, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ae09f7252636614fd/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## Why
The simulation rate goes from 16 to 32 frames a second in a later phase. Before it, every timing is written so it holds at any rate, and the game plays exactly as today at 16. Two things still assume 16: DragMovement's drag ratio, and replays, which don't say what rate they were recorded at.

## The design (cite locations, never quote)
`core/scale.md > SimulationFrame` (FramesPerSecond: 16 becoming 32; old replays refused with a clear message, its wording ours) and `> Units in the design docs`; `systems/units.md > DragMovement`; `core/game_flow.md > Replays` (`> Load Replay`).

## The map
- **The rate**: `TICKS_PER_SECOND` (`crates/sim/src/units.rs:11`, 16) and its `const fn` helpers: `secs` (seconds to whole ticks), `per_sec` (a rate per second to per tick), `per_sec2` (per second² to per tick²). Every def, tunable and named timing is written through them, exact at 16 and at 32 (the rate is a power of two).
- **DragMovement** (`crates/sim/src/movement/drag.rs`, `Terms::of` about 97; `MovementAttrs::Drag` in `crates/sim/src/defs/units/movement_attrs.rs`): each tick `v ← v × (1 − DragRatio) + a`, so thrust and drag balance at `(Omni + Forward) / DragRatio`. The accelerations are per tick² through `per_sec2`, but `drag_ratio` is a bare share a tick: at 32 it would drag twice as hard a second and halve the top speed.
- **Replays**: `Replay` (`crates/sim/src/replay.rs` about 33: `scenario`, `inputs` one entry a tick, `checkpoints`, `info`; serde JSON, its later fields `#[serde(default)]`). The client records them and lists them (`crates/game/src/replay/`; the list is `core/game_flow.md > Load Replay`'s), its tests in `crates/game/tests/replay.rs`.

## Goal, in this order (amend the commit after each)
1. **DragMovement's ratio per second**: `drag_ratio` written through `per_sec` in every def and test def that has one (`grep -rn 'drag_ratio' crates | head -30`): 0.25 a tick is `per_sec(4.0)`. Its field doc says what it is: thrust and drag balance at (Omni + Forward) / DragRatio, so the top speed in su a second holds at any rate, and the decay of the velocity a second within a few percent. Then check every other field of `MovementAttrs`' variants: each speed, acceleration, turn rate or ratio written through a rate helper, or free of the rate (say which in your report).
2. **The rate in replays**: `Replay` records the rate it was played at; one without it was recorded at 16 (a serde default). Loading one of another rate is refused with a typed error naming both rates. The client's replay list shows such a replay as one this version can't play, with that reason in plain short words, and doesn't open it. At 16 every replay we have loads as before. Tests: in the sim, one saying 32 refused at 16, one without the field loaded, the field round-tripping; in the client, the list's entry for a refused replay.
3. **Docs**: `docs/architecture/` where DragMovement's ratio and the replay's format are described (`grep -rln -E 'drag_ratio|DragRatio|Replay' docs/architecture | head`): the ratio per second; the replay's rate and the refusal.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks): every test green, every golden unchanged (nothing in play changes at 16; a golden that moves is a fault: find why, don't re-record it);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
**M15-SM2** (infantry strides' goldens, the replay tests' recordings, the movement pages of `docs/architecture/`): keep out of `crates/sim/tests/golden/` and of those pages but DragMovement's section. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the drag defs and their docs, `replay.rs`, the client's replay list, their tests and the docs above.

## Commit
One commit, `M17-S1: DragMovement's ratio per second and the replay's rate`, amended as you go. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The rate itself** (it stays 16 here), **the maps' format** (another phase), **infantry strides**, **re-recording a golden**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the drag defs changed and the other movement fields (each helper or rate-free); the replays (the field, the refusal, the client's entry, the tests); the docs; the checks (each, green or not; the goldens unchanged); any gap.
