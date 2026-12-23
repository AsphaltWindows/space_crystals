# Brief: the Agent

- **Design**: `factions/syndicate/units/agent.md`, `factions/syndicate/overview.md > Look (infantry kit)` (0785, answering A0003: the pistol straps onto the forearm and unclips into a holster in the right thigh frame; every Syndicate infantry unit wears a full exoskeleton).
- **Kind**: `Agent`: `art/assets/agent/` (`asset.toml` and `model.py`); the model in `art/kit/syndicate.py` (`agent()`), sharing the Guard's and the Grenadier's skeleton, legs, trunk, head, pack and run (the design: the Grenadier's chassis).
- **Method**: a Blender Python script, as the Guard (`briefs/guard.md`).
- **Look**: the concept the user chose, S6-C-AG32 (`previews/agent/`: the pick in the right hand, resting on the right shoulder; `look_reference.jpg` for the suit); the canon legs and stance, `previews/syndicate/legs.jpg`; `style_guide.md > Syndicate`; the insights' "The Agent's pickaxe".

## Size and footprint
- HeavyInfantry, Silhouette a near-circle **41 su** across; everything inside it.
- **About 43 su** to the top of the hood, as the Guard (the block-out's human on the canon legs, `figures_syn5.agent`, `figures_syn6.canon_legs`), built slimmer (k 0.95 across). The pick's upper point rises to about the hood's height beside it.
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings).
- The point `muzzle`: the pistol rides in its thigh holster in every frame drawn now, so the point stands where its muzzle would be clipped onto the right forearm and aimed forward (about 9 su ahead, at chest height, moving with the chest). To settle when the client draws `fire` (see Open).

## Materials
- `TeamColor` (player colour): the jumpsuit's shoulders, upper sleeves and upper chest, between the harness straps.
- Fixed lights, the same for every player: the green eye light on the right goggle lens; amber: the pick's motor cells at its head, a window in each side of the pack and a slot in its back.
- True-black jumpsuit, black webbing harness (two shoulder straps, a cross strap, a belt with pouches), machined dark-steel exoskeleton, the pick's handle and hub in the frame's dark steel and its points in the lighter edge steel (C-AG33's brown handle was not chosen), black rubber boots, gloves, pads; the holster black webbing on a steel bracket, the pistol's grip showing.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The canon stance. At work: the right fist in front of the upper chest, just right of the middle, holds the pick's handle, which rests on the right shoulder's top edge and crosses the chest as in C-AG32, the head behind the shoulder and out past it (C-AG32's double-ended pick: two long points in a crescent bending toward the grip, the upper rising beside the hood, the lower hanging behind the shoulder, the amber-lit motor at the hub between them); the elbow down at the side. The pistol in the holster on the right thigh frame, muzzle down, its grip up and back. The left arm hangs free. |
| `move` | 8, `clock = "stride"` | The Guard's run (`briefs/guard.md`) at 192 su/s: a cycle covers 96 su, the pads planted through the slow parts (left frames 2-3, right 6-7), stepping back 4.8 su a frame. The pick stays on the shoulder; the left arm pumps. |
| `fire` | later | When the client draws it: the pistol clipped onto the right forearm (where does the pick go meanwhile? see Open). |
| `death` | later | When the client draws it. |
| gather, carry | later | If the client draws them (the design's gathering: crystals and Supplies). |
| `deliver` (drop-off) | later | The user, 2026-12-23: at the hatch he hangs the pick at his waist, reaches up and behind his head with both arms, grabs the two handles of the K1 canister (clipped level across the back of the power pack, KP2), unclips it, dumps it down into the hatch, clips it back on and draws the pick again. It must fill DropOffDuration (crystals 64 frames = 4 s, Supplies 48 frames = 3 s; `factions/syndicate/units/agent.md`), so the client would spread it over the drop-off as `fire` spreads over the attack: a request to the Director when the clip is made. The canister shows full, empty or a Supply (approved 2026-12-23). |

## Open
- The `idle` and `move` rows predate the user's later changes (the pick held low by the end of the handle in a relaxed grip and swinging as he runs; the K1 canister on the pack): the tracker's Agent row has them.
- Where the pick goes while the Agent fights with its pistol clipped to the right forearm (insights, open: on its back frame?), and so where `muzzle` belongs; the point is a stand-in until the client draws `fire`.
- The painting's upper body is a little larger than the block-out's, as the Guard's; the model keeps the block-out's heights. So the pick's head sits about 2 px lower beside the hood at 64 px than painted, and its amber reads as a 2 px cell, not the painting's glow (the render has no bloom).
- Whether the Agent shows what it carries (crystals, Supplies) is the design's to say when gathering is drawn.
