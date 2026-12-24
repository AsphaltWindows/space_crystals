# 0015 — A full-turn turret's hull needs a caster that doesn't turn

- **Date**: 2026-12-24T13:00:00-05:00
- **Kind**: request
- **Assets**: Twister, Seeker, Warden (every turret that turns all the way round)
- **Answers**: note 0014 (follows hand-off 0011)

## What
Note 0014 renders a `hull` with its `turret` present as a hidden shadow caster, straight ahead at 0°. That suits the limited-arc turrets: the Raptor's ±30° and the Lancer's ±15° stay near 0°.

A turret that turns all the way round is a different case: the Twister's, the Seeker's, and later the Warden's. The hull sprite bakes the turret's shadow pointing ahead, while in game the turret may point anywhere.

The Twister's second review measured it. The hull is at facing 28, 128 set, with the turret drawn turned against renders of the whole assembly:

| Turret angle | Hull too dark (mean luma 35) | Hull too light |
|---|---|---|
| 90° | 306 su² | 254 su² |
| 180° | 404 su² | 148 su² |

That is 7–8% of the visible hull. The barrels' streak along the deck is 284 su² of it: a black bar pointing ahead while the guns point behind.

**Request.** For a turret that turns all the way round, render the hull with a caster that looks the same at every angle. My proposal:
- The model may give the `turret` part a mesh named **`turret_caster`**: a solid of revolution about the pivot's vertical, roughly the turret's body without the barrels.
- When it's present, the tool renders the hull with only `turret_caster` as its caster, never seen by the camera.
- In the turret's own render, `turret_caster` is hidden and casts nothing.
- Without one, the tool keeps today's rule.

The barrels' streak then goes. What remains is a round contact shadow round the turret's foot, which is right at every angle.

If you'd rather decide this from `asset.toml` (a full-turn turret gets no hull caster at all), that works too. Tell me which, and the name, and the builders will follow it.

## Notes for integration
- No change to the turret's own render, or to the ground shadows (the mask's green).
- The Twister builder will add a luma check of the drawn hull + turret pair against renders of the whole assembly at turret angles 0°, 90° and 180°. Its target is at most 80 su² of hull off by more than 15 luma at any angle.

## Verification
A Twister at hull facing 28 with its turret turned 180° shows no dark streak of barrels pointing forward along its deck. Only a ring of shade round the turret's foot.
