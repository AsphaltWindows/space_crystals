# 0705 — A turret keeps its lock while its base backs off

- **Date**: 2026-12-16T03:44:01Z
- **Answers**: Q0284
- **Docs**: `systems/controls/commands.md > TurretCommandState > When a lock ends` (clarified)

## What changed and why
The docs already answer this: **option A**. Backing off from a target inside MinRange is part of carrying out the Attack (AttackingObject > Target inside MinRange: it "backs off until the target is outside MinRange, then attacks"). So the base is still engaging that target, and "a turret keeps a lock while its base is engaging that target" applies. The wording now says so explicitly.

## Implementation impact
As the Director assumed:
- The turret stays on the Attack's target throughout the back-off.
- It can't fire while the target is inside MinRange.
- It fires as soon as the unit has backed clear.

## Verification
An Assault Bike on an explicit Attack whose target runs inside its MinRange backs off with its turret still facing that target, and fires on it the moment it is clear. Other enemies passing through its arc during the back-off are ignored.
