# Task A6: A field-landed aircraft blocks ground units (0495); Enter interrupts a busy Landing carrier (0496)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is a small mechanic phase, in `crates/sim` only, and your budget is 80 tool calls, a hard limit.**

## Where things stand
- **Landing** (R1a, R1b) is one capability, summed up in the paragraph "The landing capability" in `docs/architecture/production.md`:
  - `Object::landing` (`Landing { at: Spot, descent, rearm }`); `Spot::Field(Vec2)` is a landing at a point, found by `Sim::field_spot`;
  - one step, `Sim::step_landings` (`crates/sim/src/sim/landing.rs`); `landing::take_off` and `lift_off` (`crates/sim/src/landing.rs`).
- **Movement:** read the first section of `docs/architecture/movement-and-collision.md`.
  - It keeps one spatial grid per collision layer, ground and underground. Air units collide with nothing (`layer_of` in `crates/sim/src/movement/scratch.rs`).
  - The mover's owner's idle units step aside when asked (`yielding::make_way`).
- **Boarding** (R2, GS2): units told to Enter a Landing carrier walk to it, and board on reaching it (`carry::boarding`, `Sim::step_loads`). The tests are in `crates/sim/tests/chopper_transport/`.
- **Enter on a busy carrier** (R2's placeholder, Q0203): an idle Landing carrier lands where it is for the units coming (`Sim::land_carriers`), but a busy one is followed, and lands only once idle.

## The design
- `systems/mechanics/aircraft_landing.md > Landed aircraft (every archetype)`: the bullet "Blocks ground units while landed".
- `artifacts/designer/changes/0495-landed-aircraft-block-ground-units.md`, with its Verification section.
- `systems/mechanics/carrying.md > Landing carrier` (Enter), and `artifacts/designer/changes/0496-enter-interrupts-landing-carrier.md`, with its Verification section.

## Goal
1. **Blocking:** from the end of its landing to the start of its take-off, an aircraft landed at a field spot (`Spot::Field`) is an obstacle to ground units, as a ground unit of its Silhouette would be. It is in the ground layer as a standing body that never moves or steps aside. Ground units path around it, so in a narrow pass it blocks the pass.
2. **Landing and taking off:** while it lands or takes off, ground units pass under it, as now.
3. **On structures:** aircraft landed on a structure (`Spot::Structure`) or a runway (`Spot::Runway`, R3a) are unchanged.
4. **Boarding:** units boarding a landed carrier stop at its edge and board from there.
5. **Enter interrupts (0496):** units told to Enter their own Landing carrier while it is busy with its own order (a move, a supply run, an Unload All elsewhere) make it drop its orders and land at once, at the nearest free spot, as usual. Replace R2's placeholder and its mark (Q0203).
6. **The hash:** read the obstacle off `Object::landing`, so there is no new state to hash. If you need a tag after all, take `Object` 38, `OrderKind` 45 or `Behaviour` 33 (AQe, beside you, has `Object` 37), and say so. `gdo_airlift` will likely move, since its Peacekeepers now board from the edge. Re-bless it, and give the reason in your report. No other golden may move.

## Tests
- **0495's Verification:**
  - infantry ordered through a Chopper landed in the open walk around it;
  - told to Enter, they board from its edge;
  - once it takes off, units cross its former spot.
- A Chopper landed in a narrow pass blocks it, as a standing enemy ground unit would.
- While it lands, ground units pass under it.
- It doesn't step aside when an own unit asks it to.
- **0496's Verification:** a Chopper sent on a long move, with infantry told to Enter it mid-flight, stops, lands at the nearest free spot and takes them aboard, and doesn't resume the move. The same holds during its supply run.

## Don't
- Don't change landing on structures, the runway landing, the take-off, or the Chopper's supply runs.
- Don't change the Pilgrim's Docked carrier (R3b: `CarrierArchetype::Docked`, `Reject::NotDocked`, `carry::side_spots`) or its Paradrop (R3c: `OrderKind::Drop`, `crate::paradrop`). Enter on a Docked carrier stays refused while it isn't docked; 0496 is about Landing carriers.
- No client work.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines: where the landed aircraft joins the ground layer, how boarding ends at the edge, how Enter interrupts a busy carrier, and the goldens that moved, with why.
