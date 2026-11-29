# Task MF: a Move blocked by an obstacle its owner can't see never fails (design change 0520's Verification)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

## The bug
- **The design:** `systems/controls/behaviors.md > PathKnowledge`. A unit that bumps into an obstacle its owner can't see (an unseen enemy structure in smoke) learns nothing from it. It re-plans on what its owner knows, runs into it again, and its Move ends as failed once its re-plans run out.
- **The sim's rule for that:** `crates/sim/src/movement/stuck.rs` (`after_move`, its rules 1 to 5; `docs/movement.md > 6.5`). A unit that never gets on looks for another route 32, 48 and 80 ticks after its last progress, and fails at 104 (`tuning::movement::Movement::give_up_ticks`).
- **The test that pins it,** ignored as a bug: `a_unit_bumping_into_a_structure_it_cannot_see_replans_into_it_and_its_move_fails`, at the end of `crates/sim/tests/smoke/main.rs` (program `sim_syndicate`).
  - **The setup:** a 64×24 map with a wall of `M` tiles across it and a one-tile gap. Player 2's Shadebringer lays smoke through the gap. A debug spawn then puts player 2's Missile Turret in the gap, and player 1's Militant 100 su west of it. The Militant is ordered through the gap.
  - **What happens:** the Militant bumps into the turret, its box never overlapping the tile, and never sees it. But 186 ticks after the order its Move still hasn't failed, and then the smoke ends.

## Goal
1. **Find the cause, by trace:** print the Militant's mover each tick of the test: its status, `last_progress`, `best_remaining`, the attempts left, `blocked_ticks`, whether it touched a unit, and its path's length. Find which rule keeps it from rule 5. Candidates include:
   - the progress measure (a new path "measures afresh", and the push against the turret might count as getting on);
   - the stuck grace (`Movement::stuck_grace_ticks`, for a unit that touches no unit in a tick);
   - a structure the planner doesn't know not counting as a blocker.
   - Confirm the cause by the trace, not by reading alone; it may be none of these.
2. **Fix it in the sim,** by the stuck rule's intent: a unit that never gets on fails at 104 ticks after its last progress.
   - Keep the fix as small and as cheap as the rule's per-tick cost allows.
   - Keep what's built: blocking by units (queues at a choke, the jams), and obstacles the owner knows (planned round).
3. **The test:** remove its ignore, and make it pass unchanged, unless the trace shows its expectation misreads the rule. Then correct it, say why in its doc comment, and report it.
4. **Goldens:** a fixed stuck rule may move goldens or `sc_ai`'s games.
   - For each that moves, find the unit whose Move now fails, and check that it fails for this reason.
   - Re-bless only then (`SC_BLESS=1 cargo test -q -p sc_sim --test sim_golden <name>`). A moved golden also moves the client's `replay::golden_games_play_back_in_the_client`.
   - Report each one moved, and why.

## Checks
- **While you work:** `cargo test -q -p sc_sim --test sim_syndicate smoke`, and the movement program: `cargo test -q -p sc_sim --test sim_movement`.
- **At the end:**
  - `cargo test -q -p sc_sim --test sim_golden`, `cargo test -q -p sc_sim --lib`;
  - the AI's tests (`cargo test -q -p sc_ai`);
  - `cargo test -q -p space_crystals --test game replay` if a golden moved;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Not run by you:** the full suite and the perf benches. The Director runs the gate and the movement A/B at the merge.
- One cargo command at a time, in the foreground; the first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** `MF: a Move blocked by an obstacle its owner can't see fails once its re-plans run out (0520)`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- Commit once the cause is found and the fix passes the test, and amend as you go. If the budget message comes before the end, amend what you have, marked WIP.

## Running beside you
- **LA1**, looks in the client (`crates/game`): the Transport's bars, ammo pips. Keep out of the client, except the replay test's data if a golden moves.

## Don't
- Don't change the design's rule, or another movement behaviour, to make the test pass.
- Don't edit anything under `artifacts/`.
- Don't kill processes, and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- the cause, in a line or two;
- the fix, and where;
- the test: passing, or corrected and why;
- goldens and AI games moved, and why;
- the checks;
- anything left.
