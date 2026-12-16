# Q0292 — Measured from its centre, the Assault Bike's MinRange no longer keeps its own blast off it

- **Date**: 2026-12-16T14:40:00Z
- **Blocking**: no. Until this is answered, the Bike's MinRange stays 1 grid unit as written. The tests that expect it never to be hit by its own blast are left failing until the answer arrives.
- **Docs**: `factions/syndicate/units/assault_bike.md > Placeholder stats` (Silhouette 56x32; Mortar: AoERadius 48 su, MinRange 1 grid unit "so it never fires close enough for its own blast to hit it"); `systems/combat.md > Range Measurement` (Range and MinRange from the attacker's centre)

## Question
Should the Assault Bike's MinRange go up, so that its own blast still can't reach it now that MinRange is measured from its centre?

## Context
The Bike's MinRange of 1 grid unit (64 su) was set "just beyond the 48 su blast", when Range was measured edge to edge. Range and MinRange are now measured from the attacker's centre. The Bike is 56x32 su, so its front is 28 su ahead of its centre.

When the Bike fires at a ground spot 64 su from its centre, facing it, its front is 36 su from the spot. That is inside the 48 su blast. Its corners reach up to 32 su from its centre at a slant, so at MinRange they can be as close as about 32 su.

In the build, the Bike now drives straight into Range and arc and brakes there, which the approach planner makes the fastest way to fire. Firing at a ground spot out of its arc, it comes to rest about 70 su from the spot, beyond MinRange. In 30 of 54 test layouts its own shell then hits it, taking it from 100 HP to 63. Driving the old way, it rested farther out and was never hit.

Of the other units with a MinRange, only the Artillery Rig's comes with a blast (MinRange 3 grid units, blast 1 grid unit). Its own blast can't reach it.

## Options
- **A. Raise the Bike's MinRange to 1.25 grid units (80 su).** Its front is then 52 su from a spot it faces at MinRange, clear of the 48 su blast. A corner, at a slant, can still graze the blast's edge. Implementation: one number.
- **B. Raise it to 1.5 grid units (96 su).** No part of the Bike is within 48 su of the spot at any facing. Implementation: one number. It can then hit nothing closer than 1.5 grid units.
- **C. Keep 1 grid unit and accept the risk.** A Bike that fires close can be hit by its own blast, and the doc's reason for MinRange changes. Implementation: none; the tests assert the self-damage.
- **D. A unit's own blast never hurts it.** Implementation: area damage skips the attacker that fired it. This would be a rule for every unit, or the Bike alone.
