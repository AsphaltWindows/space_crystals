# Q0206 — The Docked carrier: Enter when it isn't docked, a take-off with units walking to it, and orders to a falling passenger

- **Date**: 2026-11-28T11:33:09-05:00
- **Blocking**: no. Proceeding on the assumptions in **Options**: (1a), (2a) and (3b), each marked as a placeholder in the code.
- **Docs**: `systems/mechanics/carrying.md > Docked carrier`, `> Paradrop (an addition to an aircraft carrier)` and `> Loading`; `factions/cults/units/pilgrim.md > Carrying`

## Question
1. **Enter on a Pilgrim that isn't docked:** infantry are right-clicked onto a Pilgrim in flight. What happens?
2. **A take-off while infantry walk to it:** infantry are walking to a docked Pilgrim, and it is given an order and takes off before they reach it. What do they do?
3. **Orders to a falling passenger:** a dropped passenger is selected while it falls and given an order. Is the order refused, or carried out once it lands?

## Context
The Docked carrier and the Paradrop are the next phases (R3b, then R3c), for the Pilgrim.
- **The design says:**
  - a Docked carrier "loads and unloads only while landed on a given own structure";
  - Enter is "right-click the landed Pilgrim with infantry selected; they walk over to it";
  - a falling passenger "can't act".
- **What the design leaves open:**
  - Enter on a Pilgrim in flight, or a Pilgrim that leaves before the infantry reach it, has no rule.
  - "Can't act" doesn't say what becomes of an order given during the fall.
- **The nearest rules:**
  - A Landing carrier lands where it is on Enter. The Pilgrim never lands outside an Airstrip, so that rule can't apply.
  - An order given during a take-off run waits for the run's end, then carries on (`systems/mechanics/aircraft_landing.md > Take-off run`).

## Options
1. **Enter on a Pilgrim in flight:**
   - **(a) Refused,** with the usual refusal feedback ("Not docked"). The infantry stay where they are. *(Proceeding on this.)*
   - **(b) The infantry walk to it** and wait under it, then board if it lands on an Airstrip within reach. This needs a waiting state, and a rule for how near the runway counts.
   - **(c) A Move** to the point under the Pilgrim.
2. **The Pilgrim takes off before the infantry reach it:**
   - **(a) They stop** where they are, idle. *(Proceeding on this.)*
   - **(b) They follow it,** and board when it lands on an Airstrip again, as units follow a busy Landing carrier.
3. **An order to a falling passenger:**
   - **(a) Refused** while it falls ("Falling"); the player orders it again after it lands.
   - **(b) Held,** then carried out once it lands, as an order given during a take-off run waits for its end. *(Proceeding on this.)*
