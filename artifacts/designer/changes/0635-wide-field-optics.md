# 0635 — Orbital Command one-off: Wide-Field Optics (Prism sight and detection)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/syndicate/structures/orbital_command.md > Research > Wide-Field Optics`, Panel
  - `factions/syndicate/units/prism.md > Detector`
  - Indexes: `README.md`, `factions/syndicate/structures/README.md`

## What changed and why
The user: a second Orbital Command one-off, **Wide-Field Optics** (designer's suggestion, picked by the user), increasing the Prism's **sight range and detection range** together (they are the same: 0634). It replaced the idea of gating Prism detection behind research: Prisms remain detectors from the start.

## Implementation impact
- Placeholder: Prism SightRange and DetectionRadius 6 → 8.
- Applies to every Prism, existing ones included (designer reading, shared rule 1; Reserve Boosters is the only new-Prisms-only exception).
- Vision only (doesn't change auto-targeting reach).
- Orbital Command panel: Q Reserve Boosters, W Wide-Field Optics, X Cancel Upgrade. Placeholder 150 SC + 2 Supplies, 960 frames; requirement none beyond the Orbital Command (designer reading).

## Verification
- After Wide-Field Optics, a Prism already in orbit reveals a refracted Assault Bike 7.5 grid units away (not before), and its sight circle grows to 8.
