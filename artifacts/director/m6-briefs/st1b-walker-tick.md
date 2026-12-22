# Task ST1b: the walker's tick, between strides only

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two, **each under the machine's build lock** so that another agent's builds and yours take turns: `flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo …` (the lock file exists; flock only opens it; a run can wait a while for the lock, end your turn as for any cargo run). Your builds are capped at 4 parallel jobs: don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

**Hand back only when every goal is done, or when the Director's context message comes; never after your first run alone.**

## Your first command
Your worktree starts at origin/master; its root is the directory your shell starts in (`pwd`), and every path you write starts with it. Your base is master with two commits on top, neither on master: the stuck rule's fix (another agent's; never amend it) and the WIP of the agent before you (yours: amend it). Cherry-pick them one at a time, seed your build cache from that agent's worktree, and build, in the background:
`git cherry-pick 94ab0990d && git cherry-pick 2f21a2cbd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a2eb0f3716ab600d3/target target && flock /tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/build.lock cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The spec
**The decisions below are the spec you build: don't read the design docs.** In comments, cite `systems/units.md > StrideMovement > Rules` (Turning only between strides), `> UnitCollision > Collision Response` and `> Ground Collision`, never quoting. The rule in one line: an infantry unit never turns while striding; not mid-stride it may do nothing, just turn (up to its TurnRate's worth a tick), turn and begin a stride, or just begin one; mid-stride it continues straight or stops.

## Done by the agent before you (the WIP; build on it, don't redo it)
- `Mover` (`crates/sim/src/mover.rs`): `stride_stop: Option<Vec2>`, the point the stride stops on (hash tag 25 while `Some`); `stride_carry: f32`, the cycle's share left over (hash tag 26 while not 0); both out of saves while unset. `Mover::end_stride()` clears the phase, the stop and the carry; it is called from `stand`, `stop`, `separate.rs` (about 109) and `go_to`, so a new leg ends the stride.
- `crates/sim/src/jitter.rs`: `swap_back` copies both fields back from the walk while the unit waits; `swap_in` calls `end_stride` in the tick the new path takes over (decision 3's stop for a new order).
- Built at the last edit, not confirmed: your first build tells.

## The map (the agent before you traced it; read only these lines)
- **`crates/sim/src/movement/stride.rs`**: in `step_from`, end the cycle at 1.0 (with a small epsilon) and return the carry; `take` adds the carry at a stride's start (decision 7). A new `upcoming` (the next step without moving the phase). A new `corner(...)`: roll out (a) stop on the corner, then turn, against (b) walk the stride out, then turn, the turn ticks counted by `math::turn_toward`, a tie to (b); (b) only if the line to the stride's end has no blocked tile (make `tiles_free` in `crates/sim/src/movement/collide.rs` `pub(super)`). Rewrite `walk_to` by decisions 2 and 8. Delete `walks_curve`, `MAX_ROLLOUT` and the curve's docs; rewrite the module doc.
- **`crates/sim/src/movement/follow.rs`, `follow`**: the waypoint advance (about 192–205) uses `stride::upcoming`. The curve branch (about 252–318) becomes a stride branch:
  - **at a joint** (`mover.stride == 0`): build `d` toward the target, one first step long; run the steering as today (`world.step_aside`, the lane, `resolve_for`) and aim along `moved.pos - pos` (along `to` if the move is cut to nothing), or as decision 6 gives it for a contact step and a lane; `turn_toward` by `turn_rate`; the turn not done: `stand`, `Orientation::Turning`, return false; done: `stride::take`, take the move, and set `stride_stop` to the goal, the contact step's end or the corner's pick;
  - **mid-stride**: `d = facing_vector(facing) * step`, trimmed to where its stop lies on its line (the goal too, if within one step), moved through a new `World::straight` in `collide.rs` (the slide against tiles, `up_to` against a unit, never round); keep `yielding::ask`, and take `ask_ahead`'s shift from `world.lane(...)`, not `lane_step`, so `avoid_side` doesn't change;
  - **after the move**: `end_stride` on reaching the stop, or when the step was cut to nothing (decision 5).
  Rewrite the Facing paragraph of `follow`'s doc.
- **Tests that test the curve**: `crates/sim/src/movement/tests.rs`, `a_sharp_corner_is_taken_by_the_quicker_sequence` (about 248): rewrite it as the corner choice, both ways. The stride module's lib tests.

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
1. **The code** by the map and the decisions, minimal, in its modules; it builds. Amend after each file you finish (WIP subject until goal 4).
2. **The lib tests**: `cargo test --workspace --lib --no-fail-fast 2>&1 | grep -E '^test .* FAILED|^test result'`. The curve's tests rewritten to the new rule (the corner choice both ways; the carry over 10 strides with a speed factor; a stride's facing never changing); any other lib failure: a fault of your code fixed, or listed (the base's `sim::spot_work::tests::those_who_wait_further_out_move_in_as_room_frees` fails without your code: list it).
3. **A smoke run**: `cargo test --workspace --test sim_movement stride:: 2>&1 | grep -E '^test |test result'`. For each failure, one line: a moved number (left for the next agent) or a fault (a walker that never arrives, walks into terrain, turns mid-stride, panics): fix the faults.
4. **The docs** the change touches: the stride module's, `follow`'s Facing paragraph, `docs/architecture/`'s movement pages (`grep -rln -i -E 'curve|turn in place' docs/architecture`). Then `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and amend without `WIP`.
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
- **Reading**: only the lines the map names and those your edits need (`grep -n`, then 20 lines at a time); never a whole file.
- **Other movement models** (vehicles, drag, air, gliders), **the defs**, **the stuck fix's code** (`movement/stuck.rs`), **the integration tests** (but the lib tests of goal 2). **The goldens.**
- **Paths:** don't write into the main checkout or any other worktree, `/tmp` and the scratchpad included (redirect output only into your worktree's `target/`), or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: what is built (files, functions); each decision built or found unworkable (why, what you did); the lib tests (rewritten, failing); the smoke run (each failure: moved or fault, and the faults fixed); the docs; the checks; your commit's hash.
