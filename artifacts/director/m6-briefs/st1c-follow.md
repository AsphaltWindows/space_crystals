# Task ST1c: the walker's tick in `follow`, between strides only

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

**Your context is the constraint**: the two agents before you ran out of it, the first reading, the second writing. Read only the lines the plan names (`grep -n`, then 20 lines at a time); make each change in as few edits as you can (one per function); filter every cargo output (`grep -E '^error' -A7 | head -40`).

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with two commits on top, neither on master: the stuck rule's fix (another agent's; never amend it) and the WIP of the agents before you (yours: amend it). Cherry-pick them one at a time, seed your build cache from the last agent's worktree, and build, in the background (it fails, on the two known causes below):
`git cherry-pick 302568199 && git cherry-pick 501c0971a && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-ad6225a48a4918b76/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo build --workspace --all-targets -q 2>&1 | grep -E '^error' -A7 | head -30`

## The spec
**The decisions below are the spec you build: don't read the design docs.** In comments, cite `systems/units.md > StrideMovement > Rules` (Turning only between strides), `> UnitCollision > Collision Response` and `> Ground Collision`, never quoting. The rule in one line: an infantry unit never turns while striding; not mid-stride it may do nothing, just turn (up to its TurnRate's worth a tick), turn and begin a stride, or just begin one; mid-stride it continues straight or stops.

## Done by the agents before you (the WIP; build on it, don't redo it)
- `Mover` (`crates/sim/src/mover.rs`): `stride_stop: Option<Vec2>`, the point the stride stops on (hash tag 25 while `Some`); `stride_carry: f32`, the cycle's share left over (hash tag 26 while not 0); both out of saves while unset. `Mover::end_stride()` clears the phase, the stop and the carry; it is called from `stand`, `stop`, `separate.rs` (about 109) and `go_to`. `crates/sim/src/jitter.rs`: `swap_back`, `swap_in` (a new order's stop).
- `crates/sim/src/movement/stride.rs`, written whole: **don't read its bodies**; the doc comment above each function is its contract (`grep -n 'pub(super) fn' crates/sim/src/movement/stride.rs`, then the doc lines above the one you call):
  - `take(movement, mover) -> f32`: this tick's step, the phase moved on, the carry kept; a cycle's end clears `stride_stop`;
  - `upcoming(movement, mover) -> f32`: the same step, the phase not moved;
  - `length(movement) -> f32`: a whole cycle's distance;
  - `trimmed(pos, ahead, step, stop) -> Option<Vec2>`: where a step along `ahead` ends trimmed to `stop` (`None`: the stop is beyond the step, which goes on whole);
  - `corner(movement, mover, world, pos, heading, corner, beyond) -> Option<Vec2>`: `Some(corner)` if stopping on it is quicker than walking the stride out (or the stride's line isn't clear), else `None`;
  - `walk_to(...)`: the unordered moves' tick by the rules; `walks_curve` and `MAX_ROLLOUT` are gone.
- **It doesn't build**: `follow.rs` (about 270) calls `stride::walks_curve`; `corner` calls `World::tiles_free`, private.

## Your plan (the agent before you made it: follow it; where a step doesn't work, do the nearest thing that keeps the decisions and say why in your report)
1. **`crates/sim/src/movement/collide.rs`**: make `tiles_free` (about 122) and `turned_90` (about 98) `pub(super)`. Add `World::straight_on(&mut self, pos, d, snap, touched) -> Moved` after `resolve_for` (about 349): the mid-stride move, never round a unit. On a blocked tile it slides as `resolve_for`'s tile branch does (pull that branch out into a helper both call); on a unit, `up_to` it (about 232), going on past it only as `resolve_for` does for a blocker moving along `d`; else the whole step, onto `snap`. (`World::straight` in `collide/straight.rs` is the doorway walk, another thing: keep it.)
2. **`crates/sim/src/movement/follow.rs`, `follow`** (157 to about 480):
   - about 192: `let step = stride::upcoming(movement, mover);` in place of `take` (drop `phase`); walkers skip today's turn block (about 252–318: `walks_curve` and the turn in place); other models keep it as it is;
   - **mid-stride** (`mover.stride != 0.0`): `d` is the facing times `step`, trimmed by `stride::trimmed` to `mover.stride_stop`, and to the goal when `next == last` and `dist <= step`; moved with `world.straight_on`. Trimmed to nothing (on its stop or past it): `mover.end_stride()`, then the joint's branch below in the same tick (a stop takes no time). Otherwise `stride::take`; `yielding::ask` as today; `yielding::ask_ahead`'s shift from `world.lane(...)`, not `lane_step`, so `avoid_side` doesn't change;
   - **at a joint** (`mover.stride == 0.0`): today's steering for `moved` (`world.step_aside`, `lane_step`, `resolve_for`). The aim: the contact step's end; when the lane step was taken, `ahead * stride::length(movement) + turned_90(ahead, Side::Right) * shift`; `to` when `moved` goes straight at the target (parallel within 1e-3) or nowhere; else `moved.pos - pos`. `math::turn_toward` the aim by `turn_rate`. **Not done**: `yielding::ask`, `stand`, `Orientation::Turning(target)`, return false. **Done**: the stop is the contact step's end, the target if `next == last`, else `stride::corner(.., path[next + 1])`, computed before `take`; then `take`; for a lane, the step taken again with `straight_on` along the facing; `stride_stop` set only if `mover.stride != 0.0` after `take`;
   - **after `*pos = moved.pos`**: `end_stride` if the step reached its stop, or `moved.pos == from` (decision 5);
   - the Facing paragraph of `follow`'s doc rewritten by the rule.
3. **`crates/sim/src/movement/yielding.rs`** (about 374) **and `separate.rs`** (about 94): `end_stride` when `World::shuffle` cuts a walker's step to nothing (decision 5 for the unordered moves).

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
6. **The steering point**: the steering rules decide where a walker heads, as today: the path's waypoint, the lane look-ahead's shifted point, the contact step aside, the detour round standing units. At a joint or standing, the direction they give is the aim of 2; they never turn a walker mid-stride. **A contact step aside** is a stop point: the stride heading for it stops on its end (trimmed), so it never walks a whole stride sideways. **A lane**: the stride is aimed to end in the lane, along the way ahead times the stride's length plus the lane's shift (`world.lane`), not along the one-step `lane_step` direction, which a whole stride would carry past the lane. Asking idle friends to part (the yielding requests) isn't the walker's own move: it goes on every tick, as today.
7. **A cycle that isn't a whole number of ticks** (a speed factor): the stride ends at the first tick boundary at or after its cycle's end, that tick's step covering only the rest of the cycle. The time left over is carried into the next stride's first tick (stored, hashed), so a chain of strides keeps the average speed (MaxSpeed × the factor). After a stop nothing is carried: the stride starts at its first step. At the default cycle (16 ticks) nothing is ever left over.
8. **Unordered moves** (`walk_to`: the make-way sidestep, the push-apart nudge): from standing, by 2 (turn, then turn and begin), the stride stopping on its spot (trimmed).
9. **Remove** `walks_curve`, `MAX_ROLLOUT`, the curve branches of `follow` and `walk_to`, and the docs describing them.
Where a decision proves unworkable in the code, take the closest workable reading and say so in your report.

## Your goals, in this order (your commit, the WIP, amended after each; its subject `ST1: the walker's tick between strides`)
1. **The code**, the plan's three steps: it builds (`cargo build --workspace --all-targets`) and `cargo clippy --workspace --all-targets -- -D warnings` is clean. Amend after each step (WIP subject).
2. **The lib tests**: `cargo test --workspace --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. `crates/sim/src/movement/tests.rs`, `a_sharp_corner_is_taken_by_the_quicker_sequence` (about 248), rewritten as the corner choice, both ways (a sharp corner stopped on, a shallow one walked out). Two new lib tests: ten strides chained at a speed factor cover ten cycles' distance in ten cycles' ticks over the factor (to a tick); a walker's facing never changes mid-stride in `follow`. Any other lib failure: a fault of your code fixed, or listed (the base's `sim::spot_work::tests::those_who_wait_further_out_move_in_as_room_frees` fails without your code: list it).
3. **A smoke run**: `cargo test --workspace --test sim_movement stride:: 2>&1 | grep -E '^test |test result'`. For each failure, one line: a moved number (left for the next agent) or a fault (a walker that never arrives, walks into terrain, turns mid-stride, panics): fix the faults.
4. **The docs** the change touches: `follow`'s Facing paragraph, `docs/architecture/`'s movement pages (`grep -rln -i -E 'curve|turn in place' docs/architecture`). Then `cargo fmt --all -- --check`, clippy again, and amend without `WIP`.
**Not yours**: the design's Verification tests, the crowd test, the four turn tests in `crates/sim/tests/stride.rs`, the fallout of the other targets: the agent after you writes them on your code.

## Running beside you
Other agents work on the units' numbers (on the same base as yours, other files), the Arena's Tunnels, the start jitter's tests and the Warden. Your cargo runs wait for the build lock while theirs run.

## Commit
Your commit (the second cherry-picked, the WIP), its message ending with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
Amend only your own commit, never the first. When the Director's context message comes, amend what you have, `WIP ` at the start of the subject, and report what is left, as a map for the next agent.
Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.

## Don't
- **The design docs**: don't read them (the decisions are the spec). A gap or a contradiction you meet goes in your report, never decided by you. No question numbers, change-entry numbers or phase names in code or comments, and no history words ("now", "was", "before", "no longer", "at 16"). Comment lines at most 120 characters.
- **Reading**: only the lines the plan names and those your edits need (`grep -n`, then 20 lines at a time); never a whole file.
- **Other movement models** (vehicles, drag, air, gliders), **the defs**, **the stuck fix's code** (`movement/stuck.rs`), **the integration tests** (but the lib tests of goal 2). **The goldens.**
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: what is built (files, functions) and whether it builds; each part of the plan built, or changed (why, what you did); the lib tests (rewritten, new, failing); the smoke run (each failure: moved or fault, and the faults fixed); the docs; the checks; your commit's hash.
