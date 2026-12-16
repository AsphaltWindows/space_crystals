# 0711 — Gliders don't plan an approach to a firing position

- **Date**: 2026-12-16T04:07:11Z
- **Answers**: Q0285
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (step 4, Approach to a firing position: clarified)

## What changed and why
The docs already answer this: **option A**. The approach rule plans the way to a position and heading where the unit **stops** and fires. The GliderMovement exception says gliders can't stop and, **instead** of stopping in range, fly strafing runs. So the approach doesn't apply to them. The approach rule now says "except gliders", as pursuit braking already did.

## Implementation impact
As the Director assumed: the Sparrow, the Talon and every other glider keep their strafing runs and loops unchanged. Only units that can stop plan an approach.

## Verification
A Talon ordered to attack a target off to its side flies its usual strafing run and loop, as before the approach planning was added.
