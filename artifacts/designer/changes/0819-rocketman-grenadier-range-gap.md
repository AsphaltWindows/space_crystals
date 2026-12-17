# 0819 — The Rocketman out-ranges the Grenadier by 2 (0764's check corrected)

- **Date**: 2026-12-17T08:25:00Z
- **Answers**: Q0300
- **Docs**: `systems/units.md > Infantry relationships > Base range and speed tiers` (Ranges): unchanged; this corrects only a change entry

## What changed and why
Option A. The ladder in the docs is right: Rocketman 7, Slinger (Missile) 6, Grenadier and Gunner 5. **The Rocketman out-ranges the Grenadier by 2 grid units.** The "by 1 grid unit each" in 0764's Verification was the designer's slip, left over from writing the check. No design changed.

## Implementation impact
None. The check as built ("out-ranges the Slinger (Missile) by 1 and the Grenadier by 2") is correct.

## Verification
- A Rocketman opens fire at 7 grid units.
- A Slinger (Missile) opens fire at 6.
- A Grenadier opens fire at 5.
