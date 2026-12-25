# The art pipeline

Read this when you run or change the render tool (`tools/render/`), or read the sprites and `sprite.json` it writes.

## The art pipeline

The render tool turns an asset's 3D model into the game's pixel-art sprite sheets, by the asset contract
(`artifacts/director/art/contract.md`; who writes what: `artifacts/director/art/contract.md > Folders`). The design it
serves is `core/art_direction.md > Sprite Production`, `core/art_direction.md > Native Pixel Scale`,
`core/art_direction.md > Unit Facings` and `core/art_direction.md > Building Orientations`. It is a Python script run
inside headless Blender 5.3.1, using only Blender's bundled Python and numpy; the game never needs Blender, since the
sprites are committed.

### Running the tool

```sh
blender -b --factory-startup --python tools/render/render.py -- <asset dir> <out dir> \
    [--stage <toml>] [--facings N] [--samples N] [--threads N]
```

- `<asset dir>`: `asset.toml` and exactly one of `model.py` and `model.blend`
  (`artifacts/director/art/contract.md > asset.toml`, `artifacts/director/art/contract.md > Parts, facings and
  orientations`). An asset of the game is `art/assets/<kind>`.
- `<out dir>`: where the sheets and `sprite.json` go; for the game, `crates/game/assets/sprites/<kind>`. It is created
  if missing; files of the same names are overwritten, others left alone.
- `--stage`: the stage's look values (`artifacts/director/art/contract.md > The stage`); default `art/stage.toml`.
- `--facings N`: N facings for every turning part (a unit's parts and any `turret`) instead of the class's count.
  Building orientations are unaffected. For tests and previews only.
- `--samples N`: Cycles samples per pixel instead of the stage's. For tests and previews only; the value used is the
  one `sprite.json` records.
- `--threads N`: render threads (default: all cores).

The tool prints one line per part (its rows, columns and canvas) and `render.py: wrote <out dir>`. On any refusal it
prints `render.py: error: <what is wrong>` and Blender exits 1; any other error prints its traceback and also exits 1
(Blender itself would exit 0 after a failing script). It refuses: any Blender but 5.3.1 (`render.check_blender`); a
missing stage or one with a missing or invalid value, or an engine other than `CYCLES`; an `asset.toml` with a
`contract` other than 1, an unknown `class`, a building without a known `symmetry` (or a `symmetry` on a non-building),
no `idle` animation, a bad frame range, a `clock` other than `"time"` or `"stride"`, `clock = "stride"` on anything
but an infantry's `move` or with `loop = false`, a `[layers.<part>]` table naming a part not in `parts`, a layer
other than `raised` or `ground`, an animation not in `[animations]` or another key, or not exactly one model
file; a model leaving no object named
`Asset`; a listed part that is not a child of `Asset`; a `turret` part without an empty `turret_pivot` under another
part; a part with no geometry; and a part whose render reaches its canvas's edge.

A full render of a vehicle (32 facings for the hull and for the turret) at the stage's 48 samples is slow (one facing of
the test tank, two parts of three frames, took 46 s on 2 threads of a busy machine, so its 32 facings about 25 minutes):
use `--facings` and `--samples` for previews.

### The outputs

Per part named in `asset.toml`, in its order (`artifacts/director/art/contract.md > The sprites`):

- `<part>.png`: the colour sheet, 8-bit RGBA with an `sRGB` chunk, each pixel fully opaque or fully transparent.
- `<part>.mask.png`: the mask sheet, 8-bit RGBA, linear (no colour chunk): red the team share (`TeamColor`), green
  255 for the ground shadow, blue the glow share (`TeamColorGlow`), alpha 255 where red, green or blue is above 0 and
  0 elsewhere.

Both sheets of a part have the same layout: `rows × columns` cells of `cell` pixels each, row `r` and column `c` at
`(c × cell[0], r × cell[1])` from the top left. A row is a facing (facing 0, east, first) or a distinct building
orientation; a column is one timeline frame, the animations one after another in `asset.toml`'s order.

And one `sprite.json` for the asset.

### sprite.json

The top level:

| Key | Type | Meaning |
|---|---|---|
| `contract` | int | The asset contract's version the sprites follow (1). |
| `kind` | string | The asset folder's name (the sim's `ObjectKind` in snake case). |
| `class` | string | `infantry`, `vehicle`, `aircraft` or `building`, from `asset.toml`. |
| `symmetry` | string | Buildings only: the def's `SymmetryType` (`AAAA` … `ABCD`). |
| `blender` | string | The Blender version that rendered it. |
| `stage` | object | The stage values used: `phi_deg` (the camera's elevation, degrees), `engine`, `samples` (after `--samples`), `sun` (`azimuth_deg` towards the light from east, counterclockwise seen from above; `elevation_deg`; `energy`; `angle_deg`), `world` (`color`, sRGB hex; `strength`) and `reduce` (`coverage`: the share of a native pixel's 4×4 block that makes it opaque, 0.5 unless the stage gives it; the sharpen step's keys, those the stage gives). |
| `team_grey` | float | The linear grey `TeamColor` surfaces were rendered in. |
| `px_per_gu` | int | Native px per grid unit east, and north on the ground: 64 (1 native px = 1 su). |
| `height_px_per_gu` | float | Native px of screen lift per grid unit of height: 64 × cot φ (48 at the provisional tilt). |
| `parts` | array | One entry per part, in `asset.toml`'s order (bottom to top). |

A part's entry:

| Key | Type | Meaning |
|---|---|---|
| `name` | string | The part's name (`body`, `hull`, `turret`). |
| `sheet`, `mask` | string | The sheets' file names, beside `sprite.json`. |
| `cell` | [int, int] | A cell's width and height, native px (both even). |
| `anchor` | [int, int] | The pixel corner, from a cell's top left (x right, y down, native px), where the part's ground origin projects. The same in every cell; it may lie outside the cell. |
| `rows`, `columns` | int | The sheets' rows and columns of cells. |
| `facings` | int | Turning parts only: the number of facings, one row each; facing `i` is sim heading `i × 360° / facings`. |
| `orientations` | [int; 8] | Buildings' parts but a `turret` only: the row of each of the sim's eight orientations, in `Orientation::ALL`'s order. |
| `animations` | array | Per animation, in `asset.toml`'s order: `name`; `column`, its first column; `frames`, its column count; `fps`; `loop` (bool); `clock`, `"time"` (played at `fps`) or `"stride"` (an infantry's `move` only, always looping: the client picks the frame from the unit's stride phase, `artifacts/director/art/contract.md > The model's names`). |
| `points` | object | Per point (an empty under the part whose name doesn't begin with `_`), by name: `[row][column] → [dx, dy, h]`. `dx`, `dy`: the offset of the point's ground position (straight below it) from the anchor, native px, right and down. `h`: its height as screen lift, native px. Rounded to 3 places. `{}` when the part has none. |

An animation's entry also holds `layer`, `"raised"` or `"ground"`, when `asset.toml`'s `[layers.<part>]` draws the
part in that drawing layer in that animation (`artifacts/director/art/contract.md > The model's names`).

The client draws a turret's anchor at its hull's anchor plus the hull's `turret_pivot` `(dx, dy)` for the hull's row
and column, and a muzzle flash at the muzzle's `(dx, dy − h)` from the turret's anchor
(`artifacts/director/art/contract.md > The sprites`).

### The rendering steps

`render.py` (`run`, `render_part`) and the modules of `tools/render/render_tool/`:

1. **Checks** (`config.py`): the Blender version, the arguments, the stage, the asset (the refusals above).
2. **The model** (`scene.py`, `load_model`): Blender's factory scene emptied; `model.py` run with the asset's folder and
   `art/` on `sys.path`, or the object `Asset` and its children appended from `model.blend`. The parts and the turret
   pivot are checked (`check_parts`).
3. **The stage** (`scene.Stage`): Cycles on the CPU at the stage's samples, no denoising or adaptive sampling, seed 0
   (the same input renders the same pixels), a transparent film and the Standard view transform. An orthographic
   camera looks north and down at φ, with a pixel aspect of 1 / sin φ so that the ground draws 1:1
   (`artifacts/director/art/contract.md > The stage`). The sun and the world's ambient come from the stage. A shadow
   catcher plane lies on the ground. An empty `_sc_rig` parents `Asset` and carries each cell's transform, a
   reflection allowed. Every material gets two AOV outputs, `sc_team` (1 in `TeamColor`) and `sc_glow` (1 in
   `TeamColorGlow`), both 0 elsewhere (`prepare_materials`); `TeamColor`'s base colour is set to `team_grey`, and
   `TeamColorGlow`'s surface replaced by a white emission of strength 1 to camera rays and black to every other ray,
   lighting nothing (`glow_surface`), so it draws white and unshaded.
4. **Rows and columns** (`layout.py`): a turning part's facings turn the model by −heading about +Z; a building part's
   rows are the distinct orientations of its symmetry (two orientations share a row when they put the same side
   letters on the same sides), each rendered with the representative's matrix in Blender's axes. A `turret` turns
   about the ground point below the hull's `turret_pivot`, read at each frame.
5. **The canvas**: the corners of the part's bounding boxes, and their shadows on the ground along the sun, for every
   row and frame, projected, plus a 2 px margin; the anchor is the origin's projection, at a pixel corner.
6. **Two renders per cell**, at 4× (`Stage.render`): the colour pass (the world on, the ground hidden) giving the
   premultiplied colour, the coverage and the team and glow shares; and the shadow pass (the world off, no bounces,
   the part unseen by the camera but casting) giving the shadow catcher's alpha. Each is written to a multipart EXR
   and read back by `exr.py`. A turreted vehicle's two parts shade each other (`config.casters`;
   `artifacts/director/art/contract.md > Parts, facings and orientations`): in the colour pass of the `hull`, the
   `turret` is present as a shadow caster, where the model and the rig put it (on the hull's `turret_pivot`, straight
   ahead), and the `turret`'s colour pass has the `hull` present the same way, at the turret's facing. A caster is
   unseen by the camera and by the diffuse, glossy, transmission and volume rays, so it only blocks light on the
   part's own surfaces, and it is hidden from the shadow pass, so the part's ground shadow stays its own. A `body`
   or a `pool` has no casters.
7. **The reduction** (`reduce.py`, `reduce_cell`), per 4×4 block, by the rules of
   `artifacts/director/art/contract.md > The sprites`: opaque where the stage's `[reduce] coverage` of the block is
   covered (0.5 unless given), the colour averaged over the covered sub-pixels in linear light, the team and glow
   shares among them, the shadow at a third of the block where not opaque. After the block mean and before the
   8 bits, the crisper shrink (`reduce.crisp`) works on the colour of the opaque pixels, in sRGB: the luma is
   sharpened against its Gaussian blur among the opaque pixels only (`sharpen_sigma`, native px), by `sharpen_amount`
   of the difference where it brightens and `sharpen_dark` of it where it darkens; the colour is scaled by the luma's
   ratio, keeping its hue; then each channel below `floor_knee` (0-255) is eased up by up to `floor_lift`, so nothing
   is near-black. The five keys are the stage's `[reduce]` keys; with any of them absent the step is skipped and the
   output is as without it. The coverage, the masks, the shadow and the crop are unchanged.
8. **Cropping and writing** (`reduce.used_box`, `reduce.even_box`, `sheet.py`): every cell cut to the smallest box
   holding any set pixel of any cell, grown to an even width and height; the part refused if that box touches the
   canvas's edge. The cells packed into the two sheets, written as PNGs by the tool's own writer, and the part's entry
   added to `sprite.json`.

### Tests

```sh
blender -b --factory-startup --python tools/render/tests/run.py [-- <pattern>]
```

`tests/run.py` puts `tools/render` on `sys.path`, discovers every `tests/test_*.py` (or those matching `<pattern>`,
such as `test_pure.py`), runs them with unittest, and makes Blender exit 1 on any failure or error. The full run
takes about seven minutes on a busy machine (57 tests, 413 s); everything it writes goes under
`tools/render/tests/.out/` (ignored by git).

- `test_pure.py`, no rendering: the reduction's thresholds (the stage's coverage among them) and averages, the team
  and glow shares, the mask's alpha, the facings, the orientation classes of every symmetry type, the projection
  maths, the PNG round trip, the sheet packing, the stage (the coverage: 0.5 when absent, refused outside (0, 1];
  the sharpen keys), the sharpen step (skipped without its keys, the hand-off's reference as its oracle, the floor,
  a flat cell) and the
  `asset.toml` refusals (the clock's among them), the Blender version check, the casters (a `hull` and its `turret`
  each the other's, no other part).
- `test_render.py`, every render at 8 samples and 2 threads with `tests/stage.toml`:
  - **Projection**: `tests/assets/test_markers`, small cubes at known points, lands each where the contract's numbers
    put it, within a pixel: the origin on the anchor, 1 GU east 64 px right, 1 GU north 64 px up, 1 GU up
    64 × cot φ px up.
  - **Tank**: `tests/assets/test_tank` at 4 facings: the files, the sheet sizes `sprite.json` gives, the animations,
    the pivot's and the muzzle's `[dx, dy, h]` turning with the hull's and the turret's facing, the team share only
    within the stripe's projected box, the shadow on the side away from the sun, the mask's alpha. The tank rendered
    a second time with no casters (`config.casters` patched): with its turret as caster, the hull's deck is darker
    under the turret and in its shadow, by more than 0.2 of full brightness over more than 2000 pixels of every
    facing's three frames, and no part's alpha or ground shadow changes.
  - **Figure**: `tests/assets/test_figure` at 4 facings, an infantry whose one part is an empty holding boxes of
    distinct colours, the head under the torso and a muzzle under the gun, two levels down: each box's colour drawn,
    and only within its projected box; the muzzle's `[dx, dy, h]`; its `move` on the stride clock in `sprite.json`.
  - **Glow**: `tests/assets/test_glow` at facing 0, a `TeamColorGlow` strip over a `TeamColor` box's lit top and
    down its south face: every pixel of full glow share white in the colour sheet, with no team share; the mask's
    alpha where red, green or blue is set, all three present.
  - **Blend**: the tank saved to a `.blend` and rendered from there gives the same sheets and entries.
  - **Hut**: `tests/assets/test_hut` (symmetry `AAAB`, its door on the B side): 4 rows, the eight orientations mapped
    by where each puts the B side, and the door seen on that side in each row.
  - **Refusals**: each refusal through `run()`, and one refused asset through a Blender subprocess, which exits
    non-zero.

The test assets' models document the sizes and positions the tests rely on.

### In the client

`crate::sprites` (`crates/game/src/sprites.rs` and its modules) draws a ground unit by the tool's outputs.

- **The folder**: at startup the client reads `crates/game/assets/sprites/` (Bevy's asset folder), or the folder
  `--sprites <dir>` gives: a subfolder per kind, named in snake case (`raptor`), with its `sprite.json` and sheets. A
  kind keeps its placeholder shape when its folder has no `sprite.json`, or one it can't draw (another contract
  version, a missing sheet or a sheet of another size, parts other than a `body` or a `hull` and its `turret` besides
  parts in a drawing layer, a
  `clock` other than `"time"` or `"stride"`, a walk on the stride's clock that doesn't fit the kind's stride: below),
  which a warning names. The tests' folder is `crates/game/tests/fixtures/sprites/`, each kind at 4 facings at 64 px:
  the tool's `test_tank` rendered as a Raptor, and a Rifle Legionnaire rendered from
  `crates/game/tests/fixtures/sprite_sources/rifle_legionnaire/` (the tool's `test_figure`, its `move` 4 frames on
  the stride's clock); `crates/game/tests/fixtures/sprites_refused/` holds that walker with a `move` of 3 frames, which
  the client refuses; `crates/game/tests/fixtures/layers/` holds the tool's `test_rig` rendered as a Twister (its
  turret raised in `idle`) and `test_transport` as a Subterranean Transport (its `ramp` on the ground).
- **Which objects**: a ground unit of a kind with sprites, above ground (not burrowed nor lowered); structures, sites
  and aircraft keep their shapes. Its visual has no shape of its own and stays unturned; each part, and each part's
  shadow, is a child quad showing one cell (`SpritePart`), with no placeholder barrel and no facing tick.
- **The rows**: a part shows the row of the facing nearest its heading (`nearest_row`; `facings` above),
  between ticks interpolated as the placeholder bodies are; a `turret` the row of the turret's own facing, which
  turns on the hull's as the placeholder barrel's did. A turret with a limited arc (its unit's TurnAngle short of a
  full turn) shows the hull's row plus its angle to the hull rounded to a facing: (aim − heading) wrapped, divided by
  a facing's angle, rounded, added to the hull's drawn facing, so it keeps its true angle to the drawn hull within
  half a facing (`turret_row`; `artifacts/director/art/contract.md > Parts, facings and orientations`).
- **The anchors**: a part's quad has its anchor at the visual's origin, a turret's at its hull's `turret_pivot`
  `(dx, dy)` for the hull's row and column, in screen axes; the turret just above its hull.
- **Drawing layers** (`layer` in an animation's entry; `artifacts/director/art/contract.md > The model's names`):
  while its animation names one, a part leaves its visual's depth for a layer of its own (`coords::DrawLayer`):
  `raised` over every ground unit and structure and under the shroud's clouds, the smoke and the air units
  (`RaisedParts`), `ground` over the shadows and under every object (`GroundParts`). Each frame the parts of each
  layer are ranked back to front by their units' ground y, a tie by the unit's id, then by part (`draw::ranked`), and
  stand at their rank's z (`DrawLayer::ranked_z`, 0.001 z apart): the order of two parts on one ground y never
  depends on the camera or on their turrets, and the step stays far above `f32`'s precision on any map. Their
  shadows stay in the shadows' layer. A raised part's pixels outside every drawn box pick its unit on a click
  (`RaisedReaches`, below `selection::Selectables::at`); the client keeps the opacity of its colour sheet
  (`Opacity`) for that. A shot still leaves the muzzle as drawn (`muzzle_offset`).
- **The animations' clock** (each animation's `clock`, `sprite.json` above): on the time clock, the sim's ticks plus
  the render alpha, in seconds, so that a pause holds them and a fast replay speeds them; a moving unit plays `move`
  where its part has one, else `idle`. A looping animation starts at the unit's own phase (`phase_of`, from its id),
  so that a group's frames don't step together.
- **The stride's clock** (`systems/units.md > StrideMovement`): a `move` on it shows the frame of the unit's place in
  its stride cycle (`Mover::stride`, a share of the cycle from 0 up to 1), that share times its frame count, floored
  (`stride_frame`), so that its frames span the cycle evenly and the walk keeps step with the stride. Between ticks
  the share runs on from the tick before's as the unit's position is drawn, always onwards, round through the cycle's
  end (`StrideTrack`). The walk plays while the stride is under way, so its rhythm runs on through a blocked step; a
  unit standing, its stride back at 0, shows its `idle`. On load, the client refuses a walk on the stride's clock
  whose frame count isn't a multiple of the parts of the kind's StridePattern, and one for a kind that walks by no
  stride (`artifacts/director/art/contract.md > The model's names`).
- **The tint**: `rgb × mix(1, team / team_grey, red)`, the owner's colour linear, `red` the mask's share
  ("The outputs" above); the colour sheet is sRGB, the mask linear data.
- **The glow**: the mask's `blue`, the glow share (`TeamColorGlow`). The glow's own white is taken out of the pixel
  first: what lies beside the glow is `(rgb − blue × white) ÷ (1 − blue)`, its owner's share `red ÷ (1 − blue)`,
  tinted as above; that is mixed toward the owner's colour by `blue`: the owner's colour as it is, unshaded, whatever
  the light. A pixel only partly glow (a thin band's edge) so mixes the owner's colour with what lies beside the glow,
  not with the glow's white (`sprite.wesl`'s `part_colour`).
- **The edges**: the colour sheet's transparent pixels are made black on load (and the mask's red and blue cleared
  under them), so that a sample blended across a silhouette's edge is a premultiplied colour; the shader divides it
  and the shares by its alpha, so an edge never darkens nor takes a tint or glow from a pixel it doesn't cover.
- **The shadow**: the mask's green, drawn black at `look.sprite_shadow_alpha` (the Art Director's to tune) in the
  shadows' layer (`DrawLayer::Shadows`), under every unit and above the terrain. The layer darkens a pixel once,
  however many shadows cover it, a unit's parts' and different units' alike (`artifacts/director/art/contract.md >
  The sprites`): every shadow's fragment takes the layer's one depth, and the shadow's pipeline writes depth and
  draws only strictly in front of it (`SpriteMaterial`'s `specialize`), so the first shadow to reach a pixel takes it
  and every other is refused. Only a set texel (green at least one half) draws, whole, so a shadow's edge is as dark
  as its middle. No placeholder draws in that layer (an aircraft's shadow lies with the ground units' decals).
- **The muzzles** (`artifacts/director/art/contract.md > The model's names`): a shot from a unit drawn by its sprites
  leaves from a muzzle of the part that has them (`muzzle`, `muzzle.001`, …, numbered from 0 in name order), at that
  part's row and frame as its visual shows them: `(dx, dy − h)` native px from the part's anchor (`muzzle_offset`,
  `Muzzles`). The muzzle is picked by a plain integer mix of the unit's id and the tick the shot is fired (`mix`,
  `pick`), each equally likely, so a replay picks the same. Every shot that starts at its shooter's muzzle takes it:
  a tracer (a laser's too) and a projectile from their events, a homing missile from its launch, and a held beam from
  its last shot's tick (else its attack phase's first). A unit without muzzle points shoots from
  `combat_effects::draw::MUZZLE_LIFT` up.
- **The scaling** (`core/art_direction.md > Native Pixel Scale`): a native pixel is `SU_PER_GU / px_per_gu` su, and
  the camera's zoom scales it. The shader samples each native pixel whole, from its texel's centre, and blends two
  texels only within one screen pixel of their edge (`fwidth`), so the pixels stay crisp and evenly sized at any zoom.
