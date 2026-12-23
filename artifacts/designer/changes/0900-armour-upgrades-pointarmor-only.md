# 0900 — Armour upgrades add PointArmor only; FullArmor is recalculated

- **Date**: 2026-12-23T01:50:00Z
- **Answers**: —
- **Docs**: `core/tech_and_research.md > Upgrade stats` (Armour lines; Buildings too); `systems/units.md` (UpgradesPerLevel field); every unit and structure stat line with an armour upgrade (58 files: "+a / +b armour" → "+a PointArmor (FullArmor recalculated by the area rule)")

## What changed and why
The user: armour upgrades are no longer "+1 / +1". They are "**+1 / + calculated full armor**". An armour research level adds **PointArmor** only. **FullArmor is recalculated from the upgraded PointArmor** by the area rule (0860):

FullArmor = PointArmor × area ÷ light infantry area

The per-level wording has been updated everywhere, keeping the old figures as "was written" notes. Buildings follow the same rule.

## Implementation impact
- Armour lines add +PointArmor per level.
- FullArmor is derived (PointArmor × area ratio), not given its own per-level bonus. Any stored separate FullArmor bonuses (e.g. +4 or +9 on buildings, +2 on vehicles) are superseded.

## Verification
A Raptor (area ×8.72) with one level of Vehicle Plating:
- has PointArmor 2;
- has FullArmor about 17.4;
- reduces a blast covering it entirely by about 17.4.
