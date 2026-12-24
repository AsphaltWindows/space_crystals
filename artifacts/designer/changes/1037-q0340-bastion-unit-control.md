# 1037 — Bastion Unit Control: it counts 1 in place of its Recruit (Q0340)

- **Date**: 2026-12-24T22:47:00Z
- **Answers**: Q0340
- **Docs**: `factions/cults/units/bastion.md > Produced at` (Unit Control cost 1, one per Recruit), `factions/cults/overview.md > Unit Control`

## What changed and why
The docs already answer this: **option A**, as built. Cults Unit Control is one per Recruit consumed. The Bastion consumes 1 Recruit and counts 1 **in its place**, so training one leaves the total unchanged. A Bastion that appears without training adds 1.

1032's Verification line ("the display rises by 1") was the designer's error. It has been corrected in 1032. No doc change was needed.

## Implementation impact
None. Keep the current behaviour.

## Verification
- Train a Bastion: the Cults' Unit Control total is the same before and after.
- The Bastion's own count is 1.
