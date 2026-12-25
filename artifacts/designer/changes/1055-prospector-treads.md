# 1055 — Prospector: treads 16 su, TrackWidth 88, spin about 135°/s

- **Date**: 2026-12-25T06:55:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/prospector.md` (Placeholder stats: SpeedTurnRadiusMovement)

## What changed and why
The user set the Prospector's **treads to 16 su wide each**, flush with the sides of its 104 su width.
- **TrackWidth** (between the tread centre lines) = 104 − 16 = **88 su**, replacing the old 36.
- **Spin under law F** (k 3, Limit 3; designer arithmetic): 3 × 2 × 160 ÷ 160 × (1 − (160 ÷ 88) ÷ 3) ≈ 2.36 rad/s, so **about 135° per second** when stopped.

That puts it between the Bastion (~109°/s) and the Laser Battery (~143°/s). Its relatively narrow treads under a wide body keep it fairly nimble for its size.

## Implementation impact
- TrackWidth 36 → **88 su**. Spin is about 135°/s at rest, falling linearly to none at full speed (about 68°/s at half speed).
- Its acceleration, deceleration and reverse speed are still the old per-frame values. They follow next.
- **For the Art Director**: the treads are 16 su wide each (about a quarter of a grid unit), flush with the sides of the 104 su body.

## Verification
- Order a stopped Prospector to face the opposite way: a 180° turn in place takes about 1.3 s.
- At full speed it does not turn; it slows down to turn.
