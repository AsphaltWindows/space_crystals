# Task M15-SM1j: infantry walk in strides: the last failures, a full run, the checks (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Ten earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from the earlier phase's worktree (built at most of this code) and build, in the background:
`git cherry-pick 12407897b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad98258ef10199d7c/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (the Rules: Collisions), `> UnitCollision > Collision Response`, `> Ground Collision` (friendly yielding, who yields, idle units push apart, moving units steer around blockers); `systems/controls/command_behaviors.md > MovingToLocation` (an occupied target location); `factions/syndicate/tunnel_menus.md` (ejected units come out of the exit path single file; with no rally point they walk 1 grid unit straight out and go idle there, following units nudging them aside under the idle-unit rules); `factions/syndicate/structures/README.md` (the exit queue).

## What is done (commit `12407897b`, WIP; the earlier phases' work combined)
- **The model**: `MovementAttrs::Stride`, `StridePattern` and its check; `MovementModel::Stride` on the Light and Heavy infantry bases; `Mover::stride` saved and hashed; `crates/sim/src/movement/stride.rs` (`Stride::step`, `Stride::reached`: a step is the difference of the distance covered from the cycle's start, each rounded to `STRIDE_STEP_GRAIN`, 1/64 su), used by `follow` and the doorway walks; the speed changes; 16 defs; `Placeholder (Q0275)` on the two idle moves.
- **The exact steps**: a Peacekeeper's 6.40625, 6.390625, 1.609375, 1.59375 su (32 su a cycle of 8 ticks); a Guard's 8, 8, 2, 2 su. Invariant I3 allows them.
- **`TestSim::face`** (`crates/sim/src/testing.rs`): turns a unit before a test starts. A unit spawns facing east; one sent west walks its turn as a small loop (question Q0276 is open; as built, a walker sets off by walking the curve from its first frame).
- **Green**: `tests/stride.rs`, Urgency's, `oriented::soak`, `movement_collision::passing`, `reach_inset`, `behaviours_attack`, `behaviours_patrol`, `behaviours_idle`, `a_patrol_cycles`, `augmentation::raw_reads`, `combat_phases`, `attack_behind_friends`, `attack_move_own_movement`, `recruit_gathering`, `agent_gathering::trips`, `agent_supplies::station`, `production`, `research`, `riot_shield`, `defense_system`, `sludge`, `augmentation`, `design_citations`, `agent_gathering`, `popup`, `cults_construction::footprint`, `holding::entering`, `pilgrim_entity`, `prayer_mobile::inspire`, `tunnel_network::crowds::units_come_out...`.
- **A walker closes to contact before it steps aside** (`World::resolve_for`, `crates/sim/src/movement/collide.rs` about 397: `closes_first`, set in `movement/follow.rs` about 311 for a StrideMovement unit; structures and tiles already closed to contact); its two tests in `tests/stride.rs`; `target_lost` green from a start 1.59 su short of contact.
- **An idle friend on the tunnel's exit spot steps off it** while the exit queue is held (`movement::clear_spot` and `off_box`, `crates/sim/src/movement/yielding.rs`, called from `eject_next`, `sim/network/ejects.rs` about 160); its test `tunnel_network::eject::an_idle_friend_on_the_exit_spot_steps_off_it`; `tunnel_network::crowds::forty_guards...` and `tunnel_network::saves::...` green with it.
- **Green beside them**: the Raptor's two tests, `client::qa`, `recruit_gathering`, `movement::tests`, `orders::tests::scan`, `combat::phases::tail_disjointed`, `unit_moves`; fmt, clippy, `design_citations` and `playtest_docs` were green on that half.
- **`Placeholder (Q0277)` marks** on the Recruit's checks that strides take below the design's figures (`recruit_gathering/trips.rs`, `crowds.rs`; question Q0277 open).
- **The first full run's failures**: `target/d1_failures.txt` and its messages `target/d1_full.txt` (in your seeded cache: older than the fixes above).

## Goal, in this order (amend the commit after each)
1. **A full run first** (`cargo test --workspace --no-fail-fast`, the failures in `target/j_failures.txt`). Expected: the goldens, the three replays that play them (`replay::golden_games_play_back_in_the_client`, `combat::projectiles::golden::...`, `starting_exploration::an_old_replay...`) and the tests below. Any other: the combined fixes moved it; find why, and move its expectation by hand if they explain it, else report it.
2. **The tunnel's timings** (the Director's decision): `tunnel_network::eject::ten_guards_stream_out_of_the_exit_path`: check first that all ten come out: that is the test's point, the exit never staying held with no rally point (`factions/syndicate/tunnel_menus.md`). Its gaps (measured 6, 14, 6, 14, 13, 34, 7, 18, 17 ticks where it allows 16) come from the crowd at the goal 1 GU out, which the design leaves to the player's rally point: move its bound to what strides give, its doc saying why. If one never comes out: a fault; report it with what holds it. `tunnel_network::crowds::units_come_out...`: one gap of 28 ticks where it allows 20 (the entering line, at x 864 instead of 862, brushes the ejected idle Guard 3): move its bound likewise.
3. **`conversion::mid_attack`** (the Director's decision): the cause is known. A Sabre's contact step, cut short by another Sabre, leaves it blocked by a busy attacker (which doesn't yield); it counts Arrived out of reach, gives up its Attack and picks the building up again, looping. That loop isn't strides' (any crowded corner can cause it) and is queued for later. Keep the test's point (the Sabres fighting when the conversion comes) with a scene that doesn't crowd one corner (spread the Sabres' starts or their approach sides), its doc saying why; don't change the attack code.
4. **The tests that meet blockers**: `movement_stuck::a_unit_behind_one_whose_legs_begin_again...`, `path_knowledge::collision::a_structure_appearing...` (it pins 4 su a tick and gets 366.40625), `queued_group_destinations::a_mixed_line...` (it expects tick 251 and gets 253). Each: why it moved (the steps, or a walker closing to contact), its expectation moved by hand and its doc to say so; a fault: report it. The stale "4 su per tick" comment at `crates/sim/tests/group_destinations.rs` about 329 (a passing test): say what the walk is now.
5. **A second full run**: nothing fails but the goldens and the three replays.

## Checks, once each at the end
- the second full run of goal 5 (first among the checks);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
Nothing of the Director's. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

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
At most 10 lines: the first full run's failures beyond the lists (each: cause, what you did); the tunnel's two tests (all ten out or not; the bounds); `conversion::mid_attack` (the scene); the four blocker tests (each: why, green or not); the second full run (its failures, by group); the checks (each, green or not); any gap.
