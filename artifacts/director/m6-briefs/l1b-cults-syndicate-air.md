# Task L1b: the 32 fps line's cults, Syndicate and air tests

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop; never after your first run alone.**

## What this is
The 32 fps line is seven commits of movement changes, not yet on master. They moved about 140 tests, which are re-derived once, in slices by test program, before the line merges. This slice is three programs, `sim_cults`, `sim_syndicate` and `sim_air`, without their vehicles. It is **tests only**: no code under `crates/*/src` changes.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line's seven commits on it, seed your build cache from the line's own worktree, then list what fails, in the background:
`git cherry-pick 80ef6f056..72dccd9a1 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a53bf1c8b0a769605/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --test sim_cults --test sim_syndicate --test sim_air --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/l1b_base.txt`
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
- `sim_cults`: `altar::orders::` `w_q_q_gives_the_first_militant_in_enhanced_constitution_for_25_space_crystals_in_96_ticks`, `both_gives_a_recruit_55_max_hp_4_damage_a_speed_of_2_3_and_14_ticks_of_firing_for_50_space_crystals`, `improved_metabolism_caps_a_hurt_recruit_s_hp_and_never_kills`; `augmentation::stats::` `a_recruit_s_amounts_follow_its_augmentations`, `armed_infantry_get_only_the_max_hp_and_the_speed`, `a_recruit_with_improved_metabolism_walks_faster`; `augmentation::kinds::a_recruit_trained_into_infantry_keeps_its_augmentations`; `augmentation::raw_reads::no_code_reads_a_unit_s_stats_past_the_accessors`; `cathedral::disciple::a_disciple_keeps_its_recruit_s_damage_and_gets_only_the_max_hp_and_speed_parts`; `gunner::a_peacekeeper_walking_across_the_line_of_fire_is_hit`; `mirage::queue::an_inspired_disciple_s_illusions_move_at_its_speed_and_lose_the_buff_with_it`; `prayer_mobile::inspire::` `inspire_next_to_recruits_they_move_and_punch_faster_for_10_s`, `a_militant_moves_and_attacks_faster_too_and_a_recast_restarts_the_10_s`.
- `sim_syndicate`: `null_chamber::buff::with_urgency_a_buffed_guard_plays_its_stride_a_fifth_faster`; `popup::blocking::` `a_lowered_popup_is_walked_over`, `a_raised_popup_blocks_a_walker`, `its_owners_idle_unit_over_it_is_pushed_off_and_it_rises`; `sludge::slow::` `a_peacekeeper_crossing_the_trail_moves_at_0_6_of_its_speed_in_it_and_for_2_s_after`, `a_guard_whose_box_reaches_into_the_trail_but_whose_centre_stays_out_is_not_slowed`; `tunnel_network::crowds::` `twenty_guards_file_in_without_pausing`, `units_come_out_unhindered_while_others_go_in`; `tunnel_network::saves::a_game_with_units_inside_goes_on_alike_after_a_save_and_in_a_replay`.
- `sim_air`: `airfield::braking::a_hornet_drifts_to_rest_by_drag_alone_and_a_ground_hover_unit_brakes`; `holding::evacuation::` `ten_recruits_appear_on_the_armorys_tiles_at_once_then_spread`, `evacuees_appear_inside_the_footprint_whatever_stands_round_it`, `no_evacuee_lands_on_ground_it_cant_stand_on`.
**Ignored as failing at 32 frames a second** (`sim_syndicate`): `null_chamber/buff.rs:150`, `popup/blocking.rs:96`, `tunnel_network/eject.rs:102`. Run each by name with `-- --ignored`.
**Not yours** (another agent settles the vehicles on the line; leave them failing): `sim_cults`' `bastion::ride::infantry_board_it_while_it_drives` and `hand_of_heaven::hull::its_own_infantryman_in_the_way_of_its_hull_stops_it_then_steps_aside`; `sim_air`'s `transport::boarding::a_guard_walks_after_a_transport_driving_away_and_boards_it_on_its_way` and `transport::surfacing::while_it_surfaces_its_spot_holds_a_guard_back_until_it_is_up`. The goldens are recorded once at the end of the line.

## How each test is settled
1. Run it alone, read its assertion and its doc comment, and find which of the line's rules moved its value (`--nocapture`, the test's own prints, or temporary prints you remove).
2. **Re-derive** the expected value from its terms: the arithmetic in the doc comment, updated to the line's rules (a stride's length and time, a turn's frames, a trip's legs), the new value following from it. Never paste an observed number without its derivation.
3. **A bound that is the test's own measure** (a soak's rate, how long a jam waits, a band measured at 16 frames a second): first find its source. If no design doc gives it, measure it again at 32 and pin it with its margin, the doc comment saying it is a measure. If a design doc gives it (cite where), a miss is not re-pinned: list it. A target whose design section is closed (it says the Director measures nothing more against it) gives no bound: re-pin it as a measure, citing that section.
4. **A fault is listed, not fixed** (no code under `crates/*/src` changes): a unit that stalls, circles, walks the wrong way or never arrives, or a value no rule of the line explains. Give the test, what happens, and what your trace shows.
5. An ignored test that passes is un-ignored. One settled by 2 or 3 is un-ignored. One that still fails keeps its `#[ignore]`, its reason rewritten to say what fails and why now (present tense, no history words).

## Your goals, in this order (one commit of your own on top of the seven, `L1b: the line's cults, Syndicate and air tests`, amended after each)
1. **The base**: your first command's list.
2. **`sim_cults`' failing tests**, each settled.
3. **`sim_syndicate`'s and `sim_air`'s**, each settled.
4. **The three ignored tests**, each settled.
5. **The checks**, once each at the end: `cargo test --workspace --test sim_cults --test sim_syndicate --test sim_air --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'` (only the tests that aren't yours, and the ones you list, fail); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates | grep '^+' | awk 'length > 121'` prints nothing that is a comment.

## Running beside you
Other agents work on the line's vehicles and its other slices, and gates run. Your cargo runs wait for the build lock while theirs run. The Designer's and the Art Director's sessions commit their own files to master.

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
