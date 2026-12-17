# Brief: the Legionnaire (Sabre and Rifle)

- **Design**: `factions/colonists/units/legionnaire_sabre.md`, `factions/colonists/units/legionnaire_rifle.md`, `factions/colonists/units/weapon_conversion.md`, `factions/colonists/overview.md > Look (species)`.
- **Kinds**: `SabreLegionnaire` and `RifleLegionnaire`, two forms of one unit: `art/assets/sabre_legionnaire/` and `art/assets/rifle_legionnaire/` (each `asset.toml` and `model.py`), one model in `art/kit/legionnaire.py` (`build('sabre')`, `build('rifle')`).
- **Method**: a Blender Python script (2026-12-17, the default for models; the user asked to start the models and bring them into the Director's pipeline). Shapes built from primitives, hung on a rig of joints (`art/kit/rig.py`), posed by two-segment IK.
- **Look**: the concepts the user chose on 2026-12-16, L3-N-LC28 (sabre form) and L5-N-LG7 (rifle form), `previews/legionnaire/`; `style_guide.md > Colonists`.

## Size and footprint
- HeavyInfantry, Silhouette a near-circle **41 su** across. Drawn inside it; the tail, a thin part, may overhang by up to 8 su (`core/art_direction.md > Drawn Size`): its tip stays about 15 su from the middle, inside.
- **38.5 su** to the helmet's top: modelled at the humans' 35 su and scaled by 1.1 (the Colonists a tenth taller), the proportions of the block-out the concepts were painted over (`art/studies/0005_infantry/figures_col2.py`, col4 to col6).
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings).
- Rifle form: the point `muzzle`, at the rifle's muzzle face (where shots start). Sabre form: none (melee). The rig's joints are empties named with a leading `_`, which the render tool ignores.

## Materials
- `TeamColor` (player colour): the shoulder domes and the chest panel.
- Fixed lights, the same for every player, lighting nothing: the eyes pale blue (the user, 2026-12-17: "They shouldn't follow the player color"), the sabre's blade and the rifle's muzzle violet. No `TeamColorGlow`.
- Pearl armour plates over a dark suit; the tail's grey-blue skin; the gun dark grey.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The concepts' stance: left foot forward, right back. Sabre form: both hands on the hilt at the waist, the blade up and forward, the gun holstered at the right hip. Rifle form: the gun at the right shoulder, aimed forward, bladed (the chest turned 15°), the sabre sheathed high at the right hip and angled back. |
| `move` | 8, `clock = "stride"` | A run on the default stride (`systems/units.md > StrideMovement`: StrideCycle 0.5 s, StridePattern 40% / 10% / 40% / 10%, two frames a part). At 176 su/s a cycle covers 88 su, two footfalls of 44 su. Each foot is planted through a slow part (left frames 2-3, right 6-7), stepping back from +5.3 to +0.9 su ahead of the hips as the body passes, and pushes off into the fast part after it. The trunk leans 9°, the hips turn with the legs, the tail swings against them. |
| `fire` | later | When the client draws it. The sabre's swing on its phases (Aim 5/32 s, Firing 4/32, Cooldown 14/32, Reload 5/32: 0.875 s); the rifle's shot (Aim 10/32, Firing 2/32, Cooldown 14/32, Reload 14/32). |
| `death` | later | When the client draws it. |
| conversion | later | The swap between forms (`weapon_conversion.md`: 4 frames), if the client draws it. |

## Open
- The stride is the design's default placeholder; a Legionnaire stride of its own would re-time `move` (the script re-renders).
- The game's player colours are brighter than the concepts' painted blue.
