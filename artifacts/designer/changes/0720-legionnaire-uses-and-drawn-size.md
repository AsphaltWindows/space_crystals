# 0720 — Legionnaire: when to use the Rifle; drawn size against the Silhouette

- **Date**: 2026-12-16T05:07:21Z
- **Answers**: A0001 (part 2; part 1 deferred in 0695; part 3, native pixel scale, still open)
- **Docs**: `core/art_direction.md > Drawn Size` (new); `factions/colonists/units/legionnaire_sabre.md > Gameplay uses` (new); `factions/colonists/units/legionnaire_rifle.md` (When it's used)

## What changed and why
- **Legionnaire** (user): the Rifle is used **when melee is clogged**, or by **low-health Legionnaires that get pulled back**. Designer reading, marked in the doc: the Sabre is the main fighting form.
- **Drawn size** (user accepted the Art Director's recommendation, A0001 option 2a):
  - **Vehicles**: hull and wheels or tracks fill the Silhouette.
  - **Thin parts** (barrels, antennas, launcher tubes; and on infantry, e.g. a Colonists tail) may overhang it by up to 8 su.
  - **Infantry and aircraft**: otherwise drawn inside their Silhouettes.
  - **Shadows** fall outside.
  - What the player sees matches what collides and where range is measured from.

## Implementation impact
- **Art Director**: models follow the Drawn Size rule.
- **Director**: none for the simulation. The client draws sprites centred on the Silhouette; overhang and shadows may extend past it.

## Verification
In game, no unit's body visibly overlaps a neighbour it isn't colliding with. Only thin parts and shadows reach past the footprint.
