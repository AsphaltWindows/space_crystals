# Q0261 — A glider's turn past the map edge can curve outward: is "about 350 su at worst" a bound or an estimate?

- **Date**: 2026-12-14T02:30:27-05:00
- **Blocking**: no — proceeding on assumption: the rule (straight flight ends at the edge; the turn goes out as far as its turning circle takes it) governs, and the figure is an estimate; a Talon may go out up to about two turning radii (~600 su) on an outward-curving turn
- **Docs**: `systems/units.md > UnitCollision > Air Collision` (Map edge); change entry 0608

## Question
When a glider's turn after crossing the map edge curves outward first (its turning circle's centre beyond the edge), it goes out farther than one turning radius. Is "for a Talon, up to about 350 su, 5½ tiles, at worst" meant as a bound the sim must keep, or an estimate the rule's arithmetic may exceed?

## Context
Testing 0608's Verification (a Talon attacking a Deployment Center near the bottom edge), the Talon's full speed turning radius is about 302 su. Its first three passes went out 372 to 397 su. A later pass went out 521 su. A diagnostic of that pass: the Talon crossed the edge on a diagonal (about 45° off square), flew straight about 20 su past it (2 ticks: the straight course ends at the edge within a tick or two), then turned toward its target the short way, which swept outward first (heading south-west, then south, then east). The turning circle's centre lay 219 su beyond the edge, so its far side reached 219 + 302 = 521 su. The worst case of the rule is a glider flying along the edge that turns outward: about two turning radii, ~600 su for a Talon. The design's figure (about 350 su) matches a turn that curves back inward. Since a glider outside stays visible and attackable as at the nearest edge tile, the depth gives it nothing either way.

## Options
- **(a) The rule governs; the figure is an estimate** (correct it to "up to about two turning radii, ~600 su for a Talon, at worst"). No sim change; the test bounds the depth at two turning radii plus a tile.
- **(b) The figure is a bound: at the edge a glider turns the inward way** (toward the map), so it goes out at most one turning radius. A new turn-direction rule for gliders at the map edge (the special edge behaviour the rule's rationale set aside); it may re-bless goldens with gliders near an edge.
