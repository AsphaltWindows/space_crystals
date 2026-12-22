# Q0317 — The Raptor's missile burst: a placeholder radius to build it with

- **Date**: 2026-12-22T14:28:00Z
- **Blocking**: yes, for the Raptor's burst only. The other parts of the change are built meanwhile.
- **Docs**: `factions/gdo/units/raptor.md` (AttackAttributes: TargetType); `systems/combat.md > AoEDamage`

## Question
What placeholder AoERadius should the Raptor's missiles burst with?

## Context
The Raptor's missiles become area damage bursting on their target, with the current Damage 14 as a placeholder and
the radius still to set. An area attack can't be built without a radius, so the burst waits for one.

## Options
- **A placeholder radius** now (any value), tuned later: the burst is built at once.
- **Wait for the numbers pass**: the missiles stay single target until then.
