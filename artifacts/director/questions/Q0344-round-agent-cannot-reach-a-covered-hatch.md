# Q0344 — A patch against the crystal hatch: a round Agent can't come within DropOffReach

- **Date**: 2026-12-25T05:21:36Z
- **Blocking**: no. Proceeding as built: with a patch 0 grid units from the hatch, no Agent delivers there (the income test starts at 1 grid unit and checks 0 delivers nothing).
- **Docs**: `factions/syndicate/units/agent.md` (`> Silhouette`, the hatch and DropOffReach items, `> Close patches and traffic`, the targets' "from 3 GU outward"); `systems/mechanics/gathering.md` (DropOffReach)

## Question
When a crystal patch stands 0 grid units from the Tunnel's crystal hatch, it covers the hatch square's only outside face. The best an Agent can do is the corner between the Tunnel's wall and the patch, and there its circle's edge is 8.49 su from the hatch: just beyond DropOffReach (8 su). So no Agent ever delivers from that patch. Is that acceptable?

## Context
An Agent is a circle 41 su across (radius 20.5). Touching both the Tunnel's side and the patch's side in the corner beside the hatch, its edge is 20.5 × (√2 − 1) ≈ 8.49 su from the hatch's corner. When the Agent was a square it could stand flush in that corner and deliver. Round infantry (the circle silhouettes) made this visible; nothing else in the gathering code changed. The Agents keep trying (an Agent is never "arrived" until within reach), so they jostle at the corner for good. The design's income table starts at 3 GU and calls closer rows theoretical, so this may be acceptable as it is.

## Options
- **A. Accept it** (as built): a patch touching the hatch is useless for Agents, like any other 0-distance oddity. Nothing changes.
- **B. DropOffReach 9 su** for Agents (from 8): a round Agent in either corner reaches. One number; the income rows at other distances barely move (measured after).
- **C. Reach measured from the hatch square's whole outline**, its outer corners included, so an Agent touching the Tunnel's wall next to the hatch counts. That's a rule change; it would also let Agents deliver from beside the hatch at other distances.
