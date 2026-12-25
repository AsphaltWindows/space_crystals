# 1097 — Hand of Heaven: sight 7, cost, Blight lifetime 12 s, armour upgrade (kept)

- **Date**: 2026-12-25T14:30:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/hand_of_heaven.md` (Placeholder stats: SightRange; Cost; Blight Payload lifetime; Upgrades per level)

## What changed and why
The user kept these values. They are now user values, no longer designer placeholders:
- **SightRange 7 grid units.** It needs spotters for its full Range of 11.
- **Cost: 3 Recruits + 150 Space Crystals, 30 s**, with Unit Control 3 (one per Recruit).
- **Blight patch lifetime 12 s** ("fine for now").
- **+1 PointArmor per level** from Welded Armor, subject to the end-of-pass review of all upgrade bonuses.

## Implementation impact
- No value changes.
- **Still open**: the turret's turn speed. The user wants it faster than the hull's ~172°/s spin; 180°/s or 240°/s were offered. Until then it is 4°/frame at 16 fps (64°/s).

## Verification
- A Hand of Heaven reveals 7 grid units around it.
- Building one at the Junkyard consumes 3 Recruits and 150 Space Crystals and takes 30 s.
- A Blight patch vanishes 12 s after landing.
