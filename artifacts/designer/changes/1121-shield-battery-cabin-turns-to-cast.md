# 1121 — Shield Battery: its cabin turns to face a target before casting (180°/s)

- **Date**: 2026-12-25T20:40:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/shield_battery.md`: Look (cabin bullet); TurretAttributes; Energy > Cast source
  - `systems/mechanics/energy_and_effects.md > Cast source (like a turret)` (new "A cast source with a turn rate"); `> Targeted unit cast` ("at once" clarified)

## What changed and why
The user wants the Shield Battery's **360° turret cabin to turn to face its target before casting**. Until now it cast instantly in any direction ("it never turns to cast").
- **The cabin is its cast source**: TurnAngle 360°, **TurnRate 180° per second**, a half-turn in 1 s. The user briefly said 120, then "180/s is good".
- **CastArc stays 360°**, so the **hull never turns to cast**. The cabin turns first.
- **Overcharge and Stasis Shield go off once the cabin's forward line crosses the target's shape**. This is the same test as firing (1104, 1105).
- **It keeps driving while the cabin turns**, as a turret does. Out of cast range, a cast is still an order: it drives into range, casts, then stands.
- The **Regeneration Field** is passive and needs no facing.

These points are the designer's proposal, accepted by the user with the turn rate.

**General rule added**: a cast source may have its own turn rate, given in the caster's doc. Without one, aiming within the CastArc stays instant. The Shield Battery is the first caster with a turn rate. The **Transporter, the Prayer-mobile and the Shrine are unchanged**.

## Implementation impact
- **New**: a turning cast source on the Shield Battery. The cabin is a separate part that turns at 180°/s, independent of the hull.
- **Cast timing**: the cast fires when the cabin's line crosses the target. Energy is spent at the cast, not when it is ordered.
- **For the Art Director**: the cabin visibly turns towards each cast target. It already turns all round, so this is a new animation requirement on the existing part.

## Verification
- **Target behind**: Overcharge a unit directly behind a driving Shield Battery. The cabin swings round in about 1 s and the cast goes off. The vehicle keeps driving the whole time.
- **Target ahead**: a cast on a unit straight ahead goes off at once.
- **Regeneration Field**: it keeps working whichever way the cabin faces.
