# Brief: Hand of Heaven (Cults)

- **Design**: `factions/cults/units/hand_of_heaven.md` (Look; TurretAttributes; Placeholder stats); changes 1077, 1080–1092, 1102; Director note 0022 (drawing layers).
- **Stage**: components (concept approved 2026-12-25, H3a with two bands; views approved 2026-12-26, HOHV-H3a).
- **Approved look**: `art/approved/hand_of_heaven/concept/H3a-2b/` (paintings `H3at-C.png` travel, `H3ar-C.png` raised; the block-out `hoh1.py` build H3a-t; `measure_band.json`); `art/approved/hand_of_heaven/views/HOHV-H3a/` (seven painted views; the exact block-out renders and `ortho.json` at 0.190 su per px).

## What it is
The Cults' long-range shoot-and-scoot ballistic missile launcher: a long, narrow tracked chassis built from scavenged parts, with little armour. It carries one big, plain ballistic missile (120 × 13 su), pale and worn, with a dark nose cone, small tail fins and two blue bands. The missile travels lying on a counterweighted A-frame erector of scrap girders, hinged at the rear. It is raised almost upright during the long Aim, then launched; the empty erector lowers as the vehicle drives off and reloads. A wide roll-cage cab sits right at the front, with a blue cloth canopy and side flaps and a driver in a blue head wrap. An exposed engine block sits behind the cab, under the missile's nose, with twin radiators on the track guards. In travel, the missile's front rests in a strapped rest on the A-frame's front cross-member, clear of the canopy (4.5 su in plan).

## Footprint and size
- Silhouette **128 × 68 su**; treads 12 su wide, flush with the sides (TrackWidth 56).
- Block-out box: travel 143.1 × 68 × 56.4; raised 152.5 × 68 × 141.7.
- Drawn Size: lying down, only thin parts may reach past the outline, by at most 8 su. Raised, the missile is a raised barrel and exempt (1077).
- **1153 (answers A0011):** the Silhouette stays 128 × 68 and, lying down, the whole vehicle is drawn inside it: the cab, canopy, driver, turntable, table and yoke included. Only thin parts (the missile's tail fins) may pass, by at most 8 su. The approved layout passed by up to 7.6 su at the front and 6.7 at the rear, so its layout is being refitted with the user (a shorter missile or a lower cab).

## Parts and points (contract)
- **`hull`**: the chassis, treads, cab, canopy, driver, engine, radiators and deck stowage.
- **`turret`**: the launcher, meaning the small turntable and yoke, the A-frame erector with its counterweight and rams, the rail, and the missile. TurnAngle is only **20° total** (±10°) at 180°/s; aiming is mostly done by turning the hull. There is no turret housing.
- **`turret_pivot`**: the turntable's centre.
- **`muzzle`**: provisionally the raised missile's nose tip, because the missile itself is the projectile. To be confirmed with the Director at delivery.
- **Drawing layer (note 0022)**: `[layers.turret] layer = "raised"`, with `animations` listing only the raised ones.

## Player colour
The cab canopy and its side flaps, the two missile bands, and the driver's head wrap and scarf (`TeamColor`). The concept's share at 64 is 8.3% in travel (facings 4 and 20) and 6.9% raised. Band 1 is about 100 px at 64, band 2 about 130 px.

## Poses and animations (for the components: parameters; names settled at the animation stage)
- `raise` 0…1: travel (lying on the A-frame) to raised (the raised block-out's angle; the rams extended).
- `missile` on/off: the empty launcher after the launch.
- `yaw` ±10°: the launcher on its turntable.
- Animations, later: idle, move, raise (during Aim), launch, lower. Their frame counts come from the contract's attack clock.

## Faction look
- The Cults' rugged, scavenged rusty scrap steel, with riveted and welded seams, worn edges, dark tracks, grime, clean blue cloth and paint, and a pale worn missile.
- Reuse the materials of the approved Bastion (BA-r3) and Prayer-mobile (PM-r6) components; reuse the Prayer-mobile's crew and cloth where they fit.

## Open
- Whether a **Blight Payload** missile must look different from a Smite missile. The design gives a toggle, not a look. To ask the Designer before the animation stage.
- Whether the launcher stays centred while lying down. In travel, a ±10° yaw swings the missile's nose about 20 su sideways over the cab. The component checks report the clearance.
