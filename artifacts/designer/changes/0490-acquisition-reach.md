# 0490 — Acquisition reach: unbuffed sight − 1 GU, or weapon range, whichever is further

- **Date**: 2026-11-28T16:30:00-05:00
- **Answers**: Q0196, Q0197
- **Docs**:
  - `systems/controls/behaviors.md > BaseAutoTargeting > Active during Idle` (new: Acquisition reach), `> Active during HoldPosition`
  - `systems/mechanics/energy_and_effects.md > Timed effects` (reference)

## What changed and why
The user set how far units look for targets by themselves. A target is in the unit's **acquisition reach** when either of these holds, whichever reaches further:
- it is within the unit's **default, unbuffed SightRange − 1 GU**, measured from the unit's **centre** to the target's edge;
- it is within the unit's **weapon Range**, measured edge to edge.

The target must also be a ValidTarget that the player sees.

This **replaces 0467's "every scan measures SightRange from the centre".** It applies to idle, AttackMove and Patrol scans.

How this settles each question:
- **Q0196, point 1:** 1 GU is more than half a tile's diagonal, about 45 su. So a target inside the sight part of the reach always stands on a tile the unit's own eye sees, and a sight buff can never make a unit engage sooner. 0467's Verification 1 now holds in every case.
- **Q0196, point 2 (b):** weapon range counts. The Gunner, Rocketman and Twister strip is covered, and no unit sits idle with a visible enemy it can hit.
- **Consequence:** artillery whose Range exceeds its sight (Artillery Rig, Hand of Heaven, Laser Battery) now **auto-engages** enemies that **another** of the player's objects spots within its Range. Before, it didn't. This was the user's intent ("or those within their range, whichever value greater").
- **Q0197 (a), as built:** Hold Position engages only within weapon range, including targets another object spots.

**Dropping a target, my wording:** an auto-acquired target is now dropped when it leaves the acquisition reach or is no longer seen. Before, it was dropped when it left SightRange. The idle leash of 4 GU is unchanged.

## Implementation impact
- **The sight part of the scan shrinks by 1 GU.** Units whose Range is shorter than SightRange − 1 GU engage a little later than with 0467. Goldens and the computer players' games will move.
- **Weapon range is added** to idle, AttackMove and Patrol scans.
- **Hold Position:** no change.

## Verification
1. A lone Guard engages at the same distance buffed and unbuffed, in every case.
2. A Gunner idles behind a firing line while an enemy in a second row is within its weapon range. It fires.
3. An idle Artillery Rig, with a Scout or other unit spotting an enemy 12 GU away, inside its Range but beyond its sight, fires on its own.
4. A Militant with SightRange S notices an approaching enemy, which nothing else sees, when the enemy's edge comes within S − 1 GU of the Militant's centre, or within its weapon Range if that is further.
