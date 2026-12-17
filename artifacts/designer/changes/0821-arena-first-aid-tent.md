# 0821 — Arena: the First Aid Tent can be placed

- **Date**: 2026-12-17T17:40:00Z
- **Answers**: Q0302
- **Docs**: `core/arena.md > Setup > What can be placed`

## What changed and why
The user chose option B. The third kind of defensive structure is now **structures that act on units in a fight, with or without energy**. That brings in the GDO's First Aid Tent, which heals nearby infantry. The Arena exists to test fights, and the Tent changes how GDO infantry holds up in one.

## Implementation impact
Add the First Aid Tent to the Arena's placeable list. It is placed complete and working, like other structures.

## Verification
1. In the Arena setup, place a First Aid Tent for the GDO side with Peacekeepers beside it.
2. In the fight, wounded Peacekeepers within 3 grid units of the Tent regain HP.
