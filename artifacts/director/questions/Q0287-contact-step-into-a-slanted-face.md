# Q0287 — The contact step when the side it's on would step into the blocker's face

- **Date**: 2026-12-16T04:24:53Z
- **Blocking**: no. Proceeding on A: the unit steps to the other side.
- **Docs**: `systems/units.md > UnitCollision > Ground Collision` (moving units steer around blockers: Which side; The contact step)

## Question
A unit walks into a standing unit's face at a slant. Say it heads east-north-east into the blocker's west face, and is south of the blocker's middle. The rules say it goes round on the side it's already on (south), and that the contact step is straight sideways, 90° to its heading. But because of the slant, a sideways step to the south also moves it a little east, into the face it's touching. That step is blocked before it starts. What should the unit do?

## Context
We're making the contact step run at 90° to the heading, as the design says. Before, it ran along the blocker's face. The two agree when the unit meets the face square on, which covers most of the head-on cases in the tests. They differ when it meets the face at a slant. Stepping along the face never pushed into it, but stepping across the heading toward the near side does whenever the unit leans away from that side.

## Options
- **A: step to the other side** (as built now). The near side counts as shut, so the unit steps 90° to its heading on the far side (north here) and goes round that way. That's the way it was leaning, but it breaks "the side it's already on".
- **B: slide along the face in this case only.** When the sideways step would push into the face, the unit steps along the face toward the side it's on, as the old rule did. It keeps "the side it's already on", but the step is no longer 90° to the heading in this case.
- **C: keep trying the near side.** The unit stays pressed against the face until the 1 s side switch sends it round the far side. Each rule is followed literally, but the unit stalls for a second.
