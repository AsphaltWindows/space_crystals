# Brief: the Gunner (four looks)

- **Design**: `factions/cults/units/gunner.md`, `factions/cults/augmentation.md > Augmented looks`.
- **Kind**: `Gunner`. The unaugmented look in `art/assets/gunner/`; the augmented looks in `art/variants/gunner/{constitution,metabolism,both}/` until the asset contract has looks. Built by `art/kit/cults.py` (`build('gunner', look)`), the Recruit's body with the heavy rifle and its bandolier.
- **Method**: a Blender Python script on the shared kit, made overnight on 2026-12-17 without the user; shown for approval in the morning.
- **Look**: the concepts the user chose on 2026-12-16, `previews/gunner/concept.jpg` (C4-N-GS), `concept_constitution.jpg` (C5-N-GC), `concept_metabolism.jpg` (C5-N-GM), `concept_both.jpg` (C5-N-GB2); `gunner.md > Look`: a long, heavy rifle out of proportion to the body, the one well-made object on the figure, what tells it from a Militant at a glance.

## Size and footprint
- LightInfantry, Silhouette a near-circle **27 su** across; drawn inside it. The rifle is 23.6 su long, carried over the right shoulder.
- **35 su** to the top of the head wrap; the rifle's muzzle about **36 su** high at the idle, 8 su behind the head, so on screen it rises well above the head (the sprite cell is taller than the Recruit's: 42x46 against 36x40, the render tool crops to the extent).
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings).
- The point `muzzle`, at the muzzle brake's face, behind and above the head while the rifle is carried. The shot needs the rifle brought down to aim (`fire`, later), which moves the muzzle.

## Materials
- `TeamColor`: as the Recruit (head wrap, scarf, sash, shin patch). None on the rifle.
- The rifle: dark oiled steel and dark wood, a muzzle brake, a box magazine, a scope, a folded bipod, a leather butt pad. A leather bandolier of brass cartridges from the left shoulder to the right hip.
- Fixed: the token and the crystal plates in the concepts' pale aqua (`CRYSTAL_PAINTED` in `cults.py`, the crystals' placeholder as painted); the eyes and veins of the augmented looks (the Constitution Gunner's eyes glow, as its concept shows).

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The rifle resting on the right shoulder, the barrel up and back at 35°, the stock in front of the chest, the right hand on the grip; the left hand free. |
| `move` | 8, `clock = "stride"` | The run at the base MaxSpeed **128 su/s** (the slowest Cults infantry), the rifle carried on the shoulder, moving with the chest; the left hand pumps. |
| `fire` | later | Aiming brings the rifle down to the shoulder (Aim, Firing, Cooldown on the design's phases), when the client draws it. MinRange 2. |
| `death` | later | When the client draws it. |

## Open
- Improved Metabolism raises the speed by research level; the run is timed at the base speed.
- Whether the Gunner deploys its bipod to fire isn't in the design (a look for the `fire` animation, later).
