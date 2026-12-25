# Q0344 — A patch against the crystal hatch blocks the whole Tunnel's crystal delivery

- **Date**: 2026-12-25T05:21:36Z (rewritten 2026-12-25T05:26:30Z, after the user pointed out it isn't one patch that's lost but the whole Tunnel)
- **Blocking**: no. Proceeding as built: with a patch 0 grid units from the hatch, no Agent delivers to that Tunnel (the income test starts at 1 grid unit and checks 0 delivers nothing).
- **Docs**: `factions/syndicate/units/agent.md` (`> Silhouette`, the hatch, Which Tunnel and DropOffReach items, `> Close patches and traffic`); `factions/syndicate/tunnels.md`; `systems/mechanics/gathering.md` (DropOffReach)

## Question
When a crystal patch touches the Tunnel's side over its crystal hatch (0 grid units, edge to edge), the patch covers the hatch's whole outside face. The only open spots near the hatch are the two corners where the Tunnel's wall meets the patch's sides. A round Agent in a corner is 8.49 su from the hatch, just beyond DropOffReach (8 su). The hatch is the Tunnel's only crystal drop-off, so **that Tunnel takes no crystals at all, from any patch**. And since an Agent always heads for the hatch nearest to it, however busy (agent.md, Which Tunnel), every Agent for which this Tunnel is nearest walks there and shoves at the corners for good (it is never "arrived" until within reach). What should happen?

## Context
An Agent is a circle 41 su across (radius 20.5). Touching both the Tunnel's wall and the patch's side, its edge is 20.5 × (√2 − 1) ≈ 8.49 su from the corner of the hatch. A square Agent could stand flush in that corner and deliver; round infantry made this visible. The case isn't far-fetched: a player puts the hatch as close to the crystals as they can, and touching is the closest. Patches and Tunnels sit on the grid, so the gap is either 0 or at least 1 grid unit (64 su, where Agents stand in front of the hatch and deliver normally). Only the touching case breaks. Nothing in the design keeps a hatch clear.

## Options
- **A. Accept it** (as built): a Tunnel with a patch on its hatch takes no crystals, and its nearest Agents jam there. The player has to notice and avoid it.
- **B. DropOffReach 9 su** (from 8): a round Agent in either corner reaches, and delivers one at a time as now. The smallest change. Income at other distances barely moves (measured after).
- **C. Reach measured from the hatch square's whole outline**, its outer corners included, so an Agent touching the wall right beside the hatch counts. A rule change that also lets Agents deliver from beside the hatch at other distances.
- **D. Placement keeps the hatch clear**: a Tunnel can't be placed with a patch on its crystal hatch's face (the placement preview shows it red, like any refused spot). Reach unchanged. The player can't make the trap, at the cost of one more placement rule.
