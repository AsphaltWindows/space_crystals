# 0852 — Assault Bike back to a ground-only mortar; Raptor shoots air again

- **Date**: 2026-12-22T13:30:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (intro, weapon history, AttackAttributes, Refract, placeholder stats); `factions/gdo/units/raptor.md` (intro, AttackAttributes, role note)

## What changed and why
**Assault Bike:** back to its original **mortar**, a slow, lobbed, dodgeable shell, **ground only**. **This reverts 0832 and 0834** (unguided rockets at ground and air, 896 su/s).

Why (user): shooting air doesn't make thematic sense for the Bike. The Warden now has the unguided ground-and-air pattern (0850). The Grenadier overlap is eased instead by the separate tech path (0851).

- ProjectileSpeed goes back to the mortar's **128 su/s** (provisional).
- **Designer reading, to be confirmed by the user:** 0833's blast "smaller than the Grenadier's" (40 su) is kept for the mortar. It was set for the rockets.

**Raptor:** shoots **ground and air** again. **This reverts 0840.**

Why (user): the Twister costs a Supply, so the Raptor is GDO's Supply-free anti-air vehicle.

## Implementation impact
- Bike: TargetDomain Ground, mortar projectile at 128 su/s, AoERadius 40 su (designer reading). Other numbers unchanged and provisional. It can no longer target air.
- Raptor: TargetDomain Universal again.

## Verification
1. An Assault Bike can't attack aircraft. Its shells arc slowly to the aim point, and a moving target can dodge them.
2. A Raptor attacks and hits aircraft with homing missiles.
