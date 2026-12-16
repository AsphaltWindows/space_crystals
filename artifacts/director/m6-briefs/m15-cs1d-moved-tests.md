# Task M15-CS1d: the contact step straight across the heading: the tests it moves (finishing M15-CS1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from its worktree (built at its code) and build, in the background:
`git cherry-pick 029627f68 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a18141668c3e3ee77/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > UnitCollision > Ground Collision`, its bullet on moving units steering round blockers: the contact step of infantry, hover vehicles, DrillUnits and TrackedVehicles is at 90 degrees to the unit's heading, straight sideways, its length the unit's own width (its Silhouette's size across its heading); which side: at a standing blocker the side of it the unit is already on, right first only dead centre; two moving units head-on both step right; a moving blocker passed the way the unit leans; sliding along the blocker's face unchanged; WheeledVehicles turn and graze (unchanged). A stride walker's contact step goes by its stride's steps (`systems/units.md > StrideMovement > Rules`, as built).
**At a slant** (`systems/units.md > UnitCollision > Ground Collision`, The contact step, At a slant): where the step across the heading toward the side of the standing blocker the unit is on would push it into the blocker's face (it met the face at a slant, leaning away from that side), it **slides along the face toward the side it is on** instead: it keeps to that side, the shorter way, and doesn't stall. Square-on contacts, and slants where the step across the heading is clear, are unchanged; the side switch after 1 s still applies if it stays stuck.

## What is done (commit `029627f68`, WIP; fmt, clippy, `design_citations` and `playtest_docs` green; the contact tests green)
- `crates/sim/src/movement/collide/contact.rs` (`World::sidestep`, about 231, its Sideways branch about 257 to 305; `around`, about 150): the Sideways step along the move turned 90° toward the side, its length the Silhouette's size across that line, a box heading exactly along an axis keeping the axis step; the side at a standing blocker in the heading's terms; at a slant, where the step across isn't free in its first tick and leans into the face, master's step along the face to the same side; the module docs (1 to 45) give the rule as built.
- Its tests: `movement/collide/contact/tests.rs` (nine, green).

## The tests it moves (the Director's gate of that commit)
40 fail (4653 pass; fmt, clippy and the seed sweep green): 21 goldens and the client's replays (not yours), and these 18, in the order to take them (program, then the test, then where it panics):
1. `sim_movement`: `movement_collision::crowds::units_dont_oscillate` (`tests/movement_collision/crowds.rs:156`)
2. `sim_economy`: `recruit_gathering::crowds::four_and_five_recruits_on_one_two_tile_face_work_without_a_jam` (`recruit_gathering/crowds.rs:55`)
3. `sim_economy`: `agent_gathering::jam::the_income_never_stops_and_no_agent_goes_a_minute_without_delivering` (`agent_gathering/jam.rs:205`)
4. `sim_syndicate`: `tunnel_network::crowds::forty_guards_enter_one_tunnel_and_come_out_again` (`tunnel_network/crowds.rs:129`)
5. `sim_syndicate`: `tunnel_network::eject::ten_guards_stream_out_of_the_exit_path` (`tunnel_network/eject.rs:115`)
6. `reach_inset`: `attack_behind_friends::no_room::four_peacekeepers_attack_down_a_corridor_and_the_ones_behind_give_up` (`reach_inset/attack_behind_friends/no_room.rs:250`): the corridor; on master the last Peacekeeper stepped east out of its reach and dropped its chase; find what it does now and whether it fires once there is room (the first unit removed in tick 301, the two ahead walking up): if it fires, assert it as for the two ahead
7. `reach_inset`: `attack_behind_friends::no_room::in_a_corridor_the_units_behind_give_up_the_chase` (`no_room.rs:303`)
8. `reach_inset`: `attack_move_reach::in_a_corridor_the_units_behind_give_up_their_chase_once` (`reach_inset/attack_move_reach.rs:84`)
9. `reach_inset`: `attack_behind_friends::no_room::eight_sabres_on_a_deployment_center_give_up_and_take_it_up_again` (`no_room.rs:462`)
10. `sim_combat`: `attack_behind_friends::under_an_attack_at_most_one_guard_in_a_column_is_left_without_a_shot` (`attack_behind_friends/main.rs:48`)
11. `sim_combat`: `attack_behind_friends::the_third_of_four_guards_in_a_column_is_still_going_round_after_220_ticks` (`attack_behind_friends/main.rs:57`)
12. `behaviours_travel::a_static_object_behind_a_crowd_counts_as_reached_within_two_grid_units` (`behaviours_travel.rs:236`; its program: `grep -l behaviours_travel crates/sim/tests/sim_*.rs`)
13. `sim_combat`: `attack_move_own_movement::a_unit_standing_still_judges_no_rejection_again` (`attack_move_own_movement.rs:383`)
14. `sim_movement`: `group_destinations::a_line_clicked_on_itself_closes_up` (`group_destinations.rs:182`)
15. `sim_movement`: `movement_yield::yielding::a_unit_stopped_on_its_sidestep_by_an_idle_one_asks_that_one_on` (`movement_yield/yielding.rs:432`)
16. `sim_economy`: `gathering_pass_through::gathering_drones_go_around_an_idle_drone_parked_in_the_strip` (`gathering_pass_through.rs:156`)
17. `sim_economy`: `recruit_gathering::jam::four_recruits_on_one_patch_starve_one_another_by_turns` (`recruit_gathering/jam.rs:73`)
18. `sim_economy`: `recruit_gathering::rules::recruits_mine_one_patch_together_and_unload_together` (`recruit_gathering/rules.rs:55`)
(Paths under `crates/sim/tests/`.)

## Goal, in this order (amend the commit after each group; stop when your context nears its limit, reporting what is left)
For each test above, the goldens aside, in the order listed: run it alone (`cargo test --workspace --test <program> <name>`, or `--lib`), read its failure, and find **why** with a throwaway print of the ticks around it (the units' steps, sides and moves; 10 to 20 ticks, one line a tick):
- **its point holds, a number moved** (an arrival, a tick, a position, a count, from a step across the heading where a step along the face was): move the expectation to what the new step gives, checked by hand, its doc saying why; or
- **its point fails** (a jam, a unit that never arrives, never fires, never delivers, a stream that stops): that is a fault: find its cause in the step (the side, the length, the slant's test, the moving blocker), fix it if the design says how (`systems/units.md > UnitCollision > Ground Collision`), else report it with the cause and leave the test failing for the Director; never bend a test's point to pass.
**The goldens and the client's replays**: don't run or re-record them (the next phase does).

## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; the contact tests (`cargo test --workspace --lib collide::contact`).

## Running beside you
**M15-AP2b** (the approach to a firing position: `orders/engage.rs`, `orders/aim.rs`, `orders/attack_ground.rs`, `orders/approach.rs`, their tests). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the contact step and the tests it moves.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-CS1: the contact step straight across the heading` until every non-golden test above is green or reported. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69

## Don't
- **The graze**, **the Diagonal step**, **the lean and the side commit's timing**, **the yielding**, **the push-apart**, **the stride's steps**, **round infantry**, **the goldens**, **the client**, **the computer players**, **the approach to a firing position**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: each test you handled, one line (moved: what and why; or fault: what and its cause; or fixed: the fix); the tests not reached; the checks (each, green or not); any gap.
