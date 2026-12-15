# 0686 — Recruit throughput with strides: keep the targets, re-measure

- **Date**: 2026-12-15T16:15:00-05:00
- **Answers**: Q0277
- **Docs**: `factions/cults/economy.md > Economy check` (new bullet "Strides")

## What changed and why
(user, 2026-12-15) The economy check's targets and its ±15% tolerance **stay as they are**. The gathering figures are **re-measured** under two changes:
- the round infantry Silhouettes from 0683: Light 27 su across, Heavy 41 su;
- the fastest-turn rule from 0685, which removes the about-turn loops at the patch and at the Storage.

**The user expects the two together to more than make up for the 15.4% shortfall.** If they don't, the Recruit is retuned in the numbers pass (its MaxSpeed or its own stride), and the targets stay where they are.

## Implementation impact
- Once 0683 (round Silhouettes) and 0685 (fastest turn) are in, please re-run:
  - the lone-Recruit 1-tile check;
  - the crowd figures (3 per patch, 5 on a 2-tile face, the 6-Recruit long-side layout);
  - the Syndicate Agents' figures.
- **Please report the new numbers in a Director question** (or a note in one), so the designer can tell the user whether the intuition held.
- The 16% placeholder band can stay until then. If the figures land within ±15%, restore the normal band.

## Verification
- A lone Recruit at a 1-tile gap gathers within ±15% of 1.45 SC/s.
- Crowd efficiency returns to about its pre-stride level (94% for 3 Recruits on one patch).
