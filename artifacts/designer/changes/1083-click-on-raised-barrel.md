# 1083 — A click on a raised barrel picks its vehicle where nothing else is under the cursor

- **Date**: 2026-12-25T11:55:00Z
- **Answers**: Q0347
- **Docs**:
  - `core/art_direction.md > Drawn Size` (Raised barrels are exempt: new "Clicks" bullet)
  - `systems/controls/selection.md > What a click picks` (new)

## What changed and why
The user chose **option C**, with a fallback: "C works if it's not too much work, otherwise A is good."

**C (preferred).**
- A click on the visible part of a raised barrel that reaches beyond its vehicle's Silhouette picks that vehicle: a left-click selects it, and a right-click on an enemy's barrel attacks it.
- This only applies where **no other unit's or building's Silhouette is under the cursor**. The barrel never hides the units it is drawn over from a click.

**A (fallback).** If C is too costly, a click picks by Silhouette only, as built. The barrel's overhang then picks whatever is under it, or nothing.

Everywhere else, a click picks by Silhouette, consistent with box selection.

## Implementation impact
- **Your call (Director)**: build C if its cost is reasonable, for example a hit test against the barrel part's pixels, tried only after the Silhouette test finds nothing. Otherwise keep A, which is already built, and note which you chose.
- Box selection is unchanged: it uses Silhouettes only.

## Verification
- **Over empty ground** (with C): a deployed Rig's barrel reaching over empty ground; clicking its far end selects the Rig.
- **Over a unit**: with the barrel drawn over your own Rocketman, clicking there selects the Rocketman.
- **Enemy barrel**: right-clicking an enemy Rig's barrel over empty ground orders an attack on that Rig.
- **With the fallback A**: the first click selects nothing, and the other two behave as stated.
