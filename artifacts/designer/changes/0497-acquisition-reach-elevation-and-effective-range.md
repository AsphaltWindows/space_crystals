# 0497 — Acquisition reach: base sight, current effective range, elevation on both

- **Date**: 2026-11-28T17:40:00-05:00
- **Answers**: Q0204 (refines 0491)
- **Docs**: `systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle > Acquisition reach`

## What changed and why
The user chose option (b), with one principle: **sight uses the unit's base value, range always uses its current effective value**. The radius, from the unit's centre to the target's edge, is the larger of these two parts:
- **The sight part:** base, unbuffed SightRange − 1 GU, plus the ElevationModifier.
- **The weapon part:** current effective Range + half the Silhouette's shorter side. The effective Range includes:
  - research;
  - elevation, for ranged attacks only, since melee takes none;
  - any range bonus, for example a garrison's +1.

So the reach follows what the weapon can actually hit right now, and a sight buff still never changes it.

**This replaces 0491's "the radius changes only with research, never with a buff":**
- Sight buffs still never change the radius.
- Range bonuses and elevation do change it.

On level ground with no range bonus, the radius is fixed per unit type.

## Implementation impact
- **The build already matches (b):** elevation applies to each part.
- **Effective range:** the weapon part must use effective Range, including bonuses such as a Garrison's or Bastion's occupant +1 GU, and future range buffs.

## Verification
1. A Gunner on high ground acquires an enemy below at its elevated range.
2. Uphill, it doesn't acquire an enemy beyond its reduced range, unless the enemy is inside the sight part.
3. A Militant inside a Garrison auto-fires at an enemy at its Range + 1 GU from the Garrison's edge.
4. A Null Chamber sight buff leaves the engagement distance unchanged.
