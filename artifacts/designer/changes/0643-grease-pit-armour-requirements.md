# 0643 — Grease Pit armour lines: level requirements

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/grease_pit.md > Research > Level requirements`

## What changed and why
The user: **Welded Armor** requires nothing beyond the previous level; **Aircraft Plating** levels 2 and 3 require a **Scrap Hangar**. Replaces the TBD from 0642.

## Implementation impact
- Welded Armor 1→2→3 can be queued back to back (each after the previous completes) with only the Grease Pit.
- Aircraft Plating 2 and 3 greyed "Requires a Scrap Hangar" until one is finished.

## Verification
- With a Grease Pit and no Scrap Hangar: Welded Armor reaches level 3; Aircraft Plating stops at level 1 (level 2 greyed with the reason) until a Scrap Hangar is finished.
