# Brief: the Psion

- **Design**: `factions/colonists/units/psion.md`, `factions/colonists/overview.md > Look (species)`.
- **Kind**: the Psion, `Psion` in the sim: `art/assets/psion/`. The model in `art/kit/colonists.py` (`psion()`), on the shared biped rig and the Legionnaire's materials, skeleton, tail and tail swing (`art/kit/legionnaire.py`, unchanged).
- **Method**: a Blender Python script (as the Legionnaire): primitives hung on the biped rig, posed by two-segment IK.
- **Look**: the concept the user chose on 2026-12-16, L3-N-PS22, `previews/psion/`; `style_guide.md > Colonists > The Psion`. The Legionnaire's species, faction and colours in an elite fighter's own armour ("His armor can look different since he's more of an elite fighter"). The painting is an edit of the Legionnaire (Sabre) L3-N-LC28, so the stance and proportions are the Legionnaire's.

## Size and footprint
- HeavyInfantry, Silhouette a near-circle **41 su** across; drawn inside it. The glaive is a thin part: its butt about 9 su from the middle, its blade's tip about 20.7 su, on the Silhouette's edge (thin parts may overhang it by up to 8 su: `core/art_direction.md > Drawn Size`); the tail's tip about 15 su.
- **38.5 su** to the top of the head (the humans' 35 su x 1.1); the blade's tip rises to about 45 su.
- Origin at the unit's middle on the ground; front +X.

## The figure
- **Head**: bare, the face showing: the dusky grey-blue skull of a human's length, the eyes glowing pale blue; a headband's curved pearl plate over the forehead, temple to temple, just above the brow, large enough that its lit top reads as the painting's pale band at 64 px; long, thick, dark dreadlocks from the crown, behind and beside the head, down to the shoulders (those at the sides framing the face).
- **Guards**: on each upper arm, three overlapping plates curved close round its outside (front, outside, back), each a little wider than the one above; the top plate and a flat plate over the shoulder in player colour, the others pearl; two player-colour cords laced down the outside. They hang from the shoulder: turned half as far as the upper arm, so they hang rather than swing up with the arm on the staff. No round shoulder pads (the user: "I definitely like the removal of spherical shoulders").
- **Trunk**: a fitted pearl breastplate with the player-colour panel, a pearl belly plate with a smaller player-colour panel; a dark belt; a short skirt of three tiers of overlapping pearl plates round the hips and the tops of the thighs, with a front flap of the same tiers hanging before the hips, open only at the back for the tail (the user, 2026-12-17: "missing the front flap of the samurai-like armor"); a high dark collar.
- **Build**: a man's (the user, 2026-12-17: "Psion still has a feminine physique"): broad shoulders and chest, a thick neck, a straight waist and narrow hips, a little more muscular than the first model, like the other Colonists.
- **Arms and legs**: the dark violet suit; slim pearl plates on the forearms; pearl knee caps, greaves down the shins, ankle cuffs and boots; dark gloves.
- **Tail**: the Legionnaire's.

## The glaive
- His one weapon. A dark staff with pearl fittings: a pearl cap at the butt and a ring above it, a pearl socket and a small guard at the blade's base; a long, broad, single-edged blade bending up towards the vertical (so it stays long on screen where the glaive points at the camera), widening to about four fifths of its length and then narrowing to a short point (about 1.6 to 1.7 su across nearly to the tip, about 2 native px, as the approved views draw it, slimmer than the painting's 3 px; the blade and the shaft are 0.85 su thick so the glaive stays one piece at game size: the Opus and Fable rounds, 2026-12-18), glowing pale violet (the Legionnaire (Sabre)'s blade light; the painting's soft halo round it can't be drawn in hard-alpha sprites). The handle (cap to socket) about 20 su, the blade about 16 su along its curve (base su; 22 and 17 drawn): the handle about 1.25 times the blade (the user: "Need a higher blade to handle ratio"; its length is look only, the reach is the shared melee 8 su).
- Held across the body in both hands: the right fist at the right hip, the left before the chest, the butt out by the right hip, the blade up to the front-left. At the concept's facing this lands on the painting's diagonal: butt, fists, socket and tip within about 1 to 2 native px.

## Parts and points
- One part, `body` (class `infantry`: 16 facings). No points (melee).

## Materials
- `TeamColor` (player colour): the guards' top plates, shoulder plates and cords; the chest and belly panels.
- Fixed lights, the same for every player, lighting nothing: the eyes pale blue (the user, 2026-12-17: "They shouldn't follow the player color"); the blade pale violet.
- Pearl armour plates over the dark suit, the Legionnaire's materials; the dreadlocks near-black; the staff dark.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The Legionnaire's stance (left foot forward), the glaive held across the body as above, the shoulders square. |
| `move` | 8, `clock = "stride"` | The shared run at 192 su/s (his MaxSpeed, tier 1: the feet reach a little further than the Legionnaire's); both hands stay on the staff; the tail swings. |
| `fire` | later | The strike on its phases: Aim 5/32 s, Firing 4/32, Cooldown 10/32, Reload 13/32 (1 s). |
| abilities | later | Disable (tether), Phase Anchor / Phase Shift (blink), Preservation (stasis): effects. |

## Open
- Whether the dreadlocks should sway in the run (now rigid on the head).
