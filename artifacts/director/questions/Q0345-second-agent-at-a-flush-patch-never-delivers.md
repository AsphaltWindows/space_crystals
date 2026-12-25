# Q0345 — Two Agents at a flush patch: the second waits behind the first for good

- **Date**: 2026-12-25T07:39:11Z
- **Blocking**: no. Proceeding on the assumption that it is an accepted hatch jam (the build as it stands): the player re-orders the second Agent.
- **Docs**: `factions/syndicate/units/agent.md` (DropOffReach; the saturation table's row 0; Hatch jams; Close patches and traffic), `systems/units.md > Ground Collision`

## Question
At a patch flush against the crystal hatch, when one Agent already stands in the corner it mines and unloads from, should a second Agent heading for the hatch go to the free corner on the other side of the patch? Or is it an accepted jam?

## Context
With DropOffReach 9 su (1051), an Agent in either corner between the patch and the Tunnel's wall reaches the hatch, and the round-infantry task built and tested it:

- **Three Agents** sent to a flush patch: the first takes the south corner, the third the north one, and they take turns at the hatch for the full 12.5 a second. The second stands loaded behind the first and never delivers. That is three Agents where two saturate, so it fits the jams the design accepts (an oversaturated close patch).
- **Two Agents**: both come from the same side and go for the same corner. The first mines and unloads from that corner without ever stepping out of it, so the corner is never free. The second waits behind it, loaded, for good, while the other corner stays empty. Income is one Agent's worth, 6.25 a second.

The saturation table's row 0 gives **12.5 with 2 Agents**, and the DropOffReach line says a flush hatch "must work". Two Agents at 0 grid units is saturation, not oversaturation, so it isn't clearly one of the accepted jams. Today an Agent's only way out is the normal sidestep, and the corner it waits for is never vacated.

## Options
- **A. Accepted jam (the build as it stands).** Row 0's 12.5 with 2 Agents is reached only if the player sends them from different sides or re-orders one. No code change. The tests keep the lock-up pinned with its cause.
- **B. A waiting Agent heads for another spot within reach.** When the spot an Agent is walking to (or waiting at) to reach the hatch is held by another Agent that is mining or unloading there, it goes to the nearest other spot within DropOffReach that is free (here the far corner, round the patch). This is a rule in the Agent's approach to the hatch. Two Agents at a flush patch then deliver in turns at 12.5. It touches only the Agents' drop-off approach; the walk round the patch costs the second Agent a few tenths of a second once.
- **C. B for any blocked approach.** The same choice for every worker and every "go within reach" approach (mining, picking up, delivering), not just the hatch. It is wider: it changes where units stand around crowded targets, and many tests' trips.
