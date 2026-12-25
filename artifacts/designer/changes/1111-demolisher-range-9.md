# 1111 — Demolisher: Range 9, restoring its margin over static defences

- **Date**: 2026-12-25T18:05:00Z
- **Answers**: Q0346
- **Docs**:
  - `factions/colonists/units/demolisher.md`: Range constraint (Range; "9 against 8, a full grid unit of margin" replaces "8 against 8 is still a win"; the Turrets and Garrisons on high ground bullets); Placeholder stats (Attack Range)
  - `factions/colonists/units/README.md` (Demolisher line)

## What changed and why
The user set the Demolisher's **Range to 9 grid units** (was 8), "to make up for its unit size".

At 128 long (1108) and aiming nose-first (0°, 1104), its nose is 64 su from its centre. That is the same as a 2 × 2 Bunker's or Garrison's half-width. Range is measured along the line between centres (1105), so at equal Range the Demolisher and a range-8 garrison reach each other at exactly the same distance, and "8 against 8 is still a win" no longer held.

At **9 against 8** (designer arithmetic):
- **Range-8 garrison, head-on** (a Bunker of Rocketmen, or Gunners with Long Barrels): it reaches the garrison from **64 su further out**, 640 su centre to centre against their 576.
- **Turrets on high ground**: firing uphill it reaches 8 against their 7. That was an even 7 against 7.
- **Garrisons on high ground**: a Rocketman firing down still reaches 9 against its 8 uphill. The player takes the high ground or accepts the trade.

**Q0346 (option C)** is settled by this. From top speed, the Demolisher now stops in about 40 su (1110), less than its 64 su band, so its coast into Range keeps it out of the Rocketmen's reach. No change to how attackers stop:
- option A (stop at the edge of Range for a target that isn't moving) was not taken;
- Pursuit braking and its coast stay as written.

## Implementation impact
- Demolisher Range 8 → **9 grid units**.
- The test set aside in Q0346 (Range constraint against a Bunker of Rocketmen) should now pass head-on: the Demolisher stops outside the Rocketmen's reach and wins the exchange.
- **SightRange is still 8**, so it now out-ranges its own sight by 1. Raised with the user next.

## Verification
- Order a Demolisher at full speed to attack a Rocketman Bunker on level ground, from far off. It stops and fires from beyond the Rocketmen's reach, taking no hits.
- Against a Gunner Garrison with Long Barrels, the same.
