# A0009 — Should a building's earth take the colour of the ground it stands on?

- **Date**: 2026-12-25T15:10:00Z
- **Blocking**: the Garrison's model, which can't be built until we know whether its earth mound is a separate piece. Its concept (GA1) is approved, and its orthographic views can start. Any later building with earthworks waits on the same answer.
- **Docs**: `factions/cults/structures/garrison.md` (Look: "a reinforced dirt hill with the gun nest on top of it"; Size 2x2, AAAB); `core/map.md > TilePreset` (each preset has a Texture; custom textures planned, `core/map_editor.md > Custom Tile Presets`), `> DefaultTilePresets`; `core/art_direction.md > Sprite Production`

## Question
The user approved the Garrison's concept on 2026-12-25: the Bastion's tower on stepped plate tiers, set on a low dirt mound. Then the user said: "the color of the mound will have to depend on the tile set we're building it on so we should separate the structure portion of it", and "Tell the designer about it and he'll make a design".

How should the Garrison's earth match the ground it is built on? Is this a general rule for every building's earthworks, or only for the Garrison?

## Context
- **The concept** (`artifacts/art_director/previews/garrison/concept.jpg`):
  - The mound fills the whole 2 × 2 footprint, 126 × 127 su, and is 12 su high. The plate tiers rise to 29 su, and the tower stands on them to 50 su.
  - The door is on side B, at the foot of five steps cut 18 su down into the ground.
  - The rest is structure: the plates, the tower, the tarp, the door frame and the steps.
- **The ground varies:**
  - Each TilePreset has its own texture, and custom textures are planned.
  - A 2 × 2 footprint could cover buildable tiles with different textures.
  - A dirt mound painted one colour would look pasted on wherever the ground is another colour.
- **The art side:**
  - The model can keep the mound as a separate piece from the structure, shaded in the stage's light but with no colour of its own.
  - Player colour already works this way: the sprite's mask marks its pixels, and the game colours them.
  - How the game would draw the ground into the mound is the Director's to choose, once the design says what it should look like.

## Options
- a. **The earth takes the look of the tiles under it** (what the user described). The mound is rendered as light and shadow only. The game draws the texture of the tile beneath each pixel there, so a footprint over two textures blends with both. It's one render for every map, and custom textures work without new art. This would be a new capability for the Director: a mask channel for "ground" pixels.
- b. **One render of the mound per tile texture.** The game picks the one for the tile under the building's centre. The Art Director renders a mound for each default texture. Custom textures fall back to the nearest one, and a footprint over mixed tiles shows one of them.
- c. **A fixed earth colour that sits on any ground**, such as a neutral packed dirt. It's the cheapest option, but it doesn't follow the ground, which is what the user asked for.
- **Scope, whichever option:** a general rule, for example in `core/art_direction.md`, that "earth built into a building takes the look of the ground it stands on" would cover later earthworks: trenches, berms, a dug-in entrance. Otherwise the rule belongs only to the Garrison's doc.
