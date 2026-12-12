# Q0248 — The Map Editor from the main menu: what does it open with?

- **Date**: 2026-12-12T12:25:00-05:00
- **Blocking**: no — needed by M9-E1 (after M9-A2); proceeding on assumption: as the editor opens today without a map file, on a new default map, with New (the creation dialog) and the map files panel at hand.
- **Docs**: `core/game_flow.md > Map Editor`; `core/map_editor.md > Map Creation`

## Question
When the player picks Map Editor in the main menu, what does the editor show first?

## Context
`game_flow.md` says the main menu opens the map editor "with everything designed so far", but not what it opens on. Today the editor starts on a new default map when started without a file, and has a creation dialog for new maps (map type, size, slots, symmetry, name and description) and a panel to open saved maps.

## Options
1. **A new default map** (as today; assumption), with the creation dialog and the open-map panel a click away. No new code.
2. **The creation dialog** first: the player sets up a new map, or cancels to open a saved one. Little code.
3. **The last map edited.** The game remembers it between runs: a new settings file.
