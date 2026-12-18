# Mechanic: Damage by Distance

**Unused since 2026-12-18** (user): its only user, the Lancer, now has a beam that ramps up over time (factions/colonists/units/lancer.md). Kept in case a later unit needs it.

(Mechanics doc, 2026-12-06: moved from systems/combat.md > Range Measurement, no rule changed. Defined independently of any unit.)

(user, 2026-12-01; first user: the Colonists Lancer) An attack whose damage **depends on how close the target is**: more damage the closer it is.
- **Parameters**: **MaxDamage** (point-blank) and **MinDamage** (at the attack's base Range). These replace the single Damage value.
- **Smooth falloff** (designer placeholder, from the user's choice of "more damage at shorter distance"): damage scales **linearly** with the distance between MaxDamage and MinDamage, rounded down to a whole number.
- **Point-blank** (user, 2026-12-15; Q0280, Q0283): **MaxDamage at any distance up to the attacker's own extent toward the target**: the distance from its centre to its own Silhouette edge along the line to the target (half its length straight ahead, half its width straight out of a side; a round attacker's radius). From there damage falls linearly to MinDamage at the base Range, measured from its centre like the rest. So **a target touching the attacker on any side takes the full MaxDamage**. (Until 2026-12-15 MaxDamage was at a gap of 0, edge to edge; from the centre no target reaches 0. Anchoring it at half the width (0697) was replaced the same day (Q0283): a vehicle facing its target is touched at its front, so it never dealt MaxDamage.) E.g. the Lancer (48x32 su): MaxDamage up to 24 su from its centre straight ahead, 16 su straight out of a side.
- **The gap** (now the distance) is measured **from the attacker's centre to the target's edge**, as Range is (systems/combat.md > Range Measurement; edge to edge until 2026-12-15), **at the moment the hit is delivered** (for a FullyConnected attack, when the damage lands at the end of Firing).
- **Beyond the base Range** (e.g. with a range bonus, or ElevationModifier): **MinDamage**. The falloff is anchored to the base Range, so a range bonus never changes the damage at a given distance.
- After the falloff, the hit is an ordinary damage event: **armor** and **attack upgrades** apply to it once (systems/combat.md > Damage Calculation; systems/mechanics/multi_hit_attacks.md).

- **No closing-in behaviour** (user, 2026-12-07; Q0232): a unit with this attack approaches and stops at its Range like any unit; fighting closer is up to the player.

## Used by (index only)
Colonists Lancer.
