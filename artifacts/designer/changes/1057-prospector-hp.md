# 1057 — Prospector: 300 HP, PointArmor 2 (confirmed)

- **Date**: 2026-12-25T07:05:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/prospector.md` (Placeholder stats: MaxHP)

## What changed and why
The user confirmed **MaxHP 300** and **PointArmor 2** for the Prospector. Both are now user values: 300 was the placeholder and is kept, and PointArmor 2 was confirmed in 1053.

Lore: it is well armoured but still expects an escort. The armour shrugs off light single-target fire (2 less per hit). Heavy area fire is still deadly to it. By designer arithmetic, a direct Artillery Rig hit, with the whole 160 × 104 vehicle inside the 96 su blast, does about 431 − 58 ≈ **373** and kills it.

## Implementation impact
- No value changes: MaxHP 300, PointArmor 2, FullArmor about 58.1 (1054).
- Damage still carries over into the Outpost (Q0161): it starts at 600 minus the Prospector's damage taken.

## Verification
- A fresh Prospector shows 300/300 HP.
- A direct Artillery Rig shell on it destroys it.
- A Prospector at 200/300 deploys into an Outpost at 500/600.
