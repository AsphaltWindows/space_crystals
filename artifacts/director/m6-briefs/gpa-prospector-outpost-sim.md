# Task GPa: The Prospector and the Outpost live (the sim)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist" and "Goldens". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 50 tool calls, a hard limit.**

This is the first of GP's two phases. **GPb**, after you, builds the client's R: the placement ghost and the order. The QA shots are a later pass.

## Why
- **The design:** read these as they stand:
  - `factions/gdo/units/prospector.md`, all of it;
  - `factions/gdo/structures/outpost.md`;
  - `factions/gdo/structures/factory.md > Produces`;
  - `systems/mechanics/modes.md > Archetype: Deploy`.
- **The plan:** `artifacts/director/m6-plan.md > §B > GP: The Prospector and the Outpost`: its Goal and Acceptance. This brief wins where they differ:
  - its Code is built (R7);
  - its client is GPb's, and its QA shots a later pass's.
- **R7's Built entry** in `artifacts/director/plan.md` ("R7 …").

## What's built (R7)
- **The targeted deploy:**
  - the row's shape, `VehicleDeploy { into, frames, targeted }`;
  - `OrderKind::VehicleDeployAt { into, origin }`;
  - the gate, `Sim::check_deploy_at` through `Sim::vehicle_deploy_check(unit, into, origin, queued)`, by what the player knows;
  - the walk, then the arrival check by the truth, with the unit left out;
  - the deploy in place, not cancellable;
  - `complete_deploy_at`: `change_kind`, the damage carried, the held orders dropped with `OrderDropped`;
  - while it deploys, the site blocks movement and placement (Q0211).
- **Its tests** (`crates/sim/src/sim/tests/deploy_at.rs`) run on a test Prospector (`TestDef`, `fn targeted`) that has the row your def will hold. They cover:
  - driving to the site and deploying, with the damage carried;
  - the failure on arrival, and the gate's refusals;
  - the reservation, the held orders and the Shift-queue;
  - Unit Control, and the Outpost counting as a building;
  - another player's placement refused while it deploys.
- **The Outpost's def** (`defs/gdo/structures/outpost.rs`) has its stats: BRE 6, Power −10, `seeds_build_area`.
- **The Prospector's def** (`defs/gdo/units/prospector.rs`) has its stats but no row. Its recipe `RECIPE` is held in `PLANNED_RECIPES` (`defs/gdo.rs`).

## Goal
1. **The Prospector live:** `vehicle_deploy: Some(VehicleDeploy { into: ObjectKind::Outpost, frames: 64, targeted: true })`, the doc's placeholder stats. Fix its module and test docs where they say the deploy isn't there yet.
2. **The Factory's E:**
   - move the Prospector's recipe from `PLANNED_RECIPES` into the Factory's list, behind Advanced Mechanics;
   - in the out-of-play test (`defs/gdo/tests.rs`), add `(Factory, Prospector)` to `LIVE`. The Outpost stays the one kind no list makes. Fix the docs.
3. **R7's tests on the real def:** in `deploy_at.rs`, drop the `TestDef` where the real Prospector now gives the same row. Change nothing else in those tests.
4. **The client,** only as much as keeps it consistent (GPb does the rest):
   - `command_ui/interface/templates/parts.rs > fn vehicle_deploy`: a targeted row gets no R yet, since that is GPb's. The Rig and the Laser Battery keep theirs.
   - Remove `Planned::Prospector` and the Factory template's planned entry (`templates/gdo/factory.rs`), so that E is the live Train Prospector.
   - Re-bless the panel snapshot: only the Factory's E row changes. Regenerate the controls doc (m6-common's checklist).
5. **The golden `gdo_outpost`:** a Prospector is ordered to a site, drives there, deploys and becomes an Outpost, and a Generator is placed in the area the Outpost adds. The golden count goes from 42 to 43, in its three places (m6-common's "Goldens").
6. **Hash tags:** none is expected. If you need one, take `Object` 45, `OrderKind` 52 or `Behaviour` 40, and name it.

## Tests
New, in `crates/sim/tests/outpost/`, a module of the test program `sim_gdo_colonists` declared as its other modules are. Add no new test program.
- **The Factory's E:** it trains the Prospector with Advanced Mechanics, for 300 Space Crystals and 8 Supplies in 480 frames, and is refused without Advanced Mechanics.
- **The build area grows:** with the Outpost standing, a Generator can be placed 6 GU from the Outpost's edge, and not 7. Not before it completes, while the Prospector deploys.
- **Power:** −10 from completion, and none while it deploys.
- **Unchanged:** R7's tests, now on the real def; the Artillery Rig's and the Laser Battery's deploys.
- **The ruleset:** `structural_diff` tests for the new rows (the checklist).
- **Goldens:** only `gdo_outpost` is new, and none moves.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - `cargo test -p sc_sim --test sim_gdo_colonists`;
  - `cargo test --workspace --test sim_golden`;
  - `cargo test -p space_crystals`;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Check `git log --oneline -10 master` at your start. The phases running are named in `artifacts/director/plan.md > In progress`.
- **ST2a** (the Transport's burrowing) also changes `planned.rs`, the panel snapshot and the controls doc. The Director merges you in turn.
- **SAb** (the Specter): the Syndicate's defs and combat.
- **SCb** (the smoke in the client): `patches_view.rs`.

## Don't
- **GPb's parts:** the Prospector's R in the client (the placement ghost, the order) and its template.
- **R7's rules,** the deploy model's code: use them. Change them only if a test of yours proves a bug, and say so.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the core builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 6 lines:
- the row and the recipe, and the snapshot's changed rows;
- the tests, and what they found;
- the golden's final hash;
- placeholders for the Director to file as questions;
- **a handoff for GPb:** what the client must send and ask (with the names), and anything R7's API lacks for a ghost.

Commit in your worktree: `Prospector: live, with its Deploy into Outpost; the Factory's E (the sim)`.
