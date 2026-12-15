# Mechanic: Damage by Distance

(Mechanics doc, 2026-12-06: moved from systems/combat.md > Range Measurement, no rule changed. Defined independently of any unit.)

(user, 2026-12-01; first user: the Colonists Lancer) An attack whose damage **depends on how close the target is**: more damage the closer it is.
- **Parameters**: **MaxDamage** (at a gap of 0, point-blank) and **MinDamage** (at the attack's base Range). These replace the single Damage value.
- **Smooth falloff** (designer placeholder, from the user's choice of "more damage at shorter distance"): damage scales **linearly** with the gap between MaxDamage and MinDamage, rounded down to a whole number.
- **The gap** (now the distance) is measured **from the attacker's centre to the target's edge**, as Range is (systems/combat.md > Range Measurement; edge to edge until 2026-12-15), **at the moment the hit is delivered** (for a FullyConnected attack, when the damage lands at the end of Firing).
- **Beyond the base Range** (e.g. with a range bonus, or ElevationModifier): **MinDamage**. The falloff is anchored to the base Range, so a range bonus never changes the damage at a given distance.
- After the falloff, the hit is an ordinary damage event: **armor** and **attack upgrades** apply to it once (systems/combat.md > Damage Calculation; systems/mechanics/multi_hit_attacks.md).

- **No closing-in behaviour** (user, 2026-12-07; Q0232): a unit with this attack approaches and stops at its Range like any unit; fighting closer is up to the player.

## Used by (index only)
Colonists Lancer.
