# 0837 — Start jitter: a walking unit carries on, then switches

- **Date**: 2026-12-18T10:35:00Z
- **Answers**: Q0309
- **Docs**: `systems/units.md > StrideMovement > Rules` (Start jitter)

## What changed and why
The user chose option A. An infantry unit that is already walking when given a new order **carries on as before** during its 0–2 frame wait: on its old path, standing or turning. Then it takes the new path.

The order is the unit's at once: its marker shows, and anything that reads its current order sees the new one. Only the switch to the new path waits.

Why: redirecting a walking army shouldn't stutter, and the wait is under 0.07 s.

## Implementation impact
None. This matches what the Director built.

## Verification
At 32 fps, redirect 12 walking Peacekeepers. None stops. Each turns onto its new path within 0–2 frames, staggered.
