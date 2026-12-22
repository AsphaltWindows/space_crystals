# 0840 — The Raptor's missiles hit ground only

- **Date**: 2026-12-22T09:00:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/raptor.md` (intro, AttackAttributes, role note)

## What changed and why
The user made the Raptor's homing missiles **ground only**, "for now" (TargetDomain Universal → Ground). GDO had a lot of early anti-air: the Rocketman, the Raptor and the Twister. The Rocketman and the Twister now cover it.

The Raptor's wider direction is still open (the designer suggested an anti-vehicle striker).

## Implementation impact
The Raptor can no longer target or acquire air units. Everything else is unchanged.

## Verification
1. Order a Raptor to attack an aircraft. The order is refused (invalid target).
2. An idle Raptor ignores aircraft flying overhead.
