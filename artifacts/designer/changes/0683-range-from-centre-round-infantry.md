# 0683 — Range from the attacker's centre; round infantry; garrison range bonuses

- **Date**: 2026-12-15T15:30:00-05:00
- **Answers**: Q0274
- **Docs**:
  - `systems/combat.md > Range Measurement`, `> Melee`
  - `systems/units.md > Infantry by faction`
  - `systems/controls/command_behaviors.md > Proximity`, `> AttackingObject` (step 2 wording), `> GliderMovement exception` (step 3 wording)
  - `systems/mechanics/garrisoning.md`, `systems/mechanics/disable.md`, `systems/mechanics/damage_by_distance.md`
  - `factions/cults/structures/garrison.md`, `factions/gdo/structures/bunker.md`, `factions/cults/units/bastion.md`
  - Silhouette lines of every infantry unit: Peacekeeper, Rocketman, Field Engineer, Drone Operator (operator and drone), Recruit, Militant, Gunner, Disciple, Agent, Guard, Grenadier, Legionnaire (Sabre/Rifle), Slinger, Psion
  - `factions/colonists/units/demolisher.md`, `shield_battery.md`, `psion.md` (LeashRange); `factions/syndicate/units/laser_battery.md` (relay); `factions/syndicate/units/grenadier.md`, `factions/cults/units/hand_of_heaven.md` (wording only)

## What changed and why
All decisions are the user's (2026-12-15) unless marked as designer readings.

**1. Range from the centre.** Range and MinRange are measured **from the firing unit's or structure's centre to the target's edge**. This replaces edge to edge (user, 2026-11-23).
- Ground-location targets: from the centre to the point.
- Turrets: from their centre.
- Everything defined "as weapon Range" follows: cast ranges, LeashRange, the Laser Battery's relay to a Prism, and damage by distance (the Lancer's falloff).
- Range now starts where sight and acquisition reach do. A long unit reaches as far whichever way it faces.
- **Q0274**: answered by this. The Demolisher's SightRange 8 now covers its Range 8 on level ground, so its "needs no spotter" note is true. No stat changes.

**2. Proximity is unchanged.** Orders that reach an object (Enter, repair, gathering, pick-up and drop-off) keep the **8 su gap, edge to edge** (user, option b). For non-round units this is exact from every side. For round units it is identical to "radius + 8 su from the centre".

**3. Infantry Silhouettes become near-circles**, with odd diameters so the shape has a true centre space unit:

| Infantry type | New Silhouette | Radius | Replaces |
|---|---|---|---|
| LightInfantry | 27 su across | 13.5 | 24x24 |
| HeavyInfantry | 41 su across | 20.5 | 36x36 |

- "Near-circle" means a circle at space-unit resolution, or a close polygon (Director's call).
- The areas match the old squares closely (573 vs 576 su²; 1320 vs 1296), so area-damage shares barely change.
- The GDO Drone Operator's drone is also a 27 su near-circle (designer placeholder size), because it is a melee attacker.

**4. Melee reach** is the attacker's **radius + 8 su** from its centre, which is the same 8 su gap as before. Every melee attacker is now round.

**5. Garrisons** measure from their centre, plus a range bonus that makes up for the lost reach:

| Garrison | Militants and Gunners | Other occupants |
|---|---|---|
| Cults Garrison | +2 (was +1 from its edge) | Recruits +1 (designer reading, to confirm) |
| GDO Bunker | +1 for every occupant (was none) | +1 for every occupant |
| Cults Bastion | +1 for now | none |

The Bastion's occupants therefore reach about 0.44 GU less than before. Its compensation is open for the numbers pass.

**Not changed**: the glider pass distance in the GliderMovement exception (measured from the glider's edge to the target's centre). Whether it should move to the glider's centre is open.

## Implementation impact
- **Range checks** everywhere switch from shape-to-shape gap to centre-to-shape distance: attacks, MinRange, casts, leashes, relay, auto-acquisition (already centre to edge), the arc approach (0682), and damage by distance.
- **Big attackers' effective reach drops** by about their half-size. Range values are placeholders; the numbers pass will retune them.
- **Proximity code stays as it is.**
- **Infantry collision shape is round**: a new mask. This affects collision, crushing, sidestep widths and AoE overlap. Rotation no longer changes the infantry shape.
- **Garrisons**: occupants' Range is measured from the garrison's centre plus the bonuses above.
- **Art Director**: every infantry footprint changes from a square to a circle, slightly larger: 27 su across for light infantry, 41 su for heavy. This includes the Colonists' 36x36 from 0676, which it replaces. The GDO drone is also 27 su round.

## Verification
- Order a Demolisher alone on level ground to attack a target at the far end of its Range. It sees the target and keeps attacking.
- Place a long vehicle so its target sits ahead of it, then turn it 90° in place. Whether the target is in Range doesn't change.
- A melee infantry unit attacks once the gap to its target is 8 su or less, from any direction.
- Put a Militant in a Cults Garrison. It reaches 2 GU beyond its normal Range, measured from the Garrison's centre. A Peacekeeper in a Bunker reaches 1 GU beyond its normal Range.
- Infantry show and collide as circles, and turning them changes nothing about their footprint.
