# Task L2a: the 32 fps line's combat tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is seven commits of movement changes, not yet on master. They moved about 140 tests, which are re-derived once, in slices by test program, before the line merges. This slice is `sim_combat`, `reach_inset` and the sim's lib tests, without their vehicles. It is **tests only**: no code under `crates/*/src` changes.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line's seven commits on it, seed your build cache from the line's own worktree, then list what fails, in the background:
`git cherry-pick 80ef6f056..72dccd9a1 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a53bf1c8b0a769605/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_combat --test reach_inset --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/l2a_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.)

## The line's rules (what moved the tests)
`docs/movement.md` describes all of them; each commit's own diff shows its code (`git show <sha> --stat`).
- `M17-TR3` (`2c949184a`): a waiter takes over a leading blocker's progress only if the blocker's leg began no later than its own last re-path (`movement/stuck.rs`).
- `ST0` (`a1c4a25c9`): the infantry tiers' speeds and strides, the Riot Shield, the Drone (its drag held a second), the Field Engineer and the Drone Operator, from their unit docs (`factions/*/units/*.md`, UnitBaseAttributes) and `systems/units.md > StrideMovement`.
- `ST1` (`cc6076ad3`): infantry turn only between strides, never on a curve: up to the TurnRate's worth a frame off a stride, then a straight stride (`systems/units.md > StrideMovement`).
- `ST2` (`731cea35e`): re-planning on deviation: within the tolerance the unit rejoins its plan, beyond 1 grid unit it re-paths (`systems/controls/command_behaviors.md > MovingToLocation > Algorithm`).
- `ST3` (`d89c757a9`): the rejoin point 2 grid units along the route.
- `ST4` (`97e956e89`) and `ST5` (`72dccd9a1`): vehicles' turns (waypoints along a wheeled or tracked unit's arc, its braking).
For the old scenes' analyses (never their numbers), these commits are references: `0174a26ce`, `d8db63342`.
Master, under the line, also has an object seen by its edge (`core/vision.md > Visible > Objects seen by their edge`: seen while an eye reaches its edge, and for the fog delay after): a fog test's values follow from both.

## Your tests
**Failing on the line** (your first command's list should also hold tests the line moves only together with the edge rule: settle those too; vehicle tests, below, stay out):
- `sim_combat`: `attack_move_own_movement::several_rejections_are_judged_again_within_the_budget`; `behaviours_attack::` `a_target_lost_in_the_fog_ends_the_attack_where_the_unit_stands`, `an_enemy_back_in_view_is_engaged_by_the_idle_unit`, `an_attacker_stops_when_its_centre_is_its_range_from_the_targets_edge`; `behaviours_idle::` `an_idle_unit_chases_within_its_leash_and_returns`, `own_and_neutral_units_are_never_picked_and_a_move_doesnt_engage`; `behaviours_patrol::` `two_failed_patrol_legs_in_a_row_end_the_patrol`, `a_queued_patrol_starts_from_where_the_order_before_it_ended`, `a_patrol_cycles_and_engages`; `behaviours_travel::` `a_followed_enemy_lost_in_the_fog_ends_the_follow_where_the_unit_stands`, `a_new_order_ends_a_follow`, `a_move_to_a_unit_follows_it`; `combat_phases::` `a_new_order_interrupts_aiming`, `a_target_leaving_range_cancels_the_aim_and_the_unit_goes_after_it`, `out_of_range_the_unit_closes_in_and_in_range_it_attacks`; `unit_orders::` `an_order_replaces_the_queue_and_a_queued_one_waits_its_turn`, `hold_stays_put_until_a_new_order_replaces_it`, `stop_halts_the_unit_where_it_is`; `target_lost::` `after_an_attack_lost_in_the_fog_the_unit_goes_on_to_its_queued_move`, `after_a_follow_lost_in_the_fog_the_unit_goes_on_to_its_queued_order`; `fog_delay::a_short_gap_in_sight_keeps_the_attack_and_the_follow`.
- `reach_inset`: `attack_behind_friends::no_room::eight_sabres_on_a_deployment_center_give_up_and_take_it_up_again`, `attack_behind_friends::no_room::in_a_narrow_passage_the_second_row_gives_up_the_chase`.
- The lib: `combat::phases::tests::tail_disjointed::a_target_that_walks_off_the_spot_during_firing_dodges`, `combat::projectiles::homing::tests::a_homing_missile_follows_a_target_that_walks_off_and_hits_it`, `sim::cast_on::tests::a_cast_range_is_from_the_casters_centre`.
**Ignored as failing at 32 frames a second**: `reach_inset/attack_behind_friends.rs:36`, `reach_inset/attack_behind_friends/no_room.rs:208` (`reach_inset`); `attack_behind_friends/main.rs:64` and `:82` (`sim_combat`). Run each by name with `-- --ignored`.
**Not yours** (other slices settle them; leave them failing): every vehicle test (the lib's `movement::drag`, `movement::follow`, `orders::turret`, `sim::stasis` tests; `sim_combat`'s `approach::` tests), `starting_exploration::an_old_replay_without_the_option_replays_to_its_recorded_hash` and the lib's `combat::projectiles::golden::golden_area_attacks_with_test_throwers` (recorded with the goldens at the end).

## How each test is settled
1. Run it alone, read its assertion and its doc comment, and find which of the line's rules moved its value (`--nocapture`, the test's own prints, or temporary prints you remove).
2. **Re-derive** the expected value from its terms: the arithmetic in the doc comment, updated to the line's rules (a stride's length and time, a turn's frames, a trip's legs), the new value following from it. Never paste an observed number without its derivation.
3. **A bound that is the test's own measure** (a soak's rate, how long a jam waits, a band measured at 16 frames a second): first find its source. If no design doc gives it, measure it again at 32 and pin it with its margin, the doc comment saying it is a measure. If a design doc gives it (cite where), a miss is not re-pinned: list it.
4. **A fault is listed, not fixed** (no code under `crates/*/src` changes): a unit that stalls, circles, walks the wrong way or never arrives, or a value no rule of the line explains. Give the test, what happens, and what your trace shows.
5. An ignored test that passes is un-ignored. One settled by 2 or 3 is un-ignored. One that still fails keeps its `#[ignore]`, its reason rewritten to say what fails and why now (present tense, no history words).

## Your goals, in this order (one commit of your own on top of the seven, `L2a: the line's combat tests`, amended after each)
1. **The base**: your first command's list.
2. **`sim_combat`'s failing tests**, each settled.
3. **`reach_inset`'s and the lib's**, each settled.
4. **The four ignored tests**, each settled.
5. **The checks**, once each at the end: `cargo test --workspace --test sim_combat --test reach_inset --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (only the tests that aren't yours, and the ones you list, fail); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; every comment line you add at most 120 characters.

## Running beside you
Other agents work on the vehicles' silhouettes (on master) and on the line's other slices, and gates run. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own on top of the seven, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Never amend the seven. Commit as soon as your first test is settled, and amend after each goal. If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond your tests**: no code under `crates/*/src`, no other program's tests, no goldens (they are recorded once at the end of the line), no defs, no docs except a test's own comments.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines: the base count; for each program, the tests re-derived (by name, one clause each: the rule that moved it), re-measured (its bound's old and new value), un-ignored; the faults listed (test, what happens, your trace); the tests left failing or ignored and why; the checks; your commit's hash.
