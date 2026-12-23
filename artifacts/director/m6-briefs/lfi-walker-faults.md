# Task LF-I: the walkers' and orders' faults on the 32 fps line

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director asks you to stop.**

## What this is
The 32 fps line is a branch not yet on master: seven commits of movement rules, the light vehicles' silhouettes (`WIP VS1b`) and slices of tests settled to them. The slices listed faults that only code fixes cure; you fix the walkers' and the orders' ones, each with a test, and settle the tests that follow from your fixes. Another agent fixes the vehicles' faults beside you.

## Your first command
Your worktree starts at origin/master, and its root is the directory your shell starts in (`pwd`). Put the line on it, seed your build cache from the vehicles' worktree (built on the line's code), then list what fails, in the background:
`git cherry-pick 80ef6f056..80b78c76b && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ac47f71cad850aecf/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo test --workspace --lib --test sim_economy --test sim_construction --test sim_combat --test reach_inset --test sim_cults --test sim_syndicate --test sim_gdo_colonists --test game --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/lfi_base.txt`
(If a cherry-pick stops on a conflict, stop and report it; don't resolve it.) Vehicle tests in the list are not yours.

## The line (`git log --oneline 80ef6f056..HEAD`; each commit's message and `docs/movement.md` say what it does)
The walkers' rules: `ST0` (numbers), `ST1` (turns only between strides), `ST2` (re-planning on deviation), `ST3` (the rejoin point), `M17-TR3` (the stuck rule's take-over); the stride and its carried share of a tick in `movement/stride.rs` (`Mover::stride_carry`). The slices' commits (`L1a`, `L2a`, `L1b`, `L2b`) are tests only.

## The design (cite locations, never quote)
- `systems/units.md > StrideMovement` (Rules: real movement, speed changes play the stride faster or slower, start jitter), `> Ground Collision`, `> Who yields`, `> Idle units push apart`.
- `systems/controls/command_behaviors.md > MovingToLocation` (re-planning, Stuck, Re-route attempts, Give up, Occupied target location), `> AttackMove`, `> AttackingObject`.
- `systems/mechanics/gathering.md` (the worker round trip); `factions/cults/units/recruit.md`, `factions/syndicate/units/agent.md`.

## Decided (the Director's, on open questions)
- **Q0330, proceeding on A** (strides count, a walker in its stride's fast part can dodge the Gunner's two-frame Firing): `gunner::a_peacekeeper_walking_across_the_line_of_fire_is_hit` gets `#[ignore = "Placeholder (Q0330): …"]`, its reason saying what happens (the shot at tick 21 missing a walker in the fast part of its stride).
- **Q0326 is answered** (stuck becomes not advancing along the plan): a later task builds it. Change none of the stuck clock's progress measures here; a fault that only that rule cures is listed.

## The faults (as the slices traced them)
1. **I3 and the stride's carried share.** The invariant I3 (`testing/invariants.rs`) fires when a walker's stride carries its leftover share of a tick into the next stride's first tick across a speed change: Inspire ending in `mirage::queue` (12.6 su against 7.2), the sludge's slow ending in `sludge::slow` (10.1 against 7.2), a slowed stride handing over to a full-speed one in three Riot Shield tests (`riot_shield`'s `a_raised_shield_halves_the_speed`, `the_type_switches_at_the_press` and `while_the_shield_goes_up_or_down_the_unit_is_slow_and_does_not_attack`), and a +4 Metabolism Militant turning round that moved 15.125 su in a tick (I3's limit 11.54; seen in a scene that was dropped). The five tests run with their invariant checks off. The slices' reading: I3 allows a stride's carry only while its speed factor isn't 1, so the first full-speed stride after slowed ticks, which begins with the carried leftover (a step of 1.5 ticks' span: 10.8 su for a Peacekeeper), trips it. Find which is wrong. If the carried share is real time left over, so the walker covers its stride's distance over the time that passed, I3 must allow it, with the allowance stated in its comment. If the carry is counted at the wrong speed, or twice, fix the stride. Then **turn the five tests' invariant checks back on**.
2. **Crowds of workers**: `recruit_gathering::crowds::recruits_mining_a_patch_facing_a_long_side…` (six Recruits on a 3-tile face: Recruit 7 delivers nothing for 4396 ticks, income 5.19 against 7.68 alone); `gathering_soak.rs:235` (ignored: 24 Drones sent by one right-click give 31.46 a second, but one goes 1760 ticks without a delivery, over the 30 s asserted); `agent_gathering/jam.rs:181` (ignored: six Agents sideways at 1 grid unit, a layout of waits, 2.13 a second). Trace each to its rule (who yields, the stuck take-over, the rejoin) and fix what breaks the design; a jam the design itself makes (moving units never yield to each other) is reported with its trace, not forced.
3. **The AttackMove's re-take** (`reach_inset`'s `attack_behind_friends::no_room::eight_sabres_on_a_deployment_center_give_up_and_take_it_up_again`, layout attack false, Column 64 250): Sabre 9 gives the building up by the Failure rule at tick 197, takes it up again on its order at 202 with no shot, out of range, and drops it again at 275; the test asks that an AttackMove takes the building up again only within weapon range. The layouts after it in the loop never ran.
4. **The rallied unit** (`production/rally.rs:123`, ignored): it exits at (716, 320), 52 su from the station's west wall, walks north and stops at the north wall (799, 237).
5. **A Peacekeeper sidestepping** a Shadebringer's way twice for about 2 ticks in `sludge::slow` (at y 768; the test's order was moved later to avoid it): say whether it's right by the design, and fix it if not.
6. **The seventh of eight Peacekeepers** (`attack_behind_friends/main.rs`, ignored): all eight in the line at 24 su fire at 32 frames a second, so none is left to go round. Re-stage the scene (tests only) so that one is, and settle it.
7. **More by message**: the movement program's slice is still running; the walkers' faults it finds come to you from the Director, appended to this brief.

## Your goals, in this order (one commit of your own on top of the line, `LF-I: the walkers' and orders' faults on the line`, amended after each)
1. **The base**: your first command's list.
2. **Fault 1**, the five tests' invariant checks on and passing.
3. **Faults 3 and 4.**
4. **Fault 2**, each of the three.
5. **Faults 5 and 6**, and the Gunner's test set aside.
6. **The tests your fixes move**, each settled (re-derived from its terms).
7. **The checks**, once each at the end: your first command's programs plus `sim_movement`, `sim_air` and the client's `game` (only vehicle tests and the ones you list fail); `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; every comment line you add at most 120 characters, measured: `git diff -U0 HEAD~1 -- crates docs | grep '^+' | awk 'length > 121'` prints no comment line; `docs/movement.md` updated where a rule changed.

## Running beside you
Another agent fixes the vehicles' faults on the line: leave the rejoin's and the turns' code (`movement/follow.rs`'s rejoin, `movement/turns`, `movement/tracked`, `movement/wheeled`, `sim/producers/park.rs`) to it, and tell the Director if a fix of yours needs them. Your cargo runs wait for the build lock while theirs run. The goldens are recorded once at the end of the line: never re-record one.

## Commit
One commit of your own on top of the line, amended as you go (`git commit --amend`; never a second commit), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Never amend the line's commits. Commit as soon as your first fix passes, and amend after each goal. If the Director asks you to stop, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.

## Don't
- **Anything beyond the goals**: the vehicles' code (above), the defs' numbers, the goldens, the AI, the design. A fix that needs a design rule changed is stopped and reported.
- **Comments**: no question numbers (but `Placeholder (Q0330)` and the marks you keep), change-entry numbers, phase or task names, commit hashes or history words ("now", "was", "before", "no longer", "at 16"); cite design locations only, never quote.
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 15 lines: the base count; each fault's cause and fix (files, functions, the rule) and its test; the tests your fixes moved; what's left and why; the checks; your commit's hash.

## Decided later by message (these stand over anything above)
- **Q0330 is answered by 0914 (A, strides count)**: a walker sometimes dodges the Gunner. `gunner::a_peacekeeper_walking_across_the_line_of_fire_is_hit` is not set aside but restored as a stride-aware check, renamed to say it: a Peacekeeper walking across a Gunner's line of fire is hit by some shots and dodges others, by its stride phase when Firing ends (`factions/cults/units/gunner.md`, FiringDuration). No Placeholder mark.
- **Fault 7, from the movement program's slice**: (a) `movement_yield`'s `a_unit_walks_through_its_own_idle_group`: the walker turns 11° off its line at a stride's end (tick 34, x ≈ 344) before meeting anyone, crosses the block's south half, idle units end up to 113 su from their places; the slice relaxed "through the middle" to "inside the block's box". Find why it turns; if a fault, fix it and restore "through the middle". (b) `stride.rs`'s ignored `a_walker_closes_to_contact_with_a_structure_s_face` (its scene doesn't reach contact: a turn only between strides, from standing): re-stage it (tests only) so it does, and settle it. On the line once the slice's commit is added; its hash comes by message.
- **Clippy**: the error at `crates/sim/tests/prayer_mobile/inspire.rs:103` (a doc list item's lazy continuation) is the line's own, fixed on the line; run the check as `cargo clippy --workspace --all-targets --keep-going -- -D warnings`, that one error expected.
- **The line's tip is `a49984707`** (the Inspire doc fix `dcde992e0`, which clears the clippy error, and the movement slice's tests, fault 7's): once your work is all in your own commit, `git rebase --onto a49984707 80b78c76b` (non-interactive, your commit only; on a conflict, stop and report). After it, clippy needs no `--keep-going`.
