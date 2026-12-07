# 0545 — Warden: Colonists hover vehicle with antimatter missiles (air) and torpedoes (ground)

- **Date**: 2026-12-06T16:00:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/warden.md` (new)
  - `systems/mechanics/multiple_weapons.md` (first user named); `systems/mechanics/multi_hit_attacks.md > Used by`
  - `factions/colonists/structures/heavy_portal.md > Produces`; `exophysics_engine.md` (Unlocks, Research); `structures/README.md` (Tech Model tables)
  - `factions/colonists/units/README.md`, `design/README.md`

## What changed and why
The user designed the **Warden** (name by the user): a Colonists **HoverVehicle** from the **Heavy Portal**, requiring an **Exophysics Engine**, with **two weapons and no mode switching** (systems/mechanics/multiple_weapons.md, 0544):
- **Antimatter missiles** against **air**: a homing **salvo** (multi-hit), like the Slinger (Missile)'s.
- **Antimatter torpedoes** against **ground**: a **slow, non-homing** projectile (DoublyDisjointed, dodgeable) with an **area blast**; **Attack Ground** available.
- **Turret 360°**, turning about as fast as the hull. Hover handling very different from the Lancer: **much slower rotation, much faster acceleration, higher drag**.
- The Exophysics Engine's antimatter upgrades cover **both** weapons (user).

Designer reading: torpedo MinRange so its own blast can't hit it.

## Implementation impact
- New unit; first user of Multiple Weapons. Nothing existing changes.
- Placeholders: 64x48 su, 180 HP + 120 shields, armor 1/1, sight 8, BeaconCapacityCost 3; hover TurnRate 8°/frame, ForwardAcceleration 2.0, Omni 0.8, Drag 0.4 (MaxSpeed 7); turret 360°, 8°/frame; missiles 4 × 8 damage, HitInterval 2, Range 6, ProjectileSpeed 18, Aim 2 / Firing 8 / Cooldown 2 / Reload 20; torpedo 100 damage over AoERadius 48 su, Range 6, MinRange 1 GU, ProjectileSpeed 6, Aim 4 / Firing 2 / Cooldown 4 / Reload 30; 175 SC, 400 frames; Heavy Portal **E**; panel with D: Attack Ground, no Reverse.

## Verification
- Without an Exophysics Engine, Heavy Portal E is greyed; with one, the Warden is produced (175 SC, 25 s, 3 Beacon Capacity).
- It reaches top speed (7) almost instantly and stops almost at once, but turns slowly (hull and turret both about 8°/frame).
- Against an aircraft it fires 4 homing missiles per salvo; against ground units a slow torpedo that a moving unit can sidestep, exploding over a 48 su radius.
- Attack Ground (D) fires a torpedo at a point. Targets inside 1 grid unit are not fired on by torpedoes.
- With aircraft and ground units both near, it fights one at a time; switching targets, the turret turns and re-aims, and each weapon still respects its own reload.
