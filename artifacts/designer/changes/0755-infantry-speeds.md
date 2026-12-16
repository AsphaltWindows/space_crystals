# 0755 — Batch-1 infantry speeds (su/s)

- **Date**: 2026-12-16T21:00:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Base range and speed tiers` (Speeds); MaxSpeed lines in the Grenadier, Agent, Guard, Peacekeeper (and its Riot Shield halving), Rocketman, Militant, Recruit, Gunner, Disciple, Legionnaire (both forms) and Slinger docs

## What changed and why
The user set the four speed tiers in space units per second (1 grid unit = 64 su):

| Tier | Units | Speed |
|---|---|---|
| 1 | Grenadier, Agent | **192 su/s** (3 GU/s) |
| 2 | Legionnaire (both forms), Slinger (both forms) | **176 su/s** (2.75 GU/s) |
| 3 | Guard, Peacekeeper, Militant, Recruit (and the Disciple, with the Militant) | **144 su/s** (2.25 GU/s) |
| 4 | Rocketman, Gunner | **128 su/s** (2 GU/s) |

Reference points the user looked at, in each unit's own collision widths per second:

| Unit | Widths per second |
|---|---|
| StarCraft: Brood War Marine | about 5.6 (8.4 stimmed) |
| Red Alert 3 War Bear | about 8.5 |
| Red Alert 3 Imperial Warrior | about 3.6–5 walking |
| Our light infantry at 144 su/s | about 5.3 |
| Our heavy infantry at 192 su/s | about 4.7 |

Consequences:
- A tier-2 unit kiting a tier-3 unit gains 32 su/s.
- Cults infantry with both augmentations at Level 3 (+60%) move at about 230 su/s, faster than tier 1, as intended.

## Implementation impact
These replace the old su/frame placeholders. At 16 fps:

| Speed | su/frame |
|---|---|
| 192 su/s | 12 |
| 176 su/s | 11 |
| 144 su/s | 9 |
| 128 su/s | 8 |

(Previously 3–6 su/frame, i.e. 48–96 su/s, so **all infantry roughly double their speed**.)

- **Riot Shield**: the Peacekeeper moves at 72 su/s while raised.
- **Metabolism percentages** apply to the new base speeds.
- Stride, acceleration and turn rates are unchanged placeholders. Walk animations may need their tempo revisited (`systems/units.md > StrideMovement`).
- Anything tuned around the old infantry speeds may need checking: leash distances, the contact-step tests, mining round trips (Recruit, Agent).

## Verification
- A Peacekeeper ordered to move 9 grid units in a straight line on open ground takes about 4 s.
- A Grenadier takes 3 s for the same distance.
- A Gunner takes 4.5 s.
