# 0589 — Launch Talons: who is launched, and an enemy target gone mid-stream

- **Date**: 2026-12-13T09:15:00Z
- **Answers**: Q0254
- **Docs**: `factions/colonists/units/carrier.md > Launch Talons`

## What changed and why
User chose (a) on both parts:
1. **Only the Talons aboard when the launch starts** are launched. A Talon boarding during the stream (a follower taking a freed place, or one delivered by the Star Portal) stays aboard for the next launch, to be repaired and charged.
2. **If the enemy target dies or leaves sight mid-stream**, the Talons still to come out **Attack-move to where it was last seen**, as a rally point on an enemy that leaves sight becomes a ground rally. The later Talons still head into the fight.

## Implementation impact
- Matches the Director's stated assumptions.
- Snapshot the passenger list at the press.
- When the target is lost mid-stream, the remaining launches switch to Attack-move to its last-seen position. Talons already out keep their Attack order and its usual rules (target lost from vision ends it).

## Verification
- A full Carrier with two Talons following it: Launch. Six come out; the two followers board into the freed places and stay aboard.
- Launch on an enemy unit that dies after the second Talon is out: the remaining four come out and attack-move to where it died.
