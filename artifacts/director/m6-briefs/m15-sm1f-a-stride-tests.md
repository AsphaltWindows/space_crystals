# Task M15-SM1f-A: infantry walk in strides: the suspect failures and the unrun edits (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Six earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from an earlier phase's worktree (built at its share of the code) and build, in the background:
`git cherry-pick cddd04639 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a8edfa27168243341/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `cddd04639`, WIP; the two earlier phases' work combined, each half built)
- **The model**: `MovementAttrs::Stride`, `StridePattern` and its check; `MovementModel::Stride` on the Light and Heavy infantry bases; `Mover::stride` saved and hashed; `crates/sim/src/movement/stride.rs` (`Stride::step`, `Stride::reached`: a step is the difference of the distance covered from the cycle's start, each rounded to `STRIDE_STEP_GRAIN`, 1/64 su), used by `follow` and the doorway walks; the speed changes; 16 defs; `Placeholder (Q0275)` on the two idle moves.
- **The exact steps**: a Peacekeeper's 6.40625, 6.390625, 1.609375, 1.59375 su (32 su a cycle of 8 ticks); a Guard's 8, 8, 2, 2 su. Invariant I3 allows them.
- **`TestSim::face`** (`crates/sim/src/testing.rs`): turns a unit before a test starts. A unit spawns facing east; one sent west walks its turn as a small loop (question Q0276 is open; as built, a walker sets off by walking the curve from its first frame).
- **Green**: `tests/stride.rs`, Urgency's, `oriented::soak`, `movement_collision::passing`, `reach_inset`, `behaviours_attack`, `behaviours_patrol`, `behaviours_idle`, `a_patrol_cycles`, `augmentation::raw_reads`, `combat_phases`, `attack_behind_friends`, `attack_move_own_movement`, `recruit_gathering`, `agent_gathering::trips`, `agent_supplies::station`, `production`, `research`.
- **The first full run's failures**: `target/d1_failures.txt` and its messages `target/d1_full.txt` (in your seeded cache: older than the fixes above).

## Goal, in this order (amend the commit after each)
1. **Run the earlier phase's unrun edits by name**: `cargo test --workspace --test sim_gdo_colonists -- riot_shield defense_system`, `--test sim_syndicate sludge`, `--test sim_cults augmentation::stats`, `--lib six_part_stride`, `--test sim_game design_citations`. A failure: fix the expectation if strides explain it, else report it.
2. **`target_lost`** (`crates/sim/tests/target_lost.rs`, about 355; the earlier phase's finding: Peacekeeper 3 stops about 1.6 su short of Peacekeeper 2 and slides north, each diagonal step counting as progress in `movement/follow.rs` about 431, so `blocked_ticks` never reaches the jam and no detour is planned). Find the cause before changing anything, comparing with a throwaway that puts walkers back on their old movement: in `Object::movement_ref` (`crates/sim/src/augmentation/stats.rs`, about 107), a def's `MovementAttrs::Stride { max_speed, .. }` read as `MovementAttrs::TurnRate { turn_rate: per_sec(16.0 * PI), acceleration: None, deceleration: None, max_speed }` (every infantry def's movement before strides): where Peacekeeper 3 stopped and how `blocked_ticks` counted then, and what differs now. The design: `systems/units.md > UnitCollision > Collision Response` (the blocked part of a step is dropped: the unit stops at contact), `> Ground Collision` (moving units steer around blockers, stepping aside on contact), `> StrideMovement > Rules` (Collisions). Then:
   - **a cause in strides** (say, a short step taken as progress, or a step not carried up to contact): fix it in `crates/sim/src/`, small, keeping to those sections; name it in your report;
   - **a cause older than strides** (the old movement does the same once in the new positions): don't fix it; report it with its diagnosis; keep the test's point with a scene that avoids it only if the point survives, else leave it failing.
   Undo the throwaway by editing it back.
3. **`conversion::mid_attack`** (by tick 240, Sabre 4 has Arrived at (227.8, 251.1) without striking and Sabre 12 is still Moving; the units already face their targets): find why the same way (the throwaway), then fix the code (a fault in strides), move the expectation (a scene strides legitimately change: say why), or report (older than strides).
4. **`factory::raptor`** (`crates/sim/tests/factory/raptor.rs`): `it_hits_a_running_peacekeeper_from_range_6_every_32_frames` (about 137: the hits now 49, 80, 113, 144; the launch-gap check after them, never reached before, fails at 381.3 su at tick 7: find what it pins and what the Peacekeeper's strides give, by hand from its steps); `its_turret_holds_its_target_while_the_hull_drives_and_turns_under_it` (about 226: its start speed moved; a later turret-hold check fails: find why). The rule they test (a turreted vehicle chasing a target) is not yours to change.
5. **Not yours** (a later phase's): `movement::tests`, `orders::tests::scan`, `combat::phases::tail_disjointed` (lib), `movement_stuck`, `path_knowledge::collision`, `queued_group_destinations`, `unit_moves`.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks): every failure left a golden, a replay that plays one, or the other finisher's share; list any other;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (the new placeholder marks join the list; commit the list).

## Running beside you
**M15-SM1f-B** (the economy, construction, tunnel and client tests: their files). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the files of your share and any small fix in `crates/sim/src/` it needs.

## Commit
The cherry-picked commit is yours: amend it; keep `WIP ` in its subject. Its message ends with:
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
At most 10 lines: the unrun edits (each, green or not); `target_lost`, `conversion::mid_attack` and the Raptor's two tests (each: the cause, what you did, green or not); any fix in `crates/sim/src/` (what, why, which tests it moved); any fault older than strides; the checks (each, green or not).
