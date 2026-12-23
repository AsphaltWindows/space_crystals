# 0945 — Mines follow the area rule: FullArmor about 5.4

- **Date**: 2026-12-24T00:30:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/twister.md > Research upgrades`, `> Placeholder stats` (mine armour, "Hard to clear"); `factions/gdo/structures/advanced_mechanics.md > Advanced Minelaying`

## What changed and why
The mine's **FullArmor 12** was stale. Since 0860, FullArmor is PointArmor × area ÷ a light infantry unit's area, and a 16 × 16 su mine is ×0.447. The user chose to **follow the rule**: "blasts don't affect the mine much anyways because it's small".
- **Mine: PointArmor 12, FullArmor about 5.4.**
- **Advanced Minelaying: +4 PointArmor** (12 → 16), so FullArmor becomes about 7.2. It was written as +4 / +4, FullArmor 16.

Designer arithmetic for blasts against a mine:
- a Grenadier's grenade puts about 2.7 on it, so it does the minimum 0.5, about 80 grenades per mine;
- a Rocketman missile does about 2.6 after armour, about 16 missiles per mine.

## Implementation impact
- The mine's FullArmor is computed by the area rule like every other object's.
- Advanced Minelaying adds PointArmor only.

## Verification
- A Rocketman missile bursting on a detected mine takes about 2.6 off its 40 HP.
- A Grenadier's grenade takes off the minimum 0.5.
