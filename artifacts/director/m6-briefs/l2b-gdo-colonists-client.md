# Task L2b: the 32 fps line's GDO, Colonists and client tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is seven commits of movement changes, not yet on master. They moved about 140 tests, which are re-derived once, in slices by test program, before the line merges. This slice is `sim_gdo_colonists` without its vehicles, the client's `game` program and `sim_game`'s design citation check. It is **tests only**: no code under `crates/*/src` changes.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line's seven commits on it, seed your build cache from the line's own worktree, then list what fails, in the background:
`git cherry-pick 80ef6f056..72dccd9a1 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a53bf1c8b0a769605/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_gdo_colonists --test game --test sim_game --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/l2b_base.txt`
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
- `sim_gdo_colonists`: `bunker::garrison::four_peacekeepers_side_by_side_ordered_in_together_all_go_in`; `campus_research::improved_communications::with_improved_communications_the_raptor_and_the_twister_see_2_farther_and_the_operator_as_far` (if its value moves with a vehicle's drive, list it for the vehicles' agent); `colonists::a_drone_accelerates_to_four_space_units_a_frame`; `colonists_research::drone_mining::a_recruits_and_an_agents_loads_stay_as_they_were`; `defense_system::turret::every_missile_hits_a_running_peacekeeper`; `psion::` `a_psion_has_the_designs_stats`, `it_walks_up_and_strikes_once_every_16_frames`; `riot_shield::` `a_raised_shield_halves_the_speed`, `raising_and_lowering_take_the_toggle_time`; `riot_shield::toggle::` `the_type_switches_at_the_press`, `while_the_shield_goes_up_or_down_the_unit_is_slow_and_does_not_attack`.
- The client's `game` program: `client::qa::qa_commands_apply_at_their_ticks_and_the_overlay_shows_the_paths`; `commands::detection::an_undetected_mine_shows_nothing_and_a_detected_one_is_a_target`; `commands::mirage::f_casts_mirage_and_only_its_owner_tells_the_illusions_apart`; `commands::right_click::shift_right_clicks_queue_and_plain_ones_replace`; `commands::rocketman_ui::shift_r_after_a_move_queues_a_lock_on_a_structure`; `commands::shield_orders::` `only_the_unshielded_peacekeepers_carry_out_an_attack`, `shielded_peacekeepers_follow_an_enemy_that_the_guards_attack`; `fog::hidden_enemies_cannot_be_targeted_or_marked`; `fog_memory::area_attacks::a_revealed_shooters_projectile_at_your_object_shows_only_over_your_visible_tiles`; `fog_memory::shots::` `a_revealed_attackers_shot_at_a_third_players_hidden_unit_shows_only_over_your_vision`, `a_revealed_attackers_shots_show_from_the_fog_edge_at_your_unit_and_at_a_neutral`, `a_revealed_attackers_shots_at_your_unit_all_show_from_the_fog_edge`, `a_shot_from_an_attacker_not_revealed_shows_from_the_fog_edge`, `a_shot_from_the_fog_reveals_the_shooter_and_shows_only_from_the_fog_edge`.
- `sim_game`: `design_citations::copies::comments_copy_no_design` (a comment that copies the design: rewrite it to cite the design's location, under `crates/*/src` too; comments only).
**Not yours** (another agent settles the vehicles on the line; leave them failing): `sim_gdo_colonists`' `factory::raptor::its_turret_holds_its_target_while_the_hull_drives_and_turns_under_it`, `factory::raptor::it_hits_a_running_peacekeeper_from_range_5_every_1_75_seconds` and `factory::parking::five_raptors_and_five_twisters_park_round_the_default_rally_point`; the client's `replay::golden_games_play_back_in_the_client` (recorded with the goldens at the end of the line).

## How each test is settled
1. Run it alone, read its assertion and its doc comment, and find which of the line's rules moved its value (`--nocapture`, the test's own prints, or temporary prints you remove).
2. **Re-derive** the expected value from its terms: the arithmetic in the doc comment, updated to the line's rules (a stride's length and time, a turn's frames, a trip's legs), the new value following from it. Never paste an observed number without its derivation.
3. **A bound that is the test's own measure** (a soak's rate, how long a jam waits, a band measured at 16 frames a second): first find its source. If no design doc gives it, measure it again at 32 and pin it with its margin, the doc comment saying it is a measure. If a design doc gives it (cite where), a miss is not re-pinned: list it. A target whose design section is closed (it says the Director measures nothing more against it) gives no bound: re-pin it as a measure, citing that section.
4. **A fault is listed, not fixed** (no code under `crates/*/src` changes): a unit that stalls, circles, walks the wrong way or never arrives, or a value no rule of the line explains. Give the test, what happens, and what your trace shows.
5. An ignored test that passes is un-ignored. One settled by 2 or 3 is un-ignored. One that still fails keeps its `#[ignore]`, its reason rewritten to say what fails and why now (present tense, no history words).

## Your goals, in this order (one commit of your own on top of the seven, `L2b: the line's GDO, Colonists and client tests`, amended after each)
1. **The base**: your first command's list.
2. **`sim_gdo_colonists`' failing tests**, each settled.
3. **The client's and `sim_game`'s**, each settled.
4. **Any ignored test** in your programs whose reason says it fails at 32 frames a second, each settled.
5. **One new client test** in the `game` program, beside `own_and_other_players_structures_have_their_info_panels` (`crates/game/tests/hud.rs`): the local player selects a seen enemy Bunker manned by two of its owner's infantry; its InfoPanel shows the Bunker's name, its owner and its live HP (hurt it first), and no occupant icon or count (`core/entities.md > InfoPanel`: another player's structure shows name, owner and HP only). Your own Bunker manned the same way does show its occupants (the garrison's activity), so the test tells the two apart.
6. **The checks**, once each at the end: `cargo test --workspace --test sim_gdo_colonists --test game --test sim_game --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (only the tests that aren't yours, and the ones you list, fail); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates | grep '^+' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on the line's vehicles and its other slices, and gates run. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

## Commit
One commit of your own on top of the seven, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Never amend the seven. Commit as soon as your first test is settled, and amend after each goal. If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond your tests** (and the one new test): no code under `crates/*/src` (comments only, for the citation check), no other program's tests, no goldens (they are recorded once at the end of the line), no defs, no docs except a test's own comments.
- **Comments**: no question numbers, change-entry numbers, phase, slice or task names, commit hashes or history words ("now", "was", "before", "no longer", "used to", "at 16"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines: the base count; for each program, the tests re-derived (by name, one clause each: the rule that moved it), re-measured (its bound's old and new value), un-ignored; the faults listed (test, what happens, your trace); the tests left failing or ignored and why; the checks; your commit's hash.
