# 0848 — Arena: repairs free and counted; refunds net

- **Date**: 2026-12-22T12:05:00Z
- **Answers**: Q0314
- **Docs**: `core/arena.md > Setup` (In-fight purchases are free)

## What changed and why
The user accepted the Director's readings:
- **Repairs are free in a fight, like purchases, and counted** in the would-be spending. Repairs are worth testing, for example a Field Engineer keeping a Bunker alive.
- A **cancelled** purchase counts **net** of its refund, so the results show only what would really have been spent.

## Implementation impact
None. This matches what the Director built.

## Verification
1. In a fight, a Field Engineer repairs a damaged Bunker. The repair progresses, and its cost appears in the results.
2. A Bunker started and cancelled at once adds almost nothing to the results.
