# 1068 — Subterranean Transport: treads 32 su, spin about 123°/s

- **Date**: 2026-12-25T08:55:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md` (Placeholder stats: treads and TrackWidth)

## What changed and why
**This replaces 1067's tread width.** The user widened the Transport's treads to **32 su each**, flush with the sides of its 88 su width. The size stays 128 × 88 (1067).
- **TrackWidth** (between the tread centre lines) = 88 − 32 = **56 su**.
- **Spin under law F** (k 3, Limit 3; designer arithmetic): 3 × 2 × 192 ÷ 128 × (1 − (128 ÷ 56) ÷ 3) ≈ 2.14 rad/s, so **about 123° per second** when stopped. That falls to about 61°/s at half speed and none at full speed.

Under law F, wider treads mean a slower spin. It now turns more slowly than the Laser Battery (~143°/s) and the Prospector (~135°/s), and faster than the Bastion (~109°/s).

## Implementation impact
- **TrackWidth**: 60 → **56 su**.
- **Unchanged**: Silhouette 128 × 88 and FullArmor about 59.0.
- **Still old**: acceleration, deceleration, reverse and underground speed.
- **For the Art Director**: the treads are 32 su wide each, more than a third of its width on each side together (64 of 88 su).

## Verification
- A stopped Transport turns 180° in place in about 1.5 s.
