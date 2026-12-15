# Q0276 — A standing infantry unit ordered to walk behind it: loop or turn in place first?

- **Date**: 2026-12-15T16:08:04Z
- **Blocking**: no — proceeding on assumption: option 1 (as built: it walks the curve from its first frame). Tests whose point isn't the turn face their units first, so they hold either way.
- **Docs**: `systems/units.md > StrideMovement > Rules` (Real movement, Starting, Turning)

## Question
An infantry unit standing still gets a Move order to a point behind it. Does it start stepping at once and walk its turn as a small loop, or turn in place to face its path first and then walk straight?

## Context
StrideMovement's Rules say the unit always walks the curve, with no stop-and-turn rule, and that the first step comes on the first frame of moving. The same bullet also says that standing still, it turns in place at TurnRate. We read "standing still" as a unit that is not moving, for example turning to face a target, so a move order starts the walk at once. As built, a unit facing east sent west steps 6.4 su on each of its first two frames while turning 90° a frame. It ends about 7 su to one side of the straight line before heading back, so units ordered from standing visibly loop. In a corridor, that offset decides which side two units pass on.

## Options
1. **Walk the curve from the first frame** (as built): the first step comes at once and a sharp turn from standing is a small loop, like a turn on the move.
2. **Turn in place first, then walk**: from standing, it turns at TurnRate (2 frames for a U-turn at 1440°/s) without stepping, then takes its first step along the path. The loop only happens when it changes direction while already walking.
3. **Turn in place only for large turns**: from standing, turn in place when the path is more than some angle away (say 90°), and walk the curve otherwise.

## Update (2026-12-15, from the tests strides moved)
What option 1, as built, does elsewhere in the game:
- **Gathering**: each of a Recruit's legs starts from standing with an about-turn, so each opens with a small loop. A lone Recruit gathers 15.4% under the Cults' economy target, and crowds lose efficiency (Q0277).
- **Re-taking a target behind it**: a Peacekeeper standing idle that takes up a building behind it walks its first two strides (12.8 su) round the loop. In one corridor scene that carries it beyond its sight reach, so it drops the target and never fires.
- **Queued moves and about-turns**: a walker turning round 180° takes its first stride back 6.4 su sideways, which costs about one tick per about-turn.

Tests that depend on the answer carry a placeholder mark naming this question, so they can be revisited when it is answered.

