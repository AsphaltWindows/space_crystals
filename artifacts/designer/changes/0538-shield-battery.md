# 0538 — Colonists Shield Battery: Overcharge, Regeneration Field, Stasis Shield

- **Date**: 2026-12-06T12:00:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/shield_battery.md` (new)
  - `factions/colonists/structures/heavy_portal.md > Produces`; `fusion_core.md > Unlocks`; `structural_analyzer.md > Unlocks`; `structures/README.md > Tech Model` table
  - `factions/colonists/units/transporter.md > Transport` (a unit in stasis is not a valid target)
  - `systems/mechanics/energy_and_effects.md` (Drain toggle may use the caster's energy pool; Used by)
  - `systems/combat.md > Shields > ShieldRegenRate` (pointer)
  - `factions/colonists/units/README.md`, `design/README.md`

## What changed and why
The user designed the **Shield Battery**: a Colonists **treaded (TrackedVehicle) support vehicle with no attack**, built at the Heavy Portal, requiring a **Fusion Core and a Structural Analyzer**. It has **energy** and three abilities:
- **Overcharge** (targeted, one own unit): a timed buff granting **+X MaxShields and +X current Shields**; natural regeneration refills up to the raised maximum; when it wears off, MaxShields drop back and current Shields are **cut down to the maximum**.
- **Regeneration Field**: a **regeneration aura**, a **toggle draining energy**; own Colonists units and buildings with their centre inside regenerate Shields faster.
- **Stasis Shield** (targeted, **own or enemy** unit): the unit **can't move, attack or take damage**; it **can still be targeted** (hits do nothing); it is **frozen in time** (no regeneration, timed effects paused); **no early release**; a **Transport** aimed at it is refused.

Designer readings (flagged in the doc): cast range with approach; Overcharge recast restarts and regrants up to the raised max; field covers buildings, fields don't stack (fastest applies); stasis freezes attack sequences, transformations and production progress, resumes current orders afterwards and holds new ones; can't be loaded into carriers; obstacle like an idle vehicle; aircraft (gliders too) stay in place; recast restarts; visible stasis shell.

## Implementation impact
- New unit, two new timed effects (Overcharge raising MaxShields; Stasis), a drain toggle on an energy pool, and a new invalid-target case for Transport. Nothing else changes.
- Stasis interacts with damage (all damage ignored, AoE included), targeting (still a valid target), regeneration, timed-effect clocks, movement/collision, and order queues.
- Placeholders: 64x48 su, 200 HP + 150 shields, armor 2/2, sight 8, not Groupable, BeaconCapacityCost 3; MaxSpeed 4, TrackWidth 36; energy 200 / start 50 / 0.75 per s; Overcharge 50 energy, range 6, +50 for 20 s (R); Regeneration Field 2 energy/s, 10 to start, radius 5, ×3 regeneration (D, on/off); Stasis Shield 100 energy, range 7, 8 s (F); 150 SC, 480 frames; Heavy Portal **W**.

## Verification
- With a Fusion Core and a Structural Analyzer, build a Shield Battery at the Heavy Portal (W); without either, W is greyed.
- Overcharge a Lancer (40/40 shields): it shows 90/90; take 60 damage → 30/90, regenerates toward 90; after 20 s, max 40 and current at most 40.
- Switch the Regeneration Field on: energy drains 2/s; damaged own units within 5 grid units regain shields at 12/s; at 0 energy the field switches off.
- Stasis an enemy tank: it stops, shows a shell, takes no damage from anything for 8 s; your units keep shooting it to no effect; its shields/HP don't regenerate; it then resumes what it was doing.
- Stasis an own unit and try to Transport it: refused.
