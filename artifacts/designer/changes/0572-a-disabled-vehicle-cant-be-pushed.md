# 0572 — A disabled vehicle can't be pushed

- **Date**: 2026-12-12T14:10:00Z
- **Answers**: Q0246
- **Docs**: `systems/mechanics/disable.md > Rules` (Fully shut down; Leash)

## What changed and why
A disabled vehicle is **held**: for the Disable's duration it is an obstacle that doesn't yield, as a unit in stasis (user). "The tether holds it." This removes the doc's contradiction (the Leash bullet named "pushed" as a way to break the tether). Pushing it to break the tether is not a counter.

## Implementation impact
- The Director's stated assumption holds: reuse stasis's non-yielding obstacle handling for a disabled target.
- The leash now breaks only by the caster moving or blinking away, or the target being Transported (plus the other end conditions: death, stasis).
- Side effect, accepted: a disabled vehicle in a narrow pass blocks it for both sides for the duration.

## Verification
- Disable a vehicle and move other units (either side's) through it: they path around it; it doesn't budge.
- Walk the Psion beyond 8 GU: the tether breaks. Transport the disabled vehicle away: the tether breaks.
