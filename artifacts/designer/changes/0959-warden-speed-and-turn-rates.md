# 0959 — Warden: top speed 160, hull 80°/s, turret 180°/s

- **Date**: 2026-12-24T03:00:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md > TurretAttributes` (TurnRate), `> Placeholder stats` (UnitBaseAttributes[HoverVehicle]), `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
The user set:
- **Top speed 160 su/s**, as the asymptote of its thrust over its drag (was about 112 su/s at 16 fps values). It's the slowest vehicle set so far, below the Legionnaires' 176 that it supports.
- **Hull TurnRate 80° per second**, an about-face in 2.25 s (the Lancer's is 240; was 128° per second).
- **Turret TurnRate 180° per second**, faster than the hull now. It replaces "not too fast, comparable to the hull's".

**Still to confirm**: drag 4 per second (95% of top speed in about 0.75 s), forward thrust 448 and omnidirectional thrust 192 su/s² (30%; about 48 su/s sideways). These are the designer's proposal and are written as such.

## Implementation impact
- New top speed and turn rates. The old per-frame drag and thrust are replaced.
- Until the drag is confirmed, use the proposed values, which give the 160 asymptote.

## Verification
- A Warden flat out levels off at 160 su/s.
- Its hull takes 2.25 s to turn around.
- Its turret turns a full circle in 2 s.
