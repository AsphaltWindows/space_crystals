# Task M15-SM1d: infantry walk in strides: exact steps, three suspect failures, the tests strides move (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Three earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 69a0a4d15 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-aca7c3265bbbeb85c/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `69a0a4d15`, WIP; it builds; formatted)
- **The model**: `MovementAttrs::Stride` and `StridePattern { shares: [f32; 8], parts: u8 }` (`crates/sim/src/defs/units/movement_attrs.rs`; `stride_peak()` above `max_speed`), its def check (`ruleset/check.rs`, `stride_pattern()`); `MovementModel::Stride` on the Light and Heavy infantry bases; `Mover::stride` saved and hashed (tag 19); `crates/sim/src/movement/stride.rs` (`Stride::of`, `Stride::step`, `covered`, `take`, `walks_curve`) used by `movement/follow.rs` `follow` and the doorway walks (`movement/doorway.rs`); the speed changes (`augmentation/stats.rs`); 16 defs; `Placeholder (Q0275)` on `yielding::sidestep` and `separate::step`.
- **Fixed**: invariant I3 allows a walker's longest step (`testing/invariants.rs` and the copy in `tests/robustness.rs`); the U-turn (`follow.rs` about 269: the goal-near projection only when the goal is within this tick's step, a step under 1e-3 su none); `raw_reads`' allowances; `tests/turns.rs` at 90° a tick; the client's two test expectations (`src/data/tests.rs`, `tests/tuning.rs`).
- **Green**: the 8 tests of `tests/stride.rs`, the 2 lib tests, the check's test, Urgency's (`with_urgency_a_buffed_guard_plays_its_stride_a_fifth_faster`, `tests/null_chamber/buff.rs`).
- **The last full run**: 111 failures (`target/sm1c_failures.txt` in the earlier worktree: copy it in; its panics in `target/sm1c_panics.txt`), 44 of them goldens.

## Goal, in this order (amend the commit after each)
1. **Exact steps** (the Director's decision): a step is the difference of the distance covered from the cycle's start, before and after this tick's share of the cycle, each rounded to 1/64 su (`covered`, `Stride::step`; across a cycle's end, the rest of this cycle and the start of the next). So every step is a multiple of 1/64 su, a walk along an axis from a whole-numbered point stays exact in `f32`, and a cycle covers exactly MaxSpeed × StrideCycle. Tests compare steps within 1/64 su. Then the contact-step test (`tests/stride.rs`) at its full scope again, not only the first contact step, if exact contact now holds.
2. **Three suspect failures** (find why before touching them): `oriented::soak` (10 Hands of Heaven's moves fail), `movement_collision::passing` (two Peacekeepers meeting in a corridor no longer pass), `reach_inset`'s give-up-the-chase tests (can't get into range). Each: a fault in strides (fix the code), or an expectation strides legitimately change (move it, saying why). Report each.
3. **The tests strides move** (about 65): work through the failures' list; a test that pinned the constant speed (an arrival tick, a distance at a tick, a step's length, a trip's time): move its expectation to what the stride gives, checked by hand from the default stride (a Peacekeeper's cycle 32 su in 8 ticks, its steps about 6.4, 6.4, 1.6, 1.6 su; a Guard's 40 su, about 8, 8, 2, 2 su), and its doc comment to say so. A failure strides don't explain is a fault: report it, don't bend it. Among them `unit_moves` (its straight move rewritten by hand, not yet run), `behaviours_*`, `combat_phases`, `sludge`, `riot_shield`, `research`, `augmentation::stats`, the gathering trips (`recruit_gathering`, `agent_gathering`), `production`, `tunnel_network`, `popup`, `path_knowledge`, `defense_system`, `factory::raptor`, `client::qa` (`crates/game/tests`), `mirage`, `prayer_mobile`.
4. **The goldens**: don't run or record them (the next phase proves and re-records them); the replay tests that fail only because a golden moved (`combat::projectiles::golden`, the client's `replay::golden_games_play_back_in_the_client`, `starting_exploration`'s replay): list them.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end: every failure left a golden or a replay that plays one (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (the new placeholder marks join the list; commit the list).

## Running beside you
**M16-B1b** or its finisher (the client's sprite drawing: `crates/game/`). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the sim (`crates/sim/`), its tests and `docs/architecture/`. Keep out of `crates/game/src/` but for the placeholders' list.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-SM1: infantry walk in strides`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Vehicles' and aircraft's movement**, **the Mech's** (TurnRate kept), **the start jitter** (after the rate's switch), **the rate**, **re-recording a golden**, **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the exact steps; the three suspect failures (each: why, what you did); the tests strides moved (each, why); the replay tests a golden moves; the checks (each, green or not); any gap.
