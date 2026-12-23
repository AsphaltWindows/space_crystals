# Q0334 — A Raptor chasing a fleeing Peacekeeper stops and loses it every cycle

- **Date**: 2026-12-23T19:43:00Z
- **Blocking**: no. The 32 fps line merges with the two Raptor chase tests ignored; whatever the answer, it is built after the line.
- **Docs**: `systems/controls/command_behaviors.md > AttackingObject > Algorithm` (step 4: Pursuit braking, its Margin), `factions/gdo/units/raptor.md > Placeholder stats`

## Question
Pursuit braking is meant to let a turreted chaser follow a fleeing target without stopping. As written, a Raptor chasing a fleeing Peacekeeper brakes to a standstill inside Range and loses the Peacekeeper on every cycle. **Should the rule change so that it keeps up, and if so, how?**

A smaller point: is the Margin's "one frame" one frame at 32 frames a second (9 su for a Raptor), or the 1/16 s the code keeps (18 su)?

## Context
The tests: a Raptor at rest, a Peacekeeper (144 su/s) running away from it at Range 5. Once the Raptor keeps up, they expect a launch every 1.75 s, its reload. At 32 frames a second:
- The rule lets the Raptor brake in any frame where, after braking, the Peacekeeper would still be within Range minus the margin next frame. Well inside Range that holds frame after frame, so the Raptor brakes all the way to a stop.
- From rest, the Raptor (360 su/s²) needs 0.4 s to match the Peacekeeper's speed. Meanwhile the Peacekeeper gains about 29 su, more than the 18 su margin, and its strides vary its speed further. So it leaves Range during the reload, which cuts the next aim.
- Result: a launch every 2.5 s instead of every 1.75 s. In the second test (the turret holding its target while the hull turns under it), the Raptor slows almost to a stop inside Range, and its second aim is cut the same way.
- The code's margin is 1/16 s of the unit's top speed: two frames at 32 frames a second, 18 su for a Raptor or a Seeker. The design says one frame, with an example of 8 su for a Seeker, from when it moved 128 su/s at 16 frames a second.

## Options
- **A. Accept the stop-start** in such chases: the tests expect a launch every 2.5 s. Nothing to build.
- **B. Never brake below the speed at which the target moves away** while it is inside Range: the chaser keeps pace with a fleeing target instead of stopping, and still stops against a target that stops. It is close to the speed matching not chosen in Q0266 (option C), as a floor rather than a goal. A small change to pursuit braking after the line; the chase and approach tests and the golden games move.
- **C. A margin that covers the catch-up**: on top of a frame, what the target gains while the chaser speeds up from rest to its pace (about 29 su here). The chaser still stops and starts, but the target should stay in Range, so it fires every 1.75 s. A tuning change after the line; the same tests move.
