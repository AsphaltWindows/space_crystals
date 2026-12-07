# 0546 — New mechanic: Damage Ramp (damage grows with time held on one target)

- **Date**: 2026-12-06T16:30:00-05:00
- **Answers**: —
- **Docs**: `systems/mechanics/damage_ramp.md` (new); `design/README.md`

## What changed and why
For a coming Colonists treaded beam vehicle, the user defined a new mechanic: **the beam deals more damage the longer it is held on a single enemy**.
- Growth is **by time held** (not by number of hits): each hit deals Damage × a multiplier rising smoothly (linear, designer placeholder) from 1 to **RampCap** over **RampTime**.
- **Resets instantly** to 1 whenever the attack leaves the target (switch, target destroyed or out of range/vision, an order ending the attack). No gradual drain.

Designer readings: time counts from the first hit on that target, continuously through the attack phases; the multiplier applies to Damage including upgrades, armor after; attack speed doesn't speed the ramp; drawn as a constant beam like the Laser Battery's.

## Implementation impact
- New per-attacker state: current ramp target and the frame of its first hit; multiplier applied at each hit. No unit uses it until the vehicle's entry (next).

## Verification
- (With the vehicle) Hold the beam on a stationary tank: hit damage climbs steadily and stops climbing at the cap. Switch target and back: damage starts from base again. Let the target step out of range for a moment: reset.
