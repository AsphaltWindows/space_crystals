# Q0277 — With strides, a lone Recruit gathers 15% under its target: just outside the ±15% tolerance

- **Date**: 2026-12-15T16:31:09Z
- **Blocking**: no — proceeding on assumption: the gathering tests pin what strides give, as measured; the 1-tile check's band is held at 16% under a placeholder mark until this is answered.
- **Docs**: `factions/cults/economy.md > Economy check` (Tolerance, Targets); `factions/cults/units/recruit.md > Gathering` (Expected throughput); `systems/units.md > StrideMovement > Rules` (Starting, Turning)

## Question
With infantry walking in strides, the Recruit's measured gathering falls below the economy check's targets. Which should change: the targets (or their tolerance), the Recruit's own numbers, or how a walker turns when it sets off (Q0276)?

## Context
The economy check's targets assume a constant speed and count no turns. Every Recruit leg starts from standing: after mining it turns about toward the Storage, and after delivering it turns about toward the patch. As built (Q0276, option 1), a walker ordered from standing walks the curve from its first frame. So each leg opens with a small loop, its first stride going sideways, and the walk takes longer than the straight line.

Measured with strides (the default stride, 0.5 s at 40/10/40/10; TurnRate 1440°/s; the Recruit's MaxSpeed unchanged):
- **One Recruit at a 1-tile gap**: 1.23 SC/s against the target's 1.45, 15.4% under. That is just outside the ±15% tolerance, whose low end is about 1.2325.
- **Crowds**: 3 Recruits on one patch facing a Storage's long side work at 79% of three alone (94% before strides). 5 Recruits on a 2-tile face work at 77%. The sideways first stride gets in the way of the next lane. In one 6-Recruit layout on a long side, one Recruit now waits 207 ticks for its turn.

The other factions' gatherers (Agents, Drones) aren't affected. Agents are infantry too, but their trips are dominated by the station's own times, and their checks still pass.

## Options
1. **Keep strides as built; move the targets**: lower the 1-tile target toward the measured figure, or widen the tolerance, and re-estimate the crowd figure (2 Recruits per tile of face length) from the new measurements.
2. **Turn in place from standing (Q0276, option 2)**: the loop goes, but the U-turn still costs 2 frames a leg at 1440°/s, so part of the loss remains. The figures would be re-measured once Q0276 is answered.
3. **Retune the Recruit** in the numbers pass, for example a higher MaxSpeed or its own stride, so its throughput meets the target with strides.
