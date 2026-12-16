# 0773 — Psion: speed 192 su/s, 90 HP, 25 Shields

- **Date**: 2026-12-16T23:55:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/psion.md > Placeholder stats`; `systems/units.md > Infantry relationships` (speed tiers, Toughness values)

## What changed and why
The user set three of the Psion's stats:
- **MaxSpeed 192 su/s**: speed tier 1, with the Grenadier and Agent, because it carries only one weapon. That makes it faster than the Legionnaire (176 su/s).
- **MaxHP 90**: the Legionnaire's 80 plus 10.
- **MaxShields 25**. The old 50 broke the user's rule against handing out a lot of Shields.

## Implementation impact
- MaxSpeed: 5 su/frame → 192 su/s.
- MaxHP: 50 → 90.
- MaxShields: 50 → 25.
- Its melee attack, energy and ability numbers are unchanged and remain placeholders.

## Verification
- A Psion keeps pace with a Grenadier and pulls ahead of a Legionnaire.
- The InfoPanel shows 90 HP and 25 Shields.
