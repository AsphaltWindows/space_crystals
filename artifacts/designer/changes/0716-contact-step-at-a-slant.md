# 0716 — Contact step at a slant: slide along the face on the near side

- **Date**: 2026-12-16T04:40:58Z
- **Answers**: Q0287
- **Docs**: `systems/units.md > UnitCollision > Ground Collision` (The contact step: new "At a slant")

## What changed and why
The user chose **B**. Normally the contact step is straight sideways, at 90° to the heading, toward the side of the standing blocker the unit is already on. But sometimes that step would push the unit into the blocker's face: when it met the face at a slant, leaning away from that side. In that case the unit instead **slides along the face toward the side it's on**. It keeps to that side, which is the shorter way, and doesn't stall.

## Implementation impact
- **Replaces** the Director's assumption A (step to the far side) for this case.
- Square-on contacts, and slants where the sideways step is clear, are unchanged: 90° step, the unit's own width.
- The 1 s side switch still applies if the unit stays stuck.

## Verification
A unit heading east-north-east into a standing blocker's west face, south of its middle, slides south along the face and goes round the south side without pausing. A unit meeting the same face square on steps straight sideways as before.
