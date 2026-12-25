# 1113 — Demolisher vs range-8 garrisons: out-ranges them from a corner; positioning is the player's

- **Date**: 2026-12-25T18:35:00Z
- **Answers**: Q0346
- **Docs**: `factions/colonists/units/demolisher.md > Range constraint` (the "8 against 8" bullet; new "From a corner it still out-ranges them; positioning is the player's")

## What changed and why
The Demolisher is 128 long, keeps Range 8 (1112) and aims nose-first, so **head-on** a range-8 garrison (a Rocketman Bunker, or Gunners with Long Barrels) and the Demolisher reach each other at the same distance. The user asked about attacking **from a corner**. By designer arithmetic, measured along the line between centres (1105):
- From the garrison's **diagonal**, the line to its centre enters at the **corner**, about 90.5 su from its centre. The garrison still reaches the Demolisher's nose, 64 su from its centre.
- So at the exact diagonal the Demolisher has a **safe band of about 26 su**. It is about 10 su at 30° off head-on, and none head-on.

Its coast into Range from top speed (about 40 su) is more than that band, so an Attack order from far off overshoots into their reach. The user's rule: **"It's the player's responsibility to position correctly to range the unit."** The player moves it to a spot on a corner just outside the garrison's reach, then attacks. It is already in Range there, so it fires without moving.

**Q0346: option B.** The coast is accepted. **No stop-at-the-edge rule** is added (option A, not taken), and Range stays 8 (option C was tried in 1111 and reverted).

## Implementation impact
- No behaviour change: Pursuit braking and its coast stay as written.
- **Q0346 test**: replace the set-aside test with these two:
  - a Demolisher placed by a Move on a garrison's diagonal, just outside the Rocketmen's reach, then given an Attack, fires without moving and takes no hits;
  - an Attack order from far off, head-on, ends inside their reach (accepted).

## Verification
- **Corner position**: move a Demolisher to a Bunker's diagonal, about 600 su from its centre, and order an attack. It fires from there, and the Rocketmen can't reply.
- **Head-on**: ordered to attack head-on from far away, it coasts into the Rocketmen's reach and trades fire with them.
