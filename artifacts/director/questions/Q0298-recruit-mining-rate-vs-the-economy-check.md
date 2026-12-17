# Q0298 — The Recruit's mining rate against the Economy check, at the build's speed and at the design's new speeds

- **Date**: 2026-12-17T02:22:00Z
- **Blocking**: no. Proceeding: the 1-tile rate check is set aside as a placeholder until this is answered; the 2- and 3-tile checks pass at the build's current speed. The answer is needed before the new infantry speeds are built.
- **Docs**: `factions/cults/economy.md > Economy check` (Targets; Tolerance; Strides); `factions/cults/units/recruit.md > Gathering` (Expected throughput; Reach); `systems/units.md > Infantry relationships > Base range and speed tiers` (Speeds); `systems/units.md > StrideMovement`

## Question
Once the new infantry speeds are in, a lone Recruit mines far faster than the Economy check's targets: 23% over at a 1-tile gap, 69% at 2 and 88% at 3. The Economy check says the targets stay and the Recruit is retuned in the numbers pass. What should change, and should it come in with the new speeds?

## Context
A lone Recruit's round trip is now measured in the build with round infantry, the fastest-turn rule and the 4 su reach. Entering stays at 8 su. A trip counts walk, mine (8 frames), walk back and drop off (2 frames).

**At the build's current Recruit speed** (64 su/s, the speed before the new tiers):

| Gap | Trip | Rate | Target (±15%) | Off by |
|---|---|---|---|---|
| 1 tile | 26 frames | 1.23 SC/s | 1.45 (1.23 to 1.67) | 15.1% under, just outside |
| 2 tiles | 58 frames | 0.55 SC/s | 0.59 | 6.5% under |
| 3 tiles | 90 frames | 0.36 SC/s | 0.37 | 3.9% under |

The 1-tile trip is 2 frames longer than the design's estimate of about 24. Each 29 su leg is 8 frames, not 7: one frame for the U-turn and then 7 steps. The default stride's first 6 steps cover 28.8 su, just short of 29.

**At the design's 144 su/s** (one test run with only the Recruit's speed changed, then put back):

| Gap | Trip | Rate | Target | Off by |
|---|---|---|---|---|
| 1 tile | 18 frames | 1.78 SC/s | 1.45 | 23% over |
| 2 tiles | 32 frames | 1.00 SC/s | 0.59 | 69% over |
| 3 tiles | 46 frames | 0.70 SC/s | 0.37 | 88% over |

The faster walk gains most at long gaps, where walking is most of the trip. The Recruit's Expected throughput text (about 24 frames, ≈ 1.33 SC/s) works from the speed before the new tiers. The new speeds' entry already flagged mining round trips as something to check. The Syndicate Agent's trips will move the same way at its 192 su/s; they haven't been measured yet.

## Options
- **A. Retune the Recruit when the new speeds come in**, as the Economy check says (its MaxSpeed for gathering, or its own stride), against the 1-tile target or all three. A single speed can't hit all three: at 1 tile the trip is mostly mining, at 3 tiles mostly walking. Implementation: numbers only, then re-measure.
- **B. Re-derive the targets for the new speeds.** For example, keep 1.45 at 1 tile and let 2 and 3 tiles follow from the walk. Implementation: the test's table only.
- **C. Lengthen the work instead** (MiningDuration or the drop-off), which lowers the 1-tile rate most and the 3-tile rate least. Implementation: numbers only.
- **D. Leave the Economy check as playtest reference only** (it was closed for automated testing on 2026-11-27). The build would then check only the trips themselves, not the rates. Implementation: the rate checks go.
