# 0762 — Demolisher Range 9; range rule for garrisons not on high ground

- **Date**: 2026-12-16T22:00:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/demolisher.md` (Role, Range constraint, Placeholder stats: Range, SightRange note); `factions/colonists/units/README.md`

## What changed and why
The infantry ranges in 0761 broke the Demolisher's rule. A Rocketman in a GDO Bunker now reaches 9, and a Gunner in a Cults Garrison reaches 8, or 9 with Long Barrels. The user raised the Demolisher's Range from 8 to **9** and narrowed the rule.

**The rule now:** the Demolisher must out-range every static anti-ground defense that is **not on higher ground than it**.

9 against 9 still counts as out-ranging. Range is measured from the attacker's centre to the target's edge, so footprint size decides it:
- A 2x2 Bunker or Garrison's edge is at least 64 su from its centre.
- The Demolisher's (80x56) edge is at most about 49 su from its centre.
- So the Demolisher reaches a garrison on its own level from at least 15 su further out than the garrison reaches it.

Turrets reach 7 at most even from high ground, so the Demolisher out-ranges them even firing uphill (9 − 1 = 8). Garrisons on high ground may out-range it, which the user accepts. This supersedes Q0244's "7 against 7", which assumed Range 8.

## Implementation impact
- The Demolisher's Range changes from 8 to 9 grid units.
- Its SightRange stays 8 for now, so its last grid unit of reach needs vision from another unit. Whether to raise its sight is open.
- If any tests assert that the Demolisher out-ranges a garrison on high ground, change them to expect the opposite. Those cases are now allowed to lose.

## Verification
- On level ground, a Demolisher attacking a Bunker holding Rocketmen (or a Garrison holding Long Barrels Gunners) fires from outside the occupants' reach and takes no damage while it burns the structure, as long as other vision covers the target.
- From low ground against a turret on high ground, the Demolisher still fires first.
