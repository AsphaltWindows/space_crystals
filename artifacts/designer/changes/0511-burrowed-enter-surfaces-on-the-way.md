# 0511 — Burrowed Transport's Enter where it can't surface: it surfaces at the first spot on the way

- **Date**: 2026-11-29T11:50:00-05:00
- **Answers**: Q0217
- **Docs**: `factions/syndicate/units/subterranean_transport.md > Entering the Tunnel Network loaded`

## What changed and why
The user chose option 3. When a burrowed Transport is given an Enter somewhere it can't surface (under a building, or below ground tracked vehicles can't cross):
- it **drives underground along its route toward the Tunnel's Side A**;
- it **surfaces at the first spot on the way** where the Surface rules allow;
- it then drives in.

Enter means "go home", so it heads home and comes up as soon as it can.

**My addition:** if no spot on the route allows it, the Enter is dropped with the unavailable-command feedback.

## Implementation impact
- **Replaces ST2b's placeholder**, where the Enter was dropped at once.
- **New behaviour:** follow the underground route, check Surface validity along it, and surface at the first valid point.

## Verification
Burrow a Transport under an enemy building and right-click an own Tunnel. It moves off underground toward the Tunnel, surfaces at the first open ground, and drives in.
