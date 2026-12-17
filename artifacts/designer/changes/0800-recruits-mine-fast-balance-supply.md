# 0800 — Recruits may mine fast; balance the Cults through the Recruit supply

- **Date**: 2026-12-17T04:40:00Z
- **Answers**: — (refines 0798 / Q0298)
- **Docs**: `factions/cults/economy.md > Economy check`

## What changed and why
The user decided that **Recruits may mine much faster than the other workers**. The problem to balance is the Cults' **Recruit economy**, not their mining speed. So:
- The per-Recruit rate targets (1.45 / 0.59 / 0.37 SC/s) no longer constrain the Recruit, and its gathering will **not** be retuned down to them.
- The Cults' income is balanced through the **Recruit supply**: how fast Recruitment Halls produce Recruits, how much Recruitable land there is, and how many Recruits units and buildings use up.

## Implementation impact
- Drop the per-Recruit rate checks. They are not "set aside until retuned"; they no longer apply.
- The re-test from 0798 still runs. For the Cults, measure **income over time** (One Hall and Two Halls scenarios) with today's numbers: Recruit 144 su/s and 4 su reach, so up to about 4 Recruits per tile of face. Report it against GDO and the Colonists. The Recruit supply will be tuned from those results.

## Verification
—
