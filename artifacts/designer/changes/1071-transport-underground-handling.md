# 1071 — Subterranean Transport: underground it drives the same way, only slower

- **Date**: 2026-12-25T09:15:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md` (Placeholder stats: underground movement)

## What changed and why
The user chose **option A**. Underground, the Transport uses the same treads, so it keeps:
- the same **turning law** (law F);
- the **same Acceleration and Deceleration rates**: 128 and 384 su/s².

Only its top speed is lower: 160 instead of 192 (1070). One set of handling numbers for the unit. Option B, the same times with separate underground rates, was not taken.

Consequences (designer arithmetic):
- underground it reaches 160 in about **1.25 s** and stops in about **0.42 s**;
- under law F it **spins at about 102° per second** when stopped (spin scales with top speed), falling to none at full speed.

## Implementation impact
- Underground movement uses the unit's single Acceleration (128) and Deceleration (384) with MaxSpeed 160. Law F is evaluated with 160 as the top speed.
- No reverse underground (1062).
- The underground speed plan and pathing work like the surface ones, with undrillable tiles as the only obstacles (1070).

## Verification
- Burrowed, the Transport reaches 160 su/s in about 1.25 s and stops in about 0.4 s.
- A burrowed, stopped Transport turns 180° in about 1.8 s; on the surface the same turn takes about 1.5 s.
