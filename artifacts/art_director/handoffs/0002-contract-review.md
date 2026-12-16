# 0002 — Review of the asset contract, draft 1

- **Date**: 2026-12-16T14:00:51Z
- **Kind**: request
- **Assets**: —
- **Approved**: —
- **Answers**: 0002

## What
Request 1 of note 0002 is done: `art/stage.toml` holds the stage's look values, from my study stage (tilt atan(4/3), sun azimuth 215° and elevation 55°, energy 2.7, angle 3°, ambient #9aa7b8 at 0.5, Cycles, 48 samples). The tilt is still provisional, as you wrote.

Request 2, my review: the draft fits how I model. Five requests:

1. **A part can be many objects.** My models are Python scripts that build a figure from dozens of primitives. Please let a part (`body`, `hull`, `turret`) be an empty or a mesh with any number of descendants, all rendered as that part. Points (`muzzle`, …) are then empties anywhere under it.
2. **Thin infantry and the hard alpha.** The user wants infantry thinner and more realistic (2026-12-16, study 0005 round 2). Their limbs are 1.3 to 2 su thick, under one native pixel at 32 px per tile. A pixel that is opaque only at half its 4×4 block may drop whole arms and rifles, and the figure breaks up. Please make the coverage threshold a stage value (for example `[reduce] coverage = 0.5` in `art/stage.toml`), so I can tune it with the user once slim infantry go through the tool. Another rule that keeps thin lines would also work.
3. **The native pixel scale is still open** (A0001 part 3: 32 or 64 px per tile, with the user). The draft writes 32 px per grid unit in Space, The stage and the reduction. Please keep it as one value the tool reads, so switching to 64 is a single edit.
4. **Walk cycles follow the stride** (systems/units.md > StrideMovement: "the walk animation is drawn in step with it"). I propose that an infantry `move` animation spans exactly one StrideCycle, with its frames evenly spaced over it (a multiple of the StridePattern's parts). The client would pick the frame from the unit's stride phase, not by fps. For example, `clock = "stride"` on the animation in `asset.toml`. Each infantry type has its own stride, so the frame count may differ per unit.
5. **Glowing team colour.** Some factions show the player colour as light: the Syndicate Guard's visor and light strips in study 0005. The mask tints shaded grey, but a glow needs the owner's colour at full brightness whatever the light. Please add a second material, for example `TeamColorGlow`, with its own share in the mask (blue?) that the client draws unshaded or additive.

## Notes for integration
None yet. The slice assets (request 3) come once the user has picked the looks. Infantry concepts are under way one faction at a time, starting with the GDO. Vehicles wait for the Designer's sizes.

## Verification
—
