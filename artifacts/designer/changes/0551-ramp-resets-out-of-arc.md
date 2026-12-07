# 0551 — Damage Ramp resets when the target leaves the turret's arc

- **Date**: 2026-12-07T14:45:00-05:00
- **Answers**: Q0233
- **Docs**: `systems/mechanics/damage_ramp.md > Rules` (reset list, "Not a reset"); `factions/colonists/units/demolisher.md > TurretAttributes`

## What changed and why
User (Q0233 option 2): a target that leaves the turret's arc (outside its TurnAngle) **resets the ramp to 1**, even if it stays in range and vision and the hull turns to bring it back. The beam is off it, so the attack has left the target. Rationale: flanking and circling a narrow-turret ramp unit like the Demolisher is real counterplay. Rejected: kept (time keeps counting) and paused.

## Implementation impact
Replaces the Director's working assumption (option 1, kept). Add "target outside the turret's arc" to the ramp's reset causes. When the hull brings it back into the arc, the ramp starts again at the next first hit.

## Verification
- A Demolisher ramps on a target for a few seconds; the target moves round its side out of the 60° arc while staying within 8 GU: when the beam comes back, the first hit deals base damage (×1), then the ramp climbs again over 80 frames.
- A target that stays in the arc while the Demolisher drives keeps its ramp.
