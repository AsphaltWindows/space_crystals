# The model kit: how infantry models are made

Every model is a Blender Python script: small, reviewable in git, re-run whenever the stage or the contract changes.
The asset contract (`artifacts/director/art/contract.md`) is binding; this page is how we meet it.

## The pieces

| Path | What |
|---|---|
| `art/kit/geo.py` | Shapes in space units (su) and materials. `Units(k)` converts base su to Blender units (1 BU = 1 grid unit = 64 su), scaled by `k` (the Colonists are modelled at the humans' 35 su and drawn ×1.1). `material`, `team_material` (the contract's `TeamColor`: player colour, shaded), `light_material` (a fixed-colour glow for every player that lights nothing: eyes, energy blades, muzzles), `ellipsoid`, `limb` (tapered cylinder), `rbox` (bevelled, tapered box), `tube` (a swept tube along a smooth curve: tails, blades, straps, cables), `empty`. Meshes are built where they stand at the rest pose, objects at the origin. |
| `art/kit/rig.py` | `Skeleton`: joints are empties named `_<joint>` (the render tool ignores names starting with `_`). `attach(obj, joint)` hangs a rest-pose mesh on a joint; `attach_posed(obj, joint)` hangs a mesh built in the posed world (weapons, built at the idle pose). Posing: `turn`, `move`, `set_world_rot`, two-bone `ik`; `key(frame)`. |
| `art/kit/biped.py` | The infantry skeleton, the idle stance and the run, shared by every infantry model: rest joints (`PELVIS`, `HIP`, `KNEE_Z`, `ANKLE_Z`, `SHOULDER`, `rest(side)`), `skeleton(body, units, extra)`, `animate(sk, units, hold, chest_turn, attach, extra, speed)` keys the idle at frame 1 and the 8-frame run at frames 2-9. |
| `art/kit/legionnaire.py` | The first unit: a worked example of all the above (two forms, held and holstered weapons, a tail as an extra joint, a `muzzle` point). |
| `art/assets/<kind>/` | One folder per sim kind (`ObjectKind` in snake case: `SabreLegionnaire` is `sabre_legionnaire`): `asset.toml` and a `model.py` that calls the unit's builder. |
| `art/tools/sprite_preview.py` | Draws the render tool's sprites as the game does (player colour tint, glow, ground shadow) on the game's placeholder ground. |
| `art/tools/concept_match.py` | Compares a render with its concept tile at game size: brightness and player-colour share, side by side. |
| `art/tools/model_review.py` | Builds a review page: units running on the stride clock, every facing in two players' colours, the run frame by frame, beside the concept. |

## The model

- **Front +X, the figure's left +Y, up +Z**; origin at the unit's centre on the ground. Base su for every place.
- **One part, `body`** (an object `Asset` with the empty `body` under it; every mesh and joint under `body`).
- **Size**: the design's Silhouette (a near-circle, su across) and the height: humans 35 su to the top of the head (the
  block-out's proportions, `biped.py`), the Colonists ×1.1. Stay inside the silhouette; a thin part may overhang by up
  to 8 su (`core/art_direction.md > Drawn Size`).
- **Materials**: player colour only through `geo.team_material()` (named `TeamColor`); fixed glows through
  `geo.light_material`. Everything else `geo.material(name, '#rrggbb', rough, metal)`.
- **Points**: a ranged weapon gets an empty `muzzle` at its muzzle face (`legionnaire.rifle`). Names starting with `_`
  are joints and are ignored by the tool.
- **Animations** (`asset.toml`): `idle` frames `[1, 1]`; `move` frames `[2, 9]`, `clock = "stride"` (8 frames, two
  per part of the default stride 40/10/40/10). Give `animate` the unit's MaxSpeed (su/s, from its design doc): a slower
  unit's feet reach less far, so its planted foot doesn't slide. `fire`, `death` and toggles come later, when the client
  draws them.
- **Hands**: `hold = {'r': (wrist place, elbow pole), 'l': (...)}` in base su at the idle; a side left out hangs free
  and pumps in the run. Elbow poles go out to the side and back. A weapon is built at the idle pose and attached posed
  to the wrist that carries it (`attach_posed(o, 'wrist_r')`) or to the pelvis/chest when slung or holstered.

```toml
contract = 1
class = "infantry"
parts = ["body"]

[animations.idle]
frames = [1, 1]

[animations.move]
frames = [2, 9]
clock = "stride"
```

## The loop, per unit

1. **Read**: the unit's design doc (size, MaxSpeed, weapons, what the player must see), the concept the user chose
   (`artifacts/art_director/previews/<unit>/concept.jpg` and `concept_64px.png`, the code in `assets.md`), the
   block-out it was painted over (`art/studies/0005_infantry/figures*.py`: proportions, pose, where the gear sits), the
   faction's section of `style_guide.md`, and what the user said about the unit (`insights.md`, `assets.md`).
2. **Brief**: `artifacts/art_director/briefs/<unit>.md` (as `briefs/legionnaire.md`).
3. **Model**: a faction module `art/kit/<faction>.py` holds what the faction's units share (materials, helmets, legs);
   one builder per unit; `art/assets/<kind>/model.py` calls it.
4. **Render**, always through the lock so only one Blender runs on this machine, and never into the game's folder:
   `flock <scratchpad>/blender.lock blender -b --factory-startup --python tools/render/render.py -- art/assets/<kind> <scratch>/<kind> --facings 8 --samples 16 --threads 4`
   for quick looks (about 40 s); the final render without `--facings` and `--samples` (16 facings, the stage's
   samples; about 4 minutes).
5. **Look**: at native size and enlarged, against the concept: `concept_match.py`; then every facing and the run frames
   (`sprite_preview.py`). Iterate.
6. **Self-review** before anyone sees it: the silhouette says what the unit is at native size; player colour shows from
   every facing; adjacent facings agree (one fixed light); the feet stand on the anchor; weapons stay in the hands in
   every frame; it sits with the faction's other units (palette, materials, scale).

## Lessons

- **Match the concept at game size, not up close.** The Legionnaire's first armour looked right enlarged but came out
  a fifth brighter than the painting at 64 px (2026-12-17). `concept_match.py` numbers within about 10.
- **Thin parts need thickness at 64 px**: a blade or a tail thinner than about 1 su breaks up edge-on.
- **Glows light nothing**: `light_material`, so a muzzle or an eye never brightens the armour around it.
- **The player's colour in the game is brighter than the concepts' painted blue** (the client's `PLAYER_COLORS`); judge
  the tint with `sprite_preview.py`, not by the painting.
