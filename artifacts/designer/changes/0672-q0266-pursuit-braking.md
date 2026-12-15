# 0672 — Q0266: pursuit braking — option A with a margin

- **Date**: 2026-12-15T00:00:00Z
- **Answers**: Q0266
- **Docs**:
  - `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (Pursuit braking, under step 4)
  - `factions/colonists/units/lancer.md` (note)

## What changed and why
The user chose **option A, the one-tick look-ahead, with a margin**: a turreted unit attacking a target in Range brakes in a tick only if the target (keeping its current velocity) would still be within **Range − margin** after that tick; otherwise it keeps full thrust toward it, firing on the move. Re-checked every tick, braking included. Margin: **one tick of the unit's top speed** (placeholder). C (explicit speed matching) was not chosen: the user prefers A; B was rejected (it keeps the stop-start). Thanks for the assessment.

## Implementation impact
- Scope: units with a turret, except gliders and hull-aimers; infantry unchanged. (Your list: Seeker, Raptor, Twister, Assault Bike, Demolisher, Lancer, Warden, Phantom, and any other turreted non-glider unit.)
- Replaces "brake to a standstill once in Range" for those units. Against a target that stops, it coasts in and stops as today.
- Your technical points stand as your calls (previous-tick positions, applying only while steering straight at the target, hovers' braking from thrust and drag, determinism). Goldens with vehicle chases will change.

## Verification
- A Seeker attacking a target fleeing at half its speed follows it without ever stopping, the target staying in Range and the turret firing throughout; its speed may flicker slightly.
- The same Seeker attacking a stationary target stops near Range as before.
- Infantry and the Hand of Heaven behave as today.
