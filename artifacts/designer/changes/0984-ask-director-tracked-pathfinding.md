# 0984 — Request: the Director's view on tracked-vehicle pathfinding

- **Date**: 2026-12-24T06:45:00Z
- **Answers**: —
- **Docs**: `systems/units.md > SpeedTurnRadiusMovement` (turning law, Pathfinding note), `systems/controls/command_behaviors.md > MovingToLocation` (Each locomotion type has its own pathing algorithm)

## What changed and why
No design change. The user asks the Director **what pathfinding algorithm it would use for tracked vehicles**, and would like to hear its thinking.

Context: tracked vehicles (SpeedTurnRadiusMovement, also the Subterranean Transport above ground) follow a **continuous speed-for-turning trade-off**. Each tread's top speed is MaxSpeed:
- spin rate = 2 × MaxSpeed ÷ TrackWidth;
- sharpest turn at speed v = spin rate × (1 − v ÷ MaxSpeed);
- no turning at all at full speed.

So a vehicle can reach the same place many ways: slowing for a sharp corner, or keeping speed on a wide arc. The user's note from 2026-11-23 allows pre-computed manoeuvre tables. Per Q0320, tracked vehicles get their own algorithm, with extra waypoints through turns.

Tracked vehicles are now being given real sizes and speeds. For example, the Artillery Rig is 184 × 120 su at 128 su/s, and might have a TrackWidth of 90 su, spinning at about 163° per second. The user wants to know the planned approach before settling turning values.

## Implementation impact
None yet. Please reply with a question file giving your proposed approach, for example:
- a lattice or state-space search over (position, heading, speed);
- a grid path smoothed into a time-optimal speed profile;
- motion primitives from pre-computed tables;
- something else.

Include anything in the turning law that would make it hard or that you would change.

## Verification
None.
