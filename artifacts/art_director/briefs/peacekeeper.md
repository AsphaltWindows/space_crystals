# Brief: the Peacekeeper (shield down and shield up)

- **Design**: `factions/gdo/units/peacekeeper.md` (the look, the Riot Shield: two unit types, Peacekeeper and Peacekeeper (Shielded); MaxSpeed 144 su/s, halved to 72 with the shield up; the shielded type cannot attack).
- **Kinds**: `Peacekeeper` and `PeacekeeperShielded`, two forms of one unit: `art/assets/peacekeeper/` and `art/assets/peacekeeper_shielded/` (each `asset.toml` and `model.py`), one model in `art/kit/gdo.py` (`build('peacekeeper')`, `build('peacekeeper_shielded')`).
- **Method**: a Blender Python script on the shared biped (`art/kit/biped.py`), as the Legionnaire (2026-12-17).
- **Look**: the concept the user chose, G7-O-PK3 (`previews/peacekeeper/concept.jpg`: the Nano Banana 2 painting of round 2, its gun a third longer as the user picked, its player colour from round 7); `style_guide.md > GDO`. The block-out it was painted over: `art/studies/0005_infantry/figures_r2.py > peacekeeper`.

## Size and footprint
- LightInfantry, Silhouette a near-circle **27 su** across; drawn inside it. The carbine's muzzle reaches about 14 su ahead of the middle, a thin part overhanging by about 0.5 su (allowed up to 8: `core/art_direction.md > Drawn Size`).
- **35 su** to the top of the helmet: the biped's proportions at scale 1.0 (`geo.Units(1.0)`), the block-out's slim adult.
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings).
- Shield down: the point `muzzle` at the carbine's muzzle (where shots start). Shield up: none (it cannot attack).

## Materials
- `TeamColor` (player colour): a thick trim round the lower edge of each shoulder plate, the shield's broad rim (1.45 su, round its edge, so it shows from the front, the back and edge-on) and a band across its face below the window (the user, 2026-12-16: "I like the outer rim of the shield being played color because that would be visible from many angles"). No `TeamColorGlow`, no fixed lights.
- Polished gunmetal plates (chest, belly, thighs, knees, shins, forearms, shoulders, the helmet) over a dark suit; a full dark visor and a chin guard; dark gloves and boots; the carbine dark; the shield's face dark blue-grey, its window light grey glass.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The concept's stance (left foot forward). Shield down: the carbine level at the waist in the right hand, pointing forward; the shield on the left arm at the left front, its face square to the front, from mid-shin to the shoulder. Shield up: the same shield raised square in front of the body, the window at eye level, the helmet just above its top edge; the carbine lowered along the right thigh, muzzle down and forward. |
| `move` | 8, `clock = "stride"` | The biped's run on the default stride (StrideCycle 0.5 s, 40/10/40/10), at 144 su/s (shield down) and 72 su/s (shield up: the feet reach less far, a shorter, careful step). The shield and the carbine move with the chest. |
| `fire` | later | Shield down only, on its phases (Aim 4/32 s, Firing 2/32, Cooldown 4/32, Reload 22/32), when the client draws it. |
| raise / lower | later | The toggle (6 frames, 0.375 s, placeholder), if the client draws it. |
| `death` | later | When the client draws it. |

## Open
- The shield-up pose is mine, derived from the concept's shield (the concept shows only the shield down): the user should see the pair.
- The carbine held one-handed at the waist (the left forearm carries the shield, as in the painting, where the left hand is hidden behind it).
