# 0882 — Lancer thrust and drag: 320 su/s in 2 s

- **Date**: 2026-12-22T22:00:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/lancer.md` (placeholder stats: UnitBaseAttributes[HoverVehicle]); `systems/units.md > Light vehicle relationships > Speed > Movement numbers`

## What changed and why
The user wants the Lancer at a top speed of **320 su/s**, taking **2 s** to reach it. "Reached" means 95%, since drag makes the last bit asymptotic.

The user took option A, the old 4 : 1 split of forward to omnidirectional thrust (designer reading of "let's go with that for now"):
- ForwardAcceleration **384 su/s²**
- OmniDirectionalAcceleration **96 su/s²**
- DragRatio **1.5 per second**

The equilibrium speed is (384 + 96) / 1.5 = 320 su/s.

Consequences:
- Sideways or backwards, on omnidirectional thrust alone, it tops out at **64 su/s**.
- With no brakes, it coasts to a stop in about 2 s.
- Rugged terrain still doubles drag, halving these speeds.

The old values were per frame at 16 fps (1.2, 0.3, 0.15: 160 su/s).

## Implementation impact
- New HoverVehicle values for the Lancer, given per second. Drag is continuous: speed falls at 1.5 × speed per second.
- If the sim applies drag per frame, the per-frame factor at 32 fps should give the same curve (about 0.954 per frame).

## Verification
1. From a standstill, a Lancer driving forward reaches about 304 su/s (95%) after 2 s.
2. Released at 320 su/s, it drifts to below 16 su/s in about 2 s.
3. Thrusting sideways only, it tops out near 64 su/s.
