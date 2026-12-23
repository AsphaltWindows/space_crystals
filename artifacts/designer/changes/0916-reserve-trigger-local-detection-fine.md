# 0916 — Reserve re-path trigger: local detection is fine (far blockades are met when seen)

- **Date**: 2026-12-23T15:05:00Z
- **Answers**: —
- **Docs**: `systems/controls/command_behaviors.md > MovingToLocation > Algorithm` (Idea kept in reserve: Its detection is local)

## What changed and why
This follows 0915. The user agreed that the reserve trigger's detection is local, while its response is a full re-path. Blockades far ahead not being noticed until the unit gets there is fine: "blockades far away are rarely things you know about until you see them anyways."

Designer note: this argues against the **event-driven alternative** raised in 0915 (re-pathing every unit whose route a newly placed structure crosses). That would react to structures the player hasn't seen. The question to the Director in 0915 still stands, with this in mind.

## Implementation impact
None. The trigger is still an idea in reserve.

## Verification
—
