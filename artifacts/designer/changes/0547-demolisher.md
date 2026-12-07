# 0547 — Demolisher: Colonists treaded semi-siege beam vehicle

- **Date**: 2026-12-07T12:00:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/demolisher.md` (new)
  - `systems/mechanics/damage_ramp.md` (first user named)
  - `factions/colonists/structures/heavy_portal.md > Produces`; `structural_analyzer.md > Unlocks`; `fusion_core.md > Research`; `structures/README.md > Tech Model` table
  - `factions/colonists/units/README.md`, `design/README.md`

## What changed and why
The user designed the **Demolisher** (name by the user): a Colonists **TrackedVehicle** from the **Heavy Portal**, requiring **only a Structural Analyzer**, with a **narrow-arc turret** and **above-average range**, firing an **energy beam drawn as a constant line like the Laser Battery's**, whose damage **ramps with the time held on one target** (systems/mechanics/damage_ramp.md, 0546).

**Role (user): semi-siege. It must outrange every static anti-ground defensive structure.** Longest static anti-ground reach today is 6 (Plasma Turret, Missile Turret, Garrison with Gunners, Bunker; Rocketmen can't Target Lock from inside a Bunker, since garrison occupants use no abilities), 7 on high ground; the Demolisher's Range is 8. This constraint is recorded in its doc to keep when tuning.

Designer readings: ground only; the beam is an energy weapon upgraded at the Fusion Core; sight equal to range.

## Implementation impact
- New unit; first user of Damage Ramp. Nothing existing changes.
- Placeholders (user: "make up the numbers for now"): 80x56 su, 400 HP + 200 shields, armor 3/3, **sight 8**, BeaconCapacityCost 4; MaxSpeed 3.5, TrackWidth 44, reverse 1.75; turret 60° total, 4°/frame; Damage 6 per hit, **Range 8**, Aim 2 / Firing 1 / Cooldown 1 / Reload 4 (8-frame cycle, 12 dps); **RampCap ×3 over RampTime 80 frames** (36 dps at cap); 250 SC, 560 frames; Heavy Portal **R**.

## Verification
- With a Structural Analyzer, build a Demolisher at the Heavy Portal (R).
- Order it to attack a Plasma Turret, Missile Turret or Laser Turret from 8 grid units: it fires; the turret can't reach it, even when the turret sits on high ground.
- The beam is drawn continuously while attacking; hit damage climbs from 6 to 18 over 5 s on the same target, and falls back to 6 on switching targets.
- It ignores aircraft.
