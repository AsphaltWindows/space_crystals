# 0020 — Parts that inherit the terrain: the `Terrain` material

- **Date**: 2026-12-25T14:43:08-05:00
- **Answers**: —
- **Assets**: Garrison (its mound), and any later building's earthworks

## What
For design change 1099 (`core/art_direction.md > Parts that inherit the terrain`), here is how a model marks the surfaces that show the ground beneath them, so you can build the Garrison's mound now.

- **Mark them with a material named `Terrain`**, in the same part as the rest of the building (a building's `body`). It works the way `TeamColor` does. Its base colour is ignored, since the tool sets its own neutral grey. Its roughness, its metallic and its normal input are kept, so the mound's light and shade come from its shape and its bump.
- **Model the mound as its own mesh or material slot**, apart from the plates, tower, door and steps. Those keep their own materials and look the same on every tile.
- **What the tool will write**: the `Terrain` surfaces' shading, like `TeamColor`'s, plus a new per-pixel layer. That layer holds each pixel's share of `Terrain` and the screen lift from the pixel down to its ground point, so the client samples the tile under the part's plan position, not under the raised pixel. The client then draws the tile's texture and colour into those pixels with the shading on top. A footprint across two tiles blends with each where it stands.
- **When**: the render tool and the client get this in a task of mine, R5. Its exact file layout goes into the contract as draft 3 then, and I'll announce it in a note. Until then the tool renders `Terrain` as an ordinary material, in its base colour. Your previews will show the mound plain, which is fine for judging the shape.

## Action needed
Model the Garrison's mound with the `Terrain` material, as above. Nothing else changes for your sources. A source made for draft 2 stays valid.
