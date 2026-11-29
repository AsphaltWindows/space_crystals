# Task ST2a: The Subterranean Transport burrows: the underground layer, and Surface's check

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`: the sections "How you work", "M6 in the ruleset's form (T101): your checklist", "Goldens" and "X1's and X2's shapes". Their rules on reading, tests, comments, budget and handoff apply. **Your budget is 90 tool calls, a hard limit.**

This is the first of ST2's three phases, mostly sim:
- **ST2b**, after you: the reservation while surfacing, Enter while burrowed, the held orders, the golden `syndicate_burrow`, and perf;
- **ST2c**: the client's look and the QA shots.

## Why
- **The design:** read these as they stand:
  - `factions/syndicate/units/subterranean_transport.md`, all of it;
  - `systems/units.md`: `> UnitCollision > Underground Collision`, `> Crushing` and `> DrillUnit`;
  - `systems/mechanics/modes.md > Archetype: Deploy`;
  - `systems/combat.md > AoEDamage`.
- **The plan:** `artifacts/director/m6-plan.md > §B > ST2: Burrowing`: its Goal, Code and Acceptance. This brief wins where they differ:
  - its D45 is answered by Q0166 (the Transport doc's "An Enter order while burrowed surfaces it by itself"), which is ST2b's;
  - its tags are void.

## What's built
- **Both kinds:** `ObjectKind::SubterraneanTransport` and `SubterraneanTransportBurrowed` (`defs/syndicate/units/subterranean_transport.rs`).
  - The burrowed kind's base is the DrillUnit: Domain Underground, `NavClass::Underground`, MaxSpeed 3.5.
  - The surfaced kind: Domain Ground, crushes, and carries 4 infantry (ST1).
  - **Neither has a `vehicle_deploy` row yet,** and the client holds their R as `Planned::{Burrow, Surface}` (`crates/game/src/command_ui/interface/templates/planned.rs`).
- **The nav:** `NavClass::Underground` (`nav/grid.rs`: a tile not Drillable blocks it, and surface footprints don't matter), and `BlockerKind::UndergroundExpansion` (`nav.rs`, `paths.rs`).
- **Targeting** (`combat/targeting.rs`): a Ground attack can't target an Underground unit; the surfaced type is Ground by its own Domain.
- **Area damage** (`combat/area.rs`): a Ground blast hits Underground units.
- **The mines** (`combat/mines.rs`, `sets_off`): only a Ground unit sets one off. Test it; don't change it.
- **Collision:** `Domain::hard_collision` (`defs/units/bases.rs`) is still true for Underground, "until the design says otherwise". It does now: `> Underground Collision`.
- **Hiding:** `Hiding::of` and `Hiding::of_kind` (`vision/hidden.rs`), the one hook of the rule. It has no arm for a unit underground yet.
- **The deploy model** (GA): `vehicle_deploy.rs`, a pair of rows. The client gives R to any type with a row (`command_ui/interface/templates/parts.rs`, `fn vehicle_deploy`).

## Goal
1. **Burrow and Surface as a pair:** a `vehicle_deploy` row on each kind, 48 frames each way (the doc's placeholder stats).
   - **The client:** remove `Planned::{Burrow, Surface}` and the Transport's planned entries, so R is live.
   - Re-bless the panel snapshot (`SC_BLESS=1`): only the two Transport rows change.
   - Regenerate the controls doc (m6-common's checklist).
   - That is all the client you touch.
   - **The sim's out-of-play list:** the burrowed type is now made by the surfaced one's row. Take it off `SK_KINDS` in `defs/syndicate/tests.rs`, and fix its doc. SAa may take the Specter off the same list.
2. **The underground layer**, for a unit whose Domain is Underground:
   - **No collision** with other underground units (`hard_collision` false for Underground), nor with anything on the surface: units, buildings, cliffs. Its path is the drillable grid's.
   - **Through everything underground and hidden:** expansions of any player, a lowered pop-up turret, mines. Nothing hidden blocks it, so moving never reveals anything.
   - **Hidden from other players,** its owner seeing it, through an arm in `Hiding::of_kind` (by its Domain, so every DrillUnit gets it).
     - The enemy neither sees nor records it.
     - Detection isn't designed yet: none.
   - **No crushing** underground.
   - **Can't be targeted** while hidden, but area damage still hits it.
   - **Can't fire** underground (it has no weapon anyway).
3. **Surface's check:** the check is the tile itself, and needs no tracked vehicle to be able to drive there. Surface is refused, with the usual feedback, where:
   - a footprint tile is impassable for a tracked vehicle (Rugged, water);
   - a building stands on it;
   - an above-ground unit overlaps the surfaced silhouette.

   It is allowed over an expansion and on a plateau behind cliffs. A refused Surface leaves it underground: it neither waits nor is moved. Whether the gate refuses it at the order, or the order fails when it runs (a Shift-queued Surface), follow the deploy model's gate.
4. **Hash tags:** new state hashes only while present. If you need a new tag, take the next above the highest in its namespace: `Object` 43, `OrderKind` 50, `Behaviour` 38 (R6, SCa and R7 hold the ones below). Name what you used.

## Tests
- **Burrow:** 48 ticks, not cancellable (Stop held). Then:
  - the enemy's vision and records never have it, and its owner's do;
  - a Peacekeeper can't target it;
  - a Grenadier's Attack Ground over it hurts it.
- **Underground:**
  - its path runs under a cliff and an enemy building;
  - it passes through an enemy expansion and an own burrowed Transport;
  - over a mine, the mine doesn't go off.
- **Surface:**
  - refused over a building, over Rugged, and where a unit stands;
  - allowed over an expansion, and on a plateau no ground path reaches;
  - surfaced, it is a Ground unit again: it crushes, collides and carries.
- **Unchanged:** the Rig's and the Laser Battery's deploys, the pop-up turret's hiding, the mines' hiding, and ST1's carrier tests.
- **The ruleset:** `structural_diff` tests for the new rows.
- **Goldens:** none moves (`cargo test --workspace --test sim_golden`). Say so if one does: an existing scene with a Transport and a new R might.
- **Perf:** `movement_perf` on your build against master's binary (`target/perf/<hash>`): it must not move. If you can't build master's binary within your budget, give your build's numbers and say so: the Director runs the A/B.
- **Checks:**
  - `cargo test -p sc_sim --lib`;
  - the test programs with the vision, transport, mines and nav tests (`grep -lE 'vision|transport|mines|nav' crates/sim/tests/sim_*.rs`);
  - `cargo test -p space_crystals`: the client, with the snapshot;
  - `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Running beside you
Check `git log --oneline -10 master` at your start; the phases running are named in `artifacts/director/plan.md > In progress`.
- **R7** (the targeted deploy): `vehicle_deploy.rs`, `orders/vehicle_deploy.rs`, `deploy.rs`. You add rows only: don't change the deploy model's code.
- **SCa** (smoke blocks sight): `vision/sight.rs`, `vision/scans.rs`. Your arm is in `vision/hidden.rs` alone.
- **R6** (aircraft rearming in the network), if it is still running.
- **OD** (one constructor for `Object`), if it hasn't merged: new `Object` state goes in its constructor once it has.

## Don't
- **ST2b's parts:** the surfacing reservation, Enter while burrowed (Q0166), the held orders' tests, the golden `syndicate_burrow`.
- **ST2c's:** the client's look for a burrowed Transport.
- **Detection,** which isn't designed.
- Don't edit anything under `artifacts/`. Don't run the full test suite: the Director runs the gate at the merge.
- **Commit early:** once the core builds and its tests pass, commit, and amend as you go. If the budget message comes before anything is green, commit as WIP anyway.

## Report
At most 8 lines:
- the rows, and the snapshot's changed rows;
- collision, hiding and the path underground;
- Surface's check: where it is judged;
- the tags you used, and the perf numbers;
- placeholders for the Director to file as questions;
- **a handoff for ST2b:** where the reservation goes, and how a Surface starts.

Commit in your worktree: `Transport: Burrow and Surface; the underground layer (hidden, no collision, through what is hidden)`.
