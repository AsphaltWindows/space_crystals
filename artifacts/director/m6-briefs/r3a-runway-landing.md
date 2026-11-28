# Task R3a: The runway landing, and one predicate for orders held during a process (a mechanic phase before CP)

Read `/tmp/claude-1000/-home-iv-dev-space-crystals/0fe17aed-7223-49e6-819d-e4ea988641e6/scratchpad/briefs/m6-common.md`, section "How you work" only. Its rules on phases, reading, tests, comments, budget and handoff apply. **This is a mechanic phase, in `crates/sim` only, and your budget is 110 tool calls, a hard limit.** Phase R3b, after you, builds the Docked carrier and Paradrop, and slice CP then makes the Pilgrim trainable.

## Where things stand
- **Landing is one capability** (R1a, R1b): `Object::landing` with `Spot::Structure` and `Spot::Field`; the def's `LandingDef { landing_ticks, takeoff_ticks }`; one step, `Sim::step_landings` (`sim/landing.rs`); and `landing::take_off` and `lift_off` (`crates/sim/src/landing.rs`). R1b's paragraph "The landing capability" in `docs/architecture/production.md` sums it up.
- **The runway take-off** exists for trained aircraft, the Sparrow's: `ExitRule::Runway`, `sim/holding/takeoff.rs` and `movement/glider.rs` (`Mover::takeoff`). The aircraft appears over the runway's B end facing C, and speeds up along it.
- **Three places hold orders during a process,** each in its own way (the mechanics audit, `artifacts/director/x4-mechanics-audit.md` §5 "Orders held during a process"; read that part only):
  - the vehicle deploy (`orders.rs`, near 373);
  - the Prism's launch (`Mover::launching`, `orders/run.rs` 80–84);
  - the runway take-off run (`movement/glider.rs`).
- **The Airstrip** (`defs/cults/structures/airstrip.rs`) is the runway. The Pilgrim has no def yet.

## The design
- `systems/mechanics/aircraft_landing.md`: `> Landing archetypes > Runway`, and `> Landed aircraft (every archetype)`.
- `factions/cults/units/pilgrim.md`: `> On the runway`, and its numbers at the end (landing 32 frames, the Silhouette and the rest).
- `factions/cults/structures/airstrip.md`: the runway's ends and what waits while it is occupied (`grep -n -i 'runway\|occup' ...`).

## Goal
1. **One predicate for orders held during a process,** in place of the three special cases. The design's rule for the runway: "**The run always finishes**: an order given during the run waits for its end and then carries on". Behaviour is unchanged.
2. **The runway landing,** a new kind of `Spot`: a structure's runway, which its def names with its ends. Nothing tests a kind.
   - **Landing:** the aircraft lines up with the runway and touches down along it, toward the far end, in its def's landing time.
   - **Occupancy:** a parameter of the runway, one landed aircraft at a time. While the runway is occupied, a finished aircraft waits at 100%, as behind a blocked exit.
   - **A second aircraft** ordered onto an occupied runway: the design doesn't say. Make it circle until the runway is free, as a placeholder, and say so in your report.
   - **Landed,** R1's rules hold: it is a ground target, it holds fire, and it dies with its structure.
   - **Taking off:** any order makes it take off along the runway, on the existing take-off run, and the order waits for the run's end (Goal 1).
   - **The order to land:** a right-click on an own runway structure flies the aircraft there and lands it. Reuse an existing order if one fits; otherwise add one, hashed as **`OrderKind` tag 44**.
   - **From production:** an aircraft whose def says so appears landed on the runway and stays there until ordered (`pilgrim.md`: "**A new Pilgrim appears landed on the runway**"). The Sparrow keeps its take-off.
3. **The Pilgrim's def,** as data from its doc: its glider movement, the runway landing (32 frames), and its numbers. It is not trainable yet (CP's), and it has no carrier part yet (R3b's). Take it out of `AWAITING_THEIR_SLICE` (`crates/sim/src/defs/cults/tests.rs`) if it is listed there.
4. **The hash:**
   - the runway spot is a new sub-tag inside the landing's hash;
   - new `Mover` state, if any, hashes under **`Mover` tag 18**, only while set;
   - every golden stays unchanged, the Sparrows' included.

## Tests
- **The held orders:** the existing deploy, launch and take-off tests stay green unchanged. Add one test per process, all three through the one predicate.
- **The runway landing,** with a Pilgrim spawned by the test on an own Airstrip:
  - ordered onto the Airstrip, it lines up, lands along the runway in 32 frames, and is then a ground target;
  - given a Move, it takes off along the runway, and the Move waits for the run's end;
  - a second Pilgrim ordered onto the occupied runway circles until it is free;
  - while the runway is occupied, a finished aircraft waits at 100%;
  - the Airstrip destroyed with a Pilgrim landed on it: the Pilgrim dies.
- **From production:** a Pilgrim's def that appears landed starts landed on the runway (spawn it as production would, without making it trainable).
- The X1/X2 tests for the new def fields.

## Don't
- Don't build the Docked carrier or Paradrop (R3b), or make the Pilgrim trainable (CP).
- No client work.
- Don't change the Sparrow's take-off, the Airfield's landing or Field landing.
- Don't edit anything under `artifacts/`.

## Report
At most 10 lines, then **Handoff** for R3b and CP, at most 6 lines:
- the predicate and where it is read;
- the runway spot, the landing order and its tag;
- how R3b knows the Pilgrim is landed on the Airstrip;
- the Pilgrim's def;
- the hash tags used.
