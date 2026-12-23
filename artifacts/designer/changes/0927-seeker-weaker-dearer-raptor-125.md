# 0927 — Seeker: no armour, 100 HP, 100 crystals; Raptor 125 HP

- **Date**: 2026-12-23T21:10:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/seeker.md > Placeholder stats` (MaxHP, armour, Cost); `factions/cults/structures/junkyard.md` (Seeker cost); `factions/gdo/units/raptor.md > Placeholder stats` (MaxHP); `systems/units.md > Light vehicle relationships > Toughness`, `> Non-treaded vehicle relationships` (Raptor's HP in the Shadebringer line)

## What changed and why
The user asked whether a Seeker would beat two Gunners. The designer's arithmetic said:
- in a standing fight, the Seeker wins facing them (about 27 HP left) and loses narrowly side-on;
- by driving inside the Gunners' 2-grid-unit MinRange, it wins without taking damage;
- it did all this for less than two Gunners cost (60 vs 80 crystals, plus the same 2 Recruits).

The user found it "too strong" and set:
- **Seeker**: **PointArmor 0, FullArmor 0** (was 1, about 9.22); **MaxHP 100** (was 115); **cost 100 Space Crystals + 2 Recruits** (was 60). Build time stays 5 s and Unit Control stays 2.
- **Raptor**: **MaxHP 125** (was 130).

Toughness order is now Raptor 125 > Seeker 100 > Assault Bike 85, with the Lancer at 80 + 20 shields.

## Implementation impact
- New HP, armour and cost values.
- The Seeker's Welded Armor research still gives +1 PointArmor per level, now starting from 0.

## Verification
- A Seeker shows 100 HP and takes a Gunner's full 14 per shot, times the directional multiplier.
- The Junkyard charges 100 Space Crystals plus 2 Recruits for one.
- A Raptor shows 125 HP.
