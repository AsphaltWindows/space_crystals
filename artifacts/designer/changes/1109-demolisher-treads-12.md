# 1109 — Demolisher: treads 12 su, TrackWidth 68, spin about 160°/s

- **Date**: 2026-12-25T17:40:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/demolisher.md` (Placeholder stats: treads and TrackWidth)

## What changed and why
The user set the Demolisher's **treads to 12 su each**, flush with the sides of its 80 su width. These are the thinnest treads, like the Shield Battery's and Hand of Heaven's.
- **TrackWidth** = 80 − 12 = **68 su** (was 44).
- **Spin under law F** (k 3, Limit 3; designer arithmetic): 3 × 2 × 160 ÷ 128 × (1 − (128 ÷ 68) ÷ 3) ≈ 2.79 rad/s, so **about 160° per second** when stopped, about 80°/s at half speed, and none at full speed.

It aims entirely with its hull (0°, 1104), so a 90° swing onto a target takes about 0.56 s. That is quicker than the Laser Battery (~143°/s) at the same size, thanks to the thinner treads.

## Implementation impact
- TrackWidth 44 → **68 su**.
- **Still old**: acceleration, deceleration and reverse speed. They follow next, together with Q0346's stopping question.
- **For the Art Director**: the treads are 12 su wide each.

## Verification
- A stopped Demolisher turns 180° in place in about 1.1 s.
