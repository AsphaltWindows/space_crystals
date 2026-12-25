# 1112 — Demolisher: Range and sight 8 (replaces 1111); the Bunker margin is open again

- **Date**: 2026-12-25T18:20:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/units/demolisher.md`: Range constraint (Range; the "8 against 8" bullet, now marked open; Turrets; Garrisons on high ground); Placeholder stats (Attack Range; SightRange)
  - `factions/colonists/units/README.md`

## What changed and why
**This replaces 1111.** The user set the Demolisher's **Range back to 8** and kept **SightRange 8**, equal to its Range, so it needs no spotter on level ground.

**Consequence** (designer arithmetic, recorded in the doc as open):
- At 128 long, aiming nose-first, its nose is 64 su from its centre, the same as a 2 × 2 garrison's half-width.
- So a range-8 garrison (a Rocketman Bunker, or Gunners with Long Barrels) and the Demolisher reach each other at exactly the same distance, head-on.
- Its ~40 su coast into Range puts it inside their reach.

"8 against 8 is still a win" no longer holds. How the Range constraint is kept or restated is being decided with the user.

**Q0346 is open again.** 1111's answer is withdrawn.

## Implementation impact
- Demolisher Range 9 → **8 grid units**. SightRange stays **8**.
- Uphill against high-ground turrets it is 7 against 7 again (an even match, accepted in Q0244). Against high-ground garrisons it is 7 against 9.
- **Director**: keep the Q0346 test set aside until the constraint is decided.

## Verification
- A Demolisher attacks from 8 grid units, measured along the line to the target's centre (1105).
