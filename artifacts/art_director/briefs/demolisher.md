# Demolisher (Colonists)

## What it is
- **Design:** `factions/colonists/units/demolisher.md` (Lore, Look, TurretAttributes, AttackAttributes).
- A siege and anti-armour vehicle on treads. Its whole body is a long triangular tube, and the tube is the weapon: a long-range disintegration beam leaves from the emitter at its front. The antimatter energy source is the end-cap at the back. The cockpit is a pod on the tube's right flank.
- **TurnAngle 0°:** no turret. The hull aims, so the whole vehicle is one part.

## Footprint and size
- Silhouette **128 × 80 su**; treads 12 su wide (1109).
- The approved block-out measures 127.4 × 80 × 66.2 su (height including the apex).
- Drawn Size: the hull and tracks fill the Silhouette; nothing thick passes it.

## The approved look
- **Concept DEM-D1b-PC8** (user, 2026-12-26), `art/approved/demolisher/concept/DEM-D1b-PC8/`; previews `previews/demolisher/concept.jpg` (facing 315, the cockpit side) and `concept_225.jpg`.
  - Shape D1b: an equilateral-triangle section, apex up, the long edges filleted at r 9; base at z 15.7.
  - Player colour PC8: the rear end-cap's whole shell and the front emitter's flared bezel.
- **Views DEMV-D1b-PC8** (user, 2026-12-26), `art/approved/demolisher/views/DEMV-D1b-PC8/`: the painted `C-DV-*.png`, the exact block-out renders `blockout-*.png`, and `ortho.json` at 0.1 su per px. The block-out's source is `dem3.py` / `builds3.py` in the concept folder.
- **Materials:** the Colonists' pale pewter-grey armour plates (crisp bevels, panel seams, small flush bolts, matte); dark tracks; the antimatter glow vivid purple (the vents and the emitter's ring and lens).
- **The user's words:**
  - "D1 is maybe the closest. Lets make the triangle equalateral with more rounded corners";
  - on player colour: "maybe there's not enough player color from the side without the cockpit", then PC0–PC4 rejected, then "Agreed PC8";
  - the concept: "Yeah, approved"; the views: "Demolisher looks good".

## Parts and points (contract draft 4)
- `parts = ["body"]`: one part, no turret.
- `muzzle`: the centre of the emitter's lens, at the front end of the tube, on its axis.
- **TeamColor:** the end-cap shell and the emitter bezel.
- **The cockpit glazing:** lit from inside in player blue with a white gleam. It needs TeamColor glass (or TeamColorGlow, if the contract makes lit glass that way). Check the contract and ask the Director if it doesn't fit.

## Facings and animations
- 32 facings.
- `idle` and `move` (the treads running).
- `attack`: the emitter's ring and lens brighten while the beam is held. The beam itself is the client's line, not the sprite.
- `death`: to be briefed at the animation stage.
- Frame counts follow the contract.

## Open
- The vents' and lens's glow strength at 64 px against the purple of other Colonists vehicles: settle it at the render stage.
