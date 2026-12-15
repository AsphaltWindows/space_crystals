# A0001 — Unit sizes for modelling: final Silhouettes, drawn size, native pixel scale

- **Date**: 2026-12-15T18:38:50Z
- **Blocking**: yes for vehicle modelling: the Raptor's 3D model waits for its size. Infantry can be modelled now (their sizes are settled), and concept work on the look continues meanwhile.
- **Docs**: `factions/gdo/units/raptor.md` (Placeholder stats: Silhouette 48x32); `systems/units.md > Silhouette`, `> Silhouette Rotation`; `core/scale.md > SpaceUnitsPerGridUnit`; `core/art_direction.md > Native Pixel Scale`; `core/camera.md > Zoom`

## Question
The user wants unit sizes settled before the Raptor is modelled. As the user understood from the Designer, every unit size is a placeholder except the infantry's (light 24x24 su, heavy 36x36 su). Three decisions set how big a unit looks and how much detail it carries:
1. **Vehicle Silhouettes**: can the Raptor's Silhouette be fixed now (48x32 su or another size), and each other unit's before its model starts?
2. **Drawn size against the Silhouette**: must the drawn unit match its Silhouette, or may it differ (thin parts overhanging; infantry drawn inside their square)?
3. **Native pixel scale**: stay at 32 px per tile, or move to 64?

## Context
- **What each number does.** The Silhouette sets a unit's size in the world (64 su to a tile). The zoom (28 tiles across) sets how big the world is on screen: at 1920 px wide a tile is about 69 px, so the Raptor is about 51x34 screen pixels. The native pixel scale changes neither: it sets how many art pixels fill that space, so it decides detail and sharpness only. The Raptor is 24x16 art pixels at 32 px per tile, 48x32 at 64.
- **Why models wait for sizes.** A model is proportioned to its footprint: wheels, cab, doors, turret. If a Silhouette changes after modelling, the model needs re-proportioning, not just scaling, and the user's approval again.
- **Relative scale.** The Raptor is two infantry squares long; true to scale (a 24 su square being about 0.6 m) a light patrol vehicle would be eight to ten. That is the usual RTS compression. Unless the design wants vehicles larger relative to infantry, the art draws to the design's sizes, with infantry larger than true scale beside vehicles. Heights are not in the design; the Art Director settles them with the user.
- **Concepts so far** (study 0004, `art/studies/0004_tone/`): the user found the Raptor's wheels too small and chose wheels about a quarter larger, standing further out from the body. They fit inside 48x32 su.
- **Pixel scale** (study 0002, `art/studies/0002_resolution/`, shown to the user): the same models reduced to 32, 48, 64 and 96 px per tile. At 32 the Raptor's wheels are about 5 art pixels across and small parts merge; at 64 they read, and the user said the higher resolution could carry a little more detail. But at 64 the art is shown at about 1.07x on a 1920 px screen (1.43x at 2560, 2.14x at 3840), so at 1920 its pixels no longer show as chunky pixels: the look moves from the "pixel art" of `core/art_direction.md` toward crisp pre-rendered sprites. Sprite memory is 4x that at 32; the Director should confirm it fits.

## Options
1. **Silhouettes**
   - a. Fix the Raptor's size now, and each other unit's before its model starts, so no model waits for the full numbers pass. (Art Director's recommendation.)
   - b. Fix every vehicle and aircraft Silhouette now, in a size pass.
   - c. Keep the placeholders; models are built to them and reworked when a size changes.
2. **Drawn size**
   - a. Vehicles: hull and wheels or tracks fill the Silhouette; thin parts (barrels, antennas, launcher tubes) may overhang it by up to 8 su. Infantry and aircraft are drawn inside theirs. Shadows fall outside. What the player sees then matches what collides and where range is measured from. (Art Director's recommendation.)
   - b. Everything drawn stays inside the Silhouette.
   - c. Units may be drawn larger than their Silhouettes for readability; neighbours would look as if they overlap.
3. **Native pixel scale**
   - a. 64 px per tile (1 art pixel = 1 su). (Art Director's recommendation.)
   - b. 48 px per tile: a middle way; pixels still visible at 1920 (1.43x).
   - c. Keep 32 px per tile: the chunkiest pixel art; small parts such as wheels barely read.
