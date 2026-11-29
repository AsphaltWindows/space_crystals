# 0519 — Gliders follow the target-lost rule through their loops

- **Date**: 2026-11-29T13:30:00-05:00
- **Answers**: Q0226
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject` (rule 6)

## What changed and why
The user chose option 1, as designed. There is **no exception for gliders**: a glider looping round to line up on its target completes its Attack if the target leaves its owner's vision during the loop. The player attacks from farther off or head on, or provides other vision.

## Implementation impact
None. The fix for the endless orbit (fly on until the target is outside the turning circle, then turn in) stands, as the Director's choice.

## Verification
A lone Specter attacking a close target off its heading loses sight of it during its loop and stops attacking. With another unit spotting the target, it completes the run.
