# Q0294 — In a 1-tile gap, a Recruit mining and one dropping off can't stand opposite each other

- **Date**: 2026-12-16T22:20:00Z
- **Blocking**: no. Proceeding on option A (the rules as written): each Recruit works from where its reach begins, so in a 1-tile gap a lane holds one Recruit at a time. The tests will assert that 4 Recruits work a 2-tile face at full rate, and treat a 5th as more Recruits than the face has lanes (Crowding).
- **Docs**: `factions/cults/units/recruit.md > Gathering` (MiningReach, DropOffReach, Expected throughput, Crowding); `factions/cults/units/recruit.md > Silhouette`

## Question
In a 1-tile gap, should a Recruit mining and a Recruit dropping off be able to stand opposite each other, as the Expected throughput note's "one lane in, one lane out" says?

## Context
A Recruit is a 27 su circle. It mines once it is within 8 su of the patch and drops off once it is within 8 su of the Storage. The note's 21 su walk (64 − 27 − 8 − 8) has it stop where its reach begins at both ends, and the build does the same.

Its centre then stands 21.5 su from each face. In a 64 su gap, a miner's centre and an unloader's centre are 21 su apart, so they overlap by 6 su. They can only stand at the same time if they are at least 17 su apart along the face. So a lane across the gap holds one Recruit at a time, and a 2-tile face (128 su) has room for 4 lanes.

Measured in the build, with one Storage, a 2-tile face of patches and a 1-tile gap:
- 4 Recruits bring 5.72 SC/s, 98% of four lone Recruits' rate.
- A 5th makes it worse for everyone. 5 Recruits bring 4.66 SC/s, 64% of five lone Recruits' rate and less than 4 bring. One of them goes about 24 s without a load.
- A lone Recruit's trip is 22 frames, as the note says.

The note also says "A 64 su gap fits two Recruits side by side (one lane in, one lane out)". At the reach lines they don't fit. They would fit standing against the faces (centres 37 su apart).

Crowding already says that more Recruits than a face has lanes can block each other head-on for a long time, and that the player's answer is more Storages. That matches the build; only the number of lanes per face is in question.

## Options
- **A. Keep it.** In a 1-tile gap a lane holds one Recruit at a time, so a 2-tile face takes 4 Recruits. The note's "two side by side" sentence changes. Implementation: none.
- **B. Recruits walk on until they touch the patch or the Storage.** A miner and an unloader then fit opposite each other. Each walk becomes 37 su, so a lone trip is 28 frames (about 1.14 SC/s per Recruit, measured) instead of 22. Implementation: the walk ends at the face instead of where the reach begins.
- **C. A Recruit Silhouette of at most 24 su across.** The two rows then clear each other at the reach lines, and the walk is 24 su. Implementation: one number, but the 27 su circle changes.
- **D. A reach of 5 su for Recruits.** The rows are then 27 su apart, just clear. The walk is 27 su, so the trip may take a frame or two longer. Implementation: two numbers.
