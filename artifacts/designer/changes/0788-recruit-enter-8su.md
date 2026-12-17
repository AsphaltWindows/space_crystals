# 0788 — Recruits enter at the shared 8 su

- **Date**: 2026-12-17T02:20:00Z
- **Answers**: Q0296
- **Docs**: `factions/cults/units/recruit.md > Gathering > Reach`, `> AttackAttributes` (Range); `systems/controls/command_behaviors.md > Proximity`; `systems/combat.md > Range Measurement`

## What changed and why
The user chose option A. **Entering keeps the shared 8 su** for Recruits: buildings, Garrisons, and anything else a unit enters. The user's reason is that the reach is short because Recruits have no tool, and entering isn't affected by the lack of one. Mining, drop-off, attacking, construction and repair stay at 4 su (0778).

With 4 su, two Recruits shoulder to shoulder at a doorway were both out of reach. They jammed the door and gave up. At 8 su both are in reach and go in one after the other.

## Implementation impact
- The Recruit's Enter proximity goes back to 8 su. Everything else from 0778 stays.
- The jam tests (10 Recruits into a Shrine, ejected Recruits ordered into another building, a Shrine's second fill) should now complete, as they did at 8 su.

## Verification
- Send 10 Recruits into a Shrine from all sides. All of them get in.
- A Shrine fills to 8 again after being emptied.
