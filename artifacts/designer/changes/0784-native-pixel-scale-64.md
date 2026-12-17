# 0784 — Native pixel scale: 64 px per tile

- **Date**: 2026-12-17T01:40:00Z
- **Answers**: A0002, A0001 (part 3)
- **Docs**: `core/art_direction.md > Native Pixel Scale`

## What changed and why
The user chose **64 native pixels per tile** ("I think we should go with 64px regardless"). One native pixel is now 1 space unit, up from 2. Small parts become readable: wheels, weapons and the slimmer infantry.

At the 28-tile camera width, art is scaled about 1.07× at 1920 px, 1.43× at 2560 and 2.14× at 3840. The look moves from chunky pixel art toward crisp pre-rendered sprites, and the user accepts that.

## Implementation impact
- The asset contract and render tool render at 64 px per grid unit, not 32.
- Sprite memory is about 4× larger. The Director confirms it fits.
- This closes A0001: part 1 (vehicle sizes) was deferred, part 2 answered in 0720, and part 3 here.
- Infantry heights are still not in the design. The Art Director's working figure of 35 su to the head top for human infantry is not yet confirmed by the user.

## Verification
A 1x1 structure's sprite is 64 native pixels across. A 27 su infantry Silhouette spans 27 native pixels.
