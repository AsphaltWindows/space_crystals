# Style Guide

The detailed look of Space Crystals, consistent with `artifacts/designer/design/core/art_direction.md` (2.5D pixel art pre-rendered from 3D, square grid in a 3/4 view, 32 native px per tile, 16 infantry and 32 vehicle facings). Only what the user has approved is binding; everything marked *provisional* is a working assumption.

## Global

### Camera and projection (provisional)
- Oblique 3/4 view matching the client: the ground maps 1:1 (a tile is a 64x64 square of native pixels: the user's choice, 2026-12-16, A0002; it was 32x32), height is drawn up the screen at **0.75 px per px** (an orthographic camera at elevation 53.13° with 1.25:1 pixel aspect). The tilt is to be settled with the user.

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
- **0003 Detail for 64 px** (2026-12-15): `art/studies/0003_detail/`. A detail layer (windows, lights, flares, steps, seams, bed rails, antenna) on the GDO Raptor's three looks, at 32 to 96 px per tile. Status: rendered, not shown yet.
- **0004 Tone concepts** (2026-12-15): `art/studies/0004_tone/`. The Raptor block-out painted over in three tones (A bright and playful, B darker with a touch of caricature, C grounded) with two Gemini image models, each also shrunk to game size. Round 2: the corporate white Raptor painted clean (1), in the field (2) and dark (3). Round 3: an advanced military version in gunmetal grey (1), desert tan (2) and slate green-grey (3). Round 4: the round 3 pick (gunmetal grey, Nano Banana 2) with four wheel sizes, from current to extreme. Status: shown to the user (https://claude.ai/artifact/GK37acJhtQZKMnreyq3sSQ).
- **0005 Infantry concepts** (2026-12-16): `art/studies/0005_infantry/`. Clay block-outs of each faction's basic infantry plus the GDO Rocketman (one tile at 1024 px, facing 315°), painted over by both Gemini models, with a game-size line-up. Round 1 shown to the user: https://claude.ai/artifact/Gs6Kou5mPXMiND9ddMGKMN
  - Round 2, GDO only (2026-12-16): the user found round 1 too thick and asked for thinner, a little more realistic figures, one faction at a time. `figures_r2.py`: a slim, athletic adult about 7 heads tall with real limb thickness and gear at its real size; the Rocketman slimmer still (no armour). Height ladder for the Peacekeeper at 28, 35 and 42 su; the four GDO infantry at 35 su. Prompts in `prompts_r2/`.
