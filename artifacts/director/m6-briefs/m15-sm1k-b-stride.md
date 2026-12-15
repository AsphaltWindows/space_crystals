# Task M15-SM1k-B: infantry walk in strides: the Armory save, the gathering crowds and the rush test (finishing M15-SM1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Eleven earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from the earlier phase's worktree (the Director's gate built it at exactly this code) and build, in the background:
`git cherry-pick cfafa51ae && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a91c8b84b16bdba97/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (the Rules: Collisions), `> UnitCollision > Collision Response`, `> Ground Collision` (friendly yielding, who yields, idle units push apart, moving units steer around blockers); `systems/controls/command_behaviors.md > MovingToLocation` (an occupied target location); `factions/syndicate/tunnel_menus.md` (ejected units come out of the exit path single file; with no rally point they walk 1 grid unit straight out and go idle there, following units nudging them aside under the idle-unit rules); `factions/syndicate/structures/README.md` (the exit queue).

## What is done (commit `cfafa51ae`, WIP; the Director's gate on it: fmt, clippy and the seed sweep green, 60 tests failing: the goldens, the replays that play them, and the list below)
- **The model**: `MovementAttrs::Stride`, `StridePattern` and its check; `MovementModel::Stride` on the Light and Heavy infantry bases; `Mover::stride` saved and hashed; `crates/sim/src/movement/stride.rs` (`Stride::step`, `Stride::reached`: a step is the difference of the distance covered from the cycle's start, each rounded to `STRIDE_STEP_GRAIN`, 1/64 su), used by `follow` and the doorway walks; the speed changes; 16 defs; `Placeholder (Q0275)` on the two idle moves.
- **The exact steps**: a Peacekeeper's 6.40625, 6.390625, 1.609375, 1.59375 su (32 su a cycle of 8 ticks); a Guard's 8, 8, 2, 2 su. Invariant I3 allows them.
- **`TestSim::face`** (`crates/sim/src/testing.rs`): turns a unit before a test starts. A unit spawns facing east; one sent west walks its turn as a small loop (question Q0276 is open; as built, a walker sets off by walking the curve from its first frame).
- **Green**: `tests/stride.rs`, Urgency's, `oriented::soak`, `movement_collision::passing`, `reach_inset`, `behaviours_attack`, `behaviours_patrol`, `behaviours_idle`, `a_patrol_cycles`, `augmentation::raw_reads`, `combat_phases`, `attack_behind_friends`, `attack_move_own_movement`, `recruit_gathering`, `agent_gathering::trips`, `agent_supplies::station`, `production`, `research`, `riot_shield`, `defense_system`, `sludge`, `augmentation`, `design_citations`, `agent_gathering`, `popup`, `cults_construction::footprint`, `holding::entering`, `pilgrim_entity`, `prayer_mobile::inspire`, `tunnel_network::crowds::units_come_out...`.
- **A walker closes to contact before it steps aside** (`World::resolve_for`, `crates/sim/src/movement/collide.rs` about 383 to 401: `closes_first`, set in `movement/follow.rs` for a StrideMovement unit; only on first meeting a blocker, `blocked_ticks` 0, and never following a unit that is only stepping aside; structures and tiles already closed to contact); its two tests in `tests/stride.rs`; `target_lost` green from a start 1.59 su short of contact.
- **An idle friend on the tunnel's exit spot steps off it** while the exit queue is held (`movement::clear_spot` and `off_box`, `crates/sim/src/movement/yielding.rs`, called from `eject_next`, `sim/network/ejects.rs` about 160); its test `tunnel_network::eject::an_idle_friend_on_the_exit_spot_steps_off_it`; `tunnel_network::crowds::forty_guards...` and `tunnel_network::saves::...` green with it.
- **Green beside them**: the Raptor's two tests, `client::qa`, `recruit_gathering`, `movement::tests`, `orders::tests::scan`, `combat::phases::tail_disjointed`, `unit_moves`; fmt, clippy, `design_citations` and `playtest_docs` were green on that half.
- **`Placeholder (Q0277)` marks** on the Recruit's checks that strides take below the design's figures (`recruit_gathering/trips.rs`, `crowds.rs`; question Q0277 open).
- **The first full run's failures**: `target/d1_failures.txt` and its messages `target/d1_full.txt` (in your seeded cache: older than the fixes above).

## Goal, in this order (amend the commit after each)
1. **`armory::saves::a_game_with_training_goes_on_alike_after_a_save_and_in_a_replay`** (`crates/sim/tests/armory/saves.rs` about 78: a held Recruit isn't leaving). Find why before changing anything, comparing with a throwaway on the old movement (in `Object::movement_ref`, `crates/sim/src/augmentation/stats.rs` about 113, `MovementAttrs::Stride { max_speed, .. }` read as `MovementAttrs::TurnRate { turn_rate: per_sec(16.0 * PI), acceleration: None, deceleration: None, max_speed }`; undone after). A fault in strides or the contact rules: fix it, small, in the movement code, with a test, keeping to the design's locations above; an expectation strides legitimately move: move it, saying why; a save that doesn't load the stride's phase back: a fault (the phase is saved while not 0).
2. **The gathering crowds**, each measured now (the contact rules moved them after they were last measured): `recruit_gathering::crowds::four_and_five_recruits_on_one_two_tile_face_work_without_a_jam`, `recruit_gathering::crowds::recruits_mining_a_patch_facing_a_long_side_use_three_lanes`, `recruit_gathering::rules::recruits_mine_one_patch_together_and_unload_together`, `agent_gathering::jam::the_income_never_stops_and_no_agent_goes_a_minute_without_delivering`. Each: move its figures to what strides give, its doc saying why; the `Placeholder (Q0277)` marks stay on the checks whose bounds come from the design's figures. A jam that never clears, or an Agent going a minute without delivering, is a fault: find why and report it, don't bend it.
3. **The computer players' `games::a_cults_rush_attacks_before_standard_would`** (`crates/ai/tests/games.rs` about 130; run it by name, with `-- --ignored` if it is ignored). If strides only move the rush's timing, move its bound with the reason; don't change the computer players.

## Checks, once each at the end
- `cargo test --workspace --no-fail-fast` to the end (first among the checks): every failure left a golden, a replay that plays one (`replay::golden_games_play_back_in_the_client`, `combat::projectiles::golden::...`, `starting_exploration::an_old_replay...`), or the other phase's share; list any other;
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`;
- `cargo test --workspace --test game playtest_docs` (if a placeholder mark moved: `UPDATE_DOCS=1` and commit the list).

## Running beside you
**M15-SM1k-A** (the tunnel's bounds, the Sabres' scene, `attack_behind_friends`, `path_knowledge`, `queued_group_destinations`, a design citation: their files; no code). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the files of your share and any small fix in the movement code it needs.

## Commit
The cherry-picked commit is yours: amend it; keep `WIP ` in its subject. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Vehicles' and aircraft's movement**, **the Mech's** (TurnRate kept), **the start jitter** (after the rate's switch), **the rate**, **re-recording a golden**, **the client**, **the computer players' code** (their test `games::a_cults_rush_attacks_before_standard_would` is yours).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: `armory::saves` (the cause, what you did); each gathering test (its figures, why, green or not); the rush test; any fix in the movement code (what, why, its test); the checks (each, green or not); any fault.
