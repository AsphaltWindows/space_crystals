# Task M15-SM3c: infantry's fastest turn: the tests it moves, a crowd test to explain, the new tests (finishing M15-SM3, the third of four phases)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only: its rules on reading, tests, comments, context and handoff apply (**launch no agents of your own; don't survey**). Don't read `ARCHITECTURE.md`, the plans or other briefs. **You have the map below: read only the lines each edit needs** (`grep -n`, then `sed -n 'A,Bp'`, 20 lines at a time), never a whole file; cut long lines (`| cut -c1-200`); never open a golden's `.json`; grep a run's output, never read it whole. **Run every cargo command with run_in_background**, one at a time, waiting for its notification before the next, its output filtered (`grep -E '^error|^warning|panicked|FAILED|test result' -A7 | head -50`); single tests by name while you work. **Always pass `--workspace`** (`cargo test --workspace --test <target> <filter>`, `cargo test --workspace --lib <filter>`): `-p` resolves features otherwise and rebuilds everything. One cargo command at a time, never two. Your builds are capped at 4 parallel jobs (`/home/iv/dev/space_crystals/.claude/worktrees/.cargo/config.toml`): don't pass `-j` or set `CARGO_BUILD_JOBS`. If the system stops a cargo run for low memory, don't start it again: report at once. While a cargo run is going, end your turn without any hand-back: its notification wakes you. Start no timers or sleeps of your own. Write files only by paths inside your own worktree.

## Your first command
Your worktree starts at origin/master. Bring in the earlier phases' commit, seed your build cache from the last one's worktree (built at its code) and build, in the background:
`git cherry-pick cba68fefd && cp -a --reflink=always /home/iv/dev/space_crystals/.claude/worktrees/agent-a87a3af6189b0a055/target target && cargo build --workspace --all-targets -q 2>&1 | grep -E '^(error|warning)' -A7 | head -40`

## The design (cite locations, never quote)
`systems/units.md > StrideMovement > Rules` (Turning: standing or walking, a stride walker that changes direction takes the fastest sequence: it walks the curve, turning up to its TurnRate each frame then stepping, or it stops at once, turns in place without stepping and sets off with its stride at its first step; how fastest is found is ours) and (Unordered moves are walked too) and `> UnitCollision` (Friendly yielding; Units that already overlap > Idle units push apart): a StrideMovement unit's sidestep and its push-apart nudge are walked like any walk: it turns towards where it must go at its TurnRate, strides there, and ends facing that way. A yielding HoverVehicle keeps its behaviour. The design's frame numbers are at 16 frames a second.

## What is done (commit `cba68fefd`, WIP; it builds clean, clippy clean)
- **The fastest turn**: `movement/stride.rs` (`walks_curve` about 116, marked `Placeholder (Q0278)`; `walk_to` about 162), `movement/follow.rs` (the phase passed to `walks_curve`; the turn-in-place branch when the curve loses).
- **The push-apart**: `separate::step` (`movement/separate.rs` about 39) keeps its four-way probe; a stride walker walks (`stride::walk_to`) to its start plus the clearance on the chosen axis, its phase back to 0 once `overlapping` (about 116) finds nothing, `Orientation::Turning(spot)` when it turned.
- **The sidestep**: `yielding::sidestep` (`movement/yielding.rs` about 307) walks to `pos + dir * left`, recomputed each tick, not moving while it turns in place, `stand` (phase 0) when it ends; the callers in `movement.rs` (about 367 and 380) pass the facing, `turned` and the movement. The Q0275 marks are gone.
- **`sim_movement` run once: 7 failures.** Six move as the rules predict (the earlier phase's analysis, each to check by hand before you move it):
  - `stride.rs` about 82 (the U-turn): it now turns in place at tick 6 (phase 4/8): make it the walking, ordered-behind test: tick 6 stands turning, tick 7 steps 410/64 su west along y = 300.
  - `stride.rs` about 279 (the structure face): it pinned a curve from standing, which a turn in place now beats by 0.007 of a tick: walk it north from x = 499 for 3 ticks (phase 3/8) and reorder it to (500, 700) at tick 5: it curves through east, its 102/64 step reaching contact at x = 500.
  - `passing.rs` about 94: the Guard walks its 36 su sidestep and ends facing −π/4: assert that facing; drop "without turning".
  - `passing.rs` about 27: the westbound unit no longer loops, so the two pass each to its right: assert a.y − b.y ≥ 24 (it gets 27.07).
  - `movement_separate.rs` about 184: two Peacekeepers part in 3 ticks (the lower id stands a tick turning, then 6.4 + 4.8; the other 6.4, 6.4): its lower bound of 12 each needs a walker's figure, about 7.
  - `yielding.rs` about 201: the fastest steps are the stride's, 410/64 unshielded and 205/64 shielded (the shielded one predicted, not yet seen).
  - **Not explained**: `movement_crowds.rs` about 135 (`eighteen_walk_through_eighteen_idle`): the farthest shove is 120 su against a bound of 96 (the mean 34, within 40; before, 12 and 35).

## Goal, in this order (amend the commit after each)
1. **The six**: check each by hand as above, then move its expectation and its doc comment to what the rules give.
2. **The crowd**: find why one idle unit is shoved 120 su (trace that unit: its requests, its turns, its steps; a likely lead is a turn in place that delays a sidestep and draws repeated requests). If it is a fault of the new moves (a sidestep asked again while the first is still turning, say), fix it in the moves and say how; if it is what the rules give, move the bound with the reason in its doc. Report which.
3. **Tests of the turn**: a standing Peacekeeper ordered to a point straight behind it turns on the spot (2 ticks at 16) and walks straight, with no loop; ordered slightly to its side, it walks off in a gentle curve; walking, ordered behind, it stops, turns in place and walks back; a path's sharp corner taken by whichever is quicker. `tests/stride.rs`' `a_u_turn_is_walked_as_a_small_loop` (about 82) pins the loop the rule removes from standing: it moves to the turn in place. Walking, the quicker sequence depends on the stride's position (for a walker ordered straight behind, the curve wins at 3/8 and 7/8 of its cycle): the walking test is at a position where the turn in place wins, and a second test pins the curve at one of those two.
4. **Tests of the moves**: a unit walked through a group of its own idle infantry: each one that makes way turns and takes the stride's steps aside (a Peacekeeper's 6.4, 6.4, 1.6, 1.6 su), never stepping sideways with its facing kept, and ends facing its move's way; a Recruit stopped overlapping another idle unit turns and walks off in strides until clear, ending facing its last move's way; a yielding HoverVehicle's move unchanged.
5. **The full run**: `cargo test --workspace --no-fail-fast` to the end, the goldens aside (`--exclude` is not available: run it whole and set the goldens' failures aside); write its other failures in your report, one a line, with what you found of each (moved as the rules predict, or not explained). Fix none of them in this phase but the ones in `sim_movement`.

## Checks, once each at the end
- `cargo fmt --all -- --check`;
- `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
**M15-AP1d** (limited-arc turrets' goldens and docs; it re-records goldens: the Director merges the two). The Art Director's session commits its own files to master (`art/`, `artifacts/art_director/`). Yours is the stride walker's turn and its two unordered moves, and their tests in `sim_movement` and the lib.

## Commit
The cherry-picked commit is yours: amend it; its subject stays `WIP M15-SM3: infantry turn by the fastest sequence; they walk the make-way sidestep and the push-apart nudge` (a last phase does the goldens, the docs and the checks). Its message ends with:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
When the Director's context message comes, amend what you have and report what is left, as a map for the next agent.

## Don't
- **Vehicles' yielding** (a HoverVehicle's sidestep stays), **the strides' rhythm** (`stride.rs`' steps and pattern), **the start jitter** (after the rate's switch), **infantry's shapes** (round, a later phase's), **the client**, **the computer players**.
- **The design.** A gap or contradiction goes in your report. No question numbers, change-entry numbers or paths to change entries in code or docs: cite design locations only.
- **Paths:** don't write into the main checkout or any other worktree, the scratchpad included, or edit anything under `artifacts/`.
- **Git:** no `reset` of any kind, `checkout --`, `restore`, `clean` or `stash`. To undo a change, edit it back. No interactive git; amend only your own commit.
- **Processes:** don't kill any (yours included: let a cargo run finish), and don't leave cargo runs going when you report.

## Report
At most 12 lines: the six (each moved, or what you found instead); the crowd (the cause; fixed or the bound moved, why); the new tests (each, green or not); the full run's other failures (each: target and test, moved as predicted or not explained); fmt and clippy; any gap.
