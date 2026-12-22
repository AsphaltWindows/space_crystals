# 0876 — Upgrades start the damage ramp at a larger number

- **Date**: 2026-12-22T20:30:00Z
- **Answers**: Q0319
- **Docs**: `systems/mechanics/damage_ramp.md > Rules` (Upgrades); `factions/colonists/units/demolisher.md` (Upgrades per level)

## What changed and why
The user: "upgrades essentially start the ramp at a larger number". An attack upgrade's bonus is **added to every hit**:

damage = starting damage + bonus + step × (hits − 1)

It is capped where the unit has a cap. Example: the Lancer at Energy Weapons level 1 does 2, 3, 4, …. This applies to both the Lancer and the Demolisher. It replaces the old "the ramp multiplies the upgraded damage", which dated from the time-based multiplier ramp. Armour applies per hit as usual.

## Implementation impact
None. This is the option the Director is proceeding on (added to each hit, for both).

## Verification
A Demolisher with Energy Weapons level 2 deals its starting damage + 2 on its first hit, then one step more per uninterrupted hit.
