# 0694 — Range from the centre: acquisition reach and leashes

- **Date**: 2026-12-15T23:08:12Z
- **Answers**: Q0280 (points 1 and 2; point 3, damage by distance at a gap of 0, waits for the user)
- **Docs**: `systems/controls/behaviors.md > Acquisition reach`; `systems/mechanics/spawned_objects.md`; `factions/gdo/units/drone_operator.md` (drone stats)

## What changed and why
Answered by the docs (systems/combat.md > Range Measurement: the attacker's size doesn't add to its reach, and acquisition reach and leash ranges are measured the same way as Range):
1. **Acquisition reach**: the weapon part is **the Range alone** (option A, as the Director proceeds). The "+ half the shorter side" term existed only to turn edge-to-edge Range into a distance from the centre; it is dropped.
2. **Leashes**: measured from the **creator's centre** to the spawned object's edge (option A), the Drone Operator's drone included. The two docs that still said edge to edge are corrected.

## Implementation impact
Matches the Director's assumptions. Where the weapon part sets the reach (Range above SightRange − 1), a unit acquires targets exactly at its Range, with no walk-in from half a width beyond it. The drone's leash is now slightly shorter in practice than edge to edge (by the operator's radius).

## Verification
- An idle unit whose Range exceeds its SightRange − 1 (e.g. artillery with a spotter) ignores an enemy just beyond its Range, and fires without moving at one just inside it.
- A drone flown away from its operator falls when its edge passes 8 grid units from the operator's centre (10 with Improved Communications).
