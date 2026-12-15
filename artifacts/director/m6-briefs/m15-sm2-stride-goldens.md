# Task M15-SM2: infantry walk in strides: prove and re-record the goldens strides move, the docs, the checks (finishing M15-SM)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick df35059ca && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a3f302350d2706732/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `df35059ca`, WIP; every test green but the goldens and the replays that play them)
- **The model**: infantry walk in strides (`MovementAttrs::Stride`, `crates/sim/src/movement/stride.rs`): each step the difference of the distance covered from the cycle's start, rounded to `STRIDE_STEP_GRAIN` (1/64 su); a Peacekeeper's steps 410, 409, 103, 102 sixty-fourths of a su (32 su a cycle of 8 ticks), a Guard's 8, 8, 2, 2 su; the phase `Mover::stride`, saved and hashed while not 0; TurnRate 1440°/s (90° a tick); the doorway walks; the speed changes (`augmentation/stats.rs`).
- **Two fixes strides needed**: a walker closes to contact before it steps aside, only on first meeting a blocker (`blocked_ticks` 0) and never following a unit that is only stepping aside (`World::resolve_for`'s `closes_first`, `crates/sim/src/movement/collide.rs`, set only for a StrideMovement unit); an idle friend on a tunnel's exit spot steps off it while the exit queue is held (`movement::clear_spot`, from `eject_next` in `sim/network/ejects.rs`), for every unit.
- **Before strides** every infantry def had `MovementAttrs::TurnRate { turn_rate: per_sec(16.0 * PI), acceleration: None, deceleration: None, max_speed }` (a constant speed, 180° a tick): `git show 4d5eee9e0:crates/sim/src/defs/syndicate/units/guard.rs`.
- **The tests**: the Director's gate on it: fmt, clippy and the seed sweep green, 4593 passed, 47 failed: the 44 goldens of `sim_golden` and the three replay tests below (`combat::projectiles::golden::golden_area_attacks_with_test_throwers`, `replay::golden_games_play_back_in_the_client`, `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash`). Tests that depend on two open design questions carry `Placeholder (Q0276)` or `Placeholder (Q0277)` marks: leave them as they are.

## Goal, in this order (amend the commit after each)
1. **Prove what moves, before you re-record anything.** A throwaway edit puts every stride walker back on its old movement at one place: `Object::movement_ref` (`crates/sim/src/augmentation/stats.rs`, about line 107) maps a def's `MovementAttrs::Stride { max_speed, .. }` to the `TurnRate` above before anything else reads it (into `slot`, then on through `augmented_movement`); a raw read of a def's movement that picks the stride (`grep -rn 'Stride' crates/sim/src --include=*.rs | grep -v defs/`) likewise. With it, every golden (`cargo test --workspace --test sim_golden`) and each replay test below must pass unchanged. The contact fix goes off with it (it keys on the stride). One that still moves: find why before re-recording anything; the exit's nudge (every unit) is the one other change a golden can see: a golden with a Tunnel's eject that moves for it is re-recorded with that cause named; anything else, report it. Don't bend the throwaway to make a golden pass. Then undo the throwaway by editing it back (`git diff HEAD` empty).
2. **Re-record only what moves** (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`), each golden with its cause (the infantry walking in it: which units, from which tick; or the exit's nudge). The replay tests a golden moves: `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash` (`crates/sim/tests/starting_exploration.rs`, about 270), `combat::projectiles::golden` and the client's `replay::golden_games_play_back_in_the_client` (`crates/game/tests/replay.rs`, about 488): find how each takes its recording (grep the test for its file and any `SC_BLESS`); a recorded hash in a test's source moves only with the proof above, its comment saying why.
3. **A second golden run**: every golden passes unchanged.
4. **Docs**: `docs/architecture/` where infantry movement, the movement models or the mover's saved fields are described (`grep -rln -E 'TurnRate|MovementModel|constant speed|Mover' docs/architecture | head`): what strides are now (the step from the cycle's start, the grain, the phase saved and hashed, speed changes shortening the cycle, the turn walked as a curve), citing the design's locations, never quoting them; `crates/sim/src/movement/stride.rs`' module doc likewise if it lacks any of these.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks; the seed sweep is in it);
- `cargo test --workspace --test sim_golden` once more (a golden passes unchanged on a second run);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations` (a citation it rejects names a heading that doesn't exist: fix the citation, never the test);
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
Nothing of the Director's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the goldens, the replays' recordings, `docs/architecture/` and the doc comments.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-SM1: infantry walk in strides`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The movement** (a golden that moves is re-recorded with its cause, never "fixed" in the code; a fault you find goes in your report), **the tests' expectations** (the earlier phases set them), **the rate**, **the start jitter**, **the client's code**, **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: the proof (the goldens and replays passing with the throwaway, or what still moved and why); the goldens re-recorded (how many; a line for any whose cause isn't infantry walking); the replay tests; the docs; the checks (each, green or not); any gap.
