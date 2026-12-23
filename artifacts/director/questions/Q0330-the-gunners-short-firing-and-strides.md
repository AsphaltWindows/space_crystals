# Q0330 — The Gunner's short Firing against a walker at its stride's fastest

- **Date**: 2026-12-23T13:34:00Z
- **Blocking**: no. Proceeding on option A; its test is set aside, marked with this question, until the answer.
- **Docs**: `factions/cults/units/gunner.md` (FiringDuration); `systems/units.md > StrideMovement`; `systems/combat.md > AttackSpeed`

## Question
Walking Peacekeepers, Militants and Recruits must not dodge the Gunner's shot. Does that hold against a walker in the fast part of its stride, or only on average?

## Context
The Gunner's FiringDuration is 0.0625 s, two frames at 32 frames a second, the minimum Firing. Its doc's arithmetic is that a light unit must cover its radius (13.5 su) during Firing to be missed. At 144 su/s that takes 0.094 s, so 0.0625 s keeps walkers hit.

That uses the **average** speed. A walker moves in strides: 7.2 su a frame in the fast part of a stride, 1.8 in the slow part, 4.5 on average. Two fast frames cover 14.4 su, past the 13.5 su radius. So a walking Peacekeeper whose Firing falls in the fast part of its stride walks out of the shot.

In the test, a Peacekeeper walks across the Gunner's line of fire. One shot in two misses.

## Options
- **A. Strides count**: a walker caught in the fast part of its stride can dodge, so "must not dodge" holds on average only. This needs nothing new. **The assumption being built.**
- **B. Never dodge while walking**: the miss needs more than the radius, for example the radius plus the stride's extra over the average (2.7 su per fast frame). That's a new rule in the dodge check.
- **C. Change the stride's shape** so that two fast frames stay under 13.5 su, for example 6 and 3 su a frame. That changes every walker's motion.

(Firing can't be shorter: two frames is the minimum Firing.)
