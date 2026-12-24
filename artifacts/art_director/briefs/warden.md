# Brief: the Warden

- **Design**: `factions/colonists/units/warden.md` (Look, UnitBase, TurretAttributes, the torpedoes).
- **Kind**: `Warden`, the Colonists' slow, heavy ranged fire-support hover vehicle. It has a crew of two: a pilot in the hull and a gunner in the turret. It fires unguided antimatter torpedoes from a raised turret that turns all the way round (180° per second).
- **Method**:
  - a Blender Python script built from primitives and modifiers, as the Lancer is;
  - it uses the shared stage (`art/stage.toml`), the finish kit (`art/kit/finish.py`) and the Colonists' kit (`art/kit/legionnaire.py`, `art/kit/colonists.py`);
  - it shares the Lancer's metal, crystal and thruster-glow materials (`scratchpad/components/lancer_hull/`), so the two read as one faction;
  - the antimatter generator follows the Slinger's launcher (`kit/colonists.py`: the cage round a glowing core), much bigger.
- **Look**:
  - The user approved concept WA1h3 on 2026-12-24 ("Lets go with Wa1h3"), `previews/warden/concept.jpg`.
  - How the concept got there, in the user's words:
    - "both cockpits should be closed";
    - "the turret is a torpedo launcher";
    - "redo the platform and then neck of the turret";
    - "the omnidirectional thrusters should be split also and then slit shouldn't have them (and the purple light)";
    - the trapezoid base (change 1000);
    - WA1g3's platform style.
  - The orthographic views WAV2 were approved the same day ("Warden approved"), after "Lets reduce the number of omnidirection thruster segments": `previews/warden/views.jpg`.
  - Originals are in `art/approved/warden/`.
- **The views' known slips (not followed)**:
  - the top view draws the platform narrower and more tapered than the design, about 48 su at the front and 70 at the back;
  - the front and back views draw the vehicle taller than the side views do.
  - So the plan follows the design (below), and the heights follow the side views.
- **Standing taste**:
  - vehicles edgy, not cartoony; no cartoony domes;
  - no circular eye or mouth shapes;
  - exact left–right symmetry;
  - previews must not lie.

## Size and footprint
- **Silhouette** (change 1000): a trapezoid with rounded corners, 112 su long, 68 su wide at the front and 84 su at the back. Drawn inside it.
- **Height**: from the side views, measured against the 112 su length (about 51 su to the generator's top). Report it.
- **Hover**: the platform floats a few su above the ground, as the Lancer's does (its belly 4.4 su up). Use the same height unless the side views clearly show otherwise.
- **Origin**: at the middle on the ground; front +X.

## Parts
Two parts (a turreted vehicle: 32 facings each).

**`hull`**: a relatively flat trapezoid hover platform, after WA1g3's and WA1h3's style:
- **Deck**: a central deck between two side sponsons, with bevelled armour plates, panel lines, bolts and small vent grilles.
- **Thrusters** (the user, 2026-12-24: "1 section for each corner that bends around it and then one along the longer sides. The corner sections should cover the shorter sides entirely. So 6 segments total"): violet hover-thruster glow round the platform's lower edge in 6 long segments with short dark gaps:
  - four corner segments, each an L round one corner. The two front ones cover the whole front edge up to the slit; the two rear ones cover the whole back edge, meeting at a short gap on the centre line;
  - one segment along the middle of each long side.
  - Concept backfill WA1h3f and views WAV3 approved 2026-12-24 (`art/approved/warden/concept/WA1h3f/`, `views/WAV3/`); they replace WA1h3's and WAV2's segments.
- **Front slit**: a plain dark cut at the front, down the centre line, with no glow.
- **Pilot's canopy**: slightly forward of the centre (design), a faceted violet crystal, never a dome. The pilot is seen through it as a dark silhouette.
- **Markings**: a blue diamond on each side of the pilot's canopy, and blue chevrons on both rear corners.
- **The turret's tower**: behind the cockpit, a stepped two-ring tower (the turret's neck and foot) with a small violet light.
  - The rotating part is the turret. The hull keeps only the fixed lower ring, so the turret's own foot can turn on it.
  - Settle the split at the ring's seam.
- **`turret_pivot`**: on the centre line at the tower's centre, about x −12 by the top view. Measure it.

**`turret`**: origin at the pivot; it turns 360° (TurnRate 180° per second):
- **The launcher**: one short, wide torpedo launch tube with the glowing violet torpedo nose at its mouth, pointing forward at rest. It sits low and level as the views paint it; the torpedoes fly flat.
- **Gunner's canopy**: a small faceted violet crystal canopy on top, with the gunner's silhouette inside.
- **Antimatter generator**: at the back of the turret, lying crosswise:
  - a cage of bars between two heavy end rings, round a glowing violet core;
  - the Slinger's launcher cage, much bigger.
- **Point**: one, `muzzle`, at the tube's mouth.
- **`turret_caster`** (contract; note 0016): a mesh among the turret's descendants, required because the turret turns all the way round. It is a solid of revolution about the vertical through the pivot, roughly the turret's body (foot, body, generator) without the tube, closed and watertight. It is never seen and casts only on the hull's render.

**Crew**: two Colonists, the pilot and the gunner. Build them seated from the Legionnaire's kit, as simple as they can be while reading as figures through the crystal: dark silhouettes, as painted.

**The full turn**: every turret angle must stay on its pivot over the hull, and the generator must clear the platform's edges and the pilot's canopy at every angle. Report the smallest clearance.

## Materials
- **`TeamColor`**: the blue diamonds and the chevrons, as painted.
  - Report the share of the sprite they cover.
  - If it is well under the Lancer's, put a player-colour option on the sheet for the user to decide (a band on the turret, for example). Don't change the look without the user.
- **Fixed glows**, the same for every player and lighting nothing:
  - the violet thrusters;
  - the torpedo nose;
  - the generator core;
  - the tower's small light.
  - Keep them inside the shimmer and flash limits the Lancer builds use.
- **Crystal canopies**: violet, faceted, with flat facets that catch the sun.
- **Metal**: silvery warm-grey Colonist metal with the 4K finish (seams, bolts, panel lines and wear of 0.5 su or more), as WA1h3.
  - The user asked for a darker body on the Lancer's views.
  - Show the Warden beside the Lancer build on the sheet, and put "the Lancer's darker body, or WA1h3's lighter one?" under "For you to decide".

## Animations (later, after the model is approved)
| Animation | Notes |
|---|---|
| `idle` | Still, or a slow thruster shimmer if the user wants it. |
| `move` | The thruster glow brightening. |
| `fire` | The torpedo leaves the tube with a flash and a small recoil, on the attack's clock (Aim 0.25 s, Firing 0.125 s). |
| `death` | To be settled with the user. |
