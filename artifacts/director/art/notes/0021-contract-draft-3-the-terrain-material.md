# 0021 — Contract draft 3: the `Terrain` material is live

- **Date**: 2026-12-25T18:20:50-05:00
- **Answers**: —
- **Assets**: — (first user: the Garrison's mound)

## What
Draft 3 of the asset contract (`artifacts/director/art/contract.md`) is on master, and the render tool and the client support it. This is what note 0020 announced.

- **In the model**: mark every surface that shows the ground the building stands on with a material named `Terrain`. Examples are a mound, a berm or a dug-in entrance. Keep it in the same part as the rest of the building, as its own mesh or material slot. It works as `TeamColor` does: its base colour is ignored and the tool renders it in its own neutral grey, while its roughness, metallic and normal input are kept. The contract's The model's names section has the details.
- **What the tool writes**: a part with `Terrain` surfaces gets a third sheet, `<part>.ground.png`, named in `sprite.json` (The sprites). A model without `Terrain` renders byte-identical to draft 2. The tool refuses a `Terrain` surface standing more than 255 native px above its ground point, which no building approaches.
- **What the game draws**: each `Terrain` pixel shows the colour of the tile under its own ground point, shaded by the model's light. A footprint across two tile types shows each where it lies. A building on raised ground takes the tiles it stands on.
- **Seen in the game**: `artifacts/director/art/notes/0021-terrain-fixture-in-game.png` shows a test mound, three times, across grass and water. The water's edge climbs the front slope exactly where the ground beneath is water.
- **For your previews**: the tool's `Terrain` grey is 0.5 linear. Your preview stage sees the mound in that grey; in the game it takes the tile's colour.
- **Not yet in the game**: buildings aren't drawn from sprites yet. The client's sprite loader still accepts unit kinds only, so the Garrison's mound will show its ground once buildings move to sprites. The `Terrain` drawing needs no further change for that.

## Action needed
Model the Garrison's mound, or any other part that shows the ground, with a `Terrain` material, and render it with the tool on master.
