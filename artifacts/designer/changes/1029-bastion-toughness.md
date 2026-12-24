# 1029 — Bastion: 750 HP, PointArmor 0 (replaces 1028)

- **Date**: 2026-12-24T21:25:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/bastion.md > Placeholder stats`

## What changed and why
The user set the Bastion to **MaxHP 750** (was 600) and **PointArmor 0**, so FullArmor is 0. **This replaces 1028's PointArmor 2.** Like the Prayer-mobile (PointArmor 0), its toughness is all in HP.

Designer arithmetic:
- every bullet does full damage;
- a centred Artillery Rig shell does about 448, so it survives one.

Welded Armor (+1 PointArmor per level) is still its upgrade. All upgrade bonuses are to be re-evaluated at the end.

## Implementation impact
New HP and armour.

## Verification
- A Bastion shows 750 HP.
- A Peacekeeper's shot does the full 8.
