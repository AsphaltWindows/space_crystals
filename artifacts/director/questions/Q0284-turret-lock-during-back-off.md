# Q0284 — A turret's lock while its base backs off from a target inside MinRange

- **Date**: 2026-12-16T03:41:12Z
- **Blocking**: no. Proceeding on A: the turret keeps its lock on the target throughout the back-off.
- **Docs**: `systems/controls/commands.md > TurretCommandState > When a lock ends`; `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`; `systems/controls/behaviors.md > TurretAutonomousScanning`

## Question
A unit has a turret and an explicit Attack on a target, and the target comes inside the weapon's MinRange. The unit backs off to MinRange + 1 grid unit, then attacks again. While it backs off, does its turret keep its lock on that target, or drop it and scan for another?

## Context
`When a lock ends` says a turret keeps a lock while its base is engaging that target, or otherwise while it can fire at it (in range, beyond MinRange, in its arc, seen). Otherwise it drops the lock and scans in the same tick. `Target inside MinRange` says the unit "backs off until the target is outside MinRange, then attacks".

The docs don't say whether a base that is backing off is still "engaging" its Attack's target:
- If it is, the turret keeps the lock. It tracks the target without firing, since the target is inside MinRange, and fires the moment the unit is clear.
- If it isn't, the target counts as being inside MinRange. The turret drops it and fires at whatever else it can, in its arc and beyond MinRange, while the unit backs away.

While writing the tests for the turret's MinRange rule, we found a bug: the unit didn't back off at all in one case. That is being fixed. This question is only about the turret during the back-off.

## Options
- **A: keep the lock** (my assumption). Backing off is part of carrying out the Attack, so the base is still engaging its target. The turret stays on it, can't fire while it is inside MinRange, and fires as soon as the unit has backed clear. Simple and predictable for the player.
- **B: drop it and scan.** The turret is free while the base backs off: it fires at other enemies in its arc and beyond MinRange, then takes the Attack's target again once the unit has backed clear. This means more fire during a retreat, but the turret may be facing away from the target when the unit is ready to fire at it.
