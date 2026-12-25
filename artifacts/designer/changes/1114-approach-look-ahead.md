# 1114 — Approach look-ahead: vehicles start their stop one look-ahead step early

- **Date**: 2026-12-25T18:50:00Z
- **Answers**: Q0346 (follow-up to 1113)
- **Docs**:
  - `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (new "Approach look-ahead" bullet with sub-bullets; Pursuit braking's "Why" points to it)
  - `factions/colonists/units/demolisher.md > Range constraint` ("From a corner…": coast figures)

## What changed and why
After Q0346 (1113: positioning is the player's job, no stop-at-the-edge rule), the user added that the chase look-ahead "can be used to help slightly, but no more than that". The rule:
- A **vehicle** closing on a target that is **not moving away from it** (standing still or coming closer) **starts its stop one look-ahead step early**.
- It brakes from the frame in which, at current velocities, the target **will be in Range within the next 1/16 s** (the Margin's look-ahead time), and keeps braking to a stop.
- From top speed it stops **about one Margin less deep** inside Range. For the Demolisher from 160 su/s (designer arithmetic): about **30 su** inside its Range, instead of about 50 when braking starts a Margin inside Range, as Q0346 measured.
- It is **not** a planned stop at the edge of Range (option A stays untaken). Positioning to out-range a target stays the player's responsibility.

**Designer reading**: a **target moving away** keeps Pursuit braking as written, its Margin included. If the target starts moving away during the stop, Pursuit braking takes over. The look-ahead shortens the stop, not the chase.

**Correction**: 1111 and 1113 gave the Demolisher's coast into Range as about 40 su. That is only its stop from top speed. With braking starting a Margin inside Range, it was about 50 su. With this rule it is about 30 su, still more than its ~26 su corner band against a range-8 garrison. So an Attack order from far off still ends slightly inside their reach, and positioning stays the player's.

## Implementation impact
- **Vehicles attacking a target that isn't moving away** (step 3's stop and Pursuit braking alike): braking begins when the target will be in Range within 1/16 s at current velocities, rather than once it is in Range or a Margin inside it. Units continue braking to a standstill.
- Every vehicle's stopping point against buildings and standing units moves about one Margin closer to the edge of its Range (e.g. 10 su at 160 su/s, 18 su at 288 su/s). Tests that check stopping points shift by that much.
- **Unchanged**:
  - chases of a target moving away (Pursuit braking, its Margin);
  - infantry (they stop instantly, in Range);
  - gliders;
  - MinRange handling.
- The 1113 tests stand. The head-on Attack from far off still ends inside the Rocketmen's reach, now about 30 su inside the Demolisher's Range.

## Verification
- **Bunker approach**: order a Demolisher at full speed to attack a still Bunker from far off. It begins braking just before the Bunker enters its Range and stops about 30 su inside it, not about 50.
- **Chase**: order a vehicle to chase a fleeing target. It keeps following without stopping, as before.
- **Infantry**: an infantry unit still stops at the moment its target comes into Range.
