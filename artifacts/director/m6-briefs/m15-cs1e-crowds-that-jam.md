# Task M15-CS1e: the contact step straight across the heading: the crowds that jam (finishing M15-CS1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 00f957509 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab58c457694a6f9e4/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > UnitCollision > Ground Collision`, its bullet on moving units steering round blockers: the contact step of infantry, hover vehicles, DrillUnits and TrackedVehicles is at 90 degrees to the unit's heading, straight sideways, its length the unit's own width (its Silhouette's size across its heading); which side: at a standing blocker the side of it the unit is already on, right first only dead centre; two moving units head-on both step right; a moving blocker passed the way the unit leans; sliding along the blocker's face unchanged; WheeledVehicles turn and graze (unchanged). A stride walker's contact step goes by its stride's steps (`systems/units.md > StrideMovement > Rules`, as built).
**At a slant** (`systems/units.md > UnitCollision > Ground Collision`, The contact step, At a slant): where the step across the heading toward the side of the standing blocker the unit is on would push it into the blocker's face (it met the face at a slant, leaning away from that side), it **slides along the face toward the side it is on** instead: it keeps to that side, the shorter way, and doesn't stall. Square-on contacts, and slants where the step across the heading is clear, are unchanged; the side switch after 1 s still applies if it stays stuck.

## What is done (commit `00f957509`, WIP)
- `crates/sim/src/movement/collide/contact.rs`: `around` (about 137; a standing blocker's side across the heading about 163 to 174), `World::sidestep` (about 228; its Sideways branch about 257 to 302, the slant's fallback, the step along the face, about 287 to 296); the module docs (1 to 45) give the rule as built. Per unit: `Mover::step_aside`, `avoid_side`, `avoid_until` (`crates/sim/src/mover.rs` about 246 to 300); `Body::id` names a unit in a print inside `around`.
- Its lib tests green (`movement/collide/contact/tests.rs`); two moved tests handled (`units_dont_oscillate`, the Recruits' crowd floors).

## The failures left (16; the Director's run of commit `00f957509`, each with its message)
**Faults, by their messages** (a stream that stops, a unit that stands, a target taken and dropped again and again):
- F1 `sim_syndicate` `tunnel_network::eject::ten_guards_stream_out_of_the_exit_path` (`tunnel_network/eject.rs:115`): out are ids 2 to 7, not 8 to 11: four of ten never come out.
- F2 `sim_syndicate` `tunnel_network::crowds::forty_guards_enter_one_tunnel_and_come_out_again` (`crowds.rs:129`): "most of a crowd gets in: 20".
- F3 `sim_economy` `agent_gathering::jam::the_income_never_stops_and_no_agent_goes_a_minute_without_delivering` (`jam.rs:205`): layout (sideways, 1 grid unit, 5 Agents): Agent 3 delivers nothing in ticks 7101 to 8444 (1343 > 960); its income 10.65/s.
- F4 `sim_economy` `recruit_gathering::jam::four_recruits_on_one_patch_starve_one_another_by_turns` (`jam.rs:73`): "four: [122, 117, 132, 95] loads: one stands".
- F5 `sim_movement` `group_destinations::a_line_clicked_on_itself_closes_up` (`group_destinations.rs:182`): "#2 at [179.99, 330.29]: shoulder to shoulder".
- F6 `sim_combat` `attack_move_own_movement::a_unit_standing_still_judges_no_rejection_again` (`attack_move_own_movement.rs:383`): "tick 190: it stands, at [1147.85, 102.00]".
- F7 `reach_inset` `attack_behind_friends::no_room::eight_sabres_on_a_deployment_center_give_up_and_take_it_up_again` (`no_room.rs:462`): "#9 takes it up again out of its reach", flips at ticks 3, 47, 195, 216, 248, 276.
- F8 `reach_inset` `attack_move_reach::in_a_corridor_the_units_behind_give_up_their_chase_once` (`attack_move_reach.rs:84`): #6 takes the building twice ([None, 104, 113, 174]), not once.
**Moved numbers, by their messages** (for a later phase; don't take them up here):
- `reach_inset` `no_room::four_peacekeepers_attack_down_a_corridor_and_the_ones_behind_give_up` (`no_room.rs:250`): #6 fires at ticks 313 to 398, once the first unit is gone (tick 301) and the two ahead walk up; `no_room::in_a_corridor_the_units_behind_give_up_the_chase` (`no_room.rs:303`): positions at tick 519;
- `sim_combat`: `attack_behind_friends::under_an_attack_at_most_one_guard_in_a_column_is_left_without_a_shot` (`main.rs:48`: left out [0, 5], was [0, 6]); `attack_behind_friends::the_third_of_four_guards_in_a_column_is_still_going_round_after_220_ticks` (`main.rs:57`: it no longer goes round: every Guard fires); `behaviours_travel::a_static_object_behind_a_crowd_counts_as_reached_within_two_grid_units` (`behaviours_travel.rs:236`: completed in tick 110, its bound 75);
- `sim_economy`: `gathering_pass_through::gathering_drones_go_around_an_idle_drone_parked_in_the_strip` (`gathering_pass_through.rs:156`: "[9]"); `recruit_gathering::rules::recruits_mine_one_patch_together_and_unload_together` (`rules.rs:55`: "[2, 2]: 1.15 per second each");
- `sim_movement` `movement_yield::yielding::a_unit_stopped_on_its_sidestep_by_an_idle_one_asks_that_one_on` (`yielding.rs:432`: 3 sidesteps, not 2).
(Paths under `crates/sim/tests/`.)

## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **F1's cause.** Run it alone. Find where the four that never come out stand and why: a throwaway print, one line a tick, of the units near the exit (position, move, `step_aside`, `avoid_side`, and the contact step taken) over the 10 to 20 ticks where the stream stops. Compare with master's step: copy `git show HEAD~1:crates/sim/src/movement/collide/contact.rs` over the file (it builds as is: the commit's other changes are docs and tests), run the same print, then copy your saved file back (keep the copy in `target/`). Name the cause in the step: the side chosen, the length, the slant's test, a step into a wall or building, two units stepping into each other, a side kept too long.
2. **The fix, or the gap.** If the design says what the step should do there (`systems/units.md > UnitCollision > Ground Collision`), fix `contact.rs` to do it, with a lib test of that case beside the others in `contact/tests.rs`; else report the cause as a gap and leave the step as it is. Never make the test pass by changing its point.
3. **The faults again.** Run F1 to F8 (one cargo command: `cargo test --workspace --no-fail-fast --test sim_syndicate --test sim_economy --test sim_movement --test sim_combat --test reach_inset -- <the eight names>`, its output redirected to `target/faults.txt`, then grep its panics) and the contact lib tests: report each, green or its new message, and for each still failing whether F1's cause explains it (judged from a print of its stuck unit, at most a few calls each).

## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --lib collide::contact`.

## Running beside you
**M15-AP2b2** (the approach to a firing position: `orders/engage.rs`, `orders/aim.rs`, `orders/approach.rs`, `orders/world.rs`, their tests). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the contact step and the tests it moves.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-CS1: the contact step straight across the heading`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The moved numbers above** (a later phase), **the graze**, **the Diagonal step**, **the lean and the side commit's timing**, **the yielding**, **the push-apart**, **the stride's steps**, **round infantry**, **the goldens**, **the client**, **the computer players**, **the approach to a firing position**, **a unit's numbers** (HP, armour, speeds: some are settled, never changed for a test).
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: F1's cause (the units, the ticks, the step that goes wrong, and why); the fix and its test, or the gap; F1 to F8 after it (each, green or its message, and whether F1's cause explains it); the checks (each, green or not); any gap.
