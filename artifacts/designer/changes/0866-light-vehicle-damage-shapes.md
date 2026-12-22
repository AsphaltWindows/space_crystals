# 0866 — Light vehicle damage: Seeker 5; Raptor homing AoE; Lancer ramps per hit

- **Date**: 2026-12-22T18:15:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/seeker.md` (Damage); `factions/gdo/units/raptor.md` (AttackAttributes: TargetType); `factions/colonists/units/lancer.md` (intro, AttackAttributes); `systems/mechanics/damage_ramp.md` (header); `systems/units.md > Light vehicle relationships > Damage`

## What changed and why
The user set the light vehicles' damage:
- **Seeker: 5 per bullet** (was 3). It still can't miss, at the current rate.
- **Raptor: homing area damage.** Its missiles now **burst on their target** (TargetType AoE; was single target). Damage and radius come later.
  - Designer reading: the burst keeps the domain of what it was fired at, as with the Rocketman's locked missiles.
- **Assault Bike: non-homing area damage.** This is its mortar, unchanged. Numbers come later.
- **Lancer: ramps per uninterrupted hit.**
  - The first hit on a target does **1**, then each uninterrupted hit does **1 more** (1, 2, 3, …). Any break resets it to 1.
  - This is **per hit, unlike the Demolisher's time-based Damage Ramp**. It **corrects 0856**, which put the Lancer on the time-based mechanic. The instant reset is shared.
  - The cap is still to set.
  - Armour applies per hit, so early hits against PointArmor 1 do the 0.5 minimum.

## Implementation impact
- Seeker Damage 3 → 5.
- Raptor missiles become AoE bursts on hit. Use the current Damage 14 as a placeholder until set; the radius is to set.
- Lancer: per-target hit counter. Damage = counter, reset on any break (0839's breaks). The cap is to set; don't build until the cap and rate are set.

## Verification
1. A Seeker's bullet does 4 to a PointArmor 1 target.
2. Raptor missiles damage units clustered around their target.
3. A Lancer's beam on one target deals 1, 2, 3… per hit (before armour), and drops back to 1 after the target leaves its arc.
