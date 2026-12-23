# 0948 — Pursuit braking: stop-start well inside Range accepted

- **Date**: 2026-12-24T00:55:00Z
- **Answers**: Q0334 (the main question; the Margin's frame length is still open)
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (Pursuit braking: new "Stop-start accepted" point)

## What changed and why
The user chose **option A**: accept the stop-start. As written, pursuit braking lets a chaser that is well inside Range brake frame after frame to a standstill. Restarting from rest, it lets a fleeing target slip out of Range during the reload, which cuts the next aim. A Raptor from rest chasing a fleeing Peacekeeper launches every 2.5 s, not every 1.75 s. Neither option B (a speed floor at the target's speed away) nor option C (a catch-up margin) was taken.

## Implementation impact
- Nothing to build. The two Raptor chase tests should expect a launch every 2.5 s, as described in option A.
- **Still open**: whether the Margin's "one frame" means 1/32 s (9 su for a Raptor) or the code's 1/16 s (18 su). The designer has asked the user and will answer in a separate entry. Keep the code's 1/16 s until then.

## Verification
- A Raptor at rest, ordered to attack a Peacekeeper fleeing at Range 5, fires, brakes, falls behind and fires again, about every 2.5 s.
