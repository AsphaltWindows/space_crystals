# Scale

## SimulationFrame
The fundamental unit of time in the game simulation. The simulation advances in discrete frames at a fixed rate.

### FramesPerSecond - 16, becoming 32
(user, 2026-12-15; Q0267) The simulation rate goes **from 16 to 32 frames per second**: an exact conversion (every whole frame count doubles), half the command latency, and room for the infantry start jitter (systems/units.md > StrideMovement). CPU cost ×2, within budget (Director's assessment).
- **When** (user): **only after the Director has finished the tech/upgrade work in flight**, so a playable version exists throughout the migration. The Director's two steps: first rewrite every timing in rate-independent units at 16 (no change in play), then switch to 32.
- **Old replays** won't play back after the switch (refused with a clear message: Director).

### Units in the design docs
(user, 2026-12-15; Q0267) The design docs write **times in seconds** and **rates per second** (speeds in space units per second, accelerations per second², turn rates in degrees per second, regeneration per second), so the simulation rate is a technical constant that can change without touching the design. **Until the docs are converted**, numbers written in frames or per frame are at **16 frames per second** (the Designer converts them; frame counts in existing docs: divide by 16 for seconds).

## GridUnit
The fundamental unit of spatial measurement for strategic-scale distances and structure placement. Structures snap to a grid measured in grid units. Range, SightRange, MinRange, and other strategic distances are measured in grid units.

## SpaceUnit
The fine-grained unit of spatial measurement for unit silhouettes, movement speeds, acceleration, and physical positioning. Movement speeds are measured in space units per frame.

### SpaceUnitsPerGridUnit - 64
