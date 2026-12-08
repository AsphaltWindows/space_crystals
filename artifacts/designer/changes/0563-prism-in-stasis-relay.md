# 0563 — A Prism in stasis and the Laser Battery relay

- **Date**: 2026-12-07T23:10:00-05:00
- **Answers**: Q0243
- **Docs**: `factions/syndicate/units/laser_battery.md > Relay` (A Prism in stasis, new); `factions/colonists/units/shield_battery.md > Stasis Shield`

## What changed and why
User: a Prism in stasis reflects nothing (nothing can affect a unit in stasis, 0562), and:
1. **The target Prism** in stasis → the relay is **cancelled** (nothing resumes after).
2. **A link Prism** in stasis → the Batteries **automatically take an alternative path** to the same target through Prisms not in stasis (each re-locks onto its nearest Prism leading to the target); with **no alternative path**, the relay is **cancelled**.

Designer readings: a frozen Prism is never part of a path (not highlighted when giving Relay); after the stasis the relay keeps its alternative path (no switch back); with several Batteries, one left with no path stops relaying while the others carry on.

## Implementation impact
Replaces the working assumption (option 1, paused and resumed). New: rerouting in the relay step when a link is in stasis, and the chain search excludes Prisms in stasis. Cancel = the existing chain-break path ("stop relaying automatically"). The existing Chain breaks rule (a link destroyed or out of range) is unchanged: it still stops the relay without rerouting.

## Verification
- Relay through A → B → target T, with a second chain A → C → T available. Stasis B: the beam switches to A → C → T at once and keeps firing; when B's stasis ends the beam stays on C.
- With no second chain, stasis B: the Batteries stop relaying and go back to ordinary deployed behavior; nothing restarts after 8 s.
- Stasis T: relay cancelled.
- While B is in stasis, choose Relay: B isn't highlighted and no path uses it.
