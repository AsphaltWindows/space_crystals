# 1090 — Hand of Heaven: Range 11

- **Date**: 2026-12-25T13:00:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: Range)

## What changed and why
The user set the Hand of Heaven's **Range to 11 grid units**, down from 14. That is now one less than the Artillery Rig's 12. MinRange stays 4 for now.

## Implementation impact
- Range 14 → **11 grid units**, measured from its centre to the target's edge.
- With the fixed 3 s flight (1082), the missile's ground speed now runs from about 85 su/s at MinRange to about 235 su/s at full Range (was up to 299 at Range 14).
- Its SightRange (7) is still below its Range, so it needs spotters for its longest shots. Sight is reviewed later in its pass.

## Verification
- A Hand of Heaven ordered to attack a building stops and fires once the building's edge is within 11 grid units of its centre.
