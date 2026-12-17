# Brief: the Recruit (four looks)

- **Design**: `factions/cults/units/recruit.md`, `factions/cults/augmentation.md > Augmented looks`, `factions/cults/overview.md`.
- **Kind**: `Recruit`. The unaugmented look in `art/assets/recruit/`; the augmented looks in `art/variants/recruit/{constitution,metabolism,both}/` (each `asset.toml` and `model.py`) until the asset contract has looks. One builder for the faction's infantry, `art/kit/cults.py` (`build('recruit', look)`, look `base`, `constitution`, `metabolism` or `both`).
- **Method**: a Blender Python script on the shared kit (`art/kit/geo.py`, `rig.py`, `biped.py`), made overnight on 2026-12-17 without the user; shown for approval in the morning.
- **Look**: the concepts the user chose on 2026-12-16, `previews/recruit/concept.jpg` (C2-N-RE5 with the patch in player colour), `concept_constitution.jpg` (C3-P-RC), `concept_metabolism.jpg` (C3-P-RM), `concept_both.jpg` (C3-P-RB2); `style_guide.md > Cults`. Proportions and stance: the block-outs they were painted over (`art/studies/0005_infantry/figures_cul2.py`, `figures_cul3.py`).

## Size and footprint
- LightInfantry, Silhouette a near-circle **27 su** across; drawn inside it.
- **35 su** to the top of the head wrap (the humans' height, `biped.py` at scale 1.0). Every look keeps the same skeleton: Constitution is wider (the torso 1.25x, the arms 1.5x thick), Metabolism crouches lower and leans; neither is taller.
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings). No points: the Recruit has no weapon (`recruit.md`: its reach is 4 su, unarmed).
- The rig's joints are empties named with a leading `_`, which the render tool ignores.

## Materials
- `TeamColor` (player colour): the head wrap (in Metabolism and Both tied flat, a bandana with a knot and a loose end streaming behind), the scarf and its hanging end (the same size in every build; slimmer and below the chin in Metabolism and Both, where the concepts show the gaunt face), the sash with its knot and two ends, the patch on the right shin (the left in Constitution, where its concept paints the patch and the rip mirrored).
- Fixed, the same for every player, lighting nothing: the token (a crystal shard on a cord at the chest) and the crystal plates of Constitution and Both, in the pale aqua the concepts paint the crystals' placeholder cyan with (`CRYSTAL_PAINTED` in `cults.py`); the glowing eyes and veins of Metabolism and Both, paler still.
- A sun-bleached beige tunic over a grey-brown shirt with the sleeves rolled to the elbow, baggy dark brown trousers bunched at the knee and wrapped at the ankle, a rip at the left knee, sandals, cloth strips round the hands. Constitution: the sleeves torn off, the shirt paler, the arms bare and thick. Both: bare from the waist up. The cloth's brightness per look follows its concept (the Metabolism and Both paintings are brighter).

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The concept's stance: the weight on the right leg, the left foot forward and out, the hands hanging; a slight stoop (frail). Constitution stands wide and upright; Metabolism in a low, wide crouch, leaning forward, the right foot back and out; Both as Metabolism, bulkier. |
| `move` | 8, `clock = "stride"` | A run on the default stride (`systems/units.md > StrideMovement`), at the base MaxSpeed 144 su/s (a cycle covers 72 su). The tunic's two halves swing with the thighs; the free hands pump. Metabolism and Both run lower and lean further. |
| `attack` | later | The unarmed melee strike, when the client draws it. |
| `carry` | later | Carrying crystals in the hands (the user: "maybe they're just collecting with their hands"), when the client draws a load. |
| `death` | later | When the client draws it. |

## Open
- Improved Metabolism raises the speed by research level (`augmentation.md`); the run is timed at the base speed, so a faster Recruit plays the same steps faster on the stride clock.
- The crystals' colour isn't chosen (placeholder cyan, `insights.md`); the token, plates, eyes and veins follow it when it is.
