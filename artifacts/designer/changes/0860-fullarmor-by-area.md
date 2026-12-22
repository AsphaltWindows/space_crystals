# 0860 — FullArmor = PointArmor × area ÷ light infantry area, for every object

- **Date**: 2026-12-22T16:20:00Z
- **Answers**: —
- **Docs**: `systems/units.md > FullArmor` (new rule); `core/entities.md > Structure Type > Building armor rule` (superseded); `systems/combat.md > AoEDamage` (effective armor wording)

## What changed and why
The user redid the armour rule. For **every object, units and buildings alike**:

**FullArmor = PointArmor × (object's area ÷ light infantry area)**

The light infantry area is a circle 27 su across, about 572.6 su². Since effective armor against a blast = FullArmor × the fraction covered, this works out as **effective armor = PointArmor × covered area ÷ light infantry area**. Every light-infantry-sized patch of anything carries PointArmor's worth of armour against blasts.

Multipliers (designer arithmetic):

| Object | Multiplier |
|---|---|
| Light infantry | ×1 |
| Heavy infantry | ×2.31 |
| Raptor, Lancer | ×2.68 |
| Assault Bike | ×3.13 |
| Seeker | ×3.91 |
| Demolisher | ×7.82 |
| One grid square | ×7.15 |
| 2x2 building | ×28.6 |

**FullArmor values written in unit and building docs are superseded**: they now follow from PointArmor. PointArmor values stand.

**This replaces the Building armor rule** (n per grid square), which becomes n per light-infantry patch, about 7.15× more per square.

## Implementation impact
- Compute FullArmor from PointArmor and the Silhouette or footprint area, instead of reading a listed value.
- **Larger objects get much more armour against blasts than before.** Examples with a 75-damage, 48 su grenade landing fully on the target:
  - a 2x2 building with PointArmor 1: effective armor about 12.6, up from 1.8; it takes about 62, down from 73;
  - an underground expansion (PointArmor 6): effective armor about 76, up from 11. Blasts now do only the minimum.
  - GDO mines (PointArmor 12) become far harder still. Their size isn't given.
- Armour upgrades (+PointArmor per level) now raise FullArmor in proportion. The separate "+FullArmor" bonuses in upgrade lines follow from the rule.
- Flagged to the user for review in the numbers pass: the Grenadier's "good damage to buildings", the underground expansions' "worn down only slowly", and the mines.

## Verification
1. A light infantry unit with PointArmor 1 fully inside a blast loses 1 armour from its share, as before.
2. A Seeker (PointArmor 1) fully inside a blast has effective armor about 3.9.
3. A 2x2 building with PointArmor 1, half covered by a blast, has effective armor about 14.3.
