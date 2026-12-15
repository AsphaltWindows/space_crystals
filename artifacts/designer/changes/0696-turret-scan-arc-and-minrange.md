# 0696 — Turret scan: any part in the arc, but never inside MinRange

- **Date**: 2026-12-15T23:16:27Z
- **Answers**: Q0279
- **Docs**: `systems/controls/behaviors.md > TurretAutonomousScanning` (intro, Algorithm step 1); `systems/controls/commands.md > When a lock ends`

## What changed and why
The user chose **one rule everywhere** (option A): the autonomous scan counts a target as within the arc when **any part** of it is, as the attack does (0682). In addition: **enemies within the arc but inside the weapon's MinRange are ignored**.

The scan already skipped enemies inside MinRange at selection (behaviors.md > Targets inside MinRange). What's new is that this also holds for a lock: a turret keeps an autonomously chosen lock only **while it can fire at it**, and that now explicitly includes **beyond MinRange**. A locked target that closes inside MinRange (the Director's test: an enemy Bike closing on an Assault Bike) is dropped, and the turret scans for a new target in the same tick (e.g. the Grenadier).

## Implementation impact
- The scan keeps the any-part rule, as built.
- New: an autonomous lock is dropped when its target enters MinRange; the turret rescans that tick. Locks the base holds while engaging (explicit Attack) are unchanged: their MinRange handling is AttackingObject > Target inside MinRange (back off).

## Verification
- An Assault Bike driving through a fight with an enemy Bike right beside it, inside its MinRange and with its edge in the arc, doesn't lock that Bike; it locks and fires on a target in its arc beyond MinRange.
- A Bike it has locked that then closes inside its MinRange is dropped at once; the turret swings to another valid target if there is one.
