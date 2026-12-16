# Task M15-CS1f: the contact step straight across the heading: the slide narrowed to the design, and each failure's cause (finishing M15-CS1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at its code), copy its print patch and scripts, and build, in the background:
`git cherry-pick 80ede32be && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a91d1d8cc7598de4b/target target && cp /home/iv/dev/space_crystals/.claude/worktrees/agent-a91d1d8cc7598de4b/target/f1_prints.patch /home/iv/dev/space_crystals/.claude/worktrees/agent-a91d1d8cc7598de4b/target/steps.awk /home/iv/dev/space_crystals/.claude/worktrees/agent-a91d1d8cc7598de4b/target/spot.awk target/ && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > UnitCollision > Ground Collision`, its bullet on moving units steering round blockers: the contact step of infantry, hover vehicles, DrillUnits and TrackedVehicles is at 90 degrees to the unit's heading, straight sideways, its length the unit's own width (its Silhouette's size across its heading); which side: at a standing blocker the side of it the unit is already on, right first only dead centre; two moving units head-on both step right; a moving blocker passed the way the unit leans; sliding along the blocker's face unchanged; WheeledVehicles turn and graze (unchanged). A stride walker's contact step goes by its stride's steps (`systems/units.md > StrideMovement > Rules`, as built).
**At a slant** (`systems/units.md > UnitCollision > Ground Collision`, The contact step, At a slant): where the step across the heading toward the side of the standing blocker the unit is on would push it into the blocker's face (it met the face at a slant, leaning away from that side), it **slides along the face toward the side it is on** instead: it keeps to that side, the shorter way, and doesn't stall. Square-on contacts, and slants where the step across the heading is clear, are unchanged; the side switch after 1 s still applies if it stays stuck.

## What the last phase found (no code change)
In `ten_guards_stream_out_of_the_exit_path`, the Tunnel's exit spot (926, 622) is held t171 to t232 by Guards that are moving, not idle, so the eject never asks them to clear it (`sim/network/ejects.rs` about 162). Their contact steps took them there, back toward the Tunnel and cut at its face:
- two straight across slanted headings (the design's step);
- two slides along a face on a side they weren't on (after a switch, and at a moving blocker): wider than the design's slide;
- one on a side kept from a lane shift (`collide/lanes.rs` about 241 sets `avoid_side` but not `avoid_until`).
After t140, 9 of 18 contact steps go back and 4 end against the Tunnel; on master, 5 of 41 and 1. **The Director has asked the Designer what should happen there** (the stream stopping is the rule's own outcome); your goals don't wait on it.

Its tools, copied into your `target/` by your first command:
- `f1_prints.patch`: prints each contact step under `CS_DEBUG=1`, in `movement/collide.rs` about 413, and the eject check. Apply it with `git apply target/f1_prints.patch`, and take it out with `git apply -R target/f1_prints.patch` before every commit.
- `steps.awk`: lists the contact steps begun, written for the Tunnel's face at y 622.
- `spot.awk`: lists who stands on the exit spot.
- To compare with master, copy `git show HEAD~1:crates/sim/src/movement/collide/contact.rs` over the file. It builds as is. Keep your own copy in `target/` and copy it back.

## The failures (16; the Director's run of commit `00f957509`, each with its message)
**Faults, by their messages** (a stream that stops, a unit that stands, a target taken and dropped again and again):
- F1 `sim_syndicate` `tunnel_network::eject::ten_guards_stream_out_of_the_exit_path` (`tunnel_network/eject.rs:115`): out are ids 2 to 7, not 8 to 11: four of ten never come out.
- F2 `sim_syndicate` `tunnel_network::crowds::forty_guards_enter_one_tunnel_and_come_out_again` (`crowds.rs:129`): "most of a crowd gets in: 20".
- F3 `sim_economy` `agent_gathering::jam::the_income_never_stops_and_no_agent_goes_a_minute_without_delivering` (`jam.rs:205`): layout (sideways, 1 grid unit, 5 Agents): Agent 3 delivers nothing in ticks 7101 to 8444 (1343 > 960); its income 10.65/s.
- F4 `sim_economy` `recruit_gathering::jam::four_recruits_on_one_patch_starve_one_another_by_turns` (`jam.rs:73`): "four: [122, 117, 132, 95] loads: one stands".
- F5 `sim_movement` `group_destinations::a_line_clicked_on_itself_closes_up` (`group_destinations.rs:182`): "#2 at [179.99, 330.29]: shoulder to shoulder".
- F6 `sim_combat` `attack_move_own_movement::a_unit_standing_still_judges_no_rejection_again` (`attack_move_own_movement.rs:383`): "tick 190: it stands, at [1147.85, 102.00]".
- F7 `reach_inset` `attack_behind_friends::no_room::eight_sabres_on_a_deployment_center_give_up_and_take_it_up_again` (`no_room.rs:462`): "#9 takes it up again out of its reach", flips at ticks 3, 47, 195, 216, 248, 276.
- F8 `reach_inset` `attack_move_reach::in_a_corridor_the_units_behind_give_up_their_chase_once` (`attack_move_reach.rs:84`): #6 takes the building twice ([None, 104, 113, 174]), not once.
**Moved numbers, by their messages**:
- `reach_inset` `no_room::four_peacekeepers_attack_down_a_corridor_and_the_ones_behind_give_up` (`no_room.rs:250`): #6 fires at ticks 313 to 398, once the first unit is gone (tick 301) and the two ahead walk up; `no_room::in_a_corridor_the_units_behind_give_up_the_chase` (`no_room.rs:303`): positions at tick 519;
- `sim_combat`: `attack_behind_friends::under_an_attack_at_most_one_guard_in_a_column_is_left_without_a_shot` (`main.rs:48`: left out [0, 5], was [0, 6]); `attack_behind_friends::the_third_of_four_guards_in_a_column_is_still_going_round_after_220_ticks` (`main.rs:57`: it no longer goes round: every Guard fires); `behaviours_travel::a_static_object_behind_a_crowd_counts_as_reached_within_two_grid_units` (`behaviours_travel.rs:236`: completed in tick 110, its bound 75);
- `sim_economy`: `gathering_pass_through::gathering_drones_go_around_an_idle_drone_parked_in_the_strip` (`gathering_pass_through.rs:156`: "[9]"); `recruit_gathering::rules::recruits_mine_one_patch_together_and_unload_together` (`rules.rs:55`: "[2, 2]: 1.15 per second each");
- `sim_movement` `movement_yield::yielding::a_unit_stopped_on_its_sidestep_by_an_idle_one_asks_that_one_on` (`yielding.rs:432`: 3 sidesteps, not 2).
(Paths under `crates/sim/tests/`.)

## Goal, in this order (amend the commit after each; stop at the end of goal 3)
1. **The slide as the design gives it**: only at a standing blocker, toward the side the unit is on (`systems/units.md > UnitCollision > Ground Collision`, At a slant). In `contact.rs` `around`'s standing branch (about 163 to 175), work out the side it's on (the offset's sign; `avoid_side` dead centre). Pass whether the side tried is that side into `sidestep` (about 227) from its calls (about 198 and 204), the lean's (about 180) passing false. At about 289, no slide where it isn't. Read what the caller does then (the other side, or a wait), and say so in the docs. Add a lib test beside the slant test (`contact/tests.rs` about 418, which stays green): a unit stepping on a side it isn't on, whose step across leans into the face, doesn't slide.
2. **The 16 again**: one cargo command, `cargo test --workspace --no-fail-fast --test sim_syndicate --test sim_economy --test sim_movement --test sim_combat --test reach_inset -- <the 16 names>`, its output redirected to `target/after_slide.txt`, then grep its panics; also `cargo test --workspace --lib collide::contact`. Report each test, green or its message.
3. **Each failure's cause**, the faults first, then the moved numbers, **at most 6 calls each**. With the patch applied, run the test alone under `CS_DEBUG=1 ... -- --nocapture 2> target/<short>.txt`. Then list its contact steps with an awk adapted from `steps.awk`: each step's tick, unit, heading, step, and whether it goes back from the unit's goal (the step against the way to its goal) or ends against a structure. Classify the test:
   - **(a) F1's cause**: steps across slanted headings carry units back, a crowd spreading outward into an exit, a doorway, a corridor's end, a patch's or hatch's face, or off a line;
   - **(b) another cause**: name it, with the ticks and the step;
   - **(c) a moved number**: no fault, the point holding.
   Move no expectation and fix nothing in this goal: it is evidence for the Designer. Take the patch out before committing.

## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --lib collide::contact`.

## Running beside you
**M19-A** (the infantry's settled MaxHP, Shields and armour: the infantry defs, their tests, the goldens). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the contact step.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-CS1: the contact step straight across the heading`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have (the patch out) and report what is left, as a map for the next agent.

## Don't
- **Moving any test's expectation**, **the lane shift's side** (report it only), **the eject's check**, **the graze**, **the Diagonal step**, **the lean and the side commit's timing**, **the yielding**, **the push-apart**, **the stride's steps**, **round infantry**, **the goldens**, **the client**, **the computer players**, **a unit's numbers**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 22 lines:
- the slide narrowed: what the caller does now, and the new test;
- the 16, one line each: green; or its class, (a), (b) or (c), with the unit, the ticks and the step that shows it;
- the tests not reached;
- the checks, each green or not;
- any gap.
