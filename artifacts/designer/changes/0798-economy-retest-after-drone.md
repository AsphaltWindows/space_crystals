# 0798 — Worker economy: design the Drone, then re-run economy tests

- **Date**: 2026-12-17T04:05:00Z
- **Answers**: Q0298
- **Docs**: `factions/cults/economy.md > Economy check`

## What changed and why
With the new infantry speeds, a lone Recruit mines far above the Economy check's targets: 23% over at a 1-tile gap, 69% at 2 tiles, 88% at 3. The user chose not to retune the Recruit alone. Instead:
1. The Colonists' **Drone** is designed next in the numbers pass.
2. **Economy tests are run again** with the new numbers.
3. The workers' gathering (Recruit, Agent, Drone) is retuned from those results.

None of Q0298's options was chosen yet. The designer suggested lengthening mining to 0.75 s to hold 1.45 per second at 1 tile; that remains a candidate, not a decision.

## Implementation impact
- Keep the Recruit rate checks set aside, as the Director proposed, until the retune.
- The user wants **economy comparisons again**, which reverses "automated economy testing closed" (Q0146) for this round. Please plan a re-measurement once the Drone's numbers are in:
  - lone-worker trip rates at 1, 2 and 3 tiles for the Recruit, Agent and Drone at their new speeds;
  - each faction's income over time, compared with GDO's plates.
- The Director may start the Agent's trip measurements now, at 192 su/s.

## Verification
—
