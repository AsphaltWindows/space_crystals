# Q0258 — How far past the map's edge may a Glider go?

- **Date**: 2026-12-13T04:08:00-05:00
- **Blocking**: no — proceeding on assumption: a Glider's straight flight on an order ends at the edge, and the turn that follows goes out as far as it must (at most about one turning radius and a bit, option a).
- **Docs**: `systems/units.md > UnitCollision > Air Collision` (its Map edge bullet: a little outside, only while turning or circling, never on orders), design changes 0045 and 0047 (the maximum overshoot left undecided), `systems/controls/command_behaviors.md > AttackingObject > GliderMovement exception` (a strafing run continues past the target until its centre is out of weapon range).

## Question
What is the most a Glider may travel outside the map's edge, and should it start turning before the edge to keep within it?

## Context
Measured with a Talon (turning radius about 302 su, about 4.7 grid units; placeholder stats), the map's bottom edge, the targets and orbits 64 su inside it:
- **Idle circling** at an orbit near the edge: 32 su out.
- **A Move** to a point on the edge (the idle circle round it): 96 su out.
- **An attack run** flying straight at the edge: **622 su out before a fix**, because the run's straight course past the target carried it across the edge. That broke "never on orders", so the sim now ends the run's straight course as soon as the Glider leaves the map. The turn that follows still goes **about 351 su out** (over 5 tiles: the Glider crosses the edge already a little off straight, so its U-turn of radius about 300 su bottoms out beyond one radius; corrected 2026-12-13 from a first measurement of 277 that missed the deepest point).
- **An attack run** coming in along the edge: 250 su out (the short turn toward the target).

Every case now stays within about one turning radius plus a tile, and "a little" is a matter of degree: a Talon can spend several seconds well outside the map in a fight near an edge (it stays visible and attackable as at the nearest edge tile, 0047).

## Options
- **(a) As now**: the straight course ends at the edge; the turn goes out as far as the turning circle takes it (about 350 su for a Talon at worst). No further change.
- **(b) Turn before the edge**: a Glider starts its turn one turning radius before it would cross, so it stays within the map (overshoot near 0, idle circles and Moves on the edge aside). Moderate change; runs near an edge get shorter, and a target within a radius of the edge can then only be passed along the edge or away from it.
- **(c) A fixed cap**: the turn starts early enough that the Glider goes at most N tiles out (say 1 or 2). Moderate change; between (a) and (b).
