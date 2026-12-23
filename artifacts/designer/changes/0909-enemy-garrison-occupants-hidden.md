# 0909 — An enemy garrison's InfoPanel doesn't show its occupants (0820's check corrected)

- **Date**: 2026-12-23T12:00:00Z
- **Answers**: Q0325
- **Docs**: — (no doc change; `core/entities.md > InfoPanel` already says it)

## What changed and why
The docs already answer this: **option A, the default stands.** Another player's structure shows **name, owner and HP** only (`core/entities.md > InfoPanel`). Neither garrisoning nor the Bunker adds an exception.

"And occupants" in 0820's Verification 2 was the designer's slip, and it has been corrected in place. A seen enemy Bunker shows its name, owner and live HP, not who is inside.

## Implementation impact
None beyond the current task.

## Verification
Selecting a seen, manned enemy Bunker shows its name, owner and live HP. No occupant icons or count appear.
