# Q0272 — The attack-speed floors at 32 frames a second: a time, or one frame?

- **Date**: 2026-12-15T11:37:37Z
- **Blocking**: no — proceeding on assumption: the floors are times (1/16 s and 1/8 s), so at 32 frames a second they become 2 and 4 frames. Nothing changes until the switch (M17-S).
- **Docs**: `systems/combat.md > AttackSpeed`; `core/scale.md > SimulationFrame > FramesPerSecond`

## Question
When the simulation runs at 32 frames a second, are the attack-speed floors (the fewest frames of Aim, Cooldown and Reload an attack-speed effect leaves: 1 frame; the fewest of FiringDuration: 2 frames) times that keep their length (1/16 s and 1/8 s, so 2 and 4 frames at 32), or frame counts that stay 1 and 2 frames (1/32 s and 1/16 s)?

## Context
Before the switch, every time in the code is being written in seconds and converted at the current rate, so that the switch changes one constant and every value keeps its length. These two floors are given in frames in the design. Every other value given in frames is a duration and converts plainly (a Release's 4 frames is 0.25 s). These two are floors, and "one frame" may mean "the shortest step the simulation has" rather than 1/16 s.

## Options
1. **Times** (the assumption): the floors stay 1/16 s and 1/8 s. At 32, a phase sped up to its limit lasts as long as at 16, and attack-speed effects cap where they cap today.
2. **Frames**: the floors stay 1 and 2 frames. At 32, a strongly sped-up attack can cycle up to twice as fast as at 16. The code keeps them in ticks, outside the conversion.
