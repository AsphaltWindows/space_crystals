# 0799 — Drone top speed 192 su/s, as the Agent

- **Date**: 2026-12-17T04:20:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/drone.md > UnitBaseAttributes[HoverVehicle]`; `factions/colonists/structures/relay_array.md > Low-Latency Control`

## What changed and why
The user set the Drone's top speed to **192 su/s**, as fast as the Syndicate Agent. It was 8 su/frame at 16 fps, 128 su/s.

The Drone is a hover vehicle whose top speed is (ForwardAcceleration + OmniDirectionalAcceleration) / DragRatio. To reach 192 su/s, both accelerations are multiplied by 1.5 (Forward 0.9 → **1.35**, Omni 0.3 → **0.45** su/frame² at 16 fps), and drag stays at 0.15 per frame. The Drone therefore takes the same time as before to reach top speed. That handling choice is the designer's reading; the user has not confirmed it.

With Low-Latency Control (+20%), its top speed is about 230 su/s (12 → 14.4 su/frame at 16 fps).

## Implementation impact
- Drone thrust changes as above; drag and turn rate are unchanged.
- Drone gathering trips get faster. This is part of the worker economy re-test (0798).

## Verification
- A Drone moving in a straight line keeps pace with an Agent.
- It reaches about 65% of top speed after about 7 frames at 16 fps, as before.
