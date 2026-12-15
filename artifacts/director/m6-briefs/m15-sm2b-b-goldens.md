# Task M15-SM2b-B: infantry walk in strides: the goldens left: the three battles and the replay tests (finishing M15-SM)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **Earlier phases ran out of context from reading: you have their map below; read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the strides' commit, seed your build cache from the earlier phase's worktree (built at its code) and build, in the background:
`git cherry-pick 55cefb45d && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a751af128f28a3973/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement` (StrideCycle, StridePattern, MaxSpeed, TurnRate, Rules, the Placeholder: the default stride and 1440°/s). The design's frame numbers are at 16 frames a second.

## What is done (commit `55cefb45d`, WIP; every test green but the goldens and the replays that play them)
- **The model**: infantry walk in strides (`MovementAttrs::Stride`, `crates/sim/src/movement/stride.rs`): each step the difference of the distance covered from the cycle's start, rounded to `STRIDE_STEP_GRAIN` (1/64 su); a Peacekeeper's steps 410, 409, 103, 102 sixty-fourths of a su (32 su a cycle of 8 ticks), a Guard's 8, 8, 2, 2 su; the phase `Mover::stride`, saved and hashed while not 0; TurnRate 1440°/s (90° a tick); the doorway walks; the speed changes (`augmentation/stats.rs`).
- **Two fixes strides needed**: a walker closes to contact before it steps aside, only on first meeting a blocker (`blocked_ticks` 0) and never following a unit that is only stepping aside (`World::resolve_for`'s `closes_first`, `crates/sim/src/movement/collide.rs`, set only for a StrideMovement unit); an idle friend on a tunnel's exit spot steps off it while the exit queue is held (`movement::clear_spot`, from `eject_next` in `sim/network/ejects.rs`), for every unit.
- **Before strides** every infantry def had `MovementAttrs::TurnRate { turn_rate: per_sec(16.0 * PI), acceleration: None, deceleration: None, max_speed }` (a constant speed, 180° a tick): `git show 4d5eee9e0:crates/sim/src/defs/syndicate/units/guard.rs`.
- **The tests**: the Director's gate on it: fmt, clippy and the seed sweep green, 4593 passed, 47 failed: the 44 goldens of `sim_golden` and the three replay tests below (`combat::projectiles::golden::golden_area_attacks_with_test_throwers`, `replay::golden_games_play_back_in_the_client`, `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash`). Tests that depend on two open design questions carry `Placeholder (Q0276)` or `Placeholder (Q0277)` marks: leave them as they are.
- **The proof** (M15-SM2): with a throwaway putting every walker back on its old movement, all 67 goldens and the three replay tests pass unchanged: strides are the only change a golden sees (the exit's nudge moves none). The throwaway, two edits, undone before any bless and never committed: `Object::movement_ref` (`crates/sim/src/augmentation/stats.rs`, about line 107) maps `MovementAttrs::Stride { max_speed, .. }` to `MovementAttrs::TurnRate { turn_rate: per_sec(16.0 * PI), acceleration: None, deceleration: None, max_speed }`, and `crates/sim/src/combat/phases.rs` about 185 (an attack's turn budget, `movement::turn_rate(&unit.movement)`) likewise.
- **Blessed** (M15-SM2): 37 goldens; for 12 whose scenario checks strides broke, the scenarios moved: stride-aware step bounds (`prayer_mobile.rs`, `syndicate_sludge.rs`, by `stride_peak` and `stride_grain`), pinned ticks (`mirage.rs` DEATH 1773, `syndicate_transport.rs` DIES 1339, `supplies.rs` 332, 758, 1870), `TRAIN` 64 to 96 (`vehicles.rs`, `hand_of_heaven.rs`: the Recruits take longer to get inside), `HAND` 4 to 3 (`hand_of_heaven.rs`).
- **Seven goldens still fail** their scenario checks (`(game.expect)` panics before the bless writes): four left to the other phase or yours below.

## Goal, in this order (amend the commit after each)
Method for each: run it, then run it with the throwaway above to see what the old movement did at the same point; find why it differs. A fault in strides or the contact rules (a unit that should step and doesn't, a phase stuck, a unit lost to a loop that the design's rules don't give): fix it small in the movement code, with a test, keeping to the design's locations, and report it. A timing or a crowd that strides legitimately move: move the scenario (its orders' ticks, its positions, its length) or its expectation, keeping the point the check makes, its comment saying why. Never the game's defs. Then bless it (`SC_BLESS=1 cargo test --workspace --test sim_golden <name>`) and run it again unchanged.
1. **The three battles**: `colonists_vs_gdo` (`crates/sim/tests/golden/colonists.rs` about 266: units must die on both sides), `cults_vs_syndicate` (`cults.rs`: the Tunnel survives), `syndicate_vs_gdo` (`syndicate.rs`: the first Tunnel survives). For each, find why the outcome changed (with the throwaway and without: who fired, who died, where the infantry were) and say what the infantry did differently (fewer shots, a loop as they turned, a crowd): it bears on an open design question. The scenarios are tests, not the game's tuning: retune the scenario so each check's point is exercised again. `colonists.rs` also holds `colonists_carrier`'s scenario: the other phase's; edit only the vs-GDO one.
2. **The three replay tests**, without the throwaway: `combat::projectiles::golden::golden_area_attacks_with_test_throwers`; the client's `replay::golden_games_play_back_in_the_client` (`crates/game/tests/replay.rs` about 488); `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash` (`crates/sim/tests/starting_exploration.rs` about 270; it plays `tests/golden/fog_chase.json`). Find how each takes its recording (grep the test for its file and any `SC_BLESS`); bless what moves; a recorded hash in a test's source moves with the proof above as its reason, its comment saying so.

## Checks, once each at the end
- `cargo test --workspace --test sim_golden` once with every golden of yours blessed: yours pass, and every failure left is one of the other phase's goldens (list them);
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`;
- `cargo test --workspace --test sim_game design_citations`.

## Running beside you
**M15-SM2b-A** (`cults_prayer_mobile`, `colonists_carrier`'s scenario in `colonists.rs`, `hand_of_heaven`, `cults_bastion`; it may make a small fix in the movement code). The Art Director's session commits its own files to master. Yours is your three battles' scenarios and recordings and the three replay tests' recordings; no change to `crates/sim/src/`.

## Commit
The cherry-picked commit is yours: amend it; its subject without `WIP `: `M15-SM1: infantry walk in strides`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **The game's defs**, **other tests' expectations** (the earlier phases set them), **the rate**, **the start jitter**, **the client's code**, **the computer players**.
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 8 lines: each battle (why the outcome changed, the infantry's part, what you retuned, blessed or not); the three replay tests (each, what moved, blessed or not); the checks (each, green or not); any gap.
