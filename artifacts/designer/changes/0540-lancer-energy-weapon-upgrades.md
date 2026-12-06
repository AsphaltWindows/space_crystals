# 0540 — The Lancer's beam is upgraded at the Fusion Core

- **Date**: 2026-12-06T12:30:00-05:00
- **Answers**: —
- **Docs**: `factions/colonists/structures/fusion_core.md > Research`; `factions/colonists/units/lancer.md > AttackAttributes`

## What changed and why
The user confirmed the Lancer's beam is an **energy weapon**, covered by the **Fusion Core's energy weapon upgrades** (alongside the Plasma Turret's beam and both Legionnaire weapons).

## Implementation impact
- When research exists: each energy-weapon level adds its flat bonus to every Lancer hit, **after** the distance falloff (systems/combat.md > Damage by distance), before armor. Upgrade levels and values are still TBD.

## Verification
- With one energy weapon level (+N), a Lancer's point-blank hit deals 9 + N and its max-range hit 3 + N (before armor).
