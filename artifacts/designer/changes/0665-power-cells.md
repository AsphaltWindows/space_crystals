# 0665 — Fusion Core one-off: Power Cells

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/fusion_core.md > Research > Power Cells`, ObjectInterfaceState
  - `factions/colonists/units/transporter.md`, `shield_battery.md` (Energy)
  - `factions/colonists/structures/README.md > Upgrade Layout`, `README.md`

## What changed and why
The user: a Fusion Core one-off, **Power Cells** (user's name): **+50 MaxEnergy** for the **Transporter** and the **Shield Battery** (200 → 250).

## Implementation impact
- Existing units' current energy unchanged; they fill to 250 (designer reading).
- Fusion Core panel: R Power Cells (after Q Shield Generators, W Energy Weapons, E Plasma Drills). Placeholder one-off cost (0661).

## Verification
- After Power Cells, a full Shield Battery reads 200/250 and keeps regenerating to 250; same for the Transporter. The Psion is unaffected.
