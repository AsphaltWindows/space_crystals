# Q0279 — Does a turret's autonomous scan also count a target as within its arc when any part of it is?

- **Date**: 2026-12-15T21:03:28Z
- **Blocking**: no — proceeding on assumption: yes; one meaning of "within the arc" everywhere, the attack's check and the autonomous scan's acquisition alike.
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (step 2, Within the arc); `systems/controls/behaviors.md > TurretAutonomousScanning`

## Question
Does `TurretAutonomousScanning` acquire a target when any part of its shape is inside the turret's TurnAngle arc, as the attack's per-tick check counts it, or only when its centre is?

## Context
Implementing 0682 (M15-AP1): the meaning of "within the arc" (any part of the target's shape, not only its centre) is stated in AttackingObject's step 2. The autonomous scan's section speaks of targets within the TurnAngle arc without restating it. The code uses one meaning for both.

It matters for which target a limited-arc turret picks on its own. In one test, a Syndicate Assault Bike (±20° arc) moving through a fight now locks an enemy Bike whose edge, not its centre, is in its arc. That Bike is the nearest such threat. It closes inside the Assault Bike's MinRange within the tick, so no shot comes. With the centre rule, it would have locked a Grenadier and fired.

## Options
- **A (as implemented)**: one meaning everywhere. The scan acquires a target with any part in its arc; a narrow-arc turret picks up big or close targets sooner.
- **B**: the scan acquires by the target's centre; an attack already under way keeps a target while any part of it is in the arc. Two meanings, and a target can be held without being acquirable.
