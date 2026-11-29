# 0508 — A moving vehicle comes to a complete stop before its deploy starts

- **Date**: 2026-11-29T11:20:00-05:00
- **Answers**: Q0222
- **Docs**: `systems/mechanics/modes.md > Archetype: Deploy (an order)`

## What changed and why
The user chose option 2. When a moving unit is given Deploy without Shift:
- it first **brakes to a complete stop**, as at any order that stops it, driving nowhere and attacking nothing meanwhile;
- the switch's frames start in the tick its momentum reaches zero.

So a deploy from full speed takes its braking time longer.

## Implementation impact
- **Changes from as built:** the deploy timer no longer starts in the order's tick. It starts when the unit is at rest.
- **Soak check:** the M6 soak check of deploying units can be strict: no movement at all while switching.
- **Undeploy:** applies to the Artillery Rig and the Laser Battery. Undeploy starts from rest anyway.

## Verification
1. Deploy an Artillery Rig at full speed. It coasts to a stop, and only then does the 48-frame deploy run.
2. Total time from the order = braking time + 48 frames.
