# 1099 — Parts of buildings may inherit the terrain's look (Garrison mound first)

- **Date**: 2026-12-25T14:55:00Z
- **Answers**: A0009
- **Docs**:
  - `core/art_direction.md > Parts that inherit the terrain` (new section)
  - `factions/cults/structures/garrison.md > Look` (new)

## What changed and why
The user wants a general concept for buildings: **some parts of a building may borrow, or inherit, the texture and colour of the terrain tiles it stands on**. This is mainly for the Cults, whose buildings are partly heaped up out of the land, and maybe for some others later. This is option a, as a general rule.
- **Look**: an inheriting part shows the ground it stands on, meaning the texture and colour of the tile beneath each point of it, lit and shaded by its own shape.
  - A footprint over two different tiles blends with both.
  - A custom tile texture works with no new art.
- **Production**: the model marks the inheriting parts separately from the structure, and they are rendered as light and shade only, like the player-colour mask.
- **Which parts**: each building's Look says which of its parts inherit the terrain.

**First user: the Garrison's dirt mound.** The Garrison also gets a Look section:
- a reinforced dirt hill with the gun nest on top (the user's words from the Bastion's lore);
- the approved concept: the tower on stepped plate tiers, on a low mound filling the footprint;
- the mound inherits the terrain, so it is modelled separately from the plates, tower, door and steps.

## Implementation impact
- **Director**: a new rendering capability. Building sprites carry a "ground" mask (like the player-colour mask), and the client draws the terrain tile beneath into the masked pixels, with the sprite's light and shade on top.
  - The method is your choice: for example a mask channel, sampling the tile texture at each pixel's ground position.
  - In the 3/4 view a raised part's pixels sit above their ground point, so the sampling should use the part's plan position. That is a technical detail for you.
- **Art Director**: the Garrison's mound is a separate, uncoloured part. Later buildings mark their earthworks the same way. This unblocks the Garrison's model.
- No gameplay change.

## Verification
- **Matching ground**: build a Garrison on plain ground. Its mound shows the plain texture and colour, shaded as a mound.
- **Other tiles**: built on another buildable tile type, the mound matches that tile instead.
- **Mixed footprint**: across two tile types, the mound shows each where it stands.
- **Structure keeps its own look**: the plates, tower, door and steps look the same everywhere.
