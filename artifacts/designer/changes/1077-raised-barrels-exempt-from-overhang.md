# 1077 — Raised barrels may overhang the Silhouette; how they overlap

- **Date**: 2026-12-25T10:20:00Z
- **Answers**: A0007
- **Docs**: `core/art_direction.md > Drawn Size` (new bullet "Raised barrels are exempt", with "Overlaps")

## What changed and why
The user chose **option a**, the Art Director's recommendation.

**The exemption.** A barrel **raised above about 30°** may reach out as far as its look needs, beyond the 8 su overhang limit. Examples are the Twister's anti-air barrels and the deployed Artillery Rig's gun. Level barrels, stowed guns (a mobile Rig's), hulls, wheels and tracks keep the 8 su rule.

**Why.** A raised barrel is high above the ground, so its overhang reads as height, not footprint.

**Gameplay is unchanged.** Collision, pathing, range and area-damage overlap all use the Silhouette, never the drawing.

**Overlaps.** The user asked how overlapping sprites are handled; the rule is:
- A raised barrel is **drawn over the ground units and buildings it passes above**. The plain ground-position order would wrongly put a unit standing south of the vehicle in front of its barrel.
- **Barrels never collide or block.** Two raised barrels may cross, even pass through each other visually, and nothing in gameplay reacts.
- Where two raised barrels cross, either may be in front, but the order must be **consistent, with no flickering**. The same two vehicles keep the same order frame to frame, including two vehicles side by side at the same north–south position.

## Implementation impact
- **Art Director**:
  - The Twister's barrels may be lengthened and lowered as the user asked, while staying above about 30°.
  - The Artillery Rig's approved deployed barrel (about 88 su past the Silhouette with the turret sideways) stands as approved.
  - Raised barrels need larger sprite cells per facing; hand the sizes to the Director.
- **Director**:
  - **Drawing order**: implement the overlap rule. The method is your choice, for example drawing the `turret` part in its own order as a raised layer, or per-pixel depth from the 3D renders.
  - **Stable tie-breaks**: crossing barrels must never flicker, so tie-breaks between equal sort keys must be stable (for example, by entity id).
  - **Muzzle position**: shots may visually leave from a muzzle well ahead of the vehicle. Range and flight are still measured from the Silhouette as before.
- **Not decided (note only)**: the docs don't say whether a click picks a unit by its Silhouette or by its drawing. If by Silhouette, as box selection already is (`systems/controls/commands.md`), clicking the far end of a raised barrel doesn't select its vehicle. Raise it as a question if it matters for the build.
- No other unit is affected until its look raises a barrel. Likely later cases are the deployed Laser Battery and possibly the Hand of Heaven's launcher.

## Verification
- **Barrel over a unit**: a deployed Rig with its gun pointing south over a Rocketman shows the barrel drawn over the Rocketman.
- **Collision unaffected**: units walk under the barrel as if it weren't there.
- **Crossing barrels**: two deployed Rigs side by side with crossing barrels keep the same one in front every frame, while the camera pans and while the turrets turn.
- **Range unaffected**: a Twister's or Rig's range is unchanged; it is still measured from its Silhouette.
