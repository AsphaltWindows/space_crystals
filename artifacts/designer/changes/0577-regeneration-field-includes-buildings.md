# 0577 — Regeneration Field: buildings included

- **Date**: 2026-12-12T15:40:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md > Regeneration Field`, Placeholder stats; `systems/combat.md > ShieldRegenRate`; `factions/colonists/units/README.md`; `README.md`

## What changed and why
The user confirmed the passive Regeneration Field (0576) affects own **units (ground and air) and buildings** within its radius: +2 Shields per second.

## Implementation impact
Corrects 0576, which excluded buildings: own Colonists buildings whose centre is inside the radius get the +2/s too. Everything else in 0576 stands.

## Verification
- Damage the shields of an own Colonists building and park a Shield Battery within 5 grid units of its centre: the building's shields refill at 6/s instead of 4/s.
