# Task M15-SM2c: infantry walk in strides: the docs, the client's replay test, the checks (finishing M15-SM)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from the earlier phase's worktree (built at its code) and build, in the background:
`git cherry-pick 1f0a1fb92 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3015c488043e8ada/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `1f0a1fb92`, the earlier phases' work combined)
- **Strides**: infantry walk in strides (`MovementAttrs::Stride`, `crates/sim/src/movement/stride.rs`): each step the difference of the distance covered from the cycle's start, rounded to `STRIDE_STEP_GRAIN` (1/64 su); the phase `Mover::stride`, saved and hashed while not 0; TurnRate 1440°/s (90° a tick); the doorway walks; speed changes shorten or lengthen the cycle, the steps kept (`augmentation/stats.rs`); the turn walked as a curve. A walker closes to contact before it steps aside, on first meeting a blocker only and never following a unit that is only stepping aside (`World::resolve_for`'s `closes_first`, `movement/collide.rs`); an idle friend on a tunnel's exit spot steps off it (`movement::clear_spot`, for every unit).
- **Proved and blessed**: with a throwaway putting every walker on its old movement, every golden and replay test passed unchanged; without it, every golden blessed (scenarios moved where strides moved a timing, each with its reason) and passing on a second run; `combat::projectiles::golden`'s recording blessed; `starting_exploration::an_old_replay...` passing unchanged.
- **Not yet run with every golden blessed**: the client's `replay::golden_games_play_back_in_the_client` (`crates/game/tests/replay.rs` about 488; it stops at the first golden that fails).

## Goal, in this order (amend the commit after each)
1. **The client's replay test**: `cargo test --workspace --test game golden_games_play_back`: every golden plays back in the client. One that fails: find why; a golden the client plays differently from the sim is a fault: report it, don't bless around it.
2. **Docs**: **Docs**: `docs/architecture/` where infantry movement, the movement models or the mover's saved fields are described (`grep -rln -E 'TurnRate|MovementModel|constant speed|Mover' docs/architecture | head`): what strides are now (the step from the cycle's start, the grain, the phase saved and hashed, speed changes shortening the cycle, the turn walked as a curve), citing the design's locations, never quoting them; `crates/sim/src/movement/stride.rs`' module doc likewise if it lacks any of these.
3. **The subject** stays `M15-SM1: infantry walk in strides`.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks; every test green, the seed sweep in it);
- `cargo test --workspace --test sim_golden` once more (every golden passes unchanged);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist: fix the citation, never the test);
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
**M17-S2** (a map's delivery interval in seconds, on master's code: `mapdef.rs`, the map files, the map format's docs). The Art Director's session commits its own files to master. Yours is `docs/architecture/`'s movement pages, `stride.rs`' module doc and the client's replay test's outcome.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-SM1: infantry walk in strides`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The movement**, **a golden or a test's expectations** (the earlier phases set them; a fault you find goes in your report), **the rate**, **the start jitter**, **the client's code**, **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 6 lines: the client's replay test (every golden played back, or which failed and why); the docs (each file, what it says now); the checks (each, green or not); any gap.
