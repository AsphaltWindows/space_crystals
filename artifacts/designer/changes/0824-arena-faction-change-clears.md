# 0824 — Arena: changing a side's faction clears its objects

- **Date**: 2026-12-17T18:15:00Z
- **Answers**: Q0304
- **Docs**: `core/arena.md > Setup > Two sides`

## What changed and why
The user chose option A. A side's objects must belong to its faction, "at this point". Changing a side's faction therefore **clears that side's placed objects and research** in the same step, and Undo restores the faction and everything with it.

"At this point" leaves room for mixed factions later. Nothing more is designed for that.

## Implementation impact
None. This matches what the Director built.

## Verification
1. Place Peacekeepers for a GDO side, then switch it to the Cults. The Peacekeepers and the GDO research are gone.
2. Undo brings back the GDO side with its Peacekeepers and research.
