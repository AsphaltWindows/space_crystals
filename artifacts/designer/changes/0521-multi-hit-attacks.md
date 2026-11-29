# 0521 — Multi-hit attacks: several deliveries in one Firing phase

- **Date**: 2026-11-29T14:00:00-05:00
- **Answers**: —
- **Docs**:
  - `systems/combat.md > Multi-hit attacks` (new, between Firing and Cooldown)
  - `factions/colonists/units/lancer.md`, `factions/colonists/structures/skylance.md` (pointers)

## What changed and why
The user defined a general **multi-hit attack**: one attack cycle delivers several hits. The Colonists salvos (Lancer, Skylance) will be the first users.
- **Parameters:** HitCount and HitInterval. A HitCount of 1 is today's single-hit attack.
- **Deliveries inside Firing:** Firing contains HitCount delivery moments. A delivery is whatever the end of Firing does for that AttackType:
  - **damage lands** (FullyConnected, and TailDisjointed at the locked spot);
  - **a projectile spawns** (HeadDisjointed, DoublyDisjointed).
- **Timing:** the last delivery is at the end of Firing, and the others come HitInterval apart before it, so FiringDuration ≥ (HitCount − 1) × HitInterval plus the lead-in. The cycle has one Aim, one Cooldown and one Reload. Firing is uninterruptible, so the sequence always finishes.
- **Each delivery is its own damage event:** armour per hit, the minimum damage, overkill, and the AoE share. Multi-hit attacks are weak against heavy armour.
- **One target per sequence:** it never switches. If the target dies partway, the remaining deliveries are wasted.

**My readings**, flagged:
- Wasted deliveries: an instant hit lands on nothing, and no further projectile spawns. Projectiles already in flight continue as normal, and location-locked attacks keep delivering to the spot.
- Under AttackSpeed, the HitInterval scales with the cycle, with a minimum of 1 frame.

## Implementation impact
- **New:** a combat mechanic generalising the single delivery at the end of Firing to N deliveries.
- **No current unit uses it.** Every existing attack is HitCount 1.
- **Lancer and Skylance values:** still TBD.

## Verification
Once a unit uses it, here with HitCount 3, interval 2, FullyConnected and 10 damage per hit against PointArmor 2:
1. Three hits land at end − 4, end − 2 and end of Firing, each for 8.
2. If the target dies after the first hit, the other two do nothing, and the attacker completes Cooldown and Reload.
