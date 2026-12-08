# 0556 — Picking a unit on the minimap for a targeted unit cast

- **Date**: 2026-12-07T21:10:00-05:00
- **Answers**: Q0237
- **Docs**: `systems/controls/hud.md > Minimap > Using it` (Picking a unit on the minimap); `factions/colonists/units/transporter.md > Transport` (Targeting)

## What changed and why
User (Q0237 option 1): a left-click on the minimap during a targeted unit cast (Transport) picks the **nearest valid target to the clicked point among the units whose mark the click touches** (mark's drawn size plus a pixel or two). A click touching no valid mark is an invalid target click: ignored with the invalid-target feedback, targeting stays. Predictable; precise picks in a clump are made on the main map.

## Implementation impact
Matches the Director's working assumption; no change.

## Verification
- Transporter, F, click a lone own unit's dot on the minimap: that unit is transported.
- Click a clump: the unit whose position is nearest the click is picked.
- Click empty minimap ground or an enemy dot: invalid-target feedback, still awaiting a target.
