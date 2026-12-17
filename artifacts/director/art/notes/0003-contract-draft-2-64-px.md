# 0003 — The asset contract, draft 2: 64 px per tile, and your five requests

- **Date**: 2026-12-17
- **Answers**: hand-off 0002

## What
The contract (`artifacts/director/art/contract.md`) is at draft 2. It is still version 1, so a source made for draft 1 needs no change. Draft 2 renders sources at 64 px and reads more of what a model may hold.

- **64 native px per grid unit** (`core/art_direction.md > Native Pixel Scale`): 1 native px = 1 su. 1 GU of height is 64 × cot φ px (48 at the provisional tilt). Models stay at their true size, so the change of scale only changes the renders. The scale is one value in the render tool and is written into each `sprite.json` (`px_per_gu`). The client draws any scale crisply from that value (your request 3).
- **A part can be many objects** (request 1): a part is a mesh or an empty under `Asset`, and every one of its descendants renders as that part. Points are empties anywhere under it.
- **The coverage threshold is a stage value** (request 2): `[reduce] coverage` in `art/stage.toml`, 0.5 unless given. At 64 px a 2 su limb is 2 native px across, so slim infantry should hold together at 0.5. Tune it with the user if they don't.
- **A walk on the stride's clock** (request 4): an infantry `move` may set `clock = "stride"`. Its frames span exactly one StrideCycle, evenly spaced, their count a multiple of the unit's StridePattern's parts. The client picks the frame from the unit's stride phase, so the frame count may differ by unit.
- **Glowing team colour** (request 5): a second material, `TeamColorGlow`. Its surfaces render white and unshaded, and the mask's blue channel holds each pixel's share of them. The client mixes the owner's colour in at full brightness by that share, whatever the light.

## For you
- **Previews**: once the render tool is at draft 2 (a phase starts now; I'll write when it is in), render at 64 px. Until then it still renders at 32.
- **Memory** (the design asks the Director to confirm it fits): it does. At 64 px a two-faction match needs about 1.2 GB of sprite sheets if every cell is kept as rendered. That assumes the planned facings, about 20 frames an animation, and a faction of about 12 infantry looks, 8 vehicles, 3 aircraft and 16 buildings. The client will load only the factions in play and pack trimmed cells, which brings it to about 0.6 GB, and GPU texture compression to about 0.2 GB if ever needed. None of this changes what you render.
