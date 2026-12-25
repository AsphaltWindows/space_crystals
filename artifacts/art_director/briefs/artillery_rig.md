# Brief: the Artillery Rig

- **Design**: `factions/gdo/units/artillery_rig.md` (Lore, Look, modes, TurretAttributes, the stats).
- **Kind**: `ArtilleryRig` and `ArtilleryRigDeployed`, the GDO's long-range artillery.
  - It cannot attack while mobile.
  - It deploys in 3 s: it anchors with four stabiliser legs and unfolds the gun.
  - It undeploys in 3 s.
  - Deployed, the turret turns all the way round at 135°/s.
  - The crew is enclosed.
- **Method**:
  - a Blender Python script built from primitives and modifiers, as the other vehicles are;
  - it uses the shared stage (`art/stage.toml`), the finish kit (`art/kit/finish.py`) and the GDO kit (`art/kit/gdo.py`);
  - it uses the Raptor's approved materials (`art/kit/components/raptor_hull.py`) as the GDO base, made darker, heavier and more worn, as the concept shows.
- **Look**:
  - The user approved concept AR4c on 2026-12-25 ("Approve"): `previews/artillery_rig/concept_packed.jpg`, `concept_deployed.jpg`.
  - The orthogonal views ARV were approved the same day ("Approved"): `previews/artillery_rig/views.jpg`.
  - The originals are in `art/approved/artillery_rig/`, with the exact block-out renders the views were painted over (`views/ARV/blockout-*.png`, `ortho.json`: 0.25 su per px).
  - **The deployed back view** was drawn by Nano Banana 2 and trimmed to the block-out's outline. Where it disagrees with the other views or the block-out, they govern.
  - The block-out script is `art/approved/artillery_rig/concept/AR4c/ar4.py` (and `scratchpad/vehicles3/ar4/ar4.py`; `measure_c.json`). Its numbers are the model's starting point.
  - How the concept got there, in the user's words:
    - "it doesn't look quite brutal enough"; "much more in line with the GDO vehicles, very neat and contractor-y. We're looking for something purely made as a weapon of war";
    - "Look at deployed broodwar siege tank for inspiration". This is for us only, never in a prompt; plain words: a heavy fixed-emplacement gun on a broad braced platform;
    - "this unit has no attack while undeployed"; "more of a packed up artillery piece that needs to deploy to really have its power on full display";
    - "the platform of the tank is too thick and really does nothing to help the artillery structure";
    - "Imagine the whole thing is a transformer: when it's deployed it's a super robust sophisticated platform supporting an incredibly high power high caliber artillery weapon, but when it's undeployed it's basically just however the underlying mechanism could be ergonomically folded to be driven around";
    - "think of the torque necessary to hold up a barrel of that size at those angles while it must simultaneously be able to survive high caliber ammunition being shot out of it. I think there should be additional supports that are folded when the rig is packed that attach themselves when it becomes unpacked";
    - "The A legs were the ones that looked quite good."
- **Standing taste**:
  - edgy and brutal, overbuilt, never neat, toy-like or cartoony;
  - exact left–right symmetry, apart from what the design places on one side;
  - previews must not lie.

## Size and footprint
- **Silhouette**: 184 × 120 su, a rectangle, packed and deployed alike. The legs don't make the footprint bigger (the design).
  - Drawn inside it, apart from thin parts up to 8 su over (contract, the drawn-size rule).
  - The deployed barrel's reach is the block-out's, with the muzzle at (161.4, 0, 197.4) at yaw 0. In plan that is about 69 su past the Silhouette, more than Drawn Size's 8 su for thin parts (`core/art_direction.md > Drawn Size`).
  - Question A0007 asks the Designer whether raised barrels are exempt. Until it is answered, the model keeps the approved barrel, built so its length is one parameter.
- **Treads**: 30 su wide each, at the body's edges (TrackWidth 90).
- **Height**:
  - packed 62.8 su;
  - deployed 204 su to the muzzle at 45°, with the mount lifted 10 su.
- **Origin**: at the middle on the ground; front +X.

## Parts
`hull` and `turret` (contract): the turret turns 360° when deployed and casts its own shadow (`turret_caster`).
- **Hull**:
  - **Treads**: two broad tracks with road wheels and heavy guards.
  - **Platform**: a thin, heavy armoured slab with cut corners, clean player-colour bands along its long edges, and low machinery boxes on the deck.
  - **Cab**: a compact armoured crew cab at the front, on the centre line, with a row of vision slits under hoods.
  - **Corner blocks**: four upright armoured blocks, one at each corner, housing the folded legs.
  - **Turntable race**: the fixed ring bearing that the turret sits on.
  - **Travel lock**: a heavy gantry at the rear that clamps the packed barrel, straddling the folded brace.
- **Legs** (hull; animated by the deploy): four heavy hydraulic stabiliser legs, the approved A legs. Each is a thick strut with two exposed rams and a broad ground pad.
  - Packed, they fold up into the corner blocks.
  - Deployed, they swing out and down, with their pads inside the outline (pads x ±70..90, y ±38..58).
- **Turret** (on the race):
  - the turntable ring, with a player-colour band;
  - an open gun cradle: two thick cheek plates braced with gussets round big trunnion bearing housings;
  - a massive breech block and two recoil cylinders;
  - a pair of heavy hydraulic elevating rams to a collar on the barrel;
  - a long spring-cylinder equilibrator outside each cheek;
  - the A-frame truss brace. Packed, it lies folded flat on the deck. Deployed, it swings up and pins onto the barrel's collar.
- **Barrel** (turret): telescoping, in three thick sections with a big boxy muzzle brake.
  - Packed: retracted, facing back at 3° down, in the travel lock.
  - Deployed: run out and raised to 45°.
- **Points**:
  - `turret_pivot` at the race's centre;
  - `muzzle` at the muzzle brake's mouth in the deployed pose.
- **Player colour** (`TeamColor`) only on:
  - the platform's long-edge bands;
  - the turntable band.
  It must read at the 64 set in both players' colours.
- **Finish**:
  - thick, angular slabs of dull dark gunmetal and drab steel, with heavy chamfers, big bolts and deep weld seams;
  - battle-worn: chipped, scorched, rust in the seams, dust on the lower parts;
  - no hazard stripes, lights, ladders, railings or markings beyond the bands;
  - 4K finish detail of 0.5 su or more.

## For the animation stage (not now)
- **Deploy** (3 s; undeploy is the reverse). The legs swing down and lift the mount 10 su. The turret turns from facing back to forward, the travel lock opens, the barrel runs out and rises, and the brace swings up and pins. The order of these is to be agreed with the user.
- **Fire**: the barrel's recoil, the muzzle brake's blast.
- **The modes in the contract** (two unit types, the turret locked when packed, the deploy frames) are for the Director at delivery.

## Checks
- likeness against the concept and the views, measured against the block-out renders at the same scale;
- the footprint in both poses;
- exact symmetry;
- 32 facings at the 64 and 128 sets, both players;
- the turret turned (deployed) at 8 angles over the hull;
- one piece at every facing;
- the legs' pads inside the outline;
- 4K finish at 0.5 su or more.
