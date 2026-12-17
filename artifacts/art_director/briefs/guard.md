# Brief: the Guard

- **Design**: `factions/syndicate/units/guard.md`, `factions/syndicate/overview.md > Look (infantry kit)` (0785, answering A0003: the weapon straps onto the forearm; every Syndicate infantry unit wears a full exoskeleton).
- **Kind**: `Guard`: `art/assets/guard/` (`asset.toml` and `model.py`); the model in `art/kit/syndicate.py` (`guard()`), which the Agent and the Grenadier share (skeleton, legs, trunk, head, pack, run).
- **Method**: a Blender Python script (the default for models). Shapes built from primitives, hung on a rig of joints (`art/kit/rig.py`), posed by two-segment IK. The skeleton is the faction's own (`syndicate.skeleton`), with `biped.py`'s joint names: biped's places don't fit the canon legs.
- **Look**: the concept the user chose, S6-C-GU13 (= N-GU7 on the chosen Guard's ground line), `previews/guard/`; the canon legs and stance, `previews/syndicate/legs.jpg`; `style_guide.md > Syndicate`.

## Size and footprint
- HeavyInfantry, Silhouette a near-circle **41 su** across. The laser's muzzle about 16 su ahead of the middle, inside it.
- **About 43 su** to the top of the hood: the block-out's human (35 su, `art/studies/0005_infantry/figures_syn5.py`) on the canon leg extension (7 su, `figures_syn6.canon_legs`), the head a tenth bigger (the paintings' heads are). Built broader than the Agent and the Grenadier (k 1.05 across).
- The canon legs: hips at 25 su, extended and locked; knees at 17.2, slightly bent; the shin sloping back to the boot, pitched toe-down on its footplate; a post from under the ball of the foot to a rubber pad on the ground; a leaf spring from the knee behind the calf into the pad's back. Feet side by side, 5.8 su apart (the painting's gap between the legs; the block-out's 4.6).
- Origin at the unit's middle on the ground; front +X.

## Parts and points
- One part, `body` (class `infantry`: 16 facings).
- The point `muzzle`, at the laser's muzzle face (where the beam starts). The rig's joints are empties named with a leading `_`, which the render tool ignores.

## Materials
- `TeamColor` (player colour): the jumpsuit's shoulders and upper sleeves, and the upper chest above the plate (the gear keeps its dark steel: the user, 2026-12-16).
- Fixed lights, the same for every player, lighting nothing: the green eye light on the right goggle lens ("green eye for everyone"); the red laser (its tube along the underside and the muzzle; "Syndicate lasers are red"); small amber cells: a window in each side of the pack, a slot in its back, the receiver's amber cells on the laser.
- The laser back to front, as painted (fidelity rounds 1 and 2, 2026-12-17, with the user's three notes: the dark rail under the red tube, the fins "rectangular with soft edges" not round, "a flat non-coil part before the edge of the barrel"): the receiver with its amber cells; seven flat soft-edged fins; a plain block; a ribbed collar; the big round red lens. Under the fins a thin pink-red tube with metal end caps, and under it the dark rail with a small lug. Two ribbed hoses loop from the pack down the left side into the laser's rear. The chest plate in two faceted parts, a ridged upper plate over a separate belly plate.
- True-black jumpsuit, a dark hood with a slight sheen, black webbing, machined dark-steel exoskeleton, dark steel chest plate, pack and laser, black rubber boots, gloves, pads and cable. Matched to the concept at 64 px (`concept_match.py`).

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The canon stance. The right forearm in the laser's rear housing (the hand inside), level, aimed forward and about 26° inward so the muzzle meets the middle line, as painted (fidelity round 1; was 18°); the cable from the pack's lower right corner loops by the hip into the housing. The left arm hangs. |
| `move` | 8, `clock = "stride"` | A bounding run on the default stride (`systems/units.md > StrideMovement`: StrideCycle 0.5 s, StridePattern 40% / 10% / 40% / 10%, two frames a part). At 144 su/s a cycle covers 72 su. Each pad is planted through a slow part (left frames 2-3, right 6-7), stepping back 3.6 su a frame as the body passes, so it doesn't slide; the pads stay level on their pivots; both pads leave the ground in the fast parts. The trunk leans 4.5°, the hips turn with the legs, the chest a little against them; the left arm pumps; the laser stays aimed. |
| `fire` | later | When the client draws it (FiringDuration 1/16 s: the muzzle flares). |
| `death` | later | When the client draws it. |

## Open
- The painting's upper body is about a fifth larger than the block-out it was painted over, and its legs shorter. The model keeps the block-out's heights (the kit's rule) and bulks the upper body toward the painting (head, shoulders, pack, laser); at 64 px it stands about 3 px taller and a little slimmer than the concept.
- The red laser beside a red player's colour: the laser's glow is fixed for every player; the red player's shoulders are a different, brighter red, but the user may want to see them side by side.
- The Guard's leg length: the canon legs make it as long-legged as the Grenadier and the Agent (insights); shorter stilts stay possible if the user wants the design's "longer-legged" chassis shown.
