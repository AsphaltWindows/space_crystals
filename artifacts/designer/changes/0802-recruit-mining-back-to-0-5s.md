# 0802 — Recruit mining back to 0.5 s (reverts 0801)

- **Date**: 2026-12-17T05:05:00Z
- **Answers**: —
- **Docs**: `factions/cults/units/recruit.md > Gathering` (MiningDuration, Expected throughput)

## What changed and why
The user decided against the 1 s mining time and **reverted 0801**. The Recruit's MiningDuration stays **0.5 s**. At 144 su/s and a 1-tile gap, a trip is 1.125 s, about 1.78 SC/s per Recruit (Q0298's measurement).

The user's concern is that Recruits get much stronger overall from the faster walk, not only in mining. No other lever (Recruit speed, Recruit supply) has been chosen. 0800 stands: the Cults are balanced through the Recruit supply, and the re-test (0798) informs it.

## Implementation impact
- Ignore 0801. MiningDuration is 0.5 s, as in the build.
- Run the re-test with that.

## Verification
A lone Recruit at a 1-tile gap completes a trip in 1.125 s.
