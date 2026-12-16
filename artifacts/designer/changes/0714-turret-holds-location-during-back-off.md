# 0714 — Attack Ground: the turret stays on the location during a back-off

- **Date**: 2026-12-16T04:22:24Z
- **Answers**: Q0286
- **Docs**: `systems/controls/command_behaviors.md > AttackingLocation > Algorithm` (clarified)

## What changed and why
The docs already answer this: **option A**.
- AttackingLocation is "Same as AttackingObject", and Target inside MinRange applies to the location too.
- For an object, backing off is part of carrying out the attack, so the turret stays on the target (0705).
- An Attack Ground is deliberate: auto-acquiring something else would override the player's intent (behaviors.md > Not active during).

So during the back-off the turret stays on the location, ignores enemies, and fires as soon as the unit is clear. The doc now says so.

## Implementation impact
This changes the current build, which leaves the turret free during the back-off (option B). The turret has to be able to hold a location, not only an object, for the whole Attack Ground, back-off included.

## Verification
A turret unit is ordered to Attack Ground at a spot inside its MinRange, with an enemy passing through its arc. It backs off with its turret on the spot, doesn't shoot the enemy, and fires at the spot once clear.
