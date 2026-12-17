# Brief: the Rocketman

- **Design**: `factions/gdo/units/rocketman.md` (a demolitions specialist rather than a soldier, little protection, a heavy launcher; MaxSpeed 128 su/s, the slowest infantry; missiles at ground and air, Target Lock).
- **Kind**: `Rocketman`: `art/assets/rocketman/` (`asset.toml`, `model.py`), the model in `art/kit/gdo.py` (`build('rocketman')`).
- **Method**: a Blender Python script on the shared biped (`art/kit/biped.py`).
- **Look**: the concept the user chose, G7-N-RM7 (`previews/rocketman/concept.jpg`: the Nano Banana Pro painting of round 2, its two launcher bands widened in round 7); `style_guide.md > GDO`. The block-out: `art/studies/0005_infantry/figures_r2.py > rocketman`. The user (2026-12-16): "should be a bit thinner since he's mostly lacking combat armor".

## Size and footprint
- LightInfantry, Silhouette a near-circle **27 su** across; drawn inside it. The launcher's mouth reaches about 14.7 su ahead of the middle, a thin part overhanging by about 1.2 su (allowed up to 8).
- **35 su** to the top of the helmet; the body slimmer than the Peacekeeper's (k 0.92: limbs and trunk, not the head, hands or boots), no plates.
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings).
- The point `muzzle` at the launcher's mouth (where the missile starts).

## Materials
- `TeamColor` (player colour): the launcher's two wide bands (4.6 and 5.2 su long, a tenth to three tenths from its back and two thirds to nine tenths along, as painted), the goggles' frame ("a blue lining on his goggles"), the shoulder pads. No `TeamColorGlow`, no fixed lights.
- Near-black fatigues with cargo pockets, a dark tactical vest with pouches, a warm grey helmet with a dark strap, dark lenses, laced boots, dark gloves; the launcher olive grey with a dark flare, mouth, sight and grips; a dark pack with two spare missiles standing in it behind the shoulders.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The concept's stance; the launcher on the right shoulder, level, pointing forward, the right hand on its pistol grip, the left on the fore grip. |
| `move` | 8, `clock = "stride"` | The biped's run on the default stride at 128 su/s (the feet reach a little less far than the Peacekeeper's). The launcher rides on the chest. |
| `fire` | later | On its phases (Aim 8/32 s, Firing 3/32, Cooldown 8/32, Reload 61/32), when the client draws it. |
| `death` | later | When the client draws it. |

## Open
- The launcher stays level in the idle; aiming up for a lobbed or air shot is the `fire` animation's.
