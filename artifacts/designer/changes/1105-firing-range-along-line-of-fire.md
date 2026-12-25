# 1105 — Firing range is measured along the line of fire

- **Date**: 2026-12-25T16:55:00Z
- **Answers**: —
- **Docs**:
  - `systems/combat.md > Range Measurement` (new "Firing: range along the line of fire" with sub-bullets; "Big targets" reworded)
  - `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (Aiming: the fire permission)
  - `systems/controls/behaviors.md > TurretAutonomousScanning` (new bullet)

## What changed and why
The user raised a gap. Range was checked to the target's **nearest point**, but units aim at the **centre** (1104), and the line of fire may meet the target farther away, for example a long building seen at an angle. The user's rule:
- A unit **may fire** when its **line of fire meets the target's shape within Range** and beyond MinRange. Distance is measured from its centre to the point where that line first meets the shape.
- If it is momentarily pointing at another part of the target (while its aim swings) and that part is within Range, it may fire.
- If, pointing at the centre, the line meets the shape beyond Range, the target is **not in range**.
- **The approach and target choice use the same measure.** Attacking units move to positions where the line to the target's centre meets its shape within Range. Auto-targeting picks only targets that pass that test. As the user put it, the pathing "would have attempted to move you closer in the first place", so no unit picks or approaches a target it then can't fire at.

By designer arithmetic, the difference from the nearest-point measure is usually small:
- none for round targets;
- a few su for rectangles at typical ranges (about 8 su for a 3 × 1 building seen at 20° from 500 su);
- larger close beside long targets (around 35 su standing off the end of a long building).

## Implementation impact
- **Fire permission**: cast a ray from the attacker's centre along its current aim. The first intersection with the target's shape must be within Range and beyond MinRange. This replaces "nearest point within Range" for firing.
- **Approach (AttackingObject) and auto-targeting** use the ray from the attacker's centre to the target's centre, with the same test. Firing positions and target picks follow from it.
- **Scope**: every attack, including ranged attacks, melee (reach = radius + 8 su from the centre, along the line) and garrison occupants (from the garrison's centre).
- **Unchanged**:
  - ground-location targets (points);
  - other ranges "as weapon Range" (cast ranges, leashes, the Laser Battery's relay) and sight keep the nearest-point measure. This is a designer reading; ask if any of them should follow.
- **Re-check**: the Demolisher's "8 against 8" margin against a Bunker. Both sides now measure along the line between centres. The designer will recompute it in the Demolisher pass, with Q0346.
- What a shot hits is unchanged (1104).

## Verification
- **Round target**: a Rocketman attacking a round target fires from the same distance as before.
- **Long building at an angle**: a unit stops a little closer than its Range to the building's nearest corner when the line to the building's centre enters farther away. It never starts firing and then stops while re-centring.
- **Approach position**: a unit whose target sits just beyond Range along the line to its centre doesn't fire. It moves closer first.
