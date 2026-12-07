# 0541 — Slinger redone: Missile Slinger (air only) ↔ Rifle Slinger (plasma rifle)

- **Date**: 2026-12-06T13:30:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/slinger.md` → `factions/colonists/units/missile_slinger.md` (rewritten); `factions/colonists/units/rifle_slinger.md` (new)
  - `factions/colonists/units/weapon_conversion.md` (intro; new **Slinger** section)
  - `factions/colonists/structures/bio_portal.md > Produces`; `exophysics_engine.md`; `fusion_core.md > Research`; `skysling.md`; `structures/README.md` (Tech Model table)
  - `factions/colonists/units/lancer.md`, `transporter.md` (references); `systems/combat.md > Multi-hit attacks` (reference)
  - `factions/colonists/units/README.md`, `design/README.md`

## What changed and why
The user redid the Slinger (replaces the all-rounder of 0524):
- Its **antimatter missiles are anti-air only** (TargetDomain Air; was Universal).
- It can **switch to a plasma rifle**, like the Legionnaire: two forms of one unit, **Missile Slinger** and **Rifle Slinger** (names by the user). The **Bio Portal produces the Missile Slinger**.
- The **Rifle Slinger's weapon is the same as the Rifle Legionnaire's** (FullyConnected, ground, Damage 10, Range 4, Aim 3 / Firing 2 / Cooldown 7 / Reload 4).
- Conversion uses the Legionnaire's rules (R, 4 frames, ActiveGroup only, target-form toggle, deferred during Firing/Cooldown, orders kept, not queueable), with one difference (user): **each weapon keeps its own reload running across a switch**, so flipping to the rifle and back never skips the missiles' 14-frame reload. The Legionnaire keeps "new weapon starts ready".

Designer readings: shared physical profile is the old Slinger's (28x28, 40 HP + 20 shields, LightInfantry 4.5, BeaconCapacity 2); the Rifle Slinger's rifle is upgraded at the Fusion Core and follows any retune of the Rifle Legionnaire's; no automatic switching.

## Implementation impact
- **Changes existing behaviour**: the Slinger's missiles no longer target ground. A Slinger auto-targets only air in its Missile form, only ground in its Rifle form.
- New unit type (Rifle Slinger) and a second Convert pair; per-weapon reload timers that keep running for the inactive weapon (Slinger only).
- The old `slinger.md` path is gone; cost, time and prerequisite unchanged (125 SC, 192 frames, Exophysics Engine; Bio Portal W).

## Verification
- A new Slinger appears as a Missile Slinger; it shoots aircraft and ignores ground enemies (no attack cursor on ground units).
- Press R: after 4 frames it is a Rifle Slinger in its own selection group, shooting ground units for 10 per hit; it ignores aircraft.
- Fire a missile salvo, then press R twice quickly: back in Missile form, it doesn't fire again until its 14-frame reload since the salvo has run out.
- A Rifle Slinger and a Rifle Legionnaire deal the same damage at the same rate.
