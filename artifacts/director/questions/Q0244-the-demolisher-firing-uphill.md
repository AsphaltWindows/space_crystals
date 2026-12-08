# Q0244 — The Demolisher firing uphill at a turret on high ground

- **Date**: 2026-12-07T23:40:00-05:00
- **Blocking**: no. Proceeding on the doc's numbers (Range 8): the Demolisher out-ranges the turrets on level ground (both low or both high) and from above; the uphill case is left as the ElevationModifier makes it (even, 7 against 7) until this is answered.
- **Docs**: `factions/colonists/units/demolisher.md` (Role; Range constraint (keep when tuning); Placeholder stats: Range 8); `core/vision.md > ElevationModifier` (Lower ground: -1 to attack range against higher-elevation targets); change 0547's Verification ("the turret can't reach it, even when the turret sits on high ground").

## Question
From low ground against a turret on high ground, the Demolisher's attack range is 8 - 1 = 7 (ElevationModifier, lower ground), and the turret's is 6 + 1 = 7 (higher ground). Neither out-ranges the other: at 8 grid units neither can fire, at 7 both can. The Role says it "outranges every static anti-ground defensive structure", and the Range constraint counts the turret's high-ground bonus (8 > 7) but not the Demolisher's own -1 when it fires uphill. Should the Demolisher out-range a turret on high ground from low ground, and if so, how?

## Context
Found while building the Demolisher (E9): its tests show it out-ranging the Plasma, Missile and Laser Turrets on level ground (both on low ground, both on high ground), but from low ground a Plasma or Missile Turret on high ground is an even match (Laser Turret: 5 + 1 = 6 < 7, still out-ranged).

## Options
1. **Range 9** (a placeholder change): 9 - 1 = 8 > 7 from below; on level ground it out-ranges by 3 (by 2 against a high-ground turret from high ground). Its sight (8, equal to its Range today) would want 9 too, or it needs a spotter. Implementation: two numbers in its def.
2. **Keep Range 8**: the out-ranging holds on level ground and from above; from below it is even (7 against 7), so the player brings it up or accepts the trade. The Range constraint would then read "above the longest reach on level ground". Implementation: none.
3. **The beam ignores the uphill penalty** (an exception to the ElevationModifier for this weapon, or for energy beams): 8 against 7 from below. Implementation: a per-weapon exemption in the elevation rule.
