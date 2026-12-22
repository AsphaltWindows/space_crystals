# Task ST1: infantry turn only between strides

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with one commit on top, not yet on master: the stuck rule's fix (another agent's; its gate runs beside you; never amend it). Cherry-pick it, seed your build cache from another agent's idle worktree, and build, in the background:
`git cherry-pick 005aa657a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ab856a86fcfc4c865/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`
Then make your own commit on top, `ST1: infantry turn only between strides`, amended as you go.

## The design (cite locations, never quote)
- `systems/units.md > StrideMovement > Rules`: **Turning only between strides** and its sub-items (the options not mid-stride and mid-stride; how far it turns in a frame; dead straight during a stride; walking on; stopping mid-stride; planning) are the rules you build. In the same section: Real movement, Starting, Start jitter (its "A unit already walking"), Stopping (the final step trimmed), Collisions, Unordered moves are walked too. The superseded "Turning: the fastest sequence" and its sub-items are history: the sim builds them today, and you remove them.
- `artifacts/designer/changes/0843-infantry-turn-only-between-strides.md`: short; read its Implementation impact and Verification.
- `systems/units.md > UnitCollision > Ground Collision` (moving units steer round blockers: the lane look-ahead, the contact step aside, which side) and `> Collision Response` (the blocked part of a step dropped).

## The map
- `crates/sim/src/movement/stride.rs`: `Stride` (the cycle's steps), `take` (a tick's step, moving the phase on: `Mover::stride`), `walks_curve` (the curve-or-turn-in-place choice, rolled out: to remove), `walk_to` (an unordered move's tick: the make-way sidestep and the push-apart nudge), `covered`; its module doc and lib tests.
- `crates/sim/src/movement/follow.rs`, `follow` (157 to about 480): one unit's tick along its path, every model's. A walker's parts: the waypoint advance (about 192–215: `next` moves past a waypoint within one step); the turn (about 250–286: `turn_toward` by the TurnRate, then the curve, `walks_curve`, or the turn in place, `stand` and `Orientation::Turning`); the step `d` (about 300–318); then the contact step (`world.step_aside`), the lane (`World::lane` and `lane_step`, `collide/lanes.rs`), the detour round standing units (`Mover::detour_end`), `creep_on`, the yielding requests (`yielding.rs`).
- `crates/sim/src/movement.rs`: `stand`, `turn_rate`, `wait`. `crates/sim/src/mover/`: the `Mover`, `hash.rs` (every field is hashed: a new one takes the next free tag), `sidestep.rs`, `aside.rs`; the start jitter's fields (`grep -n jitter`).
- Tests: `crates/sim/tests/stride.rs` (target `sim_movement`): the steps, the trimmed last step, the turns (`standing_sent_straight_behind_it_turns_on_the_spot` and `walking_sent_back_mid_stride_it_stops_and_turns_in_place`, both ignored; `standing_sent_a_little_behind_its_side_it_walks_off_in_a_curve` and `walking_sent_back_three_eighths_into_its_stride_it_walks_a_small_loop`, the curve), a blocked step, a stop mid-stride, a save mid-stride, the contact step, the doorway. `crates/sim/src/movement/follow/tests.rs`. `crates/sim/tests/start_jitter.rs`.
- **The speeds**: the sim's Peacekeeper walks 32 su a stride (16 ticks); the design's 144 su a second (72 su a stride) comes with the speeds' task on this line (ST0, beside you). Derive every distance in your tests from the def (its MaxSpeed and cycle), never a written 32 or 72.

## Decided (technical: the Director's)
1. **Mid-stride**: the stride's phase isn't at its start. Not mid-stride: standing, or the tick after a stride's cycle completed.
2. **At a joint** (not mid-stride, with somewhere to go), the unit aims at its steering point (6). If the angle to it is within one tick's turn (the TurnRate's worth, `turn_rate`: 45° a tick), it turns onto it and begins a stride in that tick: the turn first, then the stride's first step along the new facing. Otherwise it only turns, by one tick's worth, standing with its stride at its start, until the angle is within. No other mix: a stride never begins off its aim. So a standing unit sent straight behind turns 45° in each of 3 ticks, then turns its last 45° and steps in the 4th.
3. **During a stride**: no turn; each step goes along the facing the stride began with; the steering rules don't steer it. The stride ends at its cycle's end (a joint) or by a stop:
   - a new order, after the start jitter's wait (during which it carries on);
   - its goal reached (the final step trimmed);
   - a corner it chose to stop on (4);
   - a blocked step (5).
   A stop lasts no time: in the tick it stops it is standing, so it may turn and begin a stride in that same tick, at the stride's first step.
4. **A corner mid-stride**: when a stride begins, if its aim (a waypoint, not the goal) lies within the distance the stride covers, the plan picks the quicker of two, once for that stride:
   - (a) stop on it (the step trimmed to end on it), then turn toward the next point from standing;
   - (b) walk the stride out past it, then re-aim at the joint.
   Quicker means fewer ticks to the waypoint after it (or the goal, if nearer), rolled out from the stride's real steps and each option's turn ticks; a tie walks it out. Take (b) only where the stride's straight line to its end is clear for the unit (terrain, structures); otherwise (a). The choice is kept (hashed) to the stride's end, unless a stop of 3 comes first.
   A stride aimed at the goal stops on it, trimmed. A stride that passes beside its goal (a collision pushed it off its line) stops at its nearest point to the goal; from standing, it turns toward the goal and strides onto it.
5. **A blocked step** (Collision Response: the blocked part is dropped, and the facing never changes for it). A stride whose step a unit or an obstacle cuts to nothing stops, so that it can turn, and from standing takes the steering rules' direction (the contact step aside, on the side `world.step_aside` picks today). A step cut only in part goes on: the rhythm runs on.
6. **The steering point**: the steering rules decide where a walker heads, as today: the path's waypoint, the lane look-ahead's shifted point, the contact step aside, the detour round standing units. At a joint or standing, the direction they give is the aim of 2; they never turn a walker mid-stride. Asking idle friends to part (the yielding requests) isn't the walker's own move: it goes on every tick, as today.
7. **A cycle that isn't a whole number of ticks** (a speed factor): the stride ends at the first tick boundary at or after its cycle's end, that tick's step covering only the rest of the cycle. The time left over is carried into the next stride's first tick (stored, hashed), so a chain of strides keeps the average speed (MaxSpeed × the factor). After a stop nothing is carried: the stride starts at its first step. At the default cycle (16 ticks) nothing is ever left over.
8. **Unordered moves** (`walk_to`: the make-way sidestep, the push-apart nudge): from standing, by 2 (turn, then turn and begin), the stride stopping on its spot (trimmed).
9. **Remove** `walks_curve`, `MAX_ROLLOUT`, the curve branches of `follow` and `walk_to`, and the docs describing them.
Where a decision proves unworkable in the code, take the closest workable reading and say so in your report.

## Your goals, in this order (your commit, amended after each)
1. **The walker's tick** by the decisions, the code minimal and in its modules. The stride module's doc, and every doc the change touches (the sim's doc comments, `docs/architecture/`'s movement pages), in the new rule.
2. **Tests**:
   - the design's three Verification items as tests in `crates/sim/tests/stride.rs`: a standing Peacekeeper ordered straight behind (standing in ticks 1 to 3 while it turns 45° a tick, its last 45° and its first step in tick 4, then straight); a long diagonal walk (its facing changes only at joints, every 16 ticks, dead straight between); a new order mid-stride (it stops in the tick its order takes over, takes no further step along its old line, and sets off toward the new destination). Use the jitter option off, or the draw's known ticks, as `start_jitter.rs` does;
   - lib tests in the modules: the corner choice, both ways; the carried time (with a speed factor, the average holds over 10 strides); a stride's facing never changes;
   - the facing never changes mid-stride in a crowd: one test running a group move into a crowd (an existing `sim_movement` scene or a new one) that checks every walker's facing each tick against its stride's;
   - the four turn tests in `stride.rs`: the two ignored ones rewritten to the new rule and un-ignored; the two curve tests rewritten to the new rule, names included.
3. **The fallout**: once, at the end, `cargo test --workspace --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result' > target/st1_failures.txt`. Don't re-derive the moved tests: the line's slices do, after the speeds and the deviation rule. Count them per target, and look into any that shows a fault rather than a moved number: a walker that never arrives, walks into terrain, turns mid-stride, or panics. A fault in your code is yours to fix. The golden games fail: never re-record one.
4. **The checks**, once each at the end: `cargo test --workspace --lib`; `sim_movement`'s `stride::` tests green; `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; comment lines at most 120 characters.

## Running beside you
**ST0**, another agent on the same base, changes the infantry's and the Drone's numbers (the defs; the Drone's drag in `movement/drag.rs`): not your files. Two gates (the stuck fix's, the Assault Bike's) and two small tasks (the Arena's Tunnels; the start jitter's tests) also run. Your cargo runs wait for the build lock while theirs run.

## Commit
Your own commit, on top of the cherry-picked one (never amend that one), amended as you go (`git commit --amend`; never a second commit of your own), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **The design.** A gap or a contradiction goes in your report, never decided by you. No question numbers, change-entry numbers or phase names in code or comments, and no history words ("now", "was", "before", "no longer", "at 16"): cite design locations only, never quote.
- **Other movement models** (vehicles, drag, air, gliders), **the defs** and their numbers, **the stuck fix's code** (`movement/stuck.rs`).
- **Tests beyond your goals**: never loosen or re-derive a moved test. **The goldens.**
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 14 lines: the walker's tick (files, functions, new state and its hash tags); each decision built, and any found unworkable (why, and what you did); the tests, by name; the fallout per target (counts; any fault found and fixed); design gaps found; the checks; your commit's hash.
