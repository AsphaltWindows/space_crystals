# Brief: the Prayer-mobile

- **Design**: `factions/cults/units/prayer_mobile.md` (Look, UnitBase, its casts).
- **Kind**: `PrayerMobile`, the Cults' caster vehicle. It is wheeled, carries a megaphone and has **no weapon**. It boosts nearby Cults infantry and silences enemies in front of it. Its crew of two (a driver and a preacher) is why it costs 2 Recruits.
- **Method**: a Blender Python script built from primitives and modifiers, using the shared stage (`art/stage.toml`), the finish kit (`art/kit/finish.py`) and the Cults' kit (`art/kit/cults.py`). The crew are built with the Cults' shared Recruit body, as the Seeker's crew are (`scratchpad/components/seeker_gun/seeker_crew.py`).
- **Look**:
  - The user approved concept PM3g on 2026-12-23 ("I like it"), `previews/prayer_mobile/concept.jpg`. It is PM3, picked with "close the cabin with another canopy and have a triple rectangular horn instead", then "point them in different directions and center them better", the canopy evened ("the new canopy isn't quite even"), and the horns made symmetric ("still not symmetrical").
  - The orthographic views PMV2 were approved the same day ("Ok with prayermobile"), `previews/prayer_mobile/views.jpg`.
  - Originals are in `art/approved/prayer_mobile/`.
- **The user's look** (0952): a repurposed civilian vehicle, "maybe like a small ambulance", very rugged; the megaphone on top; a crew of a driver and a preacher.
- **Standing taste**:
  - vehicles edgy, not cartoony;
  - exact left–right symmetry where the vehicle is symmetric (the horn cluster above all);
  - previews must not lie.

## Size and footprint
- **Silhouette**: 88 × 52 su (length × width), a rectangle (0951), drawn inside it.
- **Height**: from the side views, measured against the 88 su length. The box stays 0.69 as tall as it is wide from behind (the user, 2026-12-24: "Keep as built"; the back view's 0.88 was "a little tall").
- **Origin**: at the middle on the ground; front +X.

## Parts
One part, `body` (a vehicle: 32 facings). The horns don't turn in play. It is made of:
- **Body**: a rusty, repurposed small box ambulance. At the front, a bonnet with a grille, two headlights and a tubular bull bar. Behind it, a tall boxy body of riveted rusty panels with a riveted plate on each side.
- **Wheels**: four rugged off-road wheels.
- **Cab**: open, with a welded roll cage, covered by a blue cloth canopy stretched level over the cage and roped down at its four corners.
- **Crew**: the driver (at the wheel) and the preacher (one arm raised) side by side under the cab canopy, in the Cults' clothing with player-colour head wraps and scarves.
- **Rear tarp**: a blue cloth tarp lying low over the rear part of the box roof, lashed down at its corners.
- **Horn cluster** (the user, 2026-12-24: chipped off-white enamel, about 1.5 times larger, PM3g-H2c), exactly as PM3g and the top view otherwise, built from the block-out `art/wip/scratch/prayer_mobile/horns_blockout.py` and mirrored exactly:
  - one round bolted mount on the roof's centre line, just behind the cab canopy;
  - a post, and a crossbar across the roof;
  - three rectangular flared horns. The middle one sits on the mount and points straight forward; the outer two sit at the crossbar's ends, turned out 40° to either side.
- **Jerry cans**: two, strapped to the box's **right** side near the rear. None on the left or the rear doors; the back view's slip is not followed.

## Materials
- `TeamColor`: the cab canopy, the rear tarp, and the crew's head wraps and scarves. Use the Cults' team roughness, 0.9.
- **Finish**:
  - rusty, worn metal with the 4K finish (rivets, seams and rust patches of 0.5 su or more);
  - worn cloth with folds and rope ties;
  - dark rubber tyres.
- No glowing parts. The headlights are lit only if the user asks.

## Animations (later, after the model is approved)
| Animation | Notes |
|---|---|
| `idle` | The preacher's arm raised, as painted. |
| `move` | The wheels turning. |
| Casts | To be settled with the user against the design's casts. |
| `death` | To be settled with the user. |
