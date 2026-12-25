# Task TV2: the tracked scenes set aside at the new speeds

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each in one of the machine's build lanes** so that other agents' builds and yours take turns: `bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh cargo …` (it takes a free lane or waits for one; a run can wait a while, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The tracked speeds (every tracked vehicle at 160 su/s or more, the Hand of Heaven at 192) and the turning law F are built and merged. Eight tests were set aside with `#[ignore = "…"]` because their scenes were built for the slower vehicles. Bring each back, by the rule below for its group. A ninth (`tests/demolisher.rs`, `it_burns_a_bunker_of_rocketmen_down_from_beyond_their_reach`) waits for a design answer: leave it ignored.

- **Six scenes built for a slower Hand of Heaven** (`factions/cults/units/hand_of_heaven.md`, its numbers and Attack approach; `systems/controls/command_behaviors.md > AttackingObject`): four in `crates/sim/src/orders/approach/tests.rs` (`a_moving_unit_that_would_lose_range_while_it_stops_drives_nearer_first`, `a_moving_unit_doesn_t_stop_for_a_target_moving_away_beyond_range_less_the_margin_at_its_turn_s_end`, `a_hand_of_heaven_s_stop_and_turn_are_priced_at_the_tick_a_scene_first_has_its_target_in_range_and_arc`, `a_hand_of_heaven_at_rest_with_a_location_ahead_beyond_its_range_chases_it`) and two in `crates/sim/tests/approach.rs` (`a_hand_of_heaven_after_a_fleeing_vehicle_follows_it_without_stopping_and_launches_each_time_its_aim_completes`, `a_hand_of_heaven_ordered_to_attack_the_ground_round_a_building_drives_to_a_firing_position_and_launches`). **The rule: re-stage the scene, test only.** Each test keeps checking what its name and doc comment say; change the distances, the target's speed or the layout so the claim is tested again at the Hand of Heaven's real numbers (its stop from 192 su/s, its spin). Don't change the sim for these. If a claim can't be staged at the new numbers at all, say why and leave that one ignored with its reason.
- **Two pursuit tests** (`crates/sim/src/orders/tests/pursuit.rs`: `the_hand_of_heaven_follows_a_fleeing_target_without_stopping`, `a_tracked_vehicle_follows_a_fleeing_target_without_stopping`). They check a design claim (`systems/controls/command_behaviors.md > AttackingObject`, Pursuit braking: a chaser follows a fleeing target without stopping), and at the new speeds the prey leaves Range by under 1 su. **The rule: find the cause first.**
  - If the chaser started well inside Range and braked to a standstill before the prey got away, that is the stop-start the design accepts (the same section, its "Stop-start accepted when it starts well inside Range" bullet): re-stage the scene so the chase starts where the design says the chaser follows without stopping, and say so.
  - If the chaser was moving and braking under the rule (braking only when, after braking, the target would still be within Range less the margin next tick) and the prey still left Range, the build's check is wrong somewhere (what it predicts against what the movement then does: the speed plan's caps, a turn, the tick's braking): **fix it in the sim** so a chaser that can keep up never lets the prey out of Range, and add a test that fails without the fix. The margin itself (1/16 s at top speed, the same section's Margin bullet) is the design's: don't change it.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Seed your build cache, then run the eight tests as they are, ignored ones included, in the background:
`cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4d3b06f9b58ee25b/target target && bash /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/tools/lane.sh sh -c 'cargo test --workspace --lib -- --include-ignored orders::approach:: orders::tests::pursuit 2>&1; cargo test --workspace --test sim_combat -- --include-ignored approach:: 2>&1' | grep -E '^error|FAILED|panicked|^test result' > target/tv2_base.txt`
(If `approach.rs` isn't in `sim_combat`, find its program with `grep -n 'mod approach' crates/sim/tests/sim_*.rs` and run that one.)

## The map
- `crates/sim` has `autotests = false`: its test programs are the `[[test]]` entries of `crates/sim/Cargo.toml`.
- Pursuit braking: `crates/sim/src/orders/engage.rs` (~79 its rule, ~261 `keeps_braking`, ~276 `margin`, from `rules().tuning.orders.pursuit_margin_ticks`); the movement side: `Mover::brake` (`grep -rn 'fn brake' crates/sim/src/mover crates/sim/src/movement`), the tracked speed plan `crates/sim/src/movement/tracked/plan.rs`, the tread law `movement/tracked.rs`.
- The approach planner: `crates/sim/src/orders/approach.rs` and `approach/`.
- `docs/movement.md` (Pursuit braking as built: `grep -n -i 'pursuit' docs/movement.md`).
- Floats: the methods `crates/sim/clippy.toml` disallows have deterministic twins in `crate::math`.

## Your goals, in this order (one commit of your own, `TV2: the tracked scenes set aside at the new speeds`, amended after each)
1. **The base**: your first command's output: which of the eight fail and how.
2. **The two pursuit tests**: the cause, traced with numbers from a run (tick, distance, speeds), then the re-staged scene or the sim fix and its test.
3. **The six Hand of Heaven scenes**, re-staged.
4. **Anything a sim fix moves**: settle each from its cause, and list it. If the sim changed, record the goldens (`SC_BLESS=1 bash …/lane.sh cargo test --workspace --test sim_golden --no-fail-fast`, then again without it, green, scene checks held or re-derived and named) and run `cargo test --workspace --test game replay::golden_games_play_back_in_the_client`.
5. **The docs**: `docs/movement.md` if the pursuit check changed.
6. **The checks**, once each at the end:
   - `bash …/lane.sh cargo nextest run --workspace --no-fail-fast --show-progress none 2>&1 | grep -E '^\s+(FAIL|TIMEOUT) \[|^\s+Summary'` and `cargo test --workspace --doc`: no failure;
   - `cargo fmt --all -- --check`;
   - `cargo clippy --workspace --all-targets -- -D warnings`;
   - every comment or doc line you add is at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | grep -v '^+++' | awk 'length > 121'` prints nothing that is a comment or doc line.

## Running beside you
Other agents work on master in their own worktrees: PR1 (the Prospector's numbers, the Outpost's armour, two panels' W: Reverse) and TR1 (the Subterranean Transport's pass). The Director merges, and the agent merged later records the goldens again. The Designer's and the Art Director's sessions commit their own files to master. Builds run one at a time on this machine, so expect `lane.sh` to wait. **While iterating, run only the tests you touch** (by name or module filter), not the whole suite: each full run holds the one lane for minutes and other agents wait behind it. `cargo fmt` runs at once, without the lane.

## Commit
One commit of your own, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

Commit after goal 2, and amend after each goal after it. Its message names, per test, what you re-staged or fixed and why; the sim fix if any and where it lives; the goldens if recorded. If the Director asks you to stop, amend what you have, put `WIP ` at the start of the subject, and report what is left.

## Don't
- **Anything beyond these eight tests** and a pursuit fix if the cause is in the sim: the Demolisher's bunker test, vehicles' numbers, the turning law, the speed plan's own rule, the tight-spot search, the design.
- **Automatic reversing**, anywhere: reversing is the player's alone.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to"). Cite a design location as `path/file.md > Section` alone, never followed by the design's words: the design-citation tests fail on a copied run of ten words and on design text after a citation.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/` or `art/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 10 lines:
- the base;
- the pursuit tests: the cause with its numbers, and what you did;
- each Hand of Heaven scene: what you re-staged (or why it stays ignored);
- anything else that moved; the goldens if recorded;
- the checks.
