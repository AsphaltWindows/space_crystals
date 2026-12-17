# Brief: the Slinger (Missile and Rifle)

- **Design**: `factions/colonists/units/slinger_missile.md`, `factions/colonists/units/slinger_rifle.md`, `factions/colonists/units/weapon_conversion.md`, `factions/colonists/overview.md > Look (species)`.
- **Kinds**: the Slinger (Missile) and the Slinger (Rifle), two forms of one unit, not in the sim yet: `art/assets/missile_slinger/` and `art/assets/rifle_slinger/` (named as `sabre_legionnaire`/`rifle_legionnaire`; renamed when the sim adds the kinds). One model in `art/kit/colonists.py` (`slinger('missile')`, `slinger('rifle')`), on the Legionnaire's kit (`art/kit/legionnaire.py`: the figure, the gun, the holds, the tail's swing), unchanged.
- **Method**: a Blender Python script (as the Legionnaire): primitives hung on the shared biped rig (`art/kit/biped.py`), posed by two-segment IK.
- **Look**: the concepts the user chose on 2026-12-16, L10-P-SM37 (missile form) and L5-N-LG56 (rifle form), `previews/slinger/`; `style_guide.md > Colonists > The Slinger`. One unit family wears one kit (the user, 2026-12-16): the Legionnaire's armour, helmet, eyes, legs, tail and gun exactly; no sabre.

## Size and footprint
- HeavyInfantry, Silhouette a near-circle **41 su** across; drawn inside it. The tail's tip about 15 su from the middle; the raised launcher's mouths about 11 su, its cage's end about 9 su: inside.
- **38.5 su** to the helmet's top (the humans' 35 su x 1.1, as the Legionnaire). The stowed launcher rises about 4 su above the helmet (its mouths at about 42 su).
- Origin at the unit's middle on the ground; front +X.

## The launcher
One rigid part, the same in both forms (the user: "The grip should stay a constant distance from the end of the barrel"), about 19 su long, from round 13's block-out (`art/studies/0005_infantry/figures_col13.py`):
- a cage, a third of its length: pearl rings at each end, five pearl ribs round an antimatter core glowing violet in both forms;
- a pearl collar; three slim pearl barrels bundled side by side (about 1.2 su across), one per missile of the salvo;
- the player-colour band, about 3 su behind the mouths; the dark grip about 5 su behind them: a short rail along the barrels, a handle standing out from it, square to them;
- on a hinge behind the left shoulder (the character's own left; the gun hand is the right), on a dark mount on the back.

The hinge swings the launcher in a plane turned **45 degrees to the figure's left** of its front: both paintings show it so. The raised launcher in L10-P-SM37 lies across the shoulders aimed front-left and up (its cage's end and its mouths land within a native pixel of the painting's at the concept's facing, which the unturned block-out missed by 2 to 6 px); the stowed one's handle in L5-N-LG56 stands out to the front-left (with the rifle form's chest turned 15 degrees to the right, the same 45 degrees).

## Forms
| Form | Launcher | Hands | Gun |
|---|---|---|---|
| Missile | raised: tilted 63 degrees forward from upright on its hinge (aimed about 27 degrees up), the cage behind the head; the barrels' last 0.8 su glow violet (the painting's lit tips) | the left on the handle under the barrels; the right hangs by the holstered gun, pumps in the run | holstered at the right hip as the Legionnaire (Sabre)'s, its muzzle dark (style guide) |
| Rifle | stowed upright behind the left shoulder, the cage behind the back: only the barrels, the band and the grip show above the shoulder; the mouths dark | the Legionnaire (Rifle)'s hold (`legionnaire.HOLD['rifle']`, the chest turned 15 degrees) | at the right shoulder, the Legionnaire (Rifle)'s |

## Parts and points
- One part, `body` (class `infantry`: 16 facings).
- Missile form: three points, `muzzle`, `muzzle.001`, `muzzle.002`, at the three barrels' mouths (a salvo is three missiles, one per barrel). Rifle form: `muzzle` at the gun's muzzle face (the Legionnaire's).

## Materials
- `TeamColor` (player colour): the shoulder domes and the chest panel (the Legionnaire's), and the launcher's band.
- Fixed lights, the same for every player, lighting nothing: the eyes pale blue; the launcher's core violet (both forms); the barrels' tips violet (missile form); the gun's muzzle violet (rifle form).
- The launcher pearl, its grip, hinge and mount dark gunmetal.

## Poses and animations
| Animation | Frames | Notes |
|---|---|---|
| `idle` | 1 | The Legionnaire's stance; the forms as above. |
| `move` | 8, `clock = "stride"` | The shared run at 176 su/s (the Legionnaire's MaxSpeed); the launcher rides on the chest, the left hand stays on its handle (missile form); the tail swings. |
| `fire` | later | Missile: Aim 3/32 s, Firing 3/32, Cooldown 4/32, Reload 22/32 (1 s); three missiles 1/32 s apart. Rifle: the Legionnaire (Rifle)'s. |
| conversion | later | The swap between forms (4 frames): the launcher swings on its hinge by its handle while the gun is drawn or holstered. |

## Open
- The Legionnaire (Sabre)'s holstered gun glows at its muzzle in its model; the style guide has it dark. The Slinger's is dark.
- The missile form's three muzzle points: one per barrel; whether the client uses one or each in turn is the Director's.
