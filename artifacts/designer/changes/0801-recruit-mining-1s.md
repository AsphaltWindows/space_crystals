# 0801 — Recruit mining time 1 s

- **Date**: 2026-12-17T04:55:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/recruit.md > Gathering` (MiningDuration, Expected throughput)

## What changed and why
The user raised the Recruit's MiningDuration from 0.5 s to **1 s**. At 144 su/s, a Recruit's trip had become mostly walking, and its income ran well ahead of the other factions.

Designer arithmetic, from the Director's Q0298 trips (0.625 s per trip spent walking, turning and dropping off at a 1-tile gap):

| Gap | Per Recruit before | Per Recruit now |
|---|---|---|
| 1 tile | 1.78 SC/s | **≈ 1.23 SC/s** (trip 1.625 s) |
| 2 tiles | 1.00 | ≈ 0.80 |
| 3 tiles | 0.70 | ≈ 0.59 |

Recruits needed to match each faction's one-base saturation, and when one Hall reaches that many (best case: 6 at the start, +1 every 12 s, all mining):

| Faction | Income to match | Recruits | One Hall reaches it at |
|---|---|---|---|
| Syndicate | 12.5 | 11 | 1:00 |
| GDO | 26.7 | 22 | 3:12 |
| Colonists | 32 | 26 | 4:00 |

A Recruit now holds its seat at the patch for 1 s per trip, so each face's ceiling is lower. Per 2-tile face it drops from about 16 to about 8 SC/s; the rough figure assumes 4 seats along the patch, each taking 2 crystals per 1 s of mining.

This is consistent with 0800: Recruits still mine faster than any other single worker, and the Cults are still balanced through the Recruit supply.

## Implementation impact
- MiningDuration changes from 0.5 s to 1 s.
- Include this in the economy re-test (0798): the Cults' One Hall and Two Halls income over time at the new speed, 4 su reach and 1 s mining.

## Verification
A lone Recruit at a 1-tile gap completes a trip in about 1.625 s, about 1.23 SC/s.
