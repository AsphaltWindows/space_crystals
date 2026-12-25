# A0007 — May raised gun barrels overhang the Silhouette by more than 8 su?

- **Date**: 2026-12-25T10:30:00Z
- **Blocking**:
  - the Twister's barrels: the user asked for "more prominent" barrels;
  - the Artillery Rig's components: its approved deployed barrel overhangs by about 69 su.
- **Docs**: `core/art_direction.md > Drawn Size` ("thin parts (barrels, antennas, launcher tubes) may overhang it by up to 8 su"; "So what the player sees matches what collides and where range is measured from"); `factions/gdo/units/twister.md > Look`; `factions/gdo/units/artillery_rig.md > Look`

## Question
Does the 8 su overhang limit in Drawn Size apply to gun barrels that are **raised** (anti-air guns, a deployed artillery piece)? Or may a raised barrel reach further out, in plan, than 8 su past the Silhouette?

## Context
- **The Twister** (104 × 60).
  - The user approved concept TW1e3, with four long anti-air barrels raised steeply.
  - On the model, the user asked: "It would be nice for the barrels to be more prominent. They probably don't need to be raised that high also. Can be lowered a few degrees."
  - Under the 8 su limit, lowering the barrels makes them shorter, since a lower barrel reaches further out in plan. At 54° they can be 51.8 su long (at 57°, 56.3). On screen they are about half the length the concept paints.
  - Thicker, brighter tubes help them read, but the length can't grow under the limit.
- **The Artillery Rig** (184 × 120).
  - The user approved concept AR4c and its orthogonal views on 2026-12-25.
  - Deployed, its long barrel is raised to 45° with the muzzle at x 161 su, about 69 su past the Silhouette's front (92 + 8 = 100 allowed).
  - Under the limit, the barrel would have to be about half as long, or raised much more steeply. Either changes the approved look: the user wanted "an incredibly high power high caliber artillery weapon".
- **Why it matters:**
  - A raised barrel is high above the ground, so its overhang doesn't sit where other units stand. It reads as height, not footprint.
  - Range is measured from the Silhouette either way.
  - Level barrels (the Raptor's launcher, tank guns) are not affected.

## Options
- a. **Raised barrels are exempt** (the Art Director's recommendation): the 8 su limit applies to barrels at rest or level. A barrel raised above about 30° may reach out as far as its look needs, within its own facing's sprite cell. Hulls, wheels and tracks still fill the Silhouette.
- b. **A larger limit for raised barrels**, for example up to one grid unit (64 su) past the Silhouette. The Artillery Rig's barrel would still need shortening by about 5 su.
- c. **Keep 8 su for everything**: the Twister's barrels stay about 52 su; the Artillery Rig's deployed gun is redesigned shorter or steeper, and the user re-approves its concept.

## Correction (2026-12-25, after the Artillery Rig's first model review)
The Artillery Rig's overhang measured on the built model is larger than the 69 su above. 69 su was measured with the turret pointing straight ahead. With the turret turned sideways, the muzzle overhangs the Silhouette by about 81 su, and the muzzle brake's corner by about 88 su. So option b (up to 64 su) would need about 34 su off the barrel, not 5. Option c can't be met with the barrel at 45°. The barrel's length is one parameter in the model, so whatever the answer, it's a single change.
