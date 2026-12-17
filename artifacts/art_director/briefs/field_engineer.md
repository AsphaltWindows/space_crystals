# Brief: the Field Engineer

- **Design**: `factions/gdo/units/field_engineer.md` (repairs buildings and vehicles, builds the Bunker and the First Aid Tent, going inside the site; no weapon). MaxSpeed: "as the Peacekeeper" (the doc's "4 su/frame" is the Peacekeeper's speed before the numbers pass), so 144 su/s, to confirm.
- **Kind**: `FieldEngineer`: `art/assets/field_engineer/` (`asset.toml`, `model.py`), the model in `art/kit/gdo.py` (`build('field_engineer')`).
- **Method**: a Blender Python script on the shared biped (`art/kit/biped.py`).
- **Look**: the concept the user chose, G3-P-FE (`previews/field_engineer/concept.jpg`: the Nano Banana Pro painting of round 3; kept in round 7: "Engineer looks mostly fine"); `style_guide.md > GDO`. The block-out: `art/studies/0005_infantry/figures_r3.py > field_engineer`. The user (2026-12-16): the toolbox "a little bigger", on his shoulder, carried with one hand.

## Size and footprint
- LightInfantry, Silhouette a near-circle **27 su** across; drawn inside it (the toolbox's outer side about 7 su from the middle, the torch's tip about 7 su ahead).
- **35 su** to the top of the hard hat (k 0.97, the block-out's).
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings). No points (no weapon).

## Materials
- `TeamColor` (player colour): the toolbox's lid (its upper half) and two stripes round the work vest. No shoulder pads: the concept has none (the style guide's "blue shoulder pads on all four" doesn't hold for him).
- Fixed lights that light nothing (`geo.light_material`), the same for every player: the hard hat's lamp (warm white) and a small pilot flame at the torch's tip (orange).
- Dark coveralls, a dark grey work vest, a dark grey hard hat with a brim and ear defenders, light tan work gloves, a steel gas bottle with a brass valve and gauge on a dark pack, a dark hose from the valve down his right side to the torch (steel grip, brass neck and bent tip), the toolbox's body dark grey with steel latches.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The concept's stance. The toolbox on his **left** shoulder, its long side front to back and turned a little outward, leaning away from the head, his left hand holding its outer side (the concept paints it on the left shoulder; the round 3 block-out had it on the right). The torch in his right hand, low by the thigh, pointing forward and down. |
| `move` | 8, `clock = "stride"` | The biped's run on the default stride at 144 su/s. Both hands keep their holds (the box and the torch ride with the chest, so the hose stays joined to the torch). |
| repair, build | later | When the client draws them (the torch's flame, sparks: effects). |
| `death` | later | When the client draws it. |

## Open
- His MaxSpeed (the doc's placeholder; the numbers pass left him out).
