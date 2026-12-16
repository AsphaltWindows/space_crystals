# 0733 — Q0289: at a slant, slide toward whichever side the unit is stepping

- **Date**: 2026-12-16T16:30:00Z
- **Answers**: Q0289
- **Docs**: `systems/units.md > UnitCollision > Ground Collision` (the contact step: At a slant, new sentence "Toward the side it isn't on")

## What changed and why
The user chose **option A**. A unit's straight-sideways step can be toward the side it **isn't** on. That happens when it's still committed to that side from an earlier step, when it has switched sides after 1 s, or when the blocker is moving and the unit passes the way it leans. If that step would push into the blocker's face, the unit **slides along the face toward the side it is stepping toward**. It keeps its commit, and nothing stalls. In the Director's crowd tests, this was the version that jammed least.

## Implementation impact
- Go back to the first build's slide on either side. Drop the narrowed "only toward the side it's on, only at a standing blocker".
- At a moving blocker, the unit slides the way it leans.
- Together with 0732 (Q0288 D), this clears M15-CS1 to merge.
- Open, not decided: the user remarked that backward contact steps seem a little strange in general. A rule against stepping back from the goal (Q0288 option C) was offered but **not chosen**. If the remaining crowd tests show backward steps as the cause, raise it again.

## Verification
- In the 40-Guards-into-one-Tunnel and Agents-at-a-hatch tests, no unit stands at contact waiting out its 1 s commit.
- A unit passing a moving blocker at a slant slides along it the way it leans instead of stopping.
