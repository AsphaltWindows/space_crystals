# Brief: the Subterranean Transport

- **Design**: `factions/syndicate/units/subterranean_transport.md` (Lore, Look, Rear hatch, Burrow, Surface, Looks, the stats).
- **Kind**: `SubterraneanTransport`, the Syndicate's burrowing infantry transport (a DrillUnit).
  - It carries 4 infantry, who board and unload at the rear.
  - Above ground it drives as a tracked vehicle.
  - Burrowing and surfacing each take 2 s; it ends up one of its own lengths ahead, underground. Since 1100 it stays on one spot meanwhile (its start spot while burrowing, its end spot while surfacing); the forward creep is drawn only.
  - Underground it is hidden from other players; its owner sees an outline.
- **Method**:
  - a Blender Python script built from primitives and modifiers, as the other vehicles are;
  - it uses the shared stage (`art/stage.toml`) and the finish kit (`art/kit/finish.py`);
  - **materials**: the Syndicate's, from the Shadebringer's approved components (`art/approved/shadebringer/components/SB-r3/`) and the Laser Battery's build: near-black steel, amber lights, the player-colour panels.
- **Look**:
  - The user approved concept ST3-B on 2026-12-25 ("Approved"): `previews/subterranean_transport/concept_{front,rear,side}.jpg`.
  - The orthogonal views STV were approved the same day ("Approved transport"): `previews/subterranean_transport/views.jpg`.
  - The originals are in `art/approved/subterranean_transport/`, with the exact block-out renders the views were painted over (`views/STV/blockout-*.png`, `ortho.json`: 0.2 su per px).
  - The block-out script is `art/approved/subterranean_transport/concept/ST3-B/pt2.py` (`job_pt2('BH')`, and `measure.json`). Its numbers are the model's starting point.
  - How the concept got there, in the user's words:
    - round 1: "I'm not sure about the drill yet but we want a sleeker body. And we want a double set of treads so that when it's underground one is pushing against the floor and one against the ceiling";
    - round 2: "I like the treads in B", then "Ok lets just go with B" (the cutter disc).
- **Standing taste**:
  - edgy, not cartoony; the Syndicate's dark, sleek look;
  - exact left–right symmetry;
  - previews must not lie;
  - nothing round or bulbous, no domes.

## Size and footprint
- **Silhouette**: 128 × 88 su, a rectangle. The pilot bit's point reaches 8 su past the front: a thin part, within Drawn Size's 8 su.
- **Treads**: four, one at each corner of the tube.
  - The bottom pair stands on the ground: 32 su wide each, flush with the sides, y ±12..±44 (TrackWidth 56).
  - The top pair mirrors them above, with their belts facing up: a look the user asked for, not in the design's numbers. It doesn't change the footprint.
- **Height**: 60 su.
- **Origin**: at the middle on the ground; front +X.

## Parts
One part, `body` (a turretless vehicle, 32 facings).
- **Tube**: a long octagonal-section armoured tube, nose to tail, near-black, with chamfered angled faces and a slightly tapered tail.
- **Treads**: four driven tracks with sprockets, idlers, road wheels and deep grousers.
- **Cutter head**: full-face, as wide and tall as the tube.
  - a shallow faceted cone face;
  - six bold radial arms with three large teeth each, and six rim teeth;
  - a hub and a pointed pilot bit;
  - an amber bearing ring joining it to the tube.
  It turns about the long axis: a separate object, so animation can spin it.
- **Rear ramp door**: framed, hinged at the bottom, between the bottom treads, with an amber light over it. Built so it can swing down for loading.
- **Lights**: a narrow amber sensor slit behind the cutter head, and small amber running lights along the flanks.
- **Player colour** (`TeamColor`) only on:
  - the band along each flank, between the tread pairs;
  - the door's frame.
  It must read at the 64 set in both players' colours. Nothing on the cutter head or the treads.
- **Points**: none needed (it has no weapon). The door's hinge is an empty, for the unload animation.
- **Finish**:
  - matte near-black steel with brighter scuffed edges;
  - the cutter head bare worn steel with brighter cutting edges;
  - 4K finish detail of 0.5 su or more.

## For the animation stage (not now)
- **Move**: the treads run (all four), and the cutter head turns slowly.
- **Burrow** (2 s, 64 frames at 32 fps): the cutter head spins up and the vehicle sinks nose first and forward into the ground **within its own footprint** (1100: the drawing stays on the start spot), with dirt thrown up. **Surface** (2 s): it rises nose first and forward **within its end footprint**, one length ahead, tail last. How the ground cut is drawn (a mask, a dirt effect) is to be agreed with the Director.
- **Unload / board**: the rear door swings down and up.
- **Burrowed**: drawn as an outline to its owner, by the client.

## Checks
- likeness against the concept and the views, measured against the block-out renders at the same scale;
- the footprint, and the pilot point within 8 su;
- exact symmetry;
- 32 facings at the 64 and 128 sets, both players;
- one piece at every facing;
- the cutter head reading as a toothed disc at the 64 set, not as noise;
- specks within the Syndicate's baseline: the approved Shadebringer's count on the same measure;
- 4K finish at 0.5 su or more.
