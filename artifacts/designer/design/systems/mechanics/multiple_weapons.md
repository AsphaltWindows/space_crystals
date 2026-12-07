# Mechanic: Multiple Weapons

(Mechanics doc, 2026-12-06; user. Defined independently of any unit. First user: the Colonists Heavy Portal antimatter hover vehicle, name pending: missiles against air, torpedoes against ground.)

A unit may carry **more than one weapon**, each with its own **AttackAttributes** (systems/combat.md), and **no mode switching** between them (unlike Weapon Conversion: factions/colonists/units/weapon_conversion.md). A unit's doc lists its weapons with their parameters.

## Rules
- **Weapons split the targets** (user, 2026-12-06): each weapon has its own TargetDomain, and the weapons' domains **don't overlap** (e.g. one Air, one Ground). For any target, at most one of its weapons applies.
- **One target at a time** (user): the unit attacks a single target; **the weapon is chosen by the target** (missiles for an aircraft, torpedoes for a ground unit or building). Weapons on one turret aim with that turret.
- **Each weapon keeps its own attack cycle and reload** (user): a weapon's reload **keeps running** while the other weapon is used. Switching from an air target to a ground target (or back) starts the new weapon's sequence with its own **Aim** (and any turret turn needed); the new weapon fires as soon as its own reload has run out.
- **Attack Ground** (systems/controls/commands.md) uses the weapon that can target the ground (designer reading); it is available when one of the weapons can (e.g. a DoublyDisjointed weapon).
- **Choosing targets by itself** (idle, AttackMove, Patrol; systems/controls/behaviors.md > BaseAutoTargeting) (designer reading): candidates are the enemies **any** of its weapons can hit; each candidate's reach uses **the range of the weapon that would hit it** (acquisition reach: the larger of the sight term and that weapon's effective Range).
- **Each weapon follows its own type's rules**: multi-hit (systems/mechanics/multi_hit_attacks.md), AoE, MinRange, projectile behaviour, and its own attack upgrades.

## Used by (index only)
Colonists Heavy Portal antimatter hover vehicle (name pending): antimatter missile salvo (Air) and antimatter torpedo (Ground).
