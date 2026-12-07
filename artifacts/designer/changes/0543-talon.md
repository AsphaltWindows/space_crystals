# 0543 — Talon: Colonists all-round combat glider (Star Portal)

- **Date**: 2026-12-06T14:30:00-05:00
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/talon.md` (new)
  - `factions/colonists/structures/star_portal.md > Produces`; `fusion_core.md > Research`
  - `factions/colonists/units/README.md`, `design/README.md`

## What changed and why
The user designed the Colonists' first combat aircraft, the **Talon** (name by the user): a **Glider** from the **Star Portal**, an **all-rounder** (air and ground; chosen over anti-air only) firing **plasma bolts** that are **instant** (FullyConnected, can't miss), from a turret of **±30° (60° total)**, a little wider than the Sparrow's 45°. **Unlimited ammo** (never lands). A **wider turning circle** than other gliders of its kind. The bolts are an energy weapon, upgraded at the Fusion Core.

Designer readings: no prerequisite beyond the Star Portal; it materializes already flying at the portal's doorway and flies out; Stop/Hold Position as the Sparrow.

## Implementation impact
- New unit using existing glider, turret and FullyConnected rules; nothing existing changes.
- Placeholders: 48x40 su, SeparationRadius 56, 100 HP + 60 shields, armor 1/1, sight 10, BeaconCapacityCost 3; IdleSpeed 5, MaxSpeed 11, Accel/Decel 0.5, MaxCentripetalAcceleration 0.4 (≈300 su full-speed turn radius), idle circle 1.5 GU; turret TurnRate 8°/frame; Damage 8, Range 5, Aim 2 / Firing 1 / Cooldown 2 / Reload 5; 175 SC, 400 frames; Star Portal **Q**.
- Known: a lone Talon's loop reaches about 11 GU from its target, beyond its 10 GU sight, so it may drop a ground target at the loop's end under the Q0226 rule. Accepted for now; numbers pass.

## Verification
- Build a Talon at a Star Portal (Q): it appears flying and leaves the portal, circling at the rally point or nearby.
- It attacks both aircraft and ground units; bolts land instantly; targets up to 30° either side of its nose are hit without turning.
- Its strafing loops are visibly wider than a Sparrow's.
- It never lands or returns to rearm.
