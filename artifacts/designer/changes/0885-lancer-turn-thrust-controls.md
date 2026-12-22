# 0885 — Lancer: hull turn 240°/s, thrust 448 : 32, per-frame controls, optimal-path moves

- **Date**: 2026-12-22T22:45:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (HoverVehicle attributes; Braking on Stop and Hold Position: Other orders, Controls per frame); `systems/units.md > Light vehicle relationships > Speed > Movement numbers`

## What changed and why
Decisions (user, 2026-12-22):

**Hull TurnRate: 240° per second** (7.5° per frame at 32 fps). An about-face takes 0.75 s. It was 45°/frame (720°/s), "too fast definitely".

**Thrust:**
- OmniDirectionalAcceleration **32 su/s²** (was 96, too high).
- ForwardAcceleration **448 su/s²**.
- DragRatio stays **1.5 per second**.

Top speed is still 320 su/s, reached in 2 s. Sideways or backwards it tops out at about 21 su/s. On Stop or Hold Position (omnidirectional thrust and drag only, 0884) it stops from 320 su/s in about 1.85 s (designer arithmetic: t = ln(1 + 1.5 × 320 / 32) / 1.5).

**Other orders:** told to move to a point behind it (or anywhere), the Lancer runs **its own pathing algorithm, which picks the optimal path**. That path may turn it round and brake with forward thrust if that is fastest. Only Stop and Hold Position forbid turning to brake.

**Controls per frame.** In each frame the Lancer may, independently and optionally:
- apply omnidirectional thrust in any direction, from 0 up to its maximum;
- apply forward thrust, forwards only, from 0 up to its maximum;
- turn either way, from 0 up to 7.5°.

## Implementation impact
- New HoverVehicle values. This supersedes 0882's 384 / 96 placeholder.
- The Lancer's movement is planned over these three per-frame controls toward the optimal path. Designer reading: plan once and re-plan on deviation, as for infantry (0842/0849).
- Whether these per-frame controls generalise to every DragMovement unit is open (designer question to the user).

## Verification
1. A Lancer told to Stop at top speed keeps its facing and halts after about 1.85 s.
2. Told to move to a point far behind it, it may spin round (180° in 0.75 s) and drive there.
3. Thrusting sideways only, it creeps at about 21 su/s.
