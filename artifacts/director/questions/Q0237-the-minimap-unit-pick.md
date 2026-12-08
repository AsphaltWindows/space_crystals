# Q0237 — Which unit does a left-click on the minimap pick for a targeted unit cast?

- **Date**: 2026-12-07T20:00:00-05:00
- **Blocking**: no — proceeding on the assumption in option 1 for the Transporter (M7's E8a)
- **Docs**: `factions/colonists/units/transporter.md > Transport` (Targeting); `systems/mechanics/energy_and_effects.md > Cast archetypes > Targeted unit cast`; `systems/controls/hud.md > Minimap > Using it`; `systems/controls/interface.md > AwaitingTarget` (Invalid target clicks)

## Question
While a Transport waits for its target, the player may left-click one of their own units **on the minimap**. A unit is a small mark there and marks overlap where units stand together: which unit does the click pick, and what does a click that lands near no valid unit do?

## Context
The Transporter's doc allows the minimap for its targeting, as an exception to the HUD doc's placeholder that the minimap targets only ground. The docs don't say how a click on the minimap's marks maps to one unit. On the main map a click picks the unit under the cursor; the minimap has no shapes to hit, only marks a few pixels wide.

## Options
1. **The nearest valid target to the clicked point**, among the player's units whose mark the click touches (the mark's drawn size plus a pixel or two). A click that touches no valid unit's mark is an invalid target click: ignored, with the invalid-target feedback, and the targeting stays (`interface.md > AwaitingTarget`, Invalid target clicks). Simple and predictable; in a clump the player gets the unit nearest the click, not a chosen one.
2. **The nearest valid target within a fixed world distance** of the clicked point (e.g. 2 grid units), marks or not. More forgiving on a small minimap; a click can pick a unit whose mark it doesn't touch.
3. **Prefer a kind**, e.g. the most expensive unit (Beacon Capacity) under the click, so a Lancer is picked over a Drone beside it. Matches what a player usually wants to move; less predictable.
