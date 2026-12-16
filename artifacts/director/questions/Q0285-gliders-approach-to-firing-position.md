# Q0285 — Does the approach to a firing position apply to gliders?

- **Date**: 2026-12-16T04:06:02Z
- **Blocking**: no. Proceeding on A: gliders keep their strafing runs, and only units that can stop plan an approach.
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (step 4, Approach to a firing position); `systems/controls/command_behaviors.md > AttackingObject > GliderMovement exception`

## Question
The Sparrow (45° arc) and the Talon (60° arc) are gliders with turrets whose arc is less than a full turn. When they attack, do they plan their way to a firing position like other limited-arc units, or do they just fly their strafing runs?

## Context
`Approach to a firing position` says a unit whose turret arc is less than full plans the fastest way to a position and heading from which the target is in Range, beyond MinRange and inside its arc. It names the Lancer, the Laser Battery, the Demolisher and the Hand of Heaven. It doesn't mention gliders either way.

The `GliderMovement exception` says gliders can't stop. Instead of stopping in range, they fly toward the target, fire while passing, carry on until the target's centre is out of range, and loop round for another pass. Pursuit braking, the rule just below the approach, excludes gliders by name. The approach rule has no such clause.

We're now wiring the approach into the attack. A glider can't stand at a firing position, so I read the exception as covering the approach too. But the docs don't say so.

## Options
- **A: gliders keep their strafing runs** (my assumption). They fly straight at the target and loop round as they do today. Only units that can stop plan an approach. This changes nothing for gliders.
- **B: gliders plan too.** A glider would still never stop, but each run and loop would be planned as the fastest way to a point and heading with the target in Range and inside its arc. Passes would line up better against targets off to the side, but strafing runs would need new code and tuning.
