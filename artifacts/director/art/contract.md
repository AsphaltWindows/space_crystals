# The asset contract

- **Version**: 1 (draft 4, 2026-12-25; draft 3, 2026-12-25; draft 2, 2026-12-16; draft 1, 2026-12-15). An asset declares the version it was made for (`contract = 1`); the render tool refuses any other. Draft 2 changes no source made for draft 1: it renders them at 64 px and reads more of what a model may hold. Draft 3 changes no source made for draft 2: it adds the `Terrain` material and the ground layer it writes, and renders a model without `Terrain` exactly as before. Draft 4 changes no source made for draft 3: it adds the drawing layers (`[layers.<part>]` in `asset.toml`) and what the tool writes for them, renders a model without them exactly as before, and sizes every canvas by what the render shows, also where the viewport alone hides it.
- **Design**: `core/art_direction.md` (projection, sprite production, native pixel scale, building orientations, unit facings, elevation display), `core/scale.md`.
- **Who**: the Art Director makes the sources and the stage's look values; the Director owns this contract, the render tool, the sprites it writes and the client that draws them. A change to this file is announced in a note (`artifacts/director/art/notes/`).

## Folders

| What | Where | Writer |
|---|---|---|
| An asset's sources | `art/assets/<kind>/`: `asset.toml`, and `model.py` or `model.blend` | Art Director |
| The stage's look values | `art/stage.toml` | Art Director |
| The render tool | `tools/render/` | Director |
| The sprites | `crates/game/assets/sprites/<kind>/`: `<part>.png`, `<part>.mask.png`, `sprite.json` | the render tool (the Director commits them) |

`<kind>` is the sim's `ObjectKind` in snake case (`AssaultBike` is `assault_bike`). The tool runs as `blender -b --factory-startup --python tools/render/render.py -- art/assets/<kind> crates/game/assets/sprites/<kind>` and refuses any Blender but 5.3.1. The sprites are committed, so building the game never needs Blender.

## Space

- **Scale**: 1 Blender unit = 1 grid unit = 64 su = 64 native px, so 1 native px = 1 su (`core/art_direction.md > Native Pixel Scale`; 32 px until 2026-12-16), the same in all three axes: a model is built at its true size, so a change of scale changes the renders, never the models.
- **Axes**: +X east, +Y north, +Z up; the ground at z = 0. The sim's +y points south, so a sim offset `(x, y)` su is Blender `(x / 64, −y / 64)`.
- **Origin**: a unit's at its centre on the ground (where the sim holds its position); a building's at its footprint's centre on the ground, the footprint laid out as its def gives it in the default orientation (rotation 0, unflipped: the width along +X, the height along −Y).
- **Front**: +X. A unit at sim heading θ (0 east, growing clockwise on screen) is drawn from the model turned by −θ about Z.

## The stage

- **Camera**: orthographic, looking north and down at the elevation φ in `art/stage.toml` (the tilt, still being settled; provisional atan(4/3) = 53.13°). In a native sprite, 1 GU east is 64 px right, 1 GU north on the ground is 64 px up (the ground draws 1:1, as the client draws the map), and 1 GU of height is 64 × cot φ px up (48 px at the provisional tilt).
- **Terrain levels**: the client lifts ground one level higher by `HEIGHT_OFFSET_PER_LEVEL` (0.25 GU, a placeholder: `core/art_direction.md > Elevation Display`), so one level is 0.25 / cot φ model units high (1/3 GU at the provisional tilt). The two are fixed together.
- **Light and render**: one sun, an ambient, the engine and its samples, all in `art/stage.toml`; the tool uses no other light. Every image is rendered at 4× and reduced to native (below).

```toml
phi_deg = 53.130102      # the camera's elevation (the tilt)
engine = "CYCLES"         # the only engine the tool takes
samples = 48

[reduce]
coverage = 0.5           # the share of a native pixel's 4×4 block that makes it opaque; 0.5 unless given

[sun]
azimuth_deg = 215        # towards the light, from +X (east), counterclockwise seen from above
elevation_deg = 55
energy = 2.7
angle_deg = 3

[world]                  # the ambient
color = "#9aa7b8"        # sRGB
strength = 0.5
```

## Parts, facings and orientations

- **The model**: `model.py` runs in an empty scene with the asset's folder and `art/` on `sys.path`, and must leave an object named `Asset`; from `model.blend`, the tool appends the object `Asset` with its children.
- **Parts**: each part is a child of `Asset`, named as `asset.toml` lists it (`body`; a turreted vehicle's `hull` and `turret`): a mesh or an empty, with any number of descendants, all of them rendered as that part (a figure built from dozens of primitives is one part). What the viewport alone hides is rendered all the same (an object or a collection hidden in the viewport, a modifier shown in the render only), and the canvas is sized to hold it. Each part is rendered alone, the others hidden from the camera, at its true height, with its own ground origin at the world origin: a body's or hull's is the unit's origin, a turret's the ground point under the hull's `turret_pivot` (it turns about the vertical through that point). So every part's anchor is its own ground origin. A turreted vehicle's two parts shade each other all the same: the `hull` is rendered with the `turret` present as a shadow caster the camera doesn't see, straight ahead on the hull (at 0°), and the `turret` with the `hull` present the same way. A caster darkens the rendered part's own surfaces only: each part's ground shadow (the mask's green) stays its own, since the turret turns in the game. Every other part (a `body`, a `pool`) is rendered with no casters. A turret that turns all the way round may give itself a `turret_caster` (below). A turret that turns through a limited arc and that the hull partly hides at some facings (set low between raised parts of the hull) sets `turret_holdout = true` in `asset.toml`: the `turret` is then rendered with the whole `hull` present at 0° as a holdout as well as a caster, so that where the hull is in front of it the turret's pixels are transparent (in the sheet and the mask's red and blue) and the hull, drawn below the turret, shows there. The hull shades the turret the same with the flag as without it, and the turret's ground shadow (the mask's green), its canvas and points and the `hull`'s own render don't change. The tool refuses `turret_holdout` on an asset whose `parts` lack a `hull` or a `turret`.
- **Unit facings** (`core/art_direction.md > Unit Facings`): an infantry part 16, a vehicle's, an aircraft's and every turret 32. The part named `turret` is the turret, whatever the class. Facing `i` of `N` is sim heading `i × 360° / N`; the client draws the facing nearest the sim's heading. A turret with a limited arc about its hull (the Lancer's ±15°) draws the hull's drawn facing plus its angle to the hull rounded to a facing, so it keeps its true angle to the drawn hull within half a facing; a turret that turns all the way round draws the facing nearest its own heading. Each facing is rendered, never mirrored.
- **Building orientations** (`core/art_direction.md > Building Orientations`): one render per distinct orientation of the building's symmetry type, its flips from the mirrored model. The eight orientations, in the sim's order (`Orientation::ALL`, offsets in sim axes): identity, 90° clockwise, 180°, 270°, mirrored east-west, then the three rotations of that mirror. Two orientations are one render when they put the same side letters on the same sides (`core/entities.md > Structure Type`); `sprite.json` maps each of the eight to its row.

## The model's names

- `TeamColor`: the material of every surface the owner's colour shows on, shaded by the light. Its base colour is ignored (the tool sets its own); its roughness, its metallic and its normal input (a Bump or Normal Map node wired into the Principled BSDF's Normal, whatever feeds it: an image, or a noise or wave texture in object or generated coordinates) are kept.
- `TeamColorGlow`: the material of every surface the owner's colour shows on as light (a visor, light strips): drawn in the owner's colour as it is, unshaded, whatever the light. Its settings are ignored.
- `Terrain`: the material of every surface that shows the ground the building stands on (`core/art_direction.md > Parts that inherit the terrain`): a mound, a berm, a dug-in entrance, in the same part as the rest of the building, as its own mesh or material slot. It works as `TeamColor` does: its base colour is ignored (the tool renders it in its own neutral grey, so its pixels hold the shading only), and its roughness, its metallic and its normal input are kept. The client draws into it the colour of the tile beneath each of its points, shaded by that grey, so a footprint over two tile types shows each where it lies. A part with `Terrain` surfaces gets a ground layer (The sprites).
- **Points**: empties anywhere under a part (among its descendants): `turret_pivot` (on the hull: where the turret part's origin sits), `muzzle`, `muzzle.001`, … (where shots start), and any other the client comes to need. A part with several muzzles fires each shot from one of them, numbered from 0 in name order and picked by a hash of the unit and the tick the shot is fired, each equally likely (the same in a replay). An empty whose name begins with `_` is ignored.
- `turret_caster`: an optional mesh among the `turret` part's descendants, a solid of revolution about the vertical through the pivot, roughly the turret's body without its barrels. When the `turret` part has one, the `hull` is rendered with `turret_caster` alone as its shadow caster (the rest of the turret absent), so a turret that turns all the way round (the Twister's, the Seeker's, the Warden's) leaves no streak of barrels pointing ahead on the deck. It shows nowhere else: the camera never sees it, it casts on no other render, and it counts in no part's bounds, canvas or points; the turret's own render is as without it. A model without one keeps the whole turret as the hull's caster at 0°.
- **Drawing layers** (`core/art_direction.md > Drawn Size`): a part that reaches past the Silhouette may be drawn in a layer of its own, declared in `asset.toml` (`[layers.<part>]`, below). The part is drawn in it in every animation, or only in those its `animations` list names (variants named as `asset.toml` names them: `fire` doesn't include `fire.001`); in the others it keeps the plain order, by its unit's ground y. `raised`: a barrel raised above about 30° (the Twister's anti-air barrels, the deployed Artillery Rig's gun, raised in its deployed animations only), drawn over every ground unit and building, under the air units; raised parts sort among themselves by their units' ground y, and a tie by the units' ids, so two crossing barrels keep their order. A click on its pixels outside every Silhouette picks its unit (`systems/controls/selection.md > What a click picks`); shots and muzzle flashes leave from its `muzzle` points as drawn. `ground`: a part lying on the ground (the Subterranean Transport's lowered rear ramp), drawn under every ground unit and building, over the terrain and the shadows, and sorted among such parts as the raised ones are. A layered part is a part of its own (the Transport's `ramp` below its `body`, the Rig's `turret`), so the rest of the unit keeps the plain order. It still collides with nothing and counts in no Silhouette. The tool refuses a layer other than these two, a part not in `parts` and an animation not in `[animations]`.
- **Animations**: frame ranges of the Blender timeline, named in `asset.toml`, played at `fps` (8 unless given) and looping unless `loop = false` (as `fire` and `death` would set). `idle` is required; `move`, `fire` and `death` are drawn once the client knows them, and others are rendered and kept until it does. Every animation is rendered at every facing or orientation.
- **A walk on the stride's clock** (`systems/units.md > StrideMovement`: the walk is drawn in step with the stride): an infantry `move` animation may set `clock = "stride"`. Its frames then span exactly one StrideCycle, evenly spaced, their count a multiple of the unit's StridePattern's parts, and the client picks the frame from the unit's stride phase, not by `fps` (which it then ignores). The frame count may differ by unit, as their strides do. A stride's animation always loops (the tool refuses `loop = false` with it). The render tool can't know a unit's StridePattern, so the client checks the multiple when it loads the sheet, and refuses one that breaks it, naming the asset.
- **An attack on the attack's clock** (`systems/combat.md`: an attack is Aim, Firing and Cooldown): a `fire` animation may set `clock = "attack"` and `release = n`, its frame (counted from 0 within the animation) that shows the cut, the shot or the recoil. The client starts it when Aim begins and spreads its frames over the attack's own phases: those before `release` evenly over Aim, `release` at the first tick of Firing, the rest evenly over Firing and Cooldown, so the clip lasts exactly Aim + Firing + Cooldown whatever the unit's numbers (`fps` is then ignored, and `loop` must be false). An attack that ends early (its target gone, a new order) drops the clip at once for the unit's `idle` or `move`. Without `clock = "attack"`, `fire` plays at `fps` from the first tick of Firing.
- **A death held on the ground**: `death` plays once at `fps` from the tick the unit dies, then the client holds its last frame for `hold` seconds (`[animations.death] hold = 3.0`; 0 unless given) and removes the body; a body never blocks or counts, as the sim has removed the unit. From the first frame of `death` until its removal, a ground unit's body draws in a band of its own: under every living ground unit and their selection rings, over the terrain, the structures and the map's resources; bodies sort among themselves by their ground y. A pool under the body is a part of its own, named `pool`, at the bottom of `parts`. The tool renders it for `death` and its variants only, so its sheets hold their columns alone, with the body's facings and frames. The client draws it from the first frame of `death` until the body's removal, at the body's anchor and frame, in a band of its own: under every body, and over the terrain, the structures and the map's resources. Pools sort among themselves by their ground y. An air unit's death is decided when one is briefed.
- **A form change on its own clock** (`factions/colonists/units/weapon_conversion.md`): the asset of the form changed **to** carries the change, as `convert` (`clock = "convert"`, `loop = false`): its first frame in the other form's pose, its last in its own. The sim gives the unit its new type at the press and its new form when the change ends, so the client plays `convert` while the unit converts, its frames spread evenly over the change's time (`fps` ignored). The reverse change is the other form's `convert`.
- **Variants of one animation**: an animation named after another with a `.001`, `.002`, … suffix (`[animations."fire.001"]`) is a variant of it: its own `frames`, and its own `release` for an attack, the base's `clock` and `loop`. Each time the client would start the base, it plays the base or one of its variants, each equally likely, picked by a hash of the unit and the tick the animation starts (the same in a replay). The client refuses a variant with no base, or with another `clock` or `loop`, naming the asset.

## `asset.toml`

```toml
contract = 1
class = "vehicle"            # infantry | vehicle | aircraft | building: sets the facings or orientations
parts = ["hull", "turret"]   # bottom to top
symmetry = "ABCD"            # buildings only: the def's SymmetryType
turret_holdout = true        # a limited-arc turret the hull partly hides (see Parts); false unless given

[layers.turret]              # a part's drawing layer (The model's names); the plain order unless given
layer = "raised"             # raised | ground
animations = ["deployed"]    # the animations it is drawn in that layer in; all of them unless given

[animations.idle]
frames = [1, 1]              # first and last timeline frame
[animations.move]
frames = [2, 9]
fps = 8
loop = true
```

## The sprites

For each part, two sheets with the same layout (three for a part with `Terrain` surfaces): a row per facing (facing 0 first) or per distinct orientation, a column per animation frame, the animations in `asset.toml`'s order. Every cell of a part is the same size, in even numbers of pixels, with the anchor (the projection of the part's ground origin) at the same pixel corner, which may lie outside the cell.

- `<part>.png` (RGBA, sRGB): a native pixel is opaque where at least the stage's `[reduce] coverage` of its 4×4 block is covered (0.5 unless given), its colour the average of the covered sub-pixels in linear light, as pixel art (no partial alpha). The `TeamColor` surfaces are rendered in a neutral grey, their shading only; the `TeamColorGlow` surfaces in white, unshaded.
- `<part>.mask.png` (RGBA, linear, with no colour profile or gamma chunk; alpha 255 where red, green or blue is set, else 0, and unread by the client): red, the share of the pixel's covered sub-pixels that are `TeamColor` (the client tints them with the owner's colour); blue, the share that are `TeamColorGlow` (the client takes the glow's white out of the pixel's colour, counts the red share within what remains, and mixes the owner's colour into it by the blue share, at full brightness and unshaded: a thin glow's edge mixes the owner's colour with what lies beside the glow); green, the ground shadow, set where at least a third of the block is in the object's shadow and the object doesn't cover it (the client draws a unit's part shadows as one: their union, darkened once as a flat translucent dark, so no ground is darker where two parts' shadows meet).
- `<part>.ground.png`, only for a part with `Terrain` surfaces (RGBA, linear, with no colour profile or gamma chunk; blue 0; alpha 255 where red is set, else 0, and unread by the client): red, the share of the pixel's covered sub-pixels that are `Terrain`, on opaque pixels; green, the screen lift from the pixel down to its ground point in native px, rounded (the mean height of its `Terrain` sub-pixels as screen lift; at most 255: the tool refuses a part whose `Terrain` stands higher). In the 3/4 view a raised surface's pixels stand above their ground point, so the client takes the ground from the tile under the pixel moved down by its lift, not from under the pixel, and from the tile the building stands on when it stands on raised ground. It multiplies that tile's colour by the pixel's grey shading over the `Terrain` grey (the grey under full light gives the tile's own colour) and mixes it in by the red share.
- `sprite.json`: the contract version, the stage's values it was rendered with, the `TeamColor` grey (`team_grey`) and, when a part has a ground layer, the `Terrain` grey (`terrain_grey`), and per part: the sheets (`ground` naming the ground layer, for a part that has one), the cell size, the anchor, the facings or the orientation map, each animation's first column, frame count, fps, loop and clock (`"time"` unless `"stride"`, `"attack"` or `"convert"`; with `release` for an attack and `hold` for `death`) and, in the animations in which the part is declared in a drawing layer, `layer` (`"raised"` or `"ground"`; absent in the others and for a part without a declaration), and per point, for every row and frame, `[dx, dy, h]`: the offset of the point's ground position from the anchor in native px (right, down) and its height as screen lift in native px. The client draws a turret at its hull's anchor plus the pivot's `(dx, dy)`, and a muzzle flash at `(dx, dy − h)`.

## Hand-off

An approved asset reaches the Director as a hand-off entry naming its folder and the commit. The Director renders it, checks it in the running game, and commits the sprites and any client support; a problem goes back as a note.
