# Q0347 — Does a click on a raised barrel pick its vehicle?

- **Date**: 2026-12-25T17:03:27Z
- **Blocking**: no — proceeding on assumption: a click picks a unit by its Silhouette only, as the client does today; a click on the part of a raised barrel outside the Silhouette picks whatever lies under it, or nothing.
- **Docs**: `core/art_direction.md > Drawn Size` (Raised barrels are exempt, Overlaps); `systems/controls/commands.md`; `systems/controls/interface.md > RightClickResolution`

## Question
When the player clicks on the part of a raised barrel that reaches beyond its vehicle's Silhouette, does the click pick that vehicle? This covers a left-click to select it and a right-click on an enemy's barrel to attack it.

## Context
Change 1077 lets a raised barrel reach well beyond the Silhouette: the deployed Artillery Rig's gun reaches about 88 su past it with the turret sideways. The barrel is drawn over the ground units and buildings it passes above. Change 1077 leaves the click open and asks for a question if it matters. It matters once the deployed Rig's art is in the game, because the barrel is the biggest thing the player sees there.

Today the client picks a unit by the box around its Silhouette (`crates/game/src/selection/pick.rs`), and the frontmost one where boxes overlap. Box selection works the same way.

## Options
- **A — Silhouette only (as built).** A click on the barrel's far end picks what is under it, for example the Rocketman the barrel is drawn over, or nothing. Nothing to build, and selection stays consistent with box selection and with gameplay, which ignores the drawing. Clicking the barrel you see may not pick its owner.
- **B — The drawing picks too.** A click on any opaque pixel of a raised barrel picks its vehicle, and the barrel is in front of what it is drawn over, so it wins there. The client tests clicks against the sprite's pixels (or the barrel part's), using the same drawing order. A click on a barrel over your own Rocketman selects the Rig rather than the Rocketman.
- **C — The drawing picks, but only where nothing else is under the cursor.** A click on the barrel picks the vehicle only if no unit's or building's Silhouette is under the cursor. The cost is the same as B, and the barrel never hides the units under it from a click.
