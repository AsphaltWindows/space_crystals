# 0700 — Point-blank: any target touching the attacker takes MaxDamage

- **Date**: 2026-12-16T02:32:02Z
- **Answers**: Q0283
- **Docs**: `systems/mechanics/damage_by_distance.md` (Point-blank); `factions/colonists/units/lancer.md` (attack stats)

## What changed and why
The user chose **B**. **Replaces 0697's anchor** (half the attacker's width). MaxDamage now applies up to the **attacker's own extent toward the target**: the distance from its centre to its own Silhouette edge along the line to the target. So any target touching it, on any side, takes MaxDamage. Under 0697 a Lancer, which faces what it beams, was touched at its nose (24 su) and so never dealt its 9.

## Implementation impact
- **Falloff**: with e = the attacker's extent toward the target (centre to own edge along the line to the target's nearest point, or the line to its centre; Director's call) and d = the distance from the attacker's centre to the target's edge:
  - MaxDamage for d ≤ e;
  - then linear to MinDamage at the base Range, rounded down;
  - MinDamage beyond the base Range.
- **Lancer (48x32)**: 9 up to 24 su straight ahead, 16 su straight out of a side.
- **Round attackers**: e is their radius, unchanged from 0697.
- **0697's Verification** ("touching its side deals 9") still holds, and now so does front contact.

## Verification
- In a Lancer duel, a target touching its front takes 9 per hit before armor (8 against PointArmor 1).
- A target touching its side also takes 9.
- At its Range it deals 3.
