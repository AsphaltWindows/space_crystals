# 1161 — Skyhauler (formerly the Supply Chopper): ramp exemption; design complete, ready for assets and implementation

- **Date**: 2026-12-26T06:00:00Z
- **Answers**: —
- **Docs**: `core/art_direction.md > Drawn Size` (new exemption: the Skyhauler's lowered rear ramp); `factions/gdo/units/skyhauler.md > Look` (ramp bullet). Otherwise this summarises `factions/gdo/units/skyhauler.md` as set in 1150–1160.

## What changed and why
**New: ramp exemption** (user). Landed on open ground to load or unload units, the Skyhauler's lowered rear ramp may lie behind its Silhouette, as far as its look needs. It is drawn under the units on it and collides with nothing, as the Subterranean Transport's ramp does. It is never lowered on a Supply Tower or Supply Delivery Station, since a Skyhauler never carries units and Supplies together.

**Ready.** The user considers the Skyhauler done. This entry gathers 1150–1160 in one place; the unit doc remains the source of truth.

| | Skyhauler |
|---|---|
| Name | **Skyhauler** (was Supply Chopper; briefly Pelican) |
| Lore | a standard-issue craft the GDO uses to supply, support and establish external bases and projects; an all-round workhorse that licensed deployments buy, or rent from sanctioned logistics services |
| Look | rotors **and** thrusters; a cargo bay with a **rear ramp**; a **Prospector or Artillery Rig hangs underneath** while carried; colouring like the contractor-built **Raptor and Twister** |
| Silhouette, separation | **120 × 120**, square; SeparationRadius 128 |
| HP, armour | **175**; PointArmor **1** (FullArmor 25.15); +1 PointArmor per Reinforced Airframes level (placeholder) |
| Sight | **7** |
| Movement (hovering aircraft) | top speed **264 su/s**; forward 380.16, sideways 42.24 su/s²; drag 1.6/s; turning **160°/s** |
| Unit Control | **2**; the free one with each Supply Tower counts even past the cap of 200 |
| Cost, time | **100 Space Crystals, 10 s**, at the Supply Tower |
| Cargo | Supplies, **or** units worth up to **4 Unit Control** (**6** with Expanded Cargo Bay), in any mix; Prospector now 4, so only one vehicle is ever slung |
| Boarding | it **lands on top of** a Prospector or Rig. With Enter, it first moves to a spot with room, hovers, and lands once the vehicle has driven under it. Everyone else goes **up the ramp** into the bay |
| Landing on a Supply Tower or station | **squares up** to the grid |

## Implementation impact
- **Director**: implement or adjust to these values. The main changes from the old Supply Chopper:
  - the name and size;
  - Unit Control-weighted capacity;
  - the slung vehicle and its boarding;
  - squaring up on structures;
  - the free Chopper counting past the cap;
  - Prospector Unit Control 4;
  - the new speed, HP and sight.
- **Art Director**: the Skyhauler is ready to brief. Points that matter for the asset:
  - the rotor and thruster mix;
  - the rear ramp and its lowered pose, now exempt from Drawn Size;
  - the slung Prospector or Rig, drawn under it, possibly as a dedicated slung pose of those vehicles;
  - a landed pose sitting on top of a Prospector or Rig;
  - contractor-style colouring.
- **Pinned, not decided**: a tactical name plus a model name for each GDO vehicle. "Pelican" is a candidate model name. If adopted, it will come in a later entry.

## Verification
- In play, the Skyhauler matches the table.
- In art review:
  - it reads as a contractor-coloured workhorse with rotors, thrusters and a rear ramp;
  - its lowered ramp lies behind it on the ground when loading;
  - a carried Prospector or Rig hangs beneath it.
