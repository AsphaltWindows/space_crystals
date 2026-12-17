# 0818 — Arena: shape the terrain with the map editor's tools

- **Date**: 2026-12-17T08:20:00Z
- **Answers**: —
- **Docs**: `core/arena.md > Setup`

## What changed and why
- **The player can shape the Arena's terrain**, for example raising high ground to test elevation (range and sight modifiers, the Demolisher's rule).
- The user chose option C: the Arena **reuses the map editor's terrain and placement tools** on its own blank ground, rather than having a second, simpler terrain tool.
- The Arena **stays separate from maps**. Setups are saved as Arena setups, not maps. The map editor gets no test-fight mode.

The arena still starts as flat, empty ground (0817).

## Implementation impact
- The Arena setup embeds the map editor's terrain tools and object placement.
- A saved Arena setup includes its terrain.

## Verification
1. In the Arena setup, raise a patch of high ground with the editor's terrain tool and place a turret on it.
2. A unit attacking it from below has −1 range.
3. Saving and loading the setup restores the terrain.
