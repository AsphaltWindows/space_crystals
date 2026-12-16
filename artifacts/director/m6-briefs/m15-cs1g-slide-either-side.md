# Task M15-CS1g: the contact step straight across the heading: the slide on either side, the exit stream, the commit waits (M15-CS1)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at its code; its prints and scripts come with it) and build, in the background:
`git cherry-pick 1ae35c660 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a4c07ca2954839f7f/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
(The commit cherry-picks cleanly onto master, which has gained the infantry's settled toughness, the circle in `Shape` that no unit uses yet, and renames with no history in strings and names: the build recompiles.)

## The design (cite locations, never quote)
`systems/units.md > UnitCollision > Ground Collision`, its bullet on moving units steering round blockers: the contact step of infantry, hover vehicles, DrillUnits and TrackedVehicles is at 90 degrees to the unit's heading, straight sideways, its length the unit's own width (its Silhouette's size across its heading); which side: at a standing blocker the side of it the unit is already on, right first only dead centre; two moving units head-on both step right; a moving blocker passed the way the unit leans; sliding along the blocker's face unchanged; WheeledVehicles turn and graze (unchanged). A stride walker's contact step goes by its stride's steps (`systems/units.md > StrideMovement > Rules`, as built).
**At a slant** (`systems/units.md > UnitCollision > Ground Collision`, The contact step: At a slant, and Toward the side it isn't on): where the step across the heading would push the unit into the blocker's face (it met the face at a slant), it **slides along the face toward the side it is stepping toward**, whichever side that is: at a standing blocker, toward the side it is on; toward the other side where it is still committed to that side from an earlier step or has switched sides after 1 s; at a **moving** blocker, the way it leans. It keeps its commit, and nothing stalls. Square-on contacts, and slants where the step across is clear, are unchanged.
**A crowd at a Tunnel's exit may stall the stream** (`factions/syndicate/tunnels.md > Tunnel > Side A`): ejected with no rally point, or one right outside, the crowd may step a unit that isn't idle back onto the exit path's end; it isn't asked to clear it, so the rest wait, and that is accepted, as a building placed against an exit is. With a rally point farther out it doesn't happen. The eject's check is unchanged (own idle units on the spot step aside; others aren't asked).

## What is done (commit `1ae35c660`, WIP)
- **The contact step straight across the heading** (the earlier phases): at 90° to the heading, its length the unit's width; the side at a standing blocker the side it is on, right first dead centre; the slide along the face at a slant; `--lib collide::contact` green.
- **The slide narrowed** (the last phase, against the design now): only at a standing blocker, toward the side the unit is on. `around`'s standing branch in `movement/collide/contact.rs` (about 163 to 175) works out the side it's on and passes whether the side tried is that side into `sidestep` (about 227) from its calls (about 198 and 204; the lean's, about 180, passes false); at about 289, no slide where it isn't; the caller then tries the other side or waits. Its lib test beside the slant test (`contact/tests.rs` about 418) says a unit stepping on a side it isn't on, its step leaning into the face, doesn't slide. **The slide on either side as first built** is the phase before's, commit `80ede32be`: `git diff 80ede32be 1ae35c660 -- crates/sim/src/movement/collide/contact.rs crates/sim/src/movement/collide/contact/tests.rs` shows the narrowing.
- **The 16 failures** (listed below): with the narrowing, all still fail, three worse (forty Guards: 9 in, was 20, 30 needed; the Agents' layout at no income; a Recruit 457 ticks without delivering). The Tunnel's exit: the step's own (4 of 11 steps back), now accepted by the design (above). Forty Guards: the narrowing's (1072 of 1640 contact waits are units waiting out a commit to the side they aren't on). The rest not classified.
- **Its tools**, in your `target/` with the cache: `cs1f_prints.patch` (the latest prints: each contact step and wait under `CS_DEBUG=1`; `f1_prints.patch` the one before), `waits.awk` (the contact waits, and those waiting out a commit), `cs.awk`, `steps.awk`, `spot.awk`, `run16.sh`: read each before use (`head -30`). Apply a patch with `git apply target/<patch>` (adapt it where it no longer applies), and take it out with `git apply -R` before every commit.
- **Round infantry** (another worktree's, not merged) makes the infantry's Silhouettes circles and measures the side at a round blocker across the move. The 16 are infantry crowds: their causes are classified once it has merged and this work is rebased on it, not in this phase.

## The failures (16; the Director's run of commit `00f957509`, each with its message; for reference: only F1 to F3 are this phase's)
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

## Your calls, made (the Director's, from the design)
- **The slide on either side** (the design above): the narrowing goes. The slide along the face goes toward the side the unit is stepping toward, whichever it is, as first built (`80ede32be`); at a moving blocker, the way it leans. It keeps its commit: no switch and no wait for it.
- **The exit stream** (`factions/syndicate/tunnels.md > Tunnel > Side A`): `ten_guards_stream_out_of_the_exit_path` ejects with a rally point several grid units out and expects all ten out; its doc says that without one a stall there is accepted (citing the design). No test without a rally point (it would assert nothing).

## Goals, in this order (amend the commit after each; stop at the end of goal 3)
1. **The slide on either side** (the call above). The narrowing's lib test turned to the rule: a unit stepping toward the side it isn't on, its step across leaning into the face, slides along the face toward the side it is stepping toward. A lib test of a unit passing a **moving** blocker at a slant: it slides along it the way it leans instead of stopping. Each failing without the change where it can (say so); the slant test stays green. Then `cargo test --workspace --lib collide::contact`.
2. **The exit stream** (the call above): run it. All ten out, or what holds them (with the patch, `spot.awk`: who stands on the exit spot, idle or not, and from which step).
3. **The commit waits**: F2 (forty Guards) and F3 (the Agents' layout), each run alone with the patch under `CS_DEBUG=1 ... -- --nocapture 2> target/<short>.txt`, then `waits.awk`: the contact waits, and how many are a unit waiting out a commit (the design wants none: it slides). Each test's message, green or not. Fix nothing more here; the rest wait for round infantry.

## Checks, once each at the end
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace --test sim_game design_citations`; `cargo test --workspace --lib collide::contact`.

## Running beside you
**M15-AP2b38** (the approach to a firing position: `crates/sim/src/orders/approach*`, `orders/engage.rs`, `movement/follow.rs`, `tests/approach.rs`), and next **M18-R2b26** (round infantry: `movement/collide.rs` and its `shuffle`, `movement/yielding*`, `movement/space*`). Yours is the contact step (`movement/collide/contact*`), the exit-stream test and the prints. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`).

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-CS1: the contact step straight across the heading`. Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have (the patch out) and report what is left, as a map for the next agent.

## Don't
- **Moving any test's expectation** but the exit stream's (the call above), **the lane shift's side** (report it only), **the eject's check**, **the graze**, **the Diagonal step**, **the lean and the side commit's timing**, **the yielding**, **the push-apart**, **the stride's steps**, **round infantry**, **the goldens**, **the client**, **the computer players**, **a unit's numbers**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 14 lines:
- the slide on either side: what changed, and the two tests (failing without it, or why they can't);
- the exit stream: all ten out, or what holds them;
- the commit waits: F2's and F3's counts, and each test's message;
- the checks, each green or not;
- any gap.
