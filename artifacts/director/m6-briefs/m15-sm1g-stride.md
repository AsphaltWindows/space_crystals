# Task M15-SM1g: infantry walk in strides: a walker closes to contact before it steps aside; the suspects it resolves (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Eight earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from an earlier phase's worktree (built at its share of the code) and build, in the background:
`git cherry-pick 4a2dd55b3 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a10b546d25fd72dee/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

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
1. **A walker closes to contact before it steps aside** (the Director's decision, from `systems/units.md > UnitCollision > Collision Response`, item 3, and `> StrideMovement > Rules`, Collisions). The earlier phase's diagnosis: a step that would run into a blocker is dropped whole and the unit goes into its contact step aside (`World::around`, `crates/sim/src/movement/collide/contact.rs` about 125) from where it stands, up to a step short of contact. Constant steps of 4 to 5 su mostly landed on contact; a stride's uneven ones rarely do. So a walker stops short beside a row of standing friends and its contact steps carry it along the row, never counting as a queue (`movement/stuck.rs` about 266), and it never jams or detours. The fix: a StrideMovement unit whose step runs into a blocker (a unit, a structure, terrain) takes the free part of the step up to contact and drops only the blocked part; its contact step aside begins only from contact, on a later tick, as it does today. Its stride's phase runs on through both. Other ground units keep today's movement in this phase: their gap is older than strides and queued for later; say so in a doc comment where the code branches, citing the design's locations. New tests in `crates/sim/tests/stride.rs` (not `src/movement/tests.rs`: another phase's): a walker 1.59 su short of a standing friend in its way ends that tick at contact, then steps aside; a walker short of a structure's face likewise.
2. **What it should resolve**, each run by name, each failure's cause found before anything changes:
   - `tunnel_network::eject::ten_guards_stream_out_of_the_exit_path` and `tunnel_network::crowds::forty_guards...` (`sim_syndicate`): only 7 of 10 Guards come out; those 1 GU out never settle, stepping back and forth at contact toward their shared goal, and none gives up. The earlier phase moved the first gap to 6 and the gaps to 6..=16 (strides explain both).
   - `conversion::mid_attack`: Sabre 4 loops at the building's corner, about (227.8, 251): blocked, counted Arrived out of reach, idle, picks the building up again; it never strikes.
   - `target_lost`: its scene now starts Peacekeeper 3 at contact, (1424, 288), facing west. With the fix, try its original start, 1.59 su short: if the test holds, restore it.
   A failure the fix doesn't resolve: compare with a throwaway on the old movement (in `Object::movement_ref`, `crates/sim/src/augmentation/stats.rs` about 107, read `MovementAttrs::Stride { max_speed, .. }` as `MovementAttrs::TurnRate { turn_rate: per_sec(16.0 * PI), acceleration: None, deceleration: None, max_speed }`), undone after; then fix it in strides' code, or report it (older than strides).
3. **A full run** (`cargo test --workspace --no-fail-fast`, the failures in `target/g_failures.txt`). Each failure that isn't a golden, a replay that plays one, or on another phase's list (`factory::raptor` (2), `client::qa`, `recruit_gathering`, `movement::tests`, `orders::tests::scan`, `combat::phases::tail_disjointed` (lib), `unit_moves` (2), `queued_group_destinations`, `path_knowledge::collision`, `movement_stuck`): one the fix moved; move its expectation (checked by hand) if the fix explains it, else report it.

## Checks, once each at the end
- the full run of goal 3 (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-SM1h** (the Raptor's tests, the client's QA test, `recruit_gathering`, `unit_moves` and the lib tests above: their files, `crates/sim/src/movement/tests.rs` among them). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is `crates/sim/src/movement/` (but its `tests.rs`), `tests/stride.rs`, `tunnel_network`, `conversion`, `target_lost`, and the tests your fix moves outside the other phase's files.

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
At most 10 lines: the fix (where, what it does, its tests, green or not); each of the four suspects (resolved by it, or the cause and what you did); the tests the fix moved (each: why, what you did); the checks (each, green or not); any gap.
