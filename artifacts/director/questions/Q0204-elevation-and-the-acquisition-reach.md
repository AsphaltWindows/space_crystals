# Q0204 — Does the ElevationModifier change the acquisition reach?

- **Date**: 2026-11-28T09:31:26-05:00
- **Blocking**: no — proceeding on (b): each part of the radius takes the ElevationModifier as today's scans do (the sight part always; the weapon part for ranged attacks, not melee), so the radius is fixed per unit type on level ground
- **Docs**: `systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle` (Acquisition reach); `core/vision.md > ElevationModifier`; `systems/combat.md` ("ElevationModifier adds to Range"; melee: "ElevationModifier does NOT apply to range")

## Question
The acquisition reach (0490, 0491) is "one fixed radius per unit type": the larger of the unbuffed SightRange − 1 GU, and the weapon Range + half the Silhouette's shorter side. Does the ElevationModifier between the unit and the target change that radius, as it changes sight range and ranged attack range today?

## Context
Today's target scans add the ElevationModifier to both the sight scan and the weapon scan. The new text says the radius changes only with research, never with a buff, and doesn't mention elevation. Two of its stated guarantees depend on the answer:
- "a target inside it is always within the real weapon range": the real range shrinks uphill, so this holds uphill only if the radius shrinks too;
- "a unit never sits idle with a visible enemy it can hit": the real range grows on high ground, so this holds there only if the radius grows too.

## Options
- **(a) No.** The radius is the same on any ground. On high ground, a unit doesn't auto-acquire an enemy its elevated Range reaches beyond the radius. Uphill, it acquires some enemies it must first close in on.
- **(b) Yes, per part, as today's scans do.** The sight part takes the modifier, and the weapon part takes it for ranged attacks only. The radius is fixed per type on level ground, and both guarantees hold on any ground.
- **(c) Yes, on the whole radius**, melee included.
