# 1074 — Subterranean Transport: sight 5, Tunnel Space 3, capacity 4 (kept)

- **Date**: 2026-12-25T09:35:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md` (Placeholder stats: SightRange, TunnelSpaceCost, Capacity)

## What changed and why
The user kept these three values. They are now user values, no longer designer placeholders:
- **SightRange 5 grid units**, the lowest of the treaded vehicles.
- **TunnelSpaceCost 3**, the same as the Laser Battery. Its passengers count separately.
- **Capacity 4 infantry**, for example 4 Guards.

## Implementation impact
- No value changes.

## Verification
- A surfaced Transport reveals 5 grid units around it.
- Building one uses 3 Tunnel Space.
- It holds 4 infantry, and a fifth stays outside.
