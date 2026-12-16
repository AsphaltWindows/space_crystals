# Task M15-EN8: an idle unit making way steps out of the way: three tests the change moves, a request passed on (the eighth of nine phases of M15-EN)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last phase's worktree (built at nearly its code) and build, in the background:
`git cherry-pick 50973ab35 && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a704f96011b635507/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
- Entering: `systems/controls/commands.md > Enter`; `systems/mechanics/garrisoning.md` (Door, Entering); boarding: `systems/mechanics/carrying.md > Loading`.
- The stuck rule: `systems/controls/command_behaviors.md > MovingToLocation > Failure` (24 frames without getting closer, three re-route attempts after waits, then the walk fails).
- Infantry's movement: `systems/units.md > StrideMovement` (Rules: the turn by the fastest sequence, curve or turn in place); `systems/units.md > UnitCollision` (Collision Response, Ground Collision: making way, the push-apart).
- `systems/controls/behaviors.md > Core principle: predictable, not optimal`.
- The make-way sidestep: `systems/units.md > UnitCollision > Ground Collision`, Friendly yielding (one short sidestep out of the way; its distance and the yielder's side left open), Which side; Collision Response (a blocked move keeps the part along what blocks it); `systems/controls/command_behaviors.md > MovingToLocation > Occupied target location`.

## What is done (commit `50973ab35`, WIP; fmt clean; its last edit (debug lines out) not yet built)
- **The spot** (`crates/sim/src/movement/yielding.rs`): `Request.steps` and `Request.goal` (the mover's box at its goal, from `goal_of`, in `ask` and `ask_ahead`); `spot` (about 468): its side's two steps, the step slid along what blocks it (`slid`), the other side's two, then a bisection along the first step; a spot is clear on free tiles and clear of every unit but those that would yield to it; **out of the way** when its depth in the goal box is 0 or less, or less than the depth where the unit stands (`depth` and `aside` closures, about 470 to 480: `(me.half + half - (pos - goal).abs()).min_element()`).
- **The Bunker test** (`crates/sim/tests/bunker/garrison.rs` about 123 to 175, `sim_gdo_colonists`): #8 in at 84, #7 at 104, #6 at 122, #5 at 157; the Engineer steps north to (752, 680) by tick 72, then on north as each asks; each one's bound from its walk (`walk ..= 2 + walk + 2 + 24 * ahead`), its doc saying so.
- **Its tests, green**: the lib test `a_spot_is_the_first_step_that_is_clear_and_out_of_the_way` (`movement/yielding/tests.rs`: the first clear step, straight across when the diagonal is in the goal box, the bisection when both of a side's steps are taken); `a_sidestep_into_a_wall_slides_along_it` and `a_unit_on_the_goal_steps_off_it` (`crates/sim/tests/movement_yield/yielding.rs`, program `sim_movement`); the doc (`docs/architecture/movement-and-collision.md` about 76).
- **Not covered**: a request passed on (a yielder whose spot is blocked by an idle unit that would yield asks that one, at depth 1). The last phase's scene for it (Peacekeeper 1 at (300, y) ordered east, Peacekeeper 2 idle at (400, y), idle units at (430, 262) and (430, 338)) didn't reach it: the walker went round to the south by itself, Peacekeeper 2 stepped only about 5.6 su and touched neither neighbour. Not written since.
- **The spot's last resort** (`movement/yielding.rs` `spot` about 470, the `partial` closure about 514, its doc's item 4): the farthest clear point along the first step, or along the slid step when the first runs into a wall the unit stands against; lib test `a_unit_whose_first_step_runs_into_the_wall_it_stands_against_goes_along_it` (`yielding/tests.rs` about 212, helper `spot_on` about 170). The doc (`docs/architecture/movement-and-collision.md` about 76) doesn't give that fallback yet.
- **The soak** (`oriented::soak::seekers_among_other_units_under_random_orders_keep_the_invariants`): no invariant broke; seed 1's Hands arrive fewer (4 of 12 that end; master 12): the game parts from master's in tick 173 (a boxed-in Guard gets no spot and stands, where master's got a sidestep that couldn't move it either). Over eight seeds (`seeker_outcomes_over_eight_seeds`) the Hands arrive 199 and fail 100 (master 175 and 100), the Seekers 170 and 301 (master 185 and 278): the bound set to 4 (`tests/oriented/soak.rs` about 235), its doc saying so.
- **How to compare with master in one build**: `spot` in `yielding::apply` is the only change of behaviour (the changes in `movement.rs` and `collide.rs` are refactors): a temporary switch there (`Some(request.steps[0])` in place of `spot(..)`) replays master's sidesteps exactly, to set a test's run beside master's tick by tick. Take it out after.
- **Three tests not looked at** (master passes them):
  - `attack_behind_friends::no_room::four_peacekeepers_attack_down_a_corridor_and_the_ones_behind_give_up` (program `reach_inset`: `crates/sim/tests/reach_inset/attack_behind_friends/no_room.rs` about 195);
  - `holding::eject::eject_all_streams_the_pool_out_of_side_c_one_at_a_time` (`crates/sim/tests/holding/eject.rs` about 33);
  - `production::portal_stalls::a_portal_surrounded_by_units_holds_its_next_unit_until_the_first_is_out` (`crates/sim/tests/production/portal_stalls.rs` about 69).

## Goal, in this order (amend the commit after each; stop at the end of goal 4)
1. **The doc**: the last resort's fallback along the slid step, in the make-way part.
2. **The three tests**, one at a time (find a test's program by `grep -rl 'mod <module>' crates/sim/tests`; master's run beside yours by the switch above, a print per tick of the units concerned, both taken out after): each one's cause. Moved by the rule (an idle unit asked to make way steps to the first clear spot out of the mover's way): move the test to what the rule gives, checked by hand, its name and doc saying what it shows. Anything else is a fault: fix it, or report it if you can't. The corridor test is moved by the other task's change too (Range from the centre, on its own branch): move it for this change alone, on master's Range.
3. **A request passed on**: a scene where the walker can't go round (say a corridor two units wide, or walls), so the yielder's only clear spots are taken by an idle unit, which is asked in its turn (depth 1) and steps aside; the test checks both sidesteps (`mover.sidestep`: `dir`, `to`, `depth`) and that the walker gets through.
4. **The full run**: `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/full_run.txt` (no `head`), then `grep -c FAILED` and `grep -c 'test result'`, and `grep FAILED` for the list. Only the goldens and the client's replay should be left: by name (the next phase re-records them).

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M18-R1h** or its finisher (Range from the attacker's centre: `crates/sim/src/combat/`, most of `crates/sim/src/orders/`, `shape.rs`, their tests; in `reach_inset/attack_behind_friends/no_room.rs`, `in_a_narrow_passage_the_second_row_gives_up_the_chase`, not the corridor test; perhaps a few lines of the movement code, which the Director merges with yours). Keep out of those but for `orders/enter.rs`. The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the movement code, entering, their tests, the three tests above and the doc.

## Commit
The cherry-picked commit is yours: amend it; its subject `WIP M15-EN: an idle unit making way steps out of the way; infantry ordered in together all go in` (`WIP ` stays: the next phase re-records the goldens). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **The stuck rule's numbers**, **orders sent apart** in a test or a golden, **a line ordered, a spot looked for or a unit held at the door**, **vehicles' and aircraft's movement**, **Range** (the other task's), **the client**, **the computer players**, **re-recording a golden** (the next phase's).
- **The design.** A gap or contradiction goes in your report.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the doc; the three tests (each: its cause, moved or fixed); the request passed on (its test, green or not); the full run (the two counts; what is left, by name); fmt and clippy; any gap.
