# Task ST2b: The Transport surfaces: the reservation, Enter while burrowed, the held orders, and the golden `syndicate_burrow`

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 70 tool calls, a hard limit.**

This is the second of ST2's three phases. **ST2c**, after you, does the client's look for a burrowed Transport, and the QA shots.

## Why
- **The design:** read these as they stand:
  - `factions/syndicate/units/subterranean_transport.md`, all of it, above all `> Surface`, its Enter while burrowed, and `> Burrowing and surfacing work like vehicle deploy`;
  - `systems/units.md > UnitCollision > Underground Collision`, its "Surfacing" and "Reserved while surfacing";
  - `systems/mechanics/modes.md > Archetype: Deploy`, for the held orders.
- **The plan:** `artifacts/director/m6-plan.md > §B > ST2: Burrowing`: its Acceptance's "Surfacing" and "Held orders". This brief wins where they differ: its D45 (Enter refused while burrowed) is replaced by Q0166, the Transport doc's rule that an Enter while burrowed surfaces it by itself.
- **ST2a's Built entry** in `artifacts/director/plan.md` ("ST2a …"), with its handoff for you.

## What's built (ST2a)
- **Burrow and Surface** are a `vehicle_deploy` pair, 48 frames each way. A Surface is `OrderKind::VehicleDeploy { into: SubterraneanTransport }`, started in phase 5a by the deploy model.
- **The underground layer:**
  - an Underground unit collides with nothing (`Domain::hard_collision`, `layer_of`);
  - it paths on the Underground grid, which ignores every footprint;
  - it is hidden from all but its owner (`Hiding::of_kind`);
  - area damage still hits it.
- **Surface's check:** `Sim::check_surface` (`sim/underground.rs`):
  - at the gate, for an unqueued Surface (`Sim::check_surfaces`);
  - when a queued or held Surface starts, just before its first frame (`Sim::surface_starts`, in `Sim::step_vehicle_deploys`). A refused one ends with `OrderDropped`, and the Transport stays underground.
- **The helpers:** `crates/sim/src/underground.rs` (`is_underground`, `surfaces`, `surfaces_into`, `surface_to_start`).
- **R7's model for blocking:** `vehicle_deploy::site_under_way` gives `paths::blocking` a targeted deploy's site while it deploys.

## Goal
1. **The reservation while surfacing:** from the Surface's first frame, the surfaced silhouette's spot blocks the ground units until the Transport is up, as R7's deploy site does in `paths::blocking`. A unit walking toward the spot is held back.
   - ST2a's handoff names the place: in `Sim::step_vehicle_deploys`, where `surface_starts` passes and the first frame is taken. From then on, `vehicle_deploy::under_way` shows the Surface in progress.
2. **Enter while burrowed:** build the doc's rule. An Enter given to a burrowed Transport, such as a right-click on an own Tunnel, surfaces it by itself, then it drives in.
   - Put the Surface ahead of the Enter in its orders.
   - If that Surface is refused where it is, follow the doc. If the doc doesn't say, the Enter is dropped with the feedback and it stays underground: mark that `Placeholder (not in the design: …)`.
3. **The held orders** follow the deploy model:
   - an Unload given while it burrows is dropped, with the feedback, since it can't unload underground;
   - one given while it surfaces runs once it is up.
   - Infantry carried stay inside while it is underground.
4. **The golden `syndicate_burrow`:** a Transport carrying infantry burrows, drives under an enemy building and a cliff, and surfaces on a plateau. The enemy's records never hold it while it is underground. The golden count goes up by one in its three places (m6-common's "Goldens"). GPa and SAb add goldens too and may merge first: count from master as you find it.
5. **`crates/sim/tests/syndicate_kinds.rs`:** the burrowed Transport is in play now, made by Burrow, so its list `UNITS` and the module's docs are stale. Fix them: keep what still holds (no building trains it), and drop what no longer applies.
6. **Hash tags:** new state hashes only while present. If you need a tag, take `Object` 47, `OrderKind` 54 or `Behaviour` 42, and name it.

## Tests
- **The reservation:** a unit ordered onto the spot is held back while the Transport surfaces, and gets there once it is up. A refused Surface reserves nothing.
- **Enter while burrowed:** it surfaces, then drives into the Tunnel. Where it can't surface, test the rule you built.
- **Held orders:** an Unload while it burrows is dropped with its feedback; one while it surfaces runs once it is up. Its passengers are still inside after a burrow and a surface.
- **Unchanged:** ST2a's tests, R7's deploy-at tests, and the Rig's and the Laser Battery's deploys.
- **Goldens:** only `syndicate_burrow` is new, and none moves.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs with the transport, Syndicate and nav tests (`grep -lE 'transport|syndicate|nav' crates/sim/tests/sim_*.rs`), and `cargo test -p sc_sim --test syndicate_kinds` if it is a program of its own;
  - `cargo test --workspace --test sim_golden`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
- **Perf:** don't run it. The Director runs `movement_perf`'s A/B for ST2a and you.

## Running beside you
Check `git log --oneline -10 master` at your start, and `artifacts/director/plan.md > In progress`.
- **SAb** (the Specter's Attack orders): the order handling of aircraft, and the phase 5e bomb.
- **GPb** (the Prospector's R in the client): the client's placement.

## Don't
- **ST2c's parts:** the client.
- **The deploy model's code** (R7's), and ST2a's underground rules: use them. Change them only where the goal needs it, and say where.
- **Detection,** which isn't designed.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the core builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 6 lines:
- the reservation: where, and how a unit is held back;
- Enter while burrowed, and what happens where it can't surface;
- the held orders;
- the golden's final hash, and the tags you used;
- placeholders for the Director to file as questions;
- **a handoff for ST2c:** what the client must show (a burrowed Transport to its owner, the surfacing reservation if it is visible), and the scene for the QA shots.

Commit in your worktree: `Transport: surfacing's reservation, Enter while burrowed, the held orders; the golden syndicate_burrow`.
