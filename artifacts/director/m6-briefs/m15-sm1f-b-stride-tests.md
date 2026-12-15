# Task M15-SM1f-B: infantry walk in strides: the economy, construction, tunnel and client tests (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Six earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from an earlier phase's worktree (built at its share of the code) and build, in the background:
`git cherry-pick cddd04639 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-adaa02adf54045d9a/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `cddd04639`, WIP; the two earlier phases' work combined, each half built)
- **The model**: `MovementAttrs::Stride`, `StridePattern` and its check; `MovementModel::Stride` on the Light and Heavy infantry bases; `Mover::stride` saved and hashed; `crates/sim/src/movement/stride.rs` (`Stride::step`, `Stride::reached`: a step is the difference of the distance covered from the cycle's start, each rounded to `STRIDE_STEP_GRAIN`, 1/64 su), used by `follow` and the doorway walks; the speed changes; 16 defs; `Placeholder (Q0275)` on the two idle moves.
- **The exact steps**: a Peacekeeper's 6.40625, 6.390625, 1.609375, 1.59375 su (32 su a cycle of 8 ticks); a Guard's 8, 8, 2, 2 su. Invariant I3 allows them.
- **`TestSim::face`** (`crates/sim/src/testing.rs`): turns a unit before a test starts. A unit spawns facing east; one sent west walks its turn as a small loop (question Q0276 is open; as built, a walker sets off by walking the curve from its first frame).
- **Green**: `tests/stride.rs`, Urgency's, `oriented::soak`, `movement_collision::passing`, `reach_inset`, `behaviours_attack`, `behaviours_patrol`, `behaviours_idle`, `a_patrol_cycles`, `augmentation::raw_reads`, `combat_phases`, `attack_behind_friends`, `attack_move_own_movement`, `recruit_gathering`, `agent_gathering::trips`, `agent_supplies::station`, `production`, `research`.
- **The first full run's failures**: `target/d1_failures.txt` and its messages `target/d1_full.txt` (in your seeded cache: older than the fixes above).

## Goal, in this order (amend the commit after each)
1. **Run the earlier phase's unrun edits by name**: `agent_gathering::jam`, `agent_gathering::line`, `popup::blocking`. A failure: fix the expectation if strides explain it, else report it.
2. **The design's targets**: the Recruit's check at a 1-tile gap (`recruit_gathering`) holds a 16% band where the design's tolerance is 15% (`factions/cults/economy.md > Economy check`): give its doc comment a `Placeholder (Q0277)` mark (allowed while the question is open), saying the figure strides give is 15.4% under the design's target and the band stays at 16% until the design's answer. The same mark on each crowd check in `recruit_gathering/crowds.rs` whose bound came from the design's figures and moved (the 79% and 77% efficiencies, the wait allowed as `CROWD_WAIT`); not on figures pinned only as measured.
3. **`cults_construction::footprint`** (`sim_construction`, about 243): #2 now starts the Hall at tick 225, not #3, after 28 waiting ticks; neither unit's walk was over when the site started. Explain it by hand (each unit's steps and turns to the site, which arrives first) before changing "the first arrival"; a failure strides don't explain is a fault: report it.
4. **The rest of your share** (its messages in `target/d1_full.txt`): `holding::entering` and `pilgrim_entity` (`sim_air`), `prayer_mobile::inspire` (`sim_cults`), `tunnel_network` (`crowds` twice, `eject`; `sim_syndicate`), the client's `client::qa` (`crates/game/tests/client/qa.rs`, about 97: it asserts a 4 su step).
   - **Facing**: where a test's point isn't the turn, face its units toward their goal first (`TestSim::face`), so it holds whichever way Q0276 goes.
   - **Each failure**: a test that pinned the constant speed: move its expectation to what the exact steps give, checked by hand where it can be, and its doc comment to say so. A failure strides don't explain is a fault: report it, don't bend it.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks): every failure left a golden, a replay that plays one, or the other finisher's share; list any other;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `UPDATE_DOCS=1 cargo test --workspace --test game playtest_docs` (the new placeholder marks join the list; commit the list).

## Running beside you
**M15-SM1f-A** (the suspect failures: `target_lost`, `conversion`, `factory::raptor`, and the movement, combat and Augmentation tests: their files; it may make a small fix in `crates/sim/src/movement/`: your measured jams could move with it, and the Director re-measures at the merge). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the files of your share and any small fix in `crates/sim/src/` it needs.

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
At most 10 lines: the unrun edits (each, green or not); the placeholder marks; `cults_construction::footprint` (why, what you did); your failures (each: why it moved, what you did, green or not); any fault; the checks (each, green or not).
