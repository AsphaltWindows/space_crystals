# Q0286 — A turret during an Attack Ground's back-off from a location inside MinRange

- **Date**: 2026-12-16T04:12:56Z
- **Blocking**: no. Proceeding as now (option B) until answered: during the back-off the turret is free and may lock enemies.
- **Docs**: `systems/controls/command_behaviors.md > AttackingLocation` (Same as AttackingObject); `systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange`; `systems/controls/commands.md > TurretCommandState > When a lock ends`

## Question
A turret unit is ordered to Attack Ground at a location inside its weapon's MinRange, so it backs off to MinRange + 1 grid unit and then fires at the location. While it backs off, does its turret stay aimed at the location, ignoring enemies, or is it free to lock and fire at enemies in its arc?

## Context
For an Attack on an object, 0705 settled it: backing off is part of carrying out the Attack, so the turret keeps its lock on the target and ignores other enemies. `AttackingLocation` is "Same as AttackingObject", which suggests the same for a location. But `When a lock ends` and LockedTarget only deal with objects, and the docs never say whether a turret holds a location the way it holds a lock.

As built, a base that is backing off engages nothing. Under an Attack Ground that leaves the turret free: it scans and may lock an enemy in its arc until the unit is clear and aims at the location again.

(A correction to Q0284's context: the back-off there did start on time. The unit was turning its hull round in place first, which looked like it wasn't moving.)

## Options
- **A: the turret stays on the location.** This matches the Attack on an object: the turret ignores enemies during the back-off and fires at the location as soon as the unit is clear. It needs new code, because a turret can hold only an object today.
- **B: the turret is free during the back-off** (as built). It may shoot enemies in its arc while the unit backs away, then goes back to the location. More fire during the retreat, but unlike an Attack on an object.
