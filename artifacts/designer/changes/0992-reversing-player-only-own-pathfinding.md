# 0992 — Reversing is a player action only, with its own backwards pathfinding

- **Date**: 2026-12-24T08:30:00Z
- **Answers**: Q0336 (point 2: backing up; point 1, the approach, is still with the user)
- **Docs**: `systems/controls/commands.md > Reverse`

## What changed and why
Q0336 point 2, option **A**, with an addition from the user:
- **Reversing is entirely a player action.** A vehicle never backs up by itself, not even for a short manoeuvre in a tight spot. Automatic driving only ever goes forwards.
- **The Reverse order triggers its own pathfinding**: it plans a path to the target location **driven backwards** the whole way, using the vehicle's own locomotion in reverse (the turning law for tracked vehicles, the turning radius for wheeled ones). It does not turn round and drive forwards.

So, as the Director said, the planner must never send a vehicle where it can't turn out of driving forwards, unless that place is its destination. In tight bases, big vehicles may take longer routes or stop short, and the player backs them out with Reverse.

## Implementation impact
- No automatic reversing in the tight-spot manoeuvres.
- The Reverse order needs a backwards path planner for each vehicle locomotion: wheeled (FixedTurnRadiusMovement), tracked (SpeedTurnRadiusMovement) and DrillUnit above ground. It applies the same rules as forward planning: the route, corners, and the deviation and rejoin rules.

## Verification
- A Rig driven into a narrow dead end stays there facing in.
- Ordering it to Reverse to a point behind the entrance backs it out along a planned path, turning as its law allows, without ever turning round.
