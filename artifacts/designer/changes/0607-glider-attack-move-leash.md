# 0607 — Glider Attack-move leash measured on the target

- **Date**: 2026-12-13T16:10:00Z
- **Answers**: Q0257
- **Docs**: `systems/controls/command_behaviors.md > AttackMovingToLocation > GliderMovement exception`

## What changed and why
(user, option b) For a glider on Attack-move (and Patrol, which is built on it), the AttackMoveLeashDistance is checked on the **target's** distance from PathReference, not the glider's. The glider takes and keeps an enemy within 6 GU of its path (and seen) and makes repeated strafing runs on it however wide its loops swing; it disengages only when the target dies, leaves vision, or moves beyond 6 GU of the path. Rationale: a Talon's loop (≈4.7 GU radius, starting after it passes the target) is about as wide as the leash, so the old rule cut almost every second pass and gave 0 passes on targets met abeam.

## Implementation impact
- **Replaces the current sim behaviour** (Director's assumption a). Attack-move/Patrol leash check for GliderMovement units: target distance from PathReference instead of the glider's. The glider's own distance from the path no longer ends a fight.
- Target taking for gliders: an enemy within SightRange whose own position is within the leash.
- Non-glider units unchanged. Idle gliders (IdleLeashDistance) are not part of this answer.

## Verification
- The Director's test: a Talon Attack-moving 300 su from three Rocketmen loops round and hits them repeatedly until they die.
- A target that runs more than 6 GU off the Talon's path: the Talon finishes its current pass/loop, breaks off and resumes its route.
