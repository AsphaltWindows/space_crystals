# 0778 — Recruit reach 4 su for everything

- **Date**: 2026-12-17T00:50:00Z
- **Answers**: Q0294
- **Docs**: `factions/cults/units/recruit.md > AttackAttributes` (Range), `> Gathering` (MiningReach, DropOffReach, new Reach bullet, Expected throughput); `factions/cults/economy.md` (Where builders work); `systems/combat.md > Range Measurement` (melee exception, proximity); `systems/controls/command_behaviors.md > Proximity`

## What changed and why
With 8 su reach, a Recruit mining and a Recruit dropping off couldn't stand opposite each other in a 1-tile gap. Each stops at the edge of its reach, and two Recruits stopped 8 su from opposite faces need 8 + 27 + 27 + 8 = 70 su of a 64 su gap.

The user chose to **cut the Recruit's reach to 4 su for everything**, since Recruits have no weapon or implement. That covers:
- mining and drop-off;
- its melee attack;
- the proximity of every order that reaches an object: construct, repair, Enter and the rest.

Now 4 + 27 + 27 + 4 = 62 su fits. A miner and a Recruit dropping off stand opposite each other, so a 2-tile face takes 4 Recruits mining and 4 dropping off at once. **Only the Recruit changes.** Every other unit keeps the shared 8 su, for both proximity and melee.

This is the user's own fix, not one of Q0294's listed options. It is closest to D (5 su reach), but goes further and applies to everything the Recruit does.

## Implementation impact
- The Recruit's reach changes from 8 su to 4 su for gathering, its attack (radius + 4 su from its centre), construction and every proximity check.
- Each walk across a 1-tile gap becomes 29 su instead of 21. The designer's estimate is about 24 frames a trip at 16 fps instead of 22, about 1.33 SC/s instead of 1.45. Please measure and report.
- The Expected throughput note is rewritten. Its "one lane in, one lane out" claim now holds.
- This supersedes the Director's working assumption (option A) and the tests built on it: 4 Recruits per 2-tile face, with a 5th as overflow.

## Verification
- In a 1-tile gap, a Recruit mining and one dropping off can stand directly opposite each other without pushing.
- 8 Recruits on a 2-tile face should not jam the way 5 did before.
- A lone Recruit's trip takes about 24 frames.
- A Recruit attacks, builds and enters only when its edge is within 4 su of the target.
