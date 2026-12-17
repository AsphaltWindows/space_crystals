# Q0300 — The Rocketman out-ranges the Grenadier by 2, not 1?

- **Date**: 2026-12-17T07:05:00Z
- **Blocking**: no. Proceeding on the range ladder: the check is built as "out-ranges the Slinger (Missile) by 1 and the Grenadier by 2".
- **Docs**: `systems/units.md > Infantry relationships > Base range and speed tiers` (Ranges)

## Question
Is the range ladder right, Rocketman 7, Slinger (Missile) 6, Grenadier 5, so that the Rocketman out-ranges the Grenadier by 2 grid units? The ranges entry's Verification has it out-ranging the Grenadier by 1.

## Context
The infantry sight and range change is being built now. The ranges entry checks that "a Rocketman out-ranges a Slinger (Missile) and a Grenadier by 1 grid unit each". The ladder in `systems/units.md` gives the Rocketman 7, the Slinger (Missile) 6, and the Grenadier and the Gunner 5. On the ladder, the Rocketman out-ranges the Grenadier by 2. The 1 may be left over from before the ladder moved down by one.

## Options
- **A. The ladder is right; the check's "by 1" for the Grenadier is a slip.** Implementation: none beyond the check as built.
- **B. The Grenadier should be 6, one below the Rocketman.** Implementation: one value, and the Grenadier would then tie the Slinger (Missile).
