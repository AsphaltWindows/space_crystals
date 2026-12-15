# 0681 — FiringDuration's minimum is 1/16 s

- **Date**: 2026-12-15T14:15:00-05:00
- **Answers**: Q0272 (amends 0680)
- **Docs**: `systems/combat.md > AttackSpeed` (the Frames bullet, Minimums)

## What changed and why
(user, 2026-12-15) This amends 0680. **FiringDuration's minimum is 1/16 s**, rounded to whole frames at the current FramesPerSecond. Aim, Cooldown and Reload keep 0680's minimum of **1/32 s**. Every minimum is rounded halves up and is never below 1 frame.

| Phase | Minimum | At 16 fps | At 32 fps |
|---|---|---|---|
| Aim, Cooldown, Reload | 1/32 s | 1 frame | 1 frame |
| FiringDuration | 1/16 s | 1 frame | 2 frames |
| Shortest cycle | | 4 frames (1/4 s) | 5 frames (5/32 s) |

## Implementation impact
- **At 16 fps (now)**: as 0680 says. FiringDuration's minimum is 1 frame, down from the earlier 2, and the shortest cycle is 4 frames.
- **At 32 fps**: FiringDuration's minimum is 2 frames, not the 1 frame 0680 gave. The other phases are 1 frame each, as in 0680.

## Verification
- Push an attack to its minimums with a strong attack-speed effect.
  - At 16 fps, every phase lasts 1 frame and the cycle is 4 frames.
  - At 32 fps, Firing lasts 2 frames, the other phases 1 frame each, and the cycle is 5 frames.
