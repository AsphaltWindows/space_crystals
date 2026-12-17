# Q0295 — Does the Specter's bomb keep its fixed fall, or fly at a speed like other projectiles?

- **Date**: 2026-12-17T03:30:00Z
- **Blocking**: no. Proceeding on A: the bomb keeps its fixed fall, as the Specter's own design describes it. Every other projectile already flies at its ProjectileSpeed.
- **Docs**: `systems/combat.md > AttackAttributes > ProjectileSpeed`; `factions/syndicate/units/specter.md` (Can miss; No turret)

## Question
0781's rule says a projectile's travel time is distance ÷ speed, **never a fixed flight time**. Does that apply to the Specter's bomb too?

## Context
I checked every projectile in the build, as 0781 asks. All of them fly at their ProjectileSpeed, so travel time is distance ÷ speed, rounded up to a whole frame. A Grenadier's grenade at 5 grid units takes 2.5 times as long as at 2, to within a frame.

There is one exception, the Specter's bomb. It lands a fixed time after release, whatever the distance. That follows the Specter's own design:
- It drops from its base, facing its target, with very low range, so it must be nearly over the target (No turret).
- "The projectile travel time is relatively high, almost all of it the vertical fall" (Can miss).

The two rules disagree for this one weapon. Under 0781 the bomb would fly at a ground speed from nearly overhead and land almost at once. Under the Specter's rule it takes a long, fixed time to fall, which is what gives targets the chance to dodge.

## Options
- **A. The bomb keeps its fixed fall** (the vertical drop). 0781's rule covers shots fired across the ground, and a bomb's flight is its fall. No code change. The ProjectileSpeed section could name the exception.
- **B. The bomb flies at a speed like the rest.** Its travel time becomes its short horizontal distance ÷ a speed, so it lands almost at once. That gives up "relatively high travel time" unless the speed is very low. Implementation: a ProjectileSpeed for the bomb in place of its fixed fall.
- **C. Both**: a fixed fall plus distance ÷ speed for any horizontal distance. Its travel time still grows with distance, and a bomb dropped from right overhead takes the full fall. Implementation: small (the fall plus the flight).
