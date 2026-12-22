# 0854 — Assault Bike: back to the ground-only mortar (replaces 0853)

- **Date**: 2026-12-22T14:00:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (intro, weapon history, AttackAttributes, Refract, placeholder stats)

## What changed and why
**This replaces 0853.** After going back and forth, the user settled on the **mortar**, **ground only**, the Bike's original weapon: a slow, lobbed, dodgeable shell with an area blast.

Air doesn't make thematic sense for the Bike. The Syndicate's weak anti-air is to be solved separately, not through the Bike (designer suggestion). It stays a loose end.

- ProjectileSpeed **128 su/s** (the mortar's; provisional).
- **Designer reading, to be confirmed by the user:** the blast stays smaller than the Grenadier's (AoERadius 40 su).

0852's Raptor half (ground and air) and 0851 (no Chemical Plant for the Vehicle Assembly) stand.

## Implementation impact
- The Bike's weapon is the mortar: DoublyDisjointed, TargetDomain Ground, 128 su/s, AoERadius 40 su. This is the same as 0852's Bike half.
- Disregard 0853's rockets.
- Other numbers provisional.

## Verification
1. An Assault Bike can't attack aircraft.
2. Its shells arc slowly to the aim point, and a moving target dodges them.
