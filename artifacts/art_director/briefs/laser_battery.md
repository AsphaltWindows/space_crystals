# Brief: the Laser Battery

- **Design**: `factions/syndicate/units/laser_battery.md` (Lore, Look, Deploy, TurretAttributes, the stats).
- **Kind**: `LaserBattery` and `LaserBatteryDeployed`, the Syndicate's mainstay laser vehicle on treads.
  - Mobile, it fires a red beam at ground targets within a narrow 30° arc. The turret turns at 120°/s.
  - It deploys in 1.5 s: it anchors on four pairs of legs, raises the cannon, and then targets only air.
  - Deployed, the turret turns all the way round at 180°/s.
  - It undeploys in 1.5 s.
  - The crew is enclosed.
- **Method**:
  - a Blender Python script built from primitives and modifiers, as the other vehicles are;
  - it uses the shared stage (`art/stage.toml`) and the finish kit (`art/kit/finish.py`);
  - **materials and cab**: the Shadebringer's approved components (`art/approved/shadebringer/components/SB-r3/`; the cockpit, near-black body, amber lights, the player-colour panels). The design gives the Laser Battery the Shadebringer's cab.
  - **the laser's look**: the Guard's approved laser (`art/kit/components/guard_laser.py`): red light tubes and a red lens.
- **Look**:
  - The user approved concept LB4c with player-colour scheme E on 2026-12-25 ("I like E approved"): `previews/laser_battery/concept_travel.jpg`, `concept_deployed.jpg`.
  - The orthogonal views LBV were approved the same day ("Approved"): `previews/laser_battery/views.jpg`.
  - The originals are in `art/approved/laser_battery/`, with the exact block-out renders the views were painted over (`views/LBV/blockout-*.png`, `ortho.json`: 0.2 su per px).
  - The block-out script is `art/approved/laser_battery/concept/LB4c/lb4.py` (variant c; `measure_c.json`). Its numbers are the model's starting point.
  - The concept shows the deployed boom turned 45° to the left. The views show it straight ahead; both are the same model.
  - How the concept got there, in the user's words:
    - round 1: LB3 is "the most promising but I'd like some indication that it's a laser weapon (similar to the guard's weapon) and I think the laser cannon base (turning part) should be a little more raised and the gun shouldn't look like it's resting on the cockpit; there should be some secondary support on which it can do the minor rotation. Also we're going to need the deployed version";
    - round 2: "I like the idea of 2 support legs from every corner, but that means the treads cannot start from the very edge of the vehicle but from a little bit closer to the center … The secondary support needs a little work and the beam cannon needs to almost have a downward tilt when in anti-ground mode. I don't like the player line color on the weapon";
    - round 3: "I said I don't want player color on weapon and I want it to tilt downwards in default anti ground position (meaning its origin base be taller)";
    - round 4: "12 degrees might be a bit too much of a downward slope … we can fit a few more batteries in front of the rotating base"; "The A legs were the ones that looked quite good";
    - "Why can't those new battery cells be connected just like the original ones?"; "maybe we can also squeeze a fourth one in between cockpit and the turret base";
    - LB4c: "I like it except we need a slightly less arbitrary way to do player color on it, otherwise it's great";
    - player colour: "What about the tops of the 4 'posts' in the corners and then the horizontal stripes on the sides"; "I like E approved".
- **Standing taste**:
  - edgy, not cartoony; the Syndicate's look is dark, stealthy and sleek;
  - exact left–right symmetry;
  - previews must not lie.

## Size and footprint
- **Silhouette**: 128 × 80 su, a rectangle. Travel fills it: the block-out is 127.8 × 80.
  - Drawn inside it, apart from thin parts up to 8 su over (contract, the drawn-size rule).
  - **Deployed, the leg pads stand 8 su past the outline** on every side (144 × 96), as in the approved concept and views. The struts are thin parts; the 11.5 su pads are at the limit. The builder reports the exact overhang, and I raise it with the user at the components stage if it's over 8.
  - The deployed beam cannon, raised to 65°, reaches at most 6.1 su past the outline at any yaw (measured by the Opus review of the components, 2026-12-25; first estimated at about 3). That's inside the 8 su allowance, so question A0007 doesn't hold it up.
- **Treads**: 16 su wide each, flush with the sides (TrackWidth 64), as the design says. They are shortened to x −48..48, 16 su in from the hull's ends, to leave room for the corner legs.
- **Height**:
  - travel 65 su (the pedestal's hinge at 60);
  - deployed 155 su to the raised cannon, with the hull lifted 2.5 su.
- **Origin**: at the middle on the ground; front +X.

## Parts
`hull` and `turret` (contract). The turret turns ±15° when mobile and 360° when deployed, and casts its own shadow (`turret_caster`).
- **Hull**:
  - **Treads**: two tracks under side fenders.
  - **Body and deck**: the near-black Syndicate body.
  - **Cab**: the Shadebringer's enclosed cockpit at the front (x 34..64), with its amber lights.
  - **Corner columns**: four leg housings, one at each corner (x ±50..63.5, |y| 23.8..40): a hood over two open bays with a corner post.
  - **Battery banks**: the rear bank and the front bank of four cells, built alike. The front bank runs from the pedestal's base to the gantry, under the boom, with its bus cabled to the pedestal like the rear bank's.
  - **Gantry**: the cradle behind the cab. Raked struts each side and a crossbeam carry a curved traverse rail (±17° about the pedestal's axis), on which the boom rests and makes its small turn. The boom never rests on the cab.
- **Legs** (hull; animated by the deploy): two per corner, round 2 A's splayed outrigger legs. Each has a big knuckle block, a 6.5 su sleeve, two rams and an 11.5 su ground pad.
  - In travel, they fold into the corner columns.
  - Deployed, they swing out at 27–29° from vertical and lift the hull 2.5 su.
- **Turret**:
  - **Pedestal**: tall, at x −22, with a flared base, a round column and a heavy ring bearing (the lower race is hull, the upper race turns). The hinge is at 60 su.
  - **Boom**: an open truss boom.
    - Travel: sloping 6° down over the cab to rest on the gantry's rail, with the lens front at x 60, z 51.4. It never reaches past the nose.
    - Deployed: raised to 65°.
  - **Emitter**: slim, inside the boom, with a red light tube along each side and a red lens in a ribbed collar. Deployed, it slides 18 su out through guide shoes.
- **Points**:
  - `turret_pivot` on the pedestal's axis;
  - `muzzle` at the lens's front, in each pose.
- **Player colour** (`TeamColor`), scheme E only:
  - one unbroken band along each side, running onto the cab;
  - the flat tops of the four corner columns.
  It must read at the 64 set in both players' colours. Nothing on the boom, emitter, pedestal, gantry, cells or deck.
- **Finish**:
  - the Shadebringer's near-black panels with fine seams and amber marker lights;
  - the laser's red tubes and lens glowing;
  - the cells, with their strips and end caps;
  - 4K finish detail of 0.5 su or more.

## For the animation stage (not now)
- **Deploy** (1.5 s; undeploy is the reverse): the legs swing down and lift the hull 2.5 su; the boom rises off the gantry to 65°, and the emitter slides out. The order of these is to be agreed with the user.
- **Fire**: a constant thin red beam with surges. The beam and surges are effects; the lens glow pulses with each surge.
- **The modes in the contract** (two unit types, the turret's ±15° arc when mobile, the deploy frames) are for the Director at delivery.

## Checks
- likeness against the concept and the views, measured against the block-out renders at the same scale;
- the footprint in both poses, and the pads' overhang;
- exact symmetry;
- 32 facings at the 64 and 128 sets, both players;
- the turret at ±15° (travel) and at 8 angles (deployed) over the hull, with no clashes against the gantry, cab or cells;
- one piece at every facing;
- the red laser and the player colour told apart at the 64 set in both players' colours (P2 is red);
- 4K finish at 0.5 su or more.
