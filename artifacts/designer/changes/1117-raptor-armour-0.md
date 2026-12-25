# 1117 — Raptor: PointArmor 0; no light vehicle has armour

- **Date**: 2026-12-25T19:25:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/raptor.md` (Placeholder stats: PointArmor, FullArmor); `systems/units.md > Light vehicle relationships > Toughness`

## What changed and why
With the Lancer's (1116), the user set the Raptor's **PointArmor to 0** (was 1), so **FullArmor 0** (was about 8.72). Its 1 was also a placeholder carried through the light vehicle pass without a decision of its own.

**No light vehicle has armour now**: Raptor 125 HP, Seeker 100, Assault Bike 85, Lancer 80 + 20 Shields, all PointArmor 0.

## Implementation impact
- Raptor PointArmor 1 → **0**, FullArmor about 8.72 → **0**.
- Its +1 PointArmor per Vehicle Plating level stays as a placeholder (upgrades are re-evaluated at the end).
- The heavier non-treaded vehicles are unchanged: the Twister and Shadebringer keep 1; the Warden and Prayer-mobile are 0.

## Verification
- A Seeker hit on a Raptor deals 5 × 0.75 = 3.75 face-on (was 3).
