# 1106 — Transport's open rear door stays within 8 su (steep stairs if need be)

- **Date**: 2026-12-25T17:05:00Z
- **Answers**: A0010
- **Docs**: `factions/syndicate/units/subterranean_transport.md > Look` (rear door sub-bullet)

## What changed and why
The user chose **option b**: the lowered rear ramp gets **no exemption** from Drawn Size's 8 su overhang. Opened for loading and unloading, the rear door reaches **at most 8 su** behind the Silhouette. In the user's words, "it can be some steep stairs if they have to be", or another form that keeps within 8 su.

Unlike raised barrels (1077), a door lying on the ground sits where units stand, so it keeps to the footprint rule.

## Implementation impact
- **Art Director**: the approved ramp (about 23 su past the rear edge when lowered) must change to steep stairs, or another door that keeps within 8 su when open. The unload animation follows the new door.
- No gameplay change: the Silhouette and the rear hatch rules (1063) are unchanged.
- **Director**: no canvas growth needed for the open door.

## Verification
- While a Transport unloads, its open rear door is drawn no more than 8 su behind its Silhouette.
- Infantry come out down steep stairs, or through the chosen door.
