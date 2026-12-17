# Brief: the Grenadier

- **Design**: `factions/syndicate/units/grenadier.md` (a one-armed grenade launcher strapped to the forearm, "think of an under-barrel grenade launcher such as the M4A1's"; the longer-legged exoskeleton; the fastest infantry), `factions/syndicate/overview.md > Look (infantry kit)` (0785, answering A0003).
- **Kind**: `Grenadier`: `art/assets/grenadier/` (`asset.toml` and `model.py`); the model in `art/kit/syndicate.py` (`grenadier()`), sharing the Guard's and the Agent's skeleton, legs, trunk, head, pack and run.
- **Method**: a Blender Python script, as the Guard (`briefs/guard.md`).
- **Look**: the concept the user chose, S6-C-GR187 (`previews/grenadier/concept.jpg`: the launcher's size and direction at the concepts' facing), its launcher's look from the side, S6-C-GR159 (`concept_side.jpg`); the mount agreed with the user (`art/studies/0005_infantry/grenadier_mount_diagram3.png`); the canon legs, `previews/syndicate/legs.jpg`; `style_guide.md > Syndicate`; the insights' "The Grenadier's launcher" ("Nothing phallic": nothing long or round, the drum and barrel launchers dropped).

## Size and footprint
- HeavyInfantry, Silhouette a near-circle **41 su** across; the launcher's muzzle about 12 su ahead of the middle and 2.8 to the right, inside it.
- **About 43 su** to the top of the hood, as the Guard and the Agent, built slimmest (k 0.92 across, `figures_syn6.grenadier`).
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings).
- The point `muzzle`, just past the launcher's muzzle ring, on the tube's axis (where the grenade leaves, rising 20°).

## The launcher (the agreed mount)
- The right forearm and hand in a level sleeve, closed at the front (the hand inside): faceted, two segments with a rubber joint, a cuff at the elbow, a spine on top, latches on the outer side.
- Under the sleeve's rear, on a short vertical strut (the mount's angle-setting strut), a squared receiver with one small amber ready light on its outer side and a rail on top; a trigger line from the sleeve down to it.
- From the receiver's front a squared, wide-bored tube in a flat-sided housing, rising 20°, through a collar under the sleeve's front, its round muzzle ring well past the sleeve; two bands round the housing.
- A ladder sight folded up on top of the sleeve's front, a graduated arc (the quadrant) with a pointer on the sleeve's outer side.
- Fidelity round 1 (2026-12-17; the user: "Grenadier gun looks a bit shorter in the model than in the concept art"): proportioned to the painting: the sleeve runs almost to the muzzle, the squared housing carries the amber light mid-gun, the muzzle a short narrow stub with a dark bore; the `muzzle` point at (11.08, -1.57, 27.25) su. Nothing longer than painted (insights: nothing phallic).
- Sized to C-GR187 (bigger than the block-out's `figures_syn6.module`, as the insights ask): about 12 su from the elbow to the muzzle, the sleeve about 3.4 su thick, the receiver about 4 su long, the tube's housing 2.3 su square and 8 su long, the receiver's bottom near the hips.

## Materials
- `TeamColor` (player colour): the jumpsuit's shoulders, upper sleeves and upper chest, between the harness straps; the chest's colour reaches 1.5 su lower than the Guard's and the Agent's (C-GR187 shows more of it).
- Fixed lights, the same for every player: the green eye light on the right goggle lens; amber: the launcher's ready light and a glowing cell on the pack's side, as painted (fidelity round 2). The grenades have no amber caps: they are ammunition, not lights (fidelity round 1).
- True-black jumpsuit, black webbing harness and bandolier, machined dark-steel exoskeleton, five shells on a strap across the chest in dull bronze, as painted (fidelity round 1; the style guide's "no brass" would make them steel: open with the user, 2026-12-17). The launcher's sleeve, receiver and tube in a lighter gunmetal (`#605d59`): C-GR187's launcher reads lighter than the suit at 64 px.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The canon stance. The right forearm level in the sleeve, pointing where the unit faces, about 20° inward, as painted (fidelity round 1; the block-out had 12°); the bandolier of five grenades from the left shoulder across the chest to the right hip. The left arm hangs free. |
| `move` | 8, `clock = "stride"` | The Guard's run (`briefs/guard.md`) at 192 su/s: a cycle covers 96 su, the pads planted through the slow parts (left frames 2-3, right 6-7). The launcher stays level on the forearm; the left arm pumps. |
| `fire` | later | When the client draws it (Firing 3/32 s). |
| EMP Grenade | later | The thrown grenade (the ability), if the client draws a throw. |
| `death` | later | When the client draws it. |

## Open
- The tilt at rest: 20° (the side view's; the insights say 20 to 25). The mount's strut sets it; a fire animation could raise it.
- The painting's upper body is a little larger than the block-out's, as the Guard's; the model keeps the block-out's heights.
