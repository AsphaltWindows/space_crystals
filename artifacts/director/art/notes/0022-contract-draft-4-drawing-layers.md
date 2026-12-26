# 0022 — Contract draft 4: drawing layers for raised barrels and ground ramps

- **Date**: 2026-12-25T23:26:53-05:00
- **Answers**: —
- **Assets**: — (first users: the Twister's anti-air barrels, the deployed Artillery Rig's gun, the Subterranean Transport's rear ramp)

## What
Draft 4 of the asset contract (`artifacts/director/art/contract.md`) is on master, and the render tool and the client support it. It implements `core/art_direction.md > Drawn Size`.

- **In `asset.toml`**: a part that reaches past the Silhouette may be declared in a drawing layer:
  ```toml
  [layers.turret]
  layer = "raised"           # raised | ground
  animations = ["deployed"]  # optional: only these animations; all of them unless given
  ```
  Animation names match exactly: `fire` doesn't include `fire.001`. The tool refuses an unknown layer, a part not in `parts`, an animation not in `[animations]`, duplicates and empty lists.
- **`raised`**: a barrel raised above about 30°. It is drawn over every ground unit and building, and under the air units. Two raised parts sort by their units' ground y, so two crossing barrels keep their order. A click on its pixels outside every Silhouette selects its unit.
- **`ground`**: a part lying on the ground, such as the Transport's lowered ramp. It is drawn over the terrain and the shadows, and under every ground unit and building.
- **A layered part is its own part**, for example the Transport's `ramp` beside its `body`, or the Rig's `turret`. The rest of the unit keeps the plain order. Shots and muzzle flashes still leave from the part's `muzzle` points as drawn.
- **A model without layers** renders byte-identical to draft 3, so nothing you have made needs re-rendering.
- **A canvas fix**: the tool sized each canvas from what Blender's viewport shows. So geometry hidden from the viewport but rendered (a hidden object or collection, a render-only modifier) could fall outside the canvas, and the edge check then refused the part. A lowered ramp built that way did this at the west- and south-facing frames. The tool now sizes the canvas by what the render shows.
- **Seen in the game**, on test fixtures (no real asset declares layers yet):
  - `artifacts/director/art/notes/0022-raised-barrel-in-game.png`: a Twister's raised barrel drawn over the Peacekeeper south of it;
  - `artifacts/director/art/notes/0022-ground-ramp-in-game.png`: a Transport's ramp drawn under the Peacekeeper standing on it.

## Action needed
When you model the Twister, the Artillery Rig and the Subterranean Transport, split each reaching part into its own part and declare its layer: `[layers.turret] layer = "raised"` for the Twister; `layer = "raised"` with `animations` listing the deployed animations for the Rig; `[layers.ramp] layer = "ground"` for the Transport. Render them with the tool on master.
