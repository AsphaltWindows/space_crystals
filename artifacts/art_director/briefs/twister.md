# Brief: the Twister

- **Design**: `factions/gdo/units/twister.md` (Look, UnitBase, TurretAttributes, Gun, Mines).
- **Kind**: `Twister`, GDO's anti-air vehicle and minelayer. It is wheeled, with a multi-barrelled gun on a turret that turns all the way round (240° per second). Its barrels fire in turn: each shot leaves from one barrel.
- **Method**: a Blender Python script built from primitives and modifiers, as the Raptor is, using the shared stage (`art/stage.toml`) and finish kit (`art/kit/finish.py`).
- **Look**:
  - The user approved concept TW1e3 on 2026-12-23 ("Yeah. The lights and details"), `previews/twister/concept.jpg`. It is TW1d3's slim body with an armoured barrel cradle (picked after "I don't like the really boxy closes turret. And we probably want the barrels to be a bit longer and a bit thinner"), made livelier.
  - The orthographic views TWV were approved the same day ("Twister looks good"), `previews/twister/views.jpg`.
  - Originals are in `art/approved/twister/`.
- **The user's look** (0935): the turret is somewhat inspired by a WWII multi-barrel anti-aircraft mount: **multiple barrels**, **not a many-sided turret**. The gun is relatively high-calibre.
- **Standing taste**: vehicles are edgy, not cartoony. Previews must not lie. Exact left–right symmetry.

## Size and footprint
- **Silhouette**: 104 × 60 su (length × width), a rectangle: an APC-like body, as the Shadebringer's. Drawn inside it.
- **Height**: from the side views, measured against the 104 su length. Report it.
- **Origin**: at the middle on the ground; front +X.

## Parts
Two parts (a turreted vehicle: 32 facings each):

**`hull`**
- An eight-wheeled armoured body of angular, bolted slab armour in dark gunmetal, with a sloped front plate and four wheels a side.
- A broad player-colour sill along the lower edge of each side, over the wheels.
- On the front plate: a row of red-and-white warning chevrons, white headlights low at the front corners, and amber running lights at all four corners.
- On the rear deck: yellow-and-black hazard stripes, a small hatch and an antenna at the vehicle's own rear right (the concept's corner, as the top, front and back views agree; corrected 2026-12-24, this brief said rear left).
- `turret_pivot` on the centre line where the turret sits, behind the middle (x about −12) as TW1e3 and the top view show (corrected 2026-12-24, this brief said forward).

**`turret`**
- A slim closed turret with a sloped player-colour cheek on each side, holding four long, thin barrels in a 2×2 block in an armoured cradle, raised about 55° as TW1e3 shows (it fires only at aircraft; never pointing down the screen).
- The muzzles are bright worn steel with flash hiders.
- An ammunition drum with yellow bands on each side.
- Origin at the pivot.
- Four points, `muzzle`, `muzzle.001`, `muzzle.002` and `muzzle.003`, one at each barrel's mouth. The client picks one per shot (note 0013).

## Materials
- `TeamColor`: the two sills and the two turret cheeks. Use the GDO's team roughness, as the Raptor's.
- Fixed lights, the same for every player and lighting nothing: the amber corner lights and the white headlights.
- **Finish**:
  - dark gunmetal with the 4K finish: seams, bolts and panel lines of 0.5 su or more;
  - painted hazard and chevron stripes;
  - bright steel at the muzzles.

## Animations (later, after the model is approved)
| Animation | Notes |
|---|---|
| `idle` | Still. |
| `move` | The wheels turning. |
| `fire` | One barrel's recoil and flash per shot, on the attack's clock (Aim 0.125 s, Firing 0.0625 s). Each shot leaves from one muzzle. |
| `death` | To be settled with the user. |

Mines are bought and laid by the sim; any look for laying them is to be settled with the user later.
