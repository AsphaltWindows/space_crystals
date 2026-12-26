# Art Direction

Decided with the user 2026-11-23 (answering Director question Q0001). The game is **2.5D pixel art / sprites**, in the spirit of StarCraft 1 and Age of Empires 2 (user's reference).

## Projection
**Square tile grid** (not an isometric diamond grid). The map is laid out on the same axis-aligned square grid as the simulation (core/scale.md > GridUnit). Sprites are drawn in a **3/4 (top-down, tilted) view**: objects show their top and their camera-facing (south) side.

## Sprite Production
Sprites are **pre-rendered from 3D models**: each unit and building is modeled in 3D, then rendered from the fixed game camera angle into pixel-art sprites. This is what makes the orientation and facing counts below affordable: an extra orientation or facing is just another render of the same model, so all orientations stay consistent with each other.

## Native Pixel Scale
- **NativePixelsPerTile - 64** (1 native pixel = 1 space unit) (user, 2026-12-16: "I think we should go with 64px regardless"; A0001 part 3, A0002; was 32).
- **Why**: twice the art pixels along each side of a tile, so small parts read: wheels, weapons, and the slimmer, realistic infantry.
- **On screen**: the camera shows 28 grid units across (core/camera.md > Zoom), so native art is scaled about **1.07× at 1920 px wide, 1.43× at 2560 px, 2.14× at 3840 px**. At 1920 the pixels no longer show as chunky pixels, so the look moves **from pixel art toward crisp pre-rendered sprites**; the user accepted this ("regardless"). (The scaling method is a technical choice.)
- **Memory**: sprite memory is about 4× that of 32 px per tile; whether it fits is the Director's to confirm.


### High-resolution sprite set
(user, 2026-12-23; A0006, option a, the Art Director's recommendation; asked for after "it's not uncommon for people to play RTS game in 1440p and even 4k"; models are built to hold up at 4K, user, 2026-12-22)
- **Two sprite sets**, rendered from the same models:
  - **64 px per tile**: the **base** set, drawn at 1080p and below;
  - **128 px per tile**: the **high-resolution** set, drawn at 1440p and above (shrunk ×0.71 at 2560, ×1.07 at 3840).
- **Chosen by the window's size**; each player loads only the set for their screen (how and when it is chosen, and whether the memory and download fit, are the Director's).
- **Readability and sizes stay judged at 64 px** (the design's sizes are tuned to it, and small things are hardest to read there); the art pipeline approves every unit's renders and animations at all three screen sizes (1080p, 1440p, 4K).
- No 96 px set: the Art Director's test found it no better at 1440p than the 128 set shrunk.

## Drawn Size
(user, 2026-12-16; A0001 part 2, the Art Director's recommendation) How a unit's drawing relates to its Silhouette (the shape that collides and that range is measured to):
- **Vehicles**: the hull and the wheels or tracks **fill the Silhouette**; **thin parts** (barrels, antennas, launcher tubes) may **overhang it by up to 8 su**.
- **Infantry and aircraft** are drawn **inside** their Silhouettes, except thin parts, which may overhang by up to 8 su the same way (e.g. a Colonists tail: factions/colonists/overview.md > Look (species)).
- **Shadows** fall outside.
So what the player sees matches what collides and where range is measured from.
- **Raised barrels are exempt** (user, 2026-12-25; A0007 option a, the Art Director's recommendation): a barrel **raised above about 30°** (e.g. the Twister's anti-air barrels, the deployed Artillery Rig's gun) may reach out **as far as its look needs**, beyond the 8 su. Level barrels, stowed guns (a mobile Rig's), hulls, wheels and tracks keep to the rule above. Why: a raised barrel is high above the ground, so its overhang reads as **height, not footprint**; it doesn't sit where other units stand. **Gameplay is unchanged**: collision, pathing, range and area-damage overlap all use the Silhouette, never the drawing.
  - **Overlaps** (user, 2026-12-25): a raised barrel is **drawn over the ground units and buildings it passes above**, since it is higher than them (the plain ground-position drawing order would put a unit standing south of the vehicle in front of its barrel). **Barrels never collide or block**: two raised barrels may cross, even pass through each other visually, and nothing in gameplay reacts. Where two raised barrels cross, either may be drawn in front, but the order must be **consistent: no flickering** (the same two vehicles keep the same order from frame to frame, including two vehicles side by side at the same north–south position). How (e.g. drawing the turret part in its own order, or per-pixel depth from the 3D renders) is the Director's choice.
  - **Clicks** (user, 2026-12-25; Q0347 option C, "if it's not too much work, otherwise A is good"): a click on the part of a raised barrel **outside** its vehicle's Silhouette picks that vehicle (left-click selects it; right-click on an enemy's barrel attacks it) **only where no unit's or building's Silhouette is under the cursor**: the barrel never hides the units it is drawn over from a click. **Fallback**, if the Director finds this too costly: **A**, a click picks by Silhouette only (the barrel's overhang picks whatever is under it, or nothing). systems/controls/selection.md > What a click picks.

- **The Subterranean Transport's lowered rear ramp is exempt too** (user, 2026-12-25; A0010 option a): while it loads or unloads, the ramp lies on the ground about 23 su behind its Silhouette; it is drawn under the units walking over it and collides with nothing (factions/syndicate/units/subterranean_transport.md > Look).
- **The Skyhauler's lowered rear ramp is exempt the same way** (user, 2026-12-26): landed on open ground to load or unload units, the ramp lies on the ground behind its Silhouette, as far as its look needs; it is drawn under the units walking or driving over it and collides with nothing (factions/gdo/units/skyhauler.md > Look). It is never lowered on a Supply Tower or Supply Delivery Station, since a Skyhauler never carries units and Supplies together.
- **A vehicle slung under a Skyhauler is exempt too** (user, 2026-12-26): a carried **Prospector or Artillery Rig** is drawn underneath the Skyhauler, as large as it is, reaching past the Skyhauler's 120 × 120 Silhouette. It is drawn only and collides with nothing (designer reading: factions/gdo/units/skyhauler.md > Look).

## Parts that inherit the terrain
(user, 2026-12-25; A0009 option a, as a general rule) **Some parts of a building may borrow, or inherit, the texture and colour of the terrain tiles it stands on.** Mainly for the **Cults**, whose buildings are partly dug from or heaped up out of the land (e.g. the Garrison's dirt mound), maybe for some others later: earthworks such as mounds, berms, trenches, a dug-in entrance.
- **What it looks like**: such a part shows **the ground it stands on**: the texture and colour of the **tile beneath each point of it**, lit and shaded by the part's own shape. A footprint over two different tiles blends with both; on a custom tile texture (core/map_editor.md > Custom Tile Presets) it takes that texture, with no new art.
- **How it is made**: the model marks the inheriting parts separately from the structure; they are rendered as **light and shade only**, with no colour of their own (as player colour is marked by a mask: Sprite Production). How the game draws the ground into them is the Director's choice.
- **Which parts**: each building's Look says which of its parts inherit the terrain. First: the **Garrison's mound** (factions/cults/structures/garrison.md > Look).

## Building Orientations
All placement orientations stay available to the player (core/entities.md > Structure Type: 4 rotations × flip, up to 8 for ABCD). Because sprites are rendered from 3D models, **each distinct orientation gets its own render**. A flip is rendered from the mirrored model, so lighting stays correct, and no orientation is restricted for art reasons.

Distinct orientations per SymmetryType (= number of renders needed): AAAA 1, ABAB 2, AABB 4, AAAB 4, ABAC 4, AABC 8, ABCD 8.

## Unit Facings
A unit's facing is continuous in the simulation (turn rates, directional armor). Sprite facings only decide how smooth turning looks and have no gameplay effect.
- **Infantry: 16 facings.**
- **Vehicles, turrets and aircraft: 32 facings.** They turn slowly and visibly, so turret tracking and wheeled turning arcs need finer steps.

Every animation (move, attack, death, etc.) is rendered at the unit's facing count. Rendering each facing directly (rather than mirroring) keeps lighting consistent. Mirroring may be used as an optimization only if it doesn't visibly break the lighting.

## Elevation Display
AoE2-like sloped terrain (user's reference), built on corner heights (core/map.md > Elevation):
- **Slopes** are drawn as tilted terrain and **shaded by the direction they face**: lighter facing the light, darker facing away. This is how hills read on screen.
- **Higher terrain is drawn shifted up the screen** in proportion to its height. Units and structures are drawn at the terrain height of their position, so a unit climbing a hill visibly rises.
- **Cliffs** (non-Traversible tiles spanning a large height difference) are drawn as cliff faces.
- Vertical screen offset per height level: TBD (art tuning).
