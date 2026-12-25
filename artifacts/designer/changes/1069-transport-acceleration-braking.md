# 1069 — Subterranean Transport: 1.5 s to top speed, stops in 0.5 s, reverse 192 above ground

- **Date**: 2026-12-25T09:00:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md` (Placeholder stats: above-ground movement)

## What changed and why
The user set the Transport's above-ground handling:
- **Acceleration 128 su/s²**: top speed (192) in **1.5 s**. This is the heavier option, the same time as the Artillery Rig, Bastion and Prospector.
- **Deceleration 384 su/s²**: it stops in **0.5 s**, as every treaded vehicle does.

**ReverseMaxSpeed 192 su/s**, with the forward acceleration, is the treaded default (0985, 1007) that the designer applied. The user didn't change it. It applies above ground only, since the Transport can't reverse while burrowed (1062).

## Implementation impact
- Replaces the old per-frame values at 16 fps: Acceleration 0.4, Deceleration 1, ReverseMaxSpeed 2.25 (36 su/s).
- Its above-ground movement is now fully set: MaxSpeed 192, 1.5 s / 0.5 s, treads 32, TrackWidth 56, spin about 123°/s, reverse 192.
- **Still old**: the underground speed (3.5 su/frame at 16 fps, 56 su/s). It is reviewed next.

## Verification
- From rest on the surface, a Transport reaches 192 su/s in about 1.5 s.
- From full speed it stops in about 0.5 s (about 48 su).
- Surfaced, a Reverse order backs it up at up to 192 su/s.
