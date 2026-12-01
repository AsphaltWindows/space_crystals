# Task VW2: finish VW (vehicles scrape free of walls)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on reading, tests, comments, budget and handoff apply. **Your budget is 45 tool calls, a hard limit.**

## Where VW left it
- **The commit:** VW's WIP commit is `dfaf48ca`, on branch `worktree-agent-a2bae5ef425938797`. Bring it into your worktree first: `git merge --ff-only dfaf48ca`.
- **Its brief:** `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/vw-vehicles-stuck-at-walls.md`. Read its "The design" section only.
- **What VW found:** in the user's games, two vehicles stayed stuck against walls.
  - A wheeled Seeker, its nose on one cliff and its side on another cliff's outside corner: backing off the way it came only slid along the side contact.
  - A tracked HandOfHeaven at the mouth of a passage one tile wide: a spin at rest sweeps its corners much farther than one tick's acceleration, so its back-off never freed any of the turn.
- **The fix** is in `crates/sim/src/movement/collide/turn.rs`: `World::back_off` now tries other directions at 45° steps round the way it came, and the new `World::back_off_turn` makes the largest part of a cut turn that backing off frees. Both are used by `wheeled.rs` and `tracked.rs`.
- **The tests:** `crates/sim/tests/vehicles/scrape.rs` reproduces both cases, and holds a sweep of a straight cliff and an inside corner.
- **Goldens:** three are re-blessed, each a vehicle whose cut turn is now freed. **`syndicate_vehicles` fails:** at tick 962 the idle AssaultBike 9 backs off sideways, the first blast lands at tick 1376 instead of 1375, and the end check "the Guards are dead" fails.

## Goal
1. **`syndicate_vehicles`:** the Director accepts the new behaviour, so the scenario moves with it.
   - Update its constants (`crates/sim/tests/golden/syndicate_vehicles.rs`: `FIRST_BLAST`, `END`, and their docs' ticks) so that its intent still holds:
     - the first round hits all four Guards;
     - the Guards all die;
     - no Bike is touched;
     - every other assertion stays as it is.
   - Then re-bless it, and only it.
   - **First check** that the cause is the one above: the first tick that differs is 962, and it is AssaultBike 9's sideways back-off.
   - If the intent can't be kept by moving ticks (a Guard survives, or a Bike is hit), stop and report.
2. **The docs:**
   - the module docs of `wheeled.rs` and `tracked.rs` (each one's steps 2 and 4), and the comments in them that still describe only the straight back-off;
   - the paragraph on the vehicles' un-sticking in `docs/architecture/movement-and-collision.md` (find it with `grep -n -i 'back off\|back_off\|un-stick'`).
   - Say what the code does; cite the design by location only.
3. **The sweep:** in `scrape.rs`, add:
   - a cliff's outside corner, as at a ramp's edge;
   - a structure's corner.

   Run them with the Seeker, the HandOfHeaven, and the ground vehicle with the longest Silhouette. Keep the whole sweep to a few seconds.

   If a run stays stuck with the fix, don't widen the fix. Add the run as an `#[ignore]`d test, named for the case, and report it with its position, facing and goal.

## Checks
- **While you work:** `cargo test --workspace --test sim_movement`, and `cargo test --workspace --test sim_golden`.
- **At the end, once each:**
  - `cargo fmt --all -- --check`;
  - `cargo clippy --workspace --all-targets -- -D warnings`;
  - `cargo test --workspace --test sim_game design_citations`.
- **Not run by you:** the full suite, the seed sweep and the perf A/Bs. The Director gates at the merge.
- One cargo command at a time. The first build in a fresh worktree is slow, so give it a timeout of at least 30 minutes.

## Commits
- **One commit:** amend VW's into `VW: vehicles scrape free of walls (the playtest's stuck vehicles)`, without "WIP". The message ends with:
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01Qrai5JsHnms2jUmmNysW69
- If the budget message comes before the end, amend what you have, marked WIP, and list what is left.

## Don't
- **The fix:** don't change `turn.rs`, `wheeled.rs` or `tracked.rs` beyond comments. A change you find needed is a report, not an edit.
- **Goldens:** re-bless none but `syndicate_vehicles`.
- **Paths:** don't edit anything under `artifacts/`. Don't write into the main checkout or VW's worktree.
- **Processes:** don't kill any, and don't leave cargo runs going when you report.

## Report
At most 6 lines:
- `syndicate_vehicles`: its cause checked, its new ticks, and that its intent holds;
- the docs;
- the sweep's new runs, and any that stay stuck;
- the checks;
- anything left.
