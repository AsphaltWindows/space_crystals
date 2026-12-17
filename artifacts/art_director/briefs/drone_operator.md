# Brief: the Drone Operator

- **Design**: `factions/gdo/units/drone_operator.md` (carries one explosive suicide drone, launches it and pilots it; no weapon; cannot move while a drone is out). MaxSpeed: the doc's "4 su/frame" is the Peacekeeper's speed before the numbers pass, so 144 su/s, to confirm.
- **Kind**: `DroneOperator`: `art/assets/drone_operator/` (`asset.toml`, `model.py`), the model in `art/kit/gdo.py` (`build('drone_operator')`). The operator only: her flying Drone is its own unit and asset (it needs player colour of its own).
- **Method**: a Blender Python script on the shared biped (`art/kit/biped.py`).
- **Look**: the concept the user chose, G7-N-DO2 (`previews/drone_operator/concept.jpg`: the Nano Banana 2 painting of round 3, made a woman in round 5, the vest's blue piping from round 7: "I like the nano banana 2 drone operator without the blue drone body"); `style_guide.md > GDO`. The block-out: `art/studies/0005_infantry/figures_r3.py > drone_operator`. The user (2026-12-16): "Lets make the drone operator a woman."

## Size and footprint
- LightInfantry, Silhouette a near-circle **27 su** across; drawn inside it: the drone's rotor guards stand out to about 7.4 su from the middle line, behind her back.
- **35 su** to the top of the helmet, as the other humans; a woman's build: slimmer (k 0.9), a narrower waist, the hips a little wider than the waist, a ponytail out under the helmet's back (at 64 px it doesn't show, as the concept warned; it shows enlarged).
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings). No points (no weapon; the drone's launch point, if the client needs one, can be added: a `drone` point on her back).

## Materials
- `TeamColor` (player colour): the shoulder pads, the vest's piping (round the chest piece's and the belly piece's lower edges, round the collar, two lines up the front), the edge of the flap over the groin, the strap round the stowed drone.
- A light grey armour vest and helmet, a mid-grey suit with grey knee pads, dark gloves and boots, a clear visor band over the eyes, the dark controller with a small screen and two antennas; the drone warm light grey with dark hubs and blades.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The concept's stance; the controller in both hands at the chest, tilted toward her face; the folded drone upright on its frame on her back, its four rotor guards flat, standing out past her shoulders and hips. |
| `move` | 8, `clock = "stride"` | The biped's run on the default stride at 144 su/s; the controller rides with the chest, the drone on her back. |
| launch | later | When the client draws it. |
| `death` | later | When the client draws it. |

## Open
- Does the look show whether her drone is in stock (design: one drone, rebuilt after it ends)? This model always carries it; an empty frame would be a second look (a toggle or a variant) and a design question.
- Her MaxSpeed (the doc's placeholder; the numbers pass left her out).
