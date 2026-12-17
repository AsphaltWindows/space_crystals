# Brief: the Militant (four looks)

- **Design**: `factions/cults/units/militant.md`, `factions/cults/augmentation.md > Augmented looks`.
- **Kind**: `Militant`. The unaugmented look in `art/assets/militant/`; the augmented looks in `art/variants/militant/{constitution,metabolism,both}/` until the asset contract has looks. Built by `art/kit/cults.py` (`build('militant', look)`), the Recruit's body with the rifle (the user: training is "primarily a question of arming").
- **Method**: a Blender Python script on the shared kit, made overnight on 2026-12-17 without the user; shown for approval in the morning.
- **Look**: the concepts the user chose on 2026-12-16, `previews/militant/concept.jpg` (C4-N-MI7), `concept_constitution.jpg` (C5-N-MC7), `concept_metabolism.jpg` (C5-N-MM17), `concept_both.jpg` (C5-N-MB19); `style_guide.md > Cults`; `insights.md` (the plain low hold; both hands visibly on the rifle; blackened steel and red wood, no player colour on the weapon).

## Size and footprint
- LightInfantry, Silhouette a near-circle **27 su** across; drawn inside it. The rifle's muzzle reaches about 11 su ahead of the middle, inside the circle's reach for a thin part.
- **35 su** to the top of the head wrap; every look keeps the Recruit's skeleton and its look's build.
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings).
- The point `muzzle`, at the rifle's muzzle face (where shots start), about 11 su ahead and 19 su up at the idle (the augmented crouches hold it lower).

## Materials
- `TeamColor`: as the Recruit (head wrap, scarf, sash, shin patch). None on the rifle.
- The rifle: blackened steel and red varnished wood (C4-N-MI7), cloth bindings, a rope sling, a curved magazine; a spare magazine in the sash.
- Fixed: the token and the crystal plates in the concepts' pale aqua (`CRYSTAL_PAINTED` in `cults.py`, the crystals' placeholder as painted); the eyes and veins of the augmented looks (the Constitution Militant's eyes glow too, as its concept shows).

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The rifle held low at the hip, pointing forward and a little down, the right hand on the grip at the right hip, the left hand on the handguard's rear half (the kit's arms are too short for its front); the chest turned 20° to the right (bladed). The augmented looks keep the hold in their own stance (Metabolism and Both lower, in their crouch). |
| `move` | 8, `clock = "stride"` | The run at the base MaxSpeed 144 su/s, the rifle carried in the same hold, moving with the chest. |
| `fire` | later | The shot (Firing 1/16 s), when the client draws it. |
| `death` | later | When the client draws it. |

## Open
- Improved Metabolism raises the speed by research level; the run is timed at the base speed.
- The red wood is near a red player's colour (flagged at the concept review, the user chose it).
