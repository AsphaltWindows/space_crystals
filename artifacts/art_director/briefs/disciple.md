# Brief: the Disciple (four looks)

- **Design**: `factions/cults/units/disciple.md`, `factions/cults/augmentation.md > Augmented looks`.
- **Kind**: `Disciple`. The unaugmented look in `art/assets/disciple/`; the augmented looks in `art/variants/disciple/{constitution,metabolism,both}/` until the asset contract has looks. Built by `art/kit/cults.py` (`build('disciple', look)`): the Recruit's body in the hood and shawl in player colour in place of the head wrap and scarf, with a staff and a bag of sand.
- **Method**: a Blender Python script on the shared kit, made overnight on 2026-12-17 without the user; shown for approval in the morning.
- **Look**: the concepts the user chose on 2026-12-16, `previews/disciple/concept.jpg` (C6-N-DS4), `concept_constitution.jpg` (C7-P-DC11), `concept_metabolism.jpg` (C7-P-DM1), `concept_both.jpg` (C7-N-DB); `style_guide.md > Cults`; `disciple.md`: Disciples carry a substance (sand) for the Shroud and Mirage.

## Size and footprint
- LightInfantry, Silhouette a near-circle **27 su** across; drawn inside it.
- **35 su** to the top of the head; the hood's soft peak and the staff's crystal stand above it, the crystal's tip about **39 su** high at the idle (it needs headroom in the sprite cell, as the Gunner's muzzle).
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings). No points: the Disciple has no weapon (`disciple.md > AttackAttributes`); Shroud and Mirage need none for now.

## Materials
- `TeamColor`: the hood, the shawl over the shoulders to mid-chest (in Constitution and Both a short capelet to the upper chest, the crystal-studded upper arms bare below it, as C7-P-DC11 and C7-N-DB paint it), the sash and its ends (the long one to mid-thigh), the patch on the left shin in the base and Constitution looks and on the right in Metabolism and Both, the rip at the other knee: as each concept paints them.
- Fixed, the same for every player, lighting nothing: the glowing eyes (every look, as every Disciple concept shows; modelled larger than an eye, as the glow is painted, so they show as a bright spot in the hood at game size), the token hanging at the shawl's front edge, or on the chest below the capelet (larger than the other units' token, a pendant as painted), the staff's crystal and the crystal plates of Constitution and Both in the concepts' pale aqua (`CRYSTAL_PAINTED`), the veins of Metabolism and Both.
- The Recruit's tunic, shirt, trousers and sandals; a plain wooden staff with a raw crystal bound to its top by cloth strips and wire; a small cloth bag of sand at the sash.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The staff planted upright at the right side, its foot on the ground, the right hand gripping it at the waist; the left hand hanging. Augmented looks: Constitution's wide stance, Metabolism's crouch with the staff leaned forward. |
| `move` | 8, `clock = "stride"` | The run at the base MaxSpeed 144 su/s, the staff carried in the right hand, tilted forward 24°; the left hand pumps. |
| `cast` | later | Shroud (channelled) and Mirage, when the client draws them (the sandstorm and the illusions are effects, not this model). |
| `death` | later | When the client draws it. |

## Open
- Improved Metabolism raises the speed by research level; the run is timed at the base speed.
- Is the Disciple's eye glow the crystal's (the placeholder cyan), or its own? The concepts paint it cyan.
- Illusions "look different on the screen" to their owner (`disciple.md > Mirage`): a client effect on this model, or a look of its own? (For the Designer and the Director, later.)
