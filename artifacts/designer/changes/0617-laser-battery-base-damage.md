# 0617 — Laser Battery: Laser Weapons raises its base damage

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/units/laser_battery.md > Attack: constant beam with surges` (Base damage), Placeholder stats (Base damage, Upgrades per level)
  - `factions/syndicate/structures/optics_lab.md > Research > Laser Weapons`

## What changed and why
The user: the Laser Battery's upgrade raises its **base damage**, the damage of a **normal surge** (one with sufficient power). The Battery's Damage stat is now stated as that base damage (18.6, the same value as before), and any other surge deals base damage × (charge used ÷ normal surge charge)^(2/3) (designer reading: the ^(2/3) rule now hangs off the base damage, so empty-battery and Amplify surges rise in proportion).

## Implementation impact
- Replaces 0616's "+0.4 to the surge constant": now **+2 base damage per level** (placeholder): normal surge 18.6 → 20.6 / 22.6 / 24.6.
- Unupgraded values unchanged (normal 18.6, empty ~11.7, Amplify from full ~86).
- All numbers and research costs remain placeholders until the unit-stats/numbers pass (user).

## Verification
- With Laser Weapons 1, a full Laser Battery's normal surge on a 0-armour target does about 20.6 (18.6 before); an empty-battery surge about 13.0; Amplify from full about 95.
