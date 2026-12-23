# Q0335 — In one locking layout, ordering one Agent away doesn't free the hatch: two must go

- **Date**: 2026-12-23T22:16:00Z
- **Blocking**: no. The 32 fps line merges with that layout's way-out test ignored; whatever the answer, the test follows it.
- **Docs**: `factions/syndicate/units/agent.md > Gathering rules` (Hatch jams)

## Question
The design says a locked hatch is freed by ordering an Agent away, or by moving the Tunnel. In one of the three locking layouts, ordering one Agent away frees none of the others; ordering a second away frees them. **Is that acceptable, or should something change?**

## Context
The way-out test runs each locking layout until the hatch locks (no load delivered for 30 s with crystals left), then orders one Agent of the jammed group away:
- Six Agents, the patch 1 grid unit to the side: locked from 3 min 19 s; the other five deliver again within 36 s.
- Four Agents, the patch 1 grid unit to the side: locked from 1 min 55 s; the other three deliver again in about 25 s.
- Five Agents, the patch 2 grid units out, facing the hatch: locked from 1 min 38 s. With the Agent nearest the hatch ordered away, the other four deliver nothing for five minutes. With a second Agent ordered away as well, the other three deliver again within 21 s.

## Options
- **A. Accept it**: in such a jam the player orders a second Agent away, or moves the Tunnel. The test orders two away in that layout. Nothing to build.
- **B. Try the larger hatch** (both middle squares of Side B, kept as an option in 0919 and 0924): a small task after the line, with the jam tests re-run over all 30 layouts; kept only if it clears these lock-ups without new ones.
