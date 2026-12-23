# 0932 — Shadebringer cost: 175 crystals, 20 s

- **Date**: 2026-12-23T22:10:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/shadebringer.md > Placeholder stats` (Cost); `factions/syndicate/structures/vehicle_assembly.md` (production list); `systems/units.md > Non-treaded vehicle relationships`

## What changed and why
- **Shadebringer: 175 Space Crystals, 20 s build** (user; was 150 crystals, 320 frames at 16 fps). The designer had suggested 150 crystals and 15 s, as the Assault Bike. The user chose 175, as dear as the Raptor and Lancer, built more slowly than any light vehicle. It still needs a Vault.
- **Vehicle Assembly's list corrected**: it still showed the Assault Bike at 125 crystals and 240 frames. It now shows 150 crystals and 15 s, as set in the light vehicle pass. The Laser Battery and Subterranean Transport keep their placeholders (400 frames at 16 fps, 25 s) until the treaded vehicles' pass.

## Implementation impact
- The Shadebringer costs 175 crystals and takes 20 s at the Vehicle Assembly.
- The Assault Bike's cost and time are 150 crystals and 15 s, if not already built that way.

## Verification
- Queue a Shadebringer at a Vehicle Assembly with a Vault owned: 175 crystals are taken, and it comes out after 20 s.
