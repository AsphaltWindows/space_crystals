# 1129 — Hand of Heaven: built in 10 s

- **Date**: 2026-12-25T22:30:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Cost); `factions/cults/structures/junkyard.md` (production list: Hand of Heaven line added)

## What changed and why
The user cut the Hand of Heaven's build time to **10 s** (was 30 s), "reduced significantly". Cults builds are short because the Recruits already cost time: its three Recruits are about 36 s of one Recruitment Hall's output. For comparison, the Seeker and Prayer-mobile take 5 s and the Bastion 15 s. Its cost is unchanged: 3 Recruits + 150 Space Crystals.

The Junkyard's production list had no Hand of Heaven line. It now has one.

## Implementation impact
- Junkyard: the Hand of Heaven takes 10 s instead of 30 s.

## Verification
- With 3 Recruits inside and 150 Space Crystals, a Junkyard produces a Hand of Heaven in 10 s.
