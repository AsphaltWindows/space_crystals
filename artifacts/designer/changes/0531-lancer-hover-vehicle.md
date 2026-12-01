# 0531 — Lancer: Colonists fast hover vehicle; new rule "Damage by distance"

- **Date**: 2026-12-01T16:00:00-05:00
- **Answers**: —
- **Docs**:
  - `systems/combat.md > Range Measurement > Damage by distance` (new); `systems/combat.md > AttackAttributes > Damage` (note)
  - `factions/colonists/units/lancer.md` (new)
  - `factions/colonists/structures/heavy_portal.md > Produces`
  - `factions/colonists/units/slinger.md`, `factions/colonists/structures/skysling.md` (name history notes)
  - `factions/colonists/units/README.md`, `design/README.md`

## What changed and why
The user wanted a Colonists hover vehicle that goes **head to head with the fast light vehicles** (Raptor, Assault Bike, Seeker). Of two beam concepts (damage ramping over time vs more damage up close), the user chose **more damage the closer the target**: fights between fast vehicles are short and mobile, so a gap-closer suits the role better than a long hold.

**New shared rule, Damage by distance** (systems/combat.md): an attack has MaxDamage (gap 0) and MinDamage (at its base Range); damage falls **linearly** in between (designer placeholder for the shape), rounded down. The gap is measured edge to edge (as Range) at the moment the hit is delivered. Beyond the base Range (range bonus, elevation): MinDamage. Armor and attack upgrades then apply once to the hit as usual.

**Lancer** (name chosen by the user; the name was freed when the missile infantry became the Slinger, 0525):
- HoverVehicle, built at the Heavy Portal, no other prerequisite.
- **Turret with a very narrow arc** (user): 30° total (placeholder), TurnRate 12°/frame. The hull must roughly face the target.
- **FullyConnected beam**, Damage by distance, **ground only** (user), single target, no Attack Ground.
- Placeholders: 48x32 su, 60 HP + 40 shields, armor 1/1, sight 7, BeaconCapacityCost 2; hover thrust Forward 1.2 / Omni 0.3 / Drag 0.15 → MaxSpeed 10, TurnRate 45°/frame; MaxDamage 9, MinDamage 3, Range 4, Aim 1 / Firing 1 / Cooldown 1 / Reload 5 (one hit per 8 frames); 125 SC, 240 frames; hotkey Q at the Heavy Portal.

## Implementation impact
- New attack parameterisation (MaxDamage/MinDamage instead of Damage) with distance-based damage at delivery. No existing unit changes.
- First Heavy Portal product; the Heavy Portal's panel was TBD — Lancer at Q, otherwise as the Bio Portal's production panel (X Cancel Production, C Set Rally Point) (designer reading).
- The beam is drawn held on the target while attacking (visual only; damage still lands per hit at the end of Firing).
- No new movement or targeting behaviour: the narrow arc uses the existing turret rules (the hull turns to bring the target into arc; turret attacks allow moving in every phase).
- All numbers are placeholders.

## Verification
- Produce a Lancer at a Heavy Portal (Q); it costs 125 SC and 15 s, and uses 2 Beacon Capacity.
- Attack an enemy ground unit with PointArmor 0 from point-blank: 9 damage per hit; at exactly 4 grid units gap: 3; at 2 grid units: 6. Against armor 1, each is one lower.
- Order it to attack air: refused / not a valid target. It has no Attack Ground.
- Target outside its ±15° arc: the hull turns until the target is in arc, then fires; while sliding past a target, it keeps firing as long as the target stays in arc.
- Top speed about 10 su/frame on open ground, halved over Rugged terrain.
