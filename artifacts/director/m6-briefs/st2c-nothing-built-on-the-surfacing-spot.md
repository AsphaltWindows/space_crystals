# Task ST2c: Nothing is built on a surfacing Transport's spot

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 35 tool calls, a hard limit.**

This is ST2's last phase. ST2a (burrowing) is merged, and ST2b (surfacing) is in the Director's gate. The QA shots of the burrowing are a later QA pass's, not yours.

## Start
- **Take ST2b's work:** your worktree is fresh from master, so `git reset --hard worktree-agent-a72cdfa8838033f52`. That branch is master plus ST2b's one commit, `Transport: surfacing's reservation, Enter while burrowed, the held orders; the golden syndicate_burrow`.
- If the Director fixes that commit in the gate, he rebases your work onto it at the merge: you don't need to.

## Why
- **The design:**
  - `systems/units.md > UnitCollision > Underground Collision`, its "Reserved while surfacing": the reserved spot is an obstacle (built), and nothing can be built there until surfacing completes (not built: your Goal 1);
  - `core/entities.md > Placement Validation`, for how a site is checked now.
- **ST2b's Built entry** in `artifacts/director/plan.md` ("ST2b …").

## What's built
- **The reservation:**
  - `underground::reserves(o)` (`crates/sim/src/underground.rs`) is true from a Surface's first frame until the Transport is up;
  - while it is, `movement::scratch::obstacle_layer` puts the Transport in the ground layer as an obstacle that never moves.
- **Placement's site check:** `crates/sim/src/placement/site.rs` (its `Occupant`), with `Placement::vehicle_deploy_check` for a vehicle deploy-at (the Prospector's).
- **The client** draws both forms of the Transport (`crates/game/src/kinds/syndicate/subterranean_transport.rs`: `STR` above ground, `STB` burrowed), with their R buttons, Burrow and Surface.

## Goal
1. **Nothing is built on the reserved spot:** while `underground::reserves` holds, a building's site that overlaps the surfacing Transport's footprint is refused, as a site over a unit or a building is now. Cover every way a building comes to stand there:
   - a worker's build placed on the spot (the player's ghost, and a queued one);
   - a lingering build ghost whose construction would start while the spot is reserved;
   - a vehicle deploy into a building: the Prospector's Outpost, the Rig, the Laser Battery.
   - Use the feedback and refusal a site over a unit already gives, not a new one.
   - The Syndicate's expansions are built underground inside a Tunnel Area: say whether your rule reaches them, and why. If the docs leave that open, mark it `Placeholder (not in the design: …)`.

## Tests
- **Goal 1:** one test for each way in its list, and one that the same site is taken once the Transport is up.
- **Unchanged:** ST2b's surfacing tests, R7's deploy-at tests, GPa's Prospector tests, and placement's tests.
- **Goldens:** none moves. `cargo test --workspace --test sim_golden`.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs with the transport, placement and Syndicate tests (`grep -lE 'transport|placement|syndicate' crates/sim/tests/sim_*.rs`);
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
- **GPb** (the Prospector's R in the client): the client's placement. It reads the sim's `vehicle_deploy_check`, so your rule shows in its ghost without client code.

## Don't
- **The reservation's obstacle,** and ST2a's and ST2b's other rules.
- **The client's code.** GPb's ghost reads the sim's check, so the rule shows there without client code.
- **Detection,** which isn't designed.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once Goal 1's tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 6 lines:
- where the rule is checked, and each way it covers;
- the expansions: covered or not, and why;
- the tests, and what the checks found;
- placeholders for the Director to file as questions.

Commit in your worktree: `Transport: nothing is built on its spot while it surfaces`. Every commit message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
