# 0544 — Mechanics split out of combat.md; new mechanic: Multiple Weapons

- **Date**: 2026-12-06T15:30:00-05:00
- **Answers**: —
- **Docs**:
  - `systems/mechanics/multi_hit_attacks.md` (new; moved from `systems/combat.md > Firing > Multi-hit attacks`, no rule changed)
  - `systems/mechanics/damage_by_distance.md` (new; moved from `systems/combat.md > Range Measurement > Damage by distance`, no rule changed)
  - `systems/mechanics/multiple_weapons.md` (new)
  - `systems/combat.md` (pointers left at the old sections)
  - References updated: `factions/colonists/units/slinger_missile.md`, `lancer.md`, `factions/colonists/structures/skysling.md`, `systems/mechanics/aircraft_landing.md`; `design/README.md`

## What changed and why
The user asked that mechanics be written out in **separate design files** (standing preference: shared mechanics live in `systems/mechanics/`). Multi-hit attacks and Damage by distance are moved there unchanged.

**Multiple Weapons** (user, 2026-12-06), for the coming Colonists antimatter hover vehicle (missiles against air, torpedoes against ground, no mode switching):
- A unit may carry several weapons whose **TargetDomains don't overlap**.
- It attacks **one target at a time**; **the target decides the weapon**.
- **Each weapon keeps its own cycle and reload**, which keeps running while the other weapon is used.
- Designer readings: Attack Ground uses the ground-capable weapon; auto-targeting considers targets of any weapon, each judged with the range of the weapon that would hit it; each weapon follows its own type's rules (multi-hit, AoE, MinRange, upgrades).

## Implementation impact
- Moves are documentation only: the behaviour of multi-hit attacks and damage by distance is unchanged.
- Multiple Weapons is new engine support (several AttackAttributes per unit, per-weapon cycle state, weapon chosen by target). No unit uses it until the hover vehicle's entry.

## Verification
- (With the hover vehicle) Order an attack on an aircraft: it fires the missile salvo. Then on a tank: the turret turns, aims, and fires a torpedo, even if the missile reload is still running; switching back, the missiles fire only once their reload is done.
