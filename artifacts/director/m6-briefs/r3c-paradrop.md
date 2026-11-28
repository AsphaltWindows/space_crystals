# Task R3c: The Paradrop, for the Pilgrim: the Drop order and the fall

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is a mechanic phase, in `crates/sim` only. Your budget is 80 tool calls, a hard limit.** The Pilgrim's recipe, panel and drawing are CP's, after you.

## Where things stand
- **The Docked carrier (R3b, merged):**
  - the archetype is `CarrierArchetype::Docked { on, side: DockSide }`; `carry::docked(o, dock)`, `Sim::dock_of` and `Sim::loads_now` tell whether a carrier is docked;
  - a docked carrier unloads along a side of its structure (`carry::side_spots`), and the gate refuses Enter and Unload All while it isn't docked (`Reject::NotDocked`);
  - tests: `crates/sim/tests/pilgrim_docked/`.
- **Passengers:**
  - they are held at `network::Place::Carrier(id)`, and `Sim::passengers(carrier)` lists them, longest aboard first;
  - **to let one out at a point,** check `check_unit_fits_facing(kind, pos, facing, None)`, call `put_on_map(unit, pos, facing_vec)`, and push `SimEvent::Unloaded`, as `Sim::unload` does (`crates/sim/src/sim/holding/carriers.rs`).
- **The runway (R3a):**
  - any order lifts a docked Pilgrim off along the runway;
  - the take-off run counts as `Object::holds_orders()`: an order given during it waits for the run's end, then carries on;
  - a glider with no order circles where it is.
- **The Pilgrim's def** is `crates/sim/src/defs/cults/units/pilgrim.rs`, with its carrier (R3b).

## The design
- `systems/mechanics/carrying.md > Paradrop (an addition to an aircraft carrier)`.
- `factions/cults/units/pilgrim.md > Carrying` (Drop) and `> On the runway` ("After a drop it doesn't come back by itself").
- `artifacts/designer/changes/0500-docked-carrier-enter-and-falling-orders.md` (answering Q0206), with its Verification section: orders to a falling passenger are held, and carried out the moment it lands.

## Goal
1. **The def:** `CarrierDef::paradrop: Option<ParadropDef>`, with the frames between passengers and the fall's frames. Other carriers get `None`, by struct-update defaults. The Pilgrim's is 2 and 48 (the design's placeholders).
2. **The order:** `OrderKind::Drop(point)`, hash tag 43, targeted anywhere on the map, Shift-queued like any command.
   - The gate refuses it, with `LacksAbility`, from a carrier with no Paradrop.
   - A Drop with no passengers just flies to the spot.
   - A Drop given while docked lifts the Pilgrim off, as any order does. Nobody is dropped during the take-off run.
3. **The drop:** on reaching the spot, the carrier lets every passenger out in quick succession while flying on, one per interval, so they come down in a short line along its path. After the last, the order ends, and it circles where it is.
4. **The fall,** an `Object` state under hash tag 35, saved and hashed only while present. Each passenger falls for the fall's frames from where it jumped.
   - **While it falls,** it is on the map as an **air target** (`combat::object_domain`), with its normal HP and armour. It can't act: no attacks and no spells. An order given to it is held, then carried out once it lands, as `holds_orders()` holds orders during a take-off run (0500).
   - **It lands** below where it jumped. If that ground isn't walkable for it, it lands at the nearest walkable spot.
   - If you need a behaviour, use tag 32.
5. **R3b's marks:** 0500 settled R3b's `Placeholder (Q0206)` marks as built (Enter only while docked; the walkers stop, idle, if it leaves first). Replace them with citations of `systems/mechanics/carrying.md > Docked carrier` (`grep -rn 'Q0206' crates`).
6. **Passengers and the fall:** a passenger killed while it falls dies as any unit does. Unit Control counts are unchanged.

## Tests
In a new `crates/sim/tests/pilgrim_drop/`:
- A Drop with 16 aboard: they come out one per 2 frames along the path. Each falls for 48 frames as an air target that an own anti-air unit's enemy can shoot, then lands below its jump point.
- A jump point over unwalkable ground: the passenger lands at the nearest walkable spot.
- A Drop with no one aboard just flies to the spot, and the Pilgrim circles there.
- Two Shift-queued Drops: the second goes on with those left. If none are left, it just flies.
- A Drop given while docked: the Pilgrim takes off along the runway, and drops only after the run.
- An order given to a falling passenger runs once it lands.
- After the drop, the Pilgrim circles where it is.

Run the full gate (fmt, clippy with `-D warnings`, `cargo test --workspace --no-fail-fast` to the end, the seed sweep) by 60% of your budget. No golden may move.

## Don't
- No client, and no recipe.
- Don't change the docked rules (R3b's), the runway (R3a's), or the other carriers.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines: the def, the order and its gate, how the drop lets passengers out, the fall's state and its landing spot, and the tests.

Then **Handoff** for CP, at most 5 lines:
- what the client reads to draw a falling passenger and the Drop's target;
- the rejects that grey the panel's R (Drop) and F (Unload All);
- where the recipe goes.
