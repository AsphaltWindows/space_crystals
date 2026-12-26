# 1152 — Supply Chopper: 175 HP, armour 1, sight 7; Unit Control 2, 100 Space Crystals, 10 s kept; the free Chopper counts even past the cap

- **Date**: 2026-12-26T03:40:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/supply_chopper.md` (MaxHP, PointArmor, FullArmor, SightRange, UnitControlCost); `factions/gdo/economy.md > SupplyTower` (Produces; On Placement); `factions/gdo/overview.md > Unit Control`

## What changed and why
This continues the Supply Chopper's numbers pass (1150, 1151). The user set:
- **MaxHP 175** (was 150).
- **PointArmor 1**, kept. FullArmor follows the area rule at the new size: 1 × 120 × 120 ÷ 572.56 = **25.15** (was written 1).
- **SightRange 7** (was 5).
- **UnitControlCost 2**, kept.
- **Cost 100 Space Crystals, build time 10 s**, kept. Each Supply Tower still comes with one free Chopper.

**The free Chopper and the cap** was a gap; the user chose its rule. The free Chopper that comes with a Supply Tower is **always spawned** and **counts toward Unit Control like any unit, even past the cap of 200**. A player taken over the cap this way keeps the Chopper. Their production then waits, by the existing reservation rule, until they are back under the cap with room for the next unit.

## Implementation impact
- New HP, sight and FullArmor values.
- **Placing a Supply Tower never fails to spawn its Chopper** because of Unit Control. The used count may then show above 200.
- No unit production starts while used Unit Control plus the unit's cost would exceed 200.
- Still open: the Chopper's lore and look.

## Verification
- A fresh Supply Chopper shows 175 HP and sees 7 grid units.
- **Free Chopper at the cap**: at 199 or 200 Unit Control, place a Supply Tower. Its free Chopper appears, and Unit Control reads 201 or 202 / 200.
- **Production waits**: queued units don't start until Unit Control falls back enough for them to fit.
