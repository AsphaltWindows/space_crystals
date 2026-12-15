# Task M15-SM1c: infantry walk in strides: build it, the tests green, the goldens listed (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Two earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at the first phase's code, close to it) and build, in the background:
`git cherry-pick f06f6bf0e && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a04bd2876e15b2f62/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `f06f6bf0e`, WIP; **the second phase's edits were never compiled**)
- **The model** (first phase, built): `MovementAttrs::Stride` (`crates/sim/src/defs/units/movement_attrs.rs`), `MovementModel::Stride` on the Light and Heavy infantry bases (`defs/units/bases.rs`; the Mech on TurnRate); `Mover::stride` saved and hashed (tag 19, `mover/hash.rs`), 0 in `movement::stand` and `Mover::stop`; `crates/sim/src/movement/stride.rs` (`Stride::of`, `Stride::step`, `covered`, `walks_curve`) wired into `movement/follow.rs` `follow` (about 187); the speed changes in `augmentation/stats.rs` (`faster`, `slower`, `quicker_stride`); 16 defs on Stride.
- **Unbuilt** (second phase):
  - the comments on turning (`rocketman.rs`, `field_engineer.rs`, `drone_operator.rs`, the Guard's test), a StrideMovement bullet in `docs/architecture/movement-and-collision.md` (about 207);
  - `StridePattern { shares: [f32; 8], parts: u8 }` (`new`, `shares()`, serde as a plain list), `MAX_STRIDE_PARTS = 8` (`movement_attrs.rs`, about 162; exported from `defs.rs` and `units.rs`); the check `stride_pattern()` in `ruleset/check.rs`, called from `def_bounds`; its test `a_stride_pattern_has_parts_with_positive_shares_adding_up_to_1` (end of `ruleset/check/tests.rs`; a share of 0 may be caught first by the sign check);
  - `stride::take(movement, mover)` (`movement/stride.rs`), used by `follow` and by `doorway::leave` (about 85, after the turn check) and `emerge` (about 221). A stride walker released into a doorway stands, so it turns in place before its first step: as the design has it (standing still, it turns in place; its stride starts at its first step);
  - `Placeholder (Q0275)` on `yielding::sidestep` and `separate::step`;
  - the new tests: `crates/sim/tests/stride.rs` (registered in `sim_movement.rs`; `unit_moves.rs`' helpers made `pub(crate)`): the rhythm, the trimmed stop, the U-turn loop, the blocked step, attacking mid-stride, the save, the contact step, the Barracks doorway; lib tests `a_six_part_stride_walks_its_six_parts` and `the_mech_steps_its_max_speed_every_tick` (end of `src/movement/tests.rs`). Never run: its contact-step detection and its attack-in-range setup are the likeliest to be wrong.

## Goal, in this order (amend the commit after each)
1. **Build**: fix what fails to compile; `cargo fmt --all`.
2. **The new tests green**: `cargo test --workspace --test sim_movement stride`, the two lib tests, the check's test. A new test that fails: work its expectation out by hand from the design's numbers (the Peacekeeper's MaxSpeed and the default stride: steps 6.4, 6.4, 1.6, 1.6 su a tick, 32 su every 8 ticks); fix the test where its setup or its arithmetic is wrong, the code where the code is.
3. **Urgency**, beside `with_urgency_a_buffed_guard_moves_a_fifth_faster_for_the_buff` (`tests/null_chamber/buff.rs`, sim_syndicate): `buffed_guard_with(&[Tech::Urgency])`, a Move order (`t.at(tick, P1, order(&[guard], OrderKind::Move(Target::Point(..))))`): its phase advancing 0.15 a tick, 40 su a cycle.
4. **The tests strides move**: `cargo test --workspace --no-fail-fast` to the end, its failures written to `target/sm1c_failures.txt`. A test that pinned the constant speed (an arrival tick, a distance at a tick, a step's length; say `unit_moves::a_straight_move_takes_ceil_distance_over_speed_ticks`): move its expectation to what the stride gives, checked by hand (the steps' sum), and its doc comment to say so. A failure strides don't explain is a fault: report it, don't bend it.
5. **The goldens**: run them (`cargo test --workspace --test sim_golden`) and **list which move**, with the first differing tick of each and whether an infantry unit is moving there; **don't re-record them** (the next phase proves and re-records them).

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end, the goldens aside (first among the checks);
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
At most 10 lines: what failed to build and what you fixed; the new tests (each, green or not, what you fixed); the tests strides moved (each, why); the goldens that move (each, its first differing tick, an infantry unit moving there or not); the checks (each, green or not); any gap.
