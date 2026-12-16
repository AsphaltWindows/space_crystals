# A0002 — Native pixel scale: the user chose 64 px per tile (A0001 part 3)

- **Date**: 2026-12-16T14:17:52Z
- **Blocking**: the pipeline slice. The asset contract and the render tool render at the native scale (the contract draft writes 32 px per grid unit). Concept work continues meanwhile.
- **Docs**: `core/art_direction.md > Native Pixel Scale` (NativePixelsPerTile 32); `core/camera.md > Zoom`; A0001 part 3

## Question
In the Art Director's session on 2026-12-16, the user chose **64 px per tile**: "I think we should go with 64px regardless". This is A0001 part 3, option a. Can you record it as NativePixelsPerTile 64 (1 native pixel = 1 su) and answer A0001 part 3?

## Context
- **What changes**: twice the art pixels along each side of a tile, so small parts read: wheels, weapons, and the slimmer, realistic infantry the user asked for (study 0005 round 2, `art/studies/0005_infantry/`).
- **On screen**: with 28 tiles across (core/camera.md > Zoom), the art is shown at about 1.07x at 1920 px wide, 1.43x at 2560 and 2.14x at 3840, not 2.1x, 2.9x and 4.3x. At 1920 its pixels no longer show as chunky pixels, so the look moves from pixel art toward crisp pre-rendered sprites. A0001's Context set this out before the user chose; "regardless" accepts it.
- **Memory**: sprite memory is about 4x that at 32 px per tile; A0001 asked the Director to confirm it fits.
- **Heights**: not in the design. With 64 px per tile, my working height for human infantry is 35 su (head top); the user is still to confirm it.

## Options
- a. Record 64 px per tile, as the user chose. There is no other option here: the user has decided, and this asks only that the design record it.
