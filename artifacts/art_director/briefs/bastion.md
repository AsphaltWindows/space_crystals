# Brief: the Bastion

- **Design**: `factions/cults/units/bastion.md` (Look, UnitBase, Garrisoning, the treads).
- **Kind**: `Bastion`, the Cults' heavy front-line vehicle, "a Garrison on treads". It has no weapon of its own: up to 4 infantry ride inside and fire out of it, even while it moves. A driver, a Recruit, sits at the front in a reinforced truck cab.
- **Method**:
  - a Blender Python script built from primitives and modifiers, as the other vehicles are;
  - it uses the shared stage (`art/stage.toml`), the finish kit (`art/kit/finish.py`) and the Cults kit (`art/kit/cults.py`);
  - it uses the Seeker's approved rusty metals, tarp cloth and strap materials (`scratchpad/components/seeker_full/`), so the two read as one faction.
- **Look**:
  - The user approved concept BA4_N2s_e on 2026-12-25 ("Looks good I approve"): `previews/bastion/concept.jpg`.
  - The orthogonal views BAV were approved the same day ("Approved bastion"): `previews/bastion/views.jpg`.
  - Originals are in `art/approved/bastion/`, with the exact block-out renders the views were painted over (`views/BAV/blockout-*.png`, `ortho.json`: 0.128 su per px).
  - The block-out script is `scratchpad/vehicles3/ba4/ba4.py` (variant `N2s_c`). Its numbers are the model's starting point.
  - How the concept got there, in the user's words:
    - "I want the turret to be fully covered at least with a tarp", "it looks very bricky/ceramic";
    - "we don't want anything more than guns sticking out unless we want to handle being able to render it with all different combinations of cult infantry in there";
    - "plated ring with tarp roof, but maybe not in a flat square form, unless maybe it's a much bigger square than the turret/ring itself";
    - "the driver cabin is a bit too tall... maybe it can be flatter and more attached to the tower mound";
    - "with the barrels already pre-drawn it creates an impression that only one occupant can shoot per direction, maybe we need bigger shooting slits and keep them barrel-less";
    - "The tarp is too neat now... not so perfectly cut, but just kind of stretched in that way from a normal tarp, with the pieces uncovering the gun slits removed"; "no holes on farther sides"; "I meant just that the sides are cut off".
- **Standing taste**:
  - edgy, not cartoony, never bricky or ceramic;
  - exact left–right symmetry in the layout. The haphazard plates are the Cults' look, so their patchwork may differ from side to side, but the parts may not;
  - previews must not lie.

## Size and footprint
- **Silhouette**: 160 × 108 su, a rectangle. Drawn inside it, apart from thin parts (straps, plate lips) up to 8 su over (contract, the drawn-size rule).
- **Treads**: 30 su wide each, flush with the body's sides (TrackWidth 78).
- **Height**: the tarp's peak at 65 su (the block-out's), the tower deck at 44.
- **Origin**: at the middle on the ground; front +X.

## Part
One part, `body` (a turretless vehicle: 32 facings).
- **Hull**: two broad tracks with road wheels and track guards. Over them, a stepped tower mound of several layers of rusty steel plates, haphazardly brazed and riveted on, overlapping:
  - tier A, a skirt out over the track guards;
  - a ledge;
  - tier B;
  - a flat deck at 44.
- **Cab**: a low, flat truck cab at the front, merged into the mound: its roof at 41 at the front, rising into tier B's face at 43.9. Plated over the same way, with narrow dark window slits, a plated grille and two warm lights low at the front corners. The driver is hidden.
- **Nest**: on the deck, set towards the rear (centre x −21). It has a flared foot of sloped plates and a low ring wall of overlapping upright plates.
- **Slits**: four long, horizontal, steel-framed firing slits (18 × 6 su, z 48.5–54.5), dark inside, facing front, back, left and right. Above each, a heavy steel shutter as wide as the slit, swung up to stand upright. No barrels and no occupants are visible.
- **Tarp**: a square, player-colour canvas tarp, peaked over the nest's centre at 65 and stretched to straps at the tower's four corners. The middle of each of its four sides is roughly cut away above each slit, the far two included, with rough, uneven cut edges, slightly frayed. Its four corners remain as arms of loose cloth pulled taut, with tension folds along them, plus a stitched patch or two.
  - The tarp is `TeamColor`. It is the only player colour, as in the concept.
  - Check that it reads at the 64 set in both players' colours.
- **Points**: four empties at the slits' centres, `muzzle` (front), `muzzle.001` (left), `muzzle.002` (back), `muzzle.003` (right), for the occupants' fire effects. This is a proposal to the Director at delivery; the contract allows points the client needs.

## Checks
- likeness against the concept and against the views, measured against the block-out renders at the same scale;
- the footprint;
- exact layout symmetry;
- 32 facings at the 64 and 128 sets, both players;
- one piece at every facing;
- the slits in view from the game camera;
- 4K finish at 0.5 su or more.
