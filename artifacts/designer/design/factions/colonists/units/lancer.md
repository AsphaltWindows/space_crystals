# Lancer

Colonists infantry produced at the Bio Portal. Fires a salvo of antimatter missiles that can hit both ground and air targets (TargetDomain: Universal).

## Entity Type - Unit
## Faction - Colonists
## Produced at - Bio Portal
## Unit Prerequisite - player owns at least one Exophysics Engine

## AttackAttributes (user, 2026-11-29):
- **Salvo = a multi-hit attack** (systems/combat.md > Multi-hit attacks): **HitCount 3** antimatter missiles per attack cycle, all at one target.
- AttackType: **HeadDisjointed**: the missiles **home in** (can't miss).
- TargetDomain: **Universal** (ground and air).
- Phase profile: **short Aim**, **short Cooldown**, **moderately long Reload**.

Still TBD: damage per missile, HitInterval, range, projectile speed, UnitBase, Silhouette, MaxHP, MaxShields, armor, SightRange, speed, BeaconCapacityCost, cost/time, and ObjectInterfaceState: TBD. A "salvo" is a **multi-hit attack** (systems/combat.md > Multi-hit attacks; 2026-11-29): its HitCount, HitInterval and per-missile damage are still TBD.
