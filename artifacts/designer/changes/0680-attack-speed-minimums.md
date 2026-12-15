# 0680 — Attack-speed minimums: 1/32 s for every phase

- **Date**: 2026-12-15T14:10:00-05:00
- **Answers**: Q0272
- **Docs**: `systems/combat.md > AttackSpeed` (the Frames bullet, Minimums)

## What changed and why
(user, 2026-12-15) The minimums an attack-speed effect leaves are now a **time**, written in seconds like the rest of the docs. **Every phase (Aim, Firing, Cooldown, Reload) is at least 1/32 s**, rounded to whole frames at the current FramesPerSecond (halves up) and never below 1 frame. That gives:
- **1 frame per phase at 16 fps** (half a frame, rounded up);
- **1 frame per phase at 32 fps**.

This replaces the designer's earlier minimums, which were 2 frames for FiringDuration and 1 frame for each of the others. FiringDuration now has the same minimum as every other phase.

## Implementation impact
- At 16 fps (now): FiringDuration's minimum drops from 2 frames to 1. The shortest possible cycle drops from 5 frames to 4. The other three phases are unchanged.
- At 32 fps (after M17-S): every phase's minimum is 1 frame, which is 1/32 s. This is half of the time the Director assumed in Q0272 (option 1: 2 and 4 frames). A heavily sped-up attack can therefore cycle faster than today, down to 1/8 s.
- Write the minimum as a time (1/32 s) converted at the current rate, with a floor of 1 frame, so the switch needs no special case.

## Verification
- Give an attack an attack-speed effect strong enough to push its phases to the minimum.
  - At 16 fps, every phase bottoms out at 1 frame, and the cycle at 4 frames.
  - After the switch to 32 fps, every phase bottoms out at 1 frame (1/32 s), and the cycle at 4 frames (1/8 s).
