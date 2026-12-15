# 0667 — Fusion Core one-off: Stasis Shield (unlocks the Shield Battery's)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/colonists/structures/fusion_core.md > Research > Stasis Shield`, ObjectInterfaceState
  - `factions/colonists/units/shield_battery.md > Stasis Shield` (Tech gate)
  - `factions/colonists/structures/README.md > Upgrade Layout`, `README.md`

## What changed and why
The user: the Shield Battery's **Stasis Shield** is now **unlocked by a Fusion Core one-off** named **Stasis Shield** (as Preservation and Empowerment). Overcharge stays available from the start. (Stasis Shield's targets are unchanged: any unit, ground or air, own or enemy; not buildings. The user checked and kept that.)

## Implementation impact
- Tech gate on the Shield Battery's F: greyed "Requires Stasis Shield" until researched; checked continuously (existing Batteries gain it).
- Fusion Core panel: Q Shield Generators, W Energy Weapons, E Plasma Drills, R Power Cells, **A Stasis Shield**, X Cancel Upgrade (designer reading for the slot). Placeholder one-off cost (0661).

## Verification
- A new Shield Battery can Overcharge but its Stasis Shield button is greyed; after the research, it (and every existing Battery) can cast it.
