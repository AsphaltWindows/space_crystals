# Task M15-SM1h: infantry walk in strides: the Raptor, the client QA, the lib and straight-move tests (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Eight earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from an earlier phase's worktree (built at its share of the code) and build, in the background:
`git cherry-pick 4a2dd55b3 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a6cdb1bdd59dd7a1e/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `4a2dd55b3`, WIP; the two earlier phases' work combined, each half built)
- **The model**: `MovementAttrs::Stride`, `StridePattern` and its check; `MovementModel::Stride` on the Light and Heavy infantry bases; `Mover::stride` saved and hashed; `crates/sim/src/movement/stride.rs` (`Stride::step`, `Stride::reached`: a step is the difference of the distance covered from the cycle's start, each rounded to `STRIDE_STEP_GRAIN`, 1/64 su), used by `follow` and the doorway walks; the speed changes; 16 defs; `Placeholder (Q0275)` on the two idle moves.
- **The exact steps**: a Peacekeeper's 6.40625, 6.390625, 1.609375, 1.59375 su (32 su a cycle of 8 ticks); a Guard's 8, 8, 2, 2 su. Invariant I3 allows them.
- **`TestSim::face`** (`crates/sim/src/testing.rs`): turns a unit before a test starts. A unit spawns facing east; one sent west walks its turn as a small loop (question Q0276 is open; as built, a walker sets off by walking the curve from its first frame).
- **Green**: `tests/stride.rs`, Urgency's, `oriented::soak`, `movement_collision::passing`, `reach_inset`, `behaviours_attack`, `behaviours_patrol`, `behaviours_idle`, `a_patrol_cycles`, `augmentation::raw_reads`, `combat_phases`, `attack_behind_friends`, `attack_move_own_movement`, `recruit_gathering`, `agent_gathering::trips`, `agent_supplies::station`, `production`, `research`, `riot_shield`, `defense_system`, `sludge`, `augmentation`, `design_citations`, `agent_gathering`, `popup`, `cults_construction::footprint`, `holding::entering`, `pilgrim_entity`, `prayer_mobile::inspire`, `tunnel_network::crowds::units_come_out...`.
- **`Placeholder (Q0277)` marks** on the Recruit's checks that strides take below the design's figures (`recruit_gathering/trips.rs`, `crowds.rs`; question Q0277 open).
- **The first full run's failures**: `target/d1_failures.txt` and its messages `target/d1_full.txt` (in your seeded cache: older than the fixes above).

## Goal, in this order (amend the commit after each)
1. **`factory::raptor`** (`crates/sim/tests/factory/raptor.rs`): `it_hits_a_running_peacekeeper_from_range_6_every_32_frames` (about 137: the hits are now 49, 80, 113, 144; the launch-gap check after them, never reached before, fails at 381.3 su at tick 7: find what it pins and what the Peacekeeper's strides give, by hand from its steps); `its_turret_holds_its_target_while_the_hull_drives_and_turns_under_it` (about 226: its start speed moved; a later turret-hold check fails: find why). The rule they test (a turreted vehicle chasing a target) is not yours to change.
2. **`client::qa`**: `cargo test --workspace --test game client::qa` (`crates/game/tests/client/qa.rs` about 95: its assert takes any one of the Peacekeeper's four step lengths; never run).
3. **`recruit_gathering`**: `cargo test --workspace --test sim_economy recruit_gathering::`, not run since its placeholder marks.
4. **The rest of your share**: the lib tests `movement::tests` (`crates/sim/src/movement/tests.rs`), `orders::tests::scan`, `combat::phases::tail_disjointed` (`cargo test --workspace --lib <name>`); `unit_moves` (2: the first step is now 106.40625; queued moves take 249 ticks where it expects 251). Their messages are in `target/d1_full.txt`.
   - **Facing**: where a test's point isn't the turn, face its units toward their goal first (`TestSim::face`), so it holds whichever way Q0276 goes.
   - **Each failure**: a test that pinned the constant speed: move its expectation to what the exact steps give, checked by hand, and its doc comment to say so. A failure strides don't explain is a fault: report it, don't bend it.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks): every failure left a golden, a replay that plays one, or the other finisher's share; list any other;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (the new placeholder marks join the list; commit the list).

## Running beside you
**M15-SM1g** (how a walker meets a blocker: `crates/sim/src/movement/` but its `tests.rs`, `tests/stride.rs`, `tunnel_network`, `conversion`, `target_lost`). Its fix changes a walker's step into a blocker: a test of yours that meets one may move again when the Director merges. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the files of your share and `docs/playtest/placeholders.md`.

## Commit
The cherry-picked commit is yours: amend it; keep `WIP ` in its subject. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Vehicles' and aircraft's movement**, **the Mech's** (TurnRate kept), **the start jitter** (after the rate's switch), **the rate**, **re-recording a golden**, **the client's code** (its test `client::qa` is yours), **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines: the Raptor's two tests (the cause, what you did, green or not); `client::qa`; `recruit_gathering`; the lib tests and `unit_moves` (each: why it moved, what you did, green or not); any fault; the checks (each, green or not).
