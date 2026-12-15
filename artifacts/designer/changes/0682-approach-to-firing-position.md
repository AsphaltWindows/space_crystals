# 0682 — Limited-arc turrets plan their approach to a firing position

- **Date**: 2026-12-15T14:40:00-05:00
- **Answers**: Q0273
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject` (step 2 "Within the arc"; step 4 "Approach to a firing position"; "Pursuit braking"; "Can't aim from where it stands"); `factions/cults/units/hand_of_heaven.md > TurretAttributes`

## What changed and why
(user, 2026-12-15) The user calls this "a pathing algorithm problem".

**Approach to a firing position.** A unit whose turret arc is less than 360° (e.g. the Lancer, the Laser Battery while mobile, the Demolisher and the Hand of Heaven) plans **the fastest way to a position and heading** from which the target is in Range, beyond MinRange, and **inside its arc**. Its end heading is part of the path calculation, not something fixed once it arrives.
- **It needn't face the target squarely.** Inside the arc is enough. Attacking a building, it turns only as much as its route requires.
- **Turning in place is part of the same calculation.** If turning on the spot reaches a firing position faster than driving round, the unit turns in place.
- **Moving targets** get the same approach, together with pursuit braking.

**Within the arc** (every turret unit): **any part of the target's shape** inside the arc counts, not only its centre. This is the same edge-to-edge idea as Range.

**Hand of Heaven.** It is treated exactly like the other limited-arc units, including pursuit braking. Because pursuit braking looks only one frame ahead, a fleeing target will often leave Range before its long Aim phase ends. The user accepts this.

This replaces "units that aim with their hull" (Q0179). That rule stopped the unit once in Range and turned its hull to face the target. **Q0273's options don't apply any more.**

## Implementation impact
- **Pathing**: an attacking limited-arc unit picks its route and end heading together, aiming for the fastest arrival at a firing position. The algorithm is the Director's call; the user asked about its cost. Full-arc turrets and infantry are unchanged.
- **Arc check**: use the nearest part of the target's shape inside the arc, not its centre. This applies to buildings and units alike.
- **Pursuit braking**: the hull-aimer exclusion is removed. Every turret unit except gliders now follows it, the Hand of Heaven included.
- The case the Director saw stops happening. Today a Laser Battery attacking a Factory parks beside it and gives up; under the new rule it approaches so that part of the Factory falls in its arc. With any part counting, a building will rarely be out of arc anyway.
- "Can't aim from where it stands" (Q0179: repositioning when a wall stops the turn) still applies as the fallback.

## Verification
1. Order a Laser Battery that is driving past a Factory to attack it. It curves or turns only as much as needed to bring part of the Factory into its 30° arc, then fires. It never parks alongside and gives up.
2. Give a Lancer a target in Range directly beside it. It turns on the spot until the target is in its arc and fires, rather than driving a loop.
3. Have a Hand of Heaven attack a slow fleeing vehicle. It keeps following without stopping and starting, and fires whenever its Aim completes with the target still in Range and arc.
