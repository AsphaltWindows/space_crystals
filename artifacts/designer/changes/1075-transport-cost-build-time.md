# 1075 — Subterranean Transport: 200 Space Crystals, 20 s

- **Date**: 2026-12-25T09:45:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/subterranean_transport.md` (Placeholder stats: Cost); `factions/syndicate/structures/vehicle_assembly.md` (Produces list)

## What changed and why
The user kept the Transport's cost at **200 Space Crystals** and set its build time to **20 s** (was 25 s, 400 frames at 16 fps). It is cheaper and quicker to build than the Laser Battery (250 SC, 25 s), and as quick as the Shadebringer (175 SC, 20 s).

## Implementation impact
- Vehicle Assembly: Subterranean Transport costs **200 SC** and takes **20 s** (640 frames at 32 fps). Tunnel Space stays 3. It still requires a Forge.
- Costs remain provisional, like every cost in the numbers pass.

## Verification
- Queueing a Transport takes 200 Space Crystals.
- It rolls out 20 s after production starts.
