# 0574 — The Map Editor opens on a new default map

- **Date**: 2026-12-12T14:30:00Z
- **Answers**: Q0248
- **Docs**: `core/game_flow.md > Map Editor`

## What changed and why
Picking Map Editor in the main menu opens the editor **on a new default map**, as the editor starts today without a file (user). New (the map creation settings) and Open (the saved maps) are a click away.

## Implementation impact
None beyond the main-menu entry: matches the Director's stated assumption and today's editor behaviour.

## Verification
- Main menu → Map Editor: the editor shows a new default map; New opens the creation settings and Open lists the saved maps; leaving returns to the main menu.
