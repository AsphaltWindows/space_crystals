# Style Guide

The detailed look of Space Crystals, consistent with `artifacts/designer/design/core/art_direction.md` (2.5D pixel art pre-rendered from 3D, square grid in a 3/4 view, 32 native px per tile, 16 infantry and 32 vehicle facings). Only what the user has approved is binding; everything marked *provisional* is a working assumption.

## Global

### Camera and projection (provisional)
- Oblique 3/4 view matching the client: the ground maps 1:1 (a tile is a 32x32 square), height is drawn up the screen at **0.75 px per px** (an orthographic camera at elevation 53.13° with 1.25:1 pixel aspect). The tilt is to be settled with the user.

### Light (provisional)
- One sun from the **front-left** (azimuth 215°, elevation 55°): tops brightest, west and south faces lit, shadows fall to the back-right. A soft uniform ambient so shaded faces keep their colour.

### Sprite treatment (provisional)
- Hard alpha (no semi-transparent edge pixels), no outline, colours from the render averaged in linear light, a flat translucent shadow.

### Level of detail
- Units are small: infantry 12 to 18 native px across, vehicles 24 to 40. Identity comes from silhouette, value (light or dark), hue, glow and where team colour sits, not from detail.

### Team colour
- Rules per faction: below, once chosen. It must show from every facing.

## Factions

Study 0001 (2026-12-15) offers three directions per faction on its fast light vehicle; the user's picks will be recorded here.

### GDO
*Not chosen yet.*

### Syndicate
*Not chosen yet.*

### Cults
*Not chosen yet.*

### Colonists
*Not chosen yet.*

## Reference studies
- **0001 Faction identity** (2026-12-15): `art/studies/0001_faction_identity/`. Status: shown to the user.
- **0002 Native resolution** (2026-12-15): `art/studies/0002_resolution/`. Study 0001's block-outs reduced from one 192 px-per-tile render to 32, 48, 64 and 96 px per tile, shown at the same on-screen size. Asked by the user ("we may want to increase it"). Status: shown to the user.
