# Task R3b: The Docked carrier, for the Pilgrim

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is a mechanic phase, in `crates/sim` only. Your budget is 80 tool calls, a hard limit.** The Paradrop is the next phase (R3c), and the Pilgrim's recipe, panel and drawing are CP's.

## Where things stand
- **Carrying (ST1, R2):**
  - `UnitDef::carries` holds the carrier's def (`CarrierDef { capacity, places, archetype }`).
  - Its archetypes are `CarrierArchetype::Ground { loading_state }` and `Landing { load }` (`crates/sim/src/defs/units.rs`, near line 277).
  - The helpers are in `crates/sim/src/carry.rs` (`def_of_kind`, `boarding`, `places`, `loads`). Units board in `Sim::step_loads` (`crates/sim/src/sim/holding/carriers.rs`).
  - Unload All comes in two forms: `OrderKind::UnloadAll`, untargeted (Ground), and `UnloadAllAt`, targeted (Landing).
  - Passengers die with their carrier.
  - Tests: `crates/sim/tests/chopper_transport/`, and the Subterranean Transport's.
- **The runway landing (R3a, merged as `d4fc8be1`):**
  - The order is `OrderKind::Land(airstrip)`, which lands the aircraft at `Spot::Runway(airstrip)`.
  - A Pilgrim is landed on an Airstrip when `o.landing == Some(Landing { at: Spot::Runway(airstrip), .. })` and `landing::down(o)`.
  - `landing::at(o)` returns the Airstrip, and the Pilgrim dies with it (`landed_on`). `landing::runway(o)` gives the runway's ends (`ExitRule::Runway`).
  - Any order lifts it off along the runway (`landing::run_off`), and the run counts as `Object::holds_orders()`.
  - R3a's tests spawn a Pilgrim landed on an Airstrip: `crates/sim/tests/airstrip/runway.rs`.
- **The Pilgrim's def** is `crates/sim/src/defs/cults/units/pilgrim.rs`. It has no carrier and no recipe yet.

## The design
- `systems/mechanics/carrying.md`: `> Docked carrier`, `> Loading`, `> Unloading`, `> Passengers` and `> Carrier destroyed`.
- `factions/cults/units/pilgrim.md > Carrying`, and `> On the runway` for where it docks.
- **Q0206** (`artifacts/director/questions/Q0206-docked-carrier-enter-and-falling-orders.md`), parts 1 and 2. Proceed on (1a) and (2a), each marked `Placeholder (Q0206)`.

## Goal
1. **`CarrierArchetype::Docked`.** Its parameters are the structure kinds it docks on, and the side of the structure its passengers come out along.
   - A Docked carrier is docked while it is landed on an own structure of one of those kinds. Derive this from its landing, with no new state.
   - Shape it for any docked carrier, not just the Pilgrim.
2. **Loading:** Enter, a right-click on the docked carrier with eligible units selected.
   - The units walk to it, and each boards on reaching it, as for every carrier. Units that don't fit stay outside, idle.
   - **Not docked:** the gate refuses Enter with a new reject (Q0206 (1a)).
   - **If it takes off before they reach it,** they stop where they are, idle (Q0206 (2a)).
3. **Unloading:** Unload All (untargeted, `OrderKind::UnloadAll`) is taken only while docked.
   - Everyone comes out along the structure's side, on the nearest free spots there. Passengers with no free spot stay aboard.
   - The gate refuses it while the carrier isn't docked.
   - An Unload All doesn't make it take off; any other order does (R3a).
4. **The Pilgrim's carrier, as data in its def:**
   - capacity 16, one place each;
   - who boards: every Cults infantry type (Recruits, Militants, Gunners, Disciples) and Disciples' illusions;
   - docked on an own Airstrip;
   - its side: the runway's long side to the left of the take-off direction (the design's placeholder).
5. **Passengers:** check that the generic rules cover a docked carrier, including one destroyed with its Airstrip. Passengers can't fire, keep counting against Unit Control, and aren't on the map.
6. **The hash:** a derived docked state needs no new tag. If you need one, take `Object` 37, `OrderKind` 45 or `Behaviour` 33, and say so. CP's reserved tags (`Object` 35, `OrderKind` 43, `Behaviour` 32) are R3c's, for the Drop and the fall. No golden may move.

## Tests
In a new `crates/sim/tests/pilgrim_docked/`:
- 16 infantry told to Enter a docked Pilgrim walk to it and board; a 17th stays outside, idle.
- A Recruit, a Militant, a Gunner, a Disciple and an illusion each board. A vehicle can't, and neither can another faction's unit.
- Enter on a Pilgrim in flight is refused.
- If the Pilgrim takes off while units walk to it, they stop, idle.
- Unload All while docked: the passengers come out along the runway's left side. In flight it is refused. Crowded, the ones with no spot stay aboard.
- The Airstrip destroyed with a loaded Pilgrim docked on it: everyone aboard dies.

Run the full gate (fmt, clippy with `-D warnings`, `cargo test --workspace --no-fail-fast` to the end, the seed sweep) by 60% of your budget.

## Don't
- No Paradrop, no client, no recipe.
- Don't change the runway landing (R3a's), or the Ground and Landing carriers' behaviour.
- Don't edit anything under `artifacts/`.

## Report
At most 8 lines: the archetype's shape, the rejects, where the side's spots come from, and the tests. Then **Handoff** for R3c, at most 4 lines:
- where the passengers are held;
- how to let one out at a point;
- what a Drop must check before it lets anyone out.
