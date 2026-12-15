# Task M15-SM1i: infantry walk in strides: the crowd failures strides cause (the tunnel's exit, the Sabres at a corner) (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Nine earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from the earlier phase's worktree (built at its code) and build, in the background:
`git cherry-pick 7db746401 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-afc2cebfe6e48ef8a/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (the Rules: Collisions), `> UnitCollision > Collision Response`, `> Ground Collision` (friendly yielding, who yields, idle units push apart, moving units steer around blockers); `systems/controls/command_behaviors.md > MovingToLocation` (an occupied target location); `factions/syndicate/tunnel_menus.md` (ejected units come out of the exit path single file; with no rally point they walk 1 grid unit straight out and go idle there, following units nudging them aside under the idle-unit rules); `factions/syndicate/structures/README.md` (the exit queue).

## What is done (commit `7db746401`, WIP; it builds)
- **The model**: `MovementAttrs::Stride`, `StridePattern` and its check; `MovementModel::Stride` on the Light and Heavy infantry bases; `Mover::stride` saved and hashed; `crates/sim/src/movement/stride.rs` (`Stride::step`, `Stride::reached`: a step is the difference of the distance covered from the cycle's start, each rounded to `STRIDE_STEP_GRAIN`, 1/64 su), used by `follow` and the doorway walks; the speed changes; 16 defs; `Placeholder (Q0275)` on the two idle moves.
- **The exact steps**: a Peacekeeper's 6.40625, 6.390625, 1.609375, 1.59375 su (32 su a cycle of 8 ticks); a Guard's 8, 8, 2, 2 su. Invariant I3 allows them.
- **`TestSim::face`** (`crates/sim/src/testing.rs`): turns a unit before a test starts. A unit spawns facing east; one sent west walks its turn as a small loop (question Q0276 is open; as built, a walker sets off by walking the curve from its first frame).
- **Green**: `tests/stride.rs`, Urgency's, `oriented::soak`, `movement_collision::passing`, `reach_inset`, `behaviours_attack`, `behaviours_patrol`, `behaviours_idle`, `a_patrol_cycles`, `augmentation::raw_reads`, `combat_phases`, `attack_behind_friends`, `attack_move_own_movement`, `recruit_gathering`, `agent_gathering::trips`, `agent_supplies::station`, `production`, `research`, `riot_shield`, `defense_system`, `sludge`, `augmentation`, `design_citations`, `agent_gathering`, `popup`, `cults_construction::footprint`, `holding::entering`, `pilgrim_entity`, `prayer_mobile::inspire`, `tunnel_network::crowds::units_come_out...`.
- **A walker closes to contact before it steps aside** (`World::resolve_for`, `crates/sim/src/movement/collide.rs` about 397: `closes_first`, set in `movement/follow.rs` about 311 for a StrideMovement unit; structures and tiles already closed to contact); its two tests in `tests/stride.rs`; `target_lost` green from a start 1.59 su short of contact.
- **`Placeholder (Q0277)` marks** on the Recruit's checks that strides take below the design's figures (`recruit_gathering/trips.rs`, `crowds.rs`; question Q0277 open).
- **The first full run's failures**: `target/d1_failures.txt` and its messages `target/d1_full.txt` (in your seeded cache: older than the fixes above).

## Goal, in this order (amend the commit after each)
1. **The tunnel's exit** (`sim_syndicate`): `tunnel_network::eject::ten_guards_stream_out_of_the_exit_path` (6 of 10 come out), `tunnel_network::crowds::forty_guards...`, `tunnel_network::crowds::units_come_out...` (one gap of 28 ticks where it allows 20), `tunnel_network::saves::a_game_with_units_inside...` (4 of 5 come out). All four pass with a throwaway on the old movement (in `Object::movement_ref`, `crates/sim/src/augmentation/stats.rs` about 113, `MovementAttrs::Stride { max_speed, .. }` read as `MovementAttrs::TurnRate { turn_rate: per_sec(16.0 * PI), acceleration: None, deceleration: None, max_speed }`; undone after), so strides cause them. What the earlier phases saw: the Guards walk 1 GU out to one shared goal, (926, 558), and bunch there; some stay Moving, stepping back and forth at contact, and never give up or settle, so, moving, they never yield; one comes to rest Arrived (the occupied-target rule, `movement/stuck.rs` about 148, `target_is_occupied`) with its box over the exit spot, and an occupied spot holds the queue, so no more come out; a walker beside an idle ejected Guard waits about 9 ticks while it yields (`movement/yielding.rs` about 126, `ask`). Trace one failing Guard tick by tick on both movements, find the first difference that matters and the rule it goes through. Then:
   - **a rule that misjudges a stride** (say, a stride's step counted as progress so a stuck clock never runs, or an arrival judged by a step's length): fix it in the movement code, keeping to the design's locations above;
   - **an idle unit at rest on the exit spot** (the Director's decision, from `factions/syndicate/tunnel_menus.md`: following units nudge idle ones aside): if the exit queue holds while an idle friend stands on its spot, so that no following unit ever comes out to nudge it, the queue's next unit asks it to yield (`yielding::ask`), as a following unit would;
   - anything else: report it with the trace; don't bend the test.
2. **`conversion::mid_attack`** (`sim_gdo_colonists`: "the Sabres should all fight by now"; it passes on the old movement): Sabre 4, in the crowd at a shared point by a building's corner (the test's own comment describes it), loops: blocked, counted Arrived out of reach, idle, picks the building up again, and never strikes. Find why the same way; fix it, or report it.
3. **A test for each fix**, in `tests/stride.rs` or the failing test's own module (not `src/movement/tests.rs`: another phase's).
4. **A full run** (`cargo test --workspace --no-fail-fast`, the failures in `target/i_failures.txt`). Each failure that isn't a golden, a replay that plays one, or on a later list (`queued_group_destinations`, `path_knowledge::collision`, `movement_stuck`; the other phase's: `factory::raptor`, `client::qa`, `recruit_gathering`, `movement::tests`, `orders::tests::scan`, `combat::phases::tail_disjointed`, `unit_moves`): name it and its cause (the contact fix or yours), fixing its expectation if a fix of yours legitimately moves it.

## Checks, once each at the end
- the full run of goal 4 (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-SM1h** (the Raptor's tests, the client's QA test, `recruit_gathering`, `unit_moves` and the lib tests `movement::tests`, `orders::tests::scan`, `combat::phases::tail_disjointed`: their files, `crates/sim/src/movement/tests.rs` among them). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is `crates/sim/src/movement/` (but its `tests.rs`), the tunnel's code, `tests/stride.rs`, `tunnel_network`, `conversion`, and the tests your fixes move outside the other phase's files.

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
At most 10 lines: the tunnel's exit (the first difference, the rule, what you did; each of the four tests, green or not); `conversion::mid_attack` (the same); each fix's test; the full run's failures beyond the lists (each: cause, what you did); the checks (each, green or not); any gap for the Designer.
