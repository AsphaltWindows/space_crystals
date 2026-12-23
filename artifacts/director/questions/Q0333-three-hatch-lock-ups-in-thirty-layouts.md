# Q0333 — Three of thirty hatch layouts lock up at 32 frames a second: too common?

- **Date**: 2026-12-23T19:20:00Z
- **Blocking**: no. The 32 fps line merges with the three accepted as lock-ups, as the design allows.
- **Docs**: `factions/syndicate/units/agent.md > Gathering rules` (Hatch jams), `factions/syndicate/units/agent.md > Close patches and traffic`

## Question
The design accepts a hatch lock-up the sidestep can't clear, and keeps a slightly larger hatch as an option if jams prove too common. With the jam test re-scoped, three of its 30 layouts lock up, not one. **Is that too common, so that the larger hatch should be tried?**

## Context
The jam test runs each layout for ten minutes: 4, 5 or 6 Agents, the patch 1 to 5 grid units from the hatch, to its side or facing it. At 16 frames a second the income never stopped in any layout. At 32 frames a second:

| Layout | Income (Space Crystals per second) | Note |
|---|---|---|
| Six Agents, patch 1 grid unit to the side | 2.13 | the lock-up of Q0332: from about 85 s, four stand in a 2 × 2 block at the hatch |
| Four Agents, patch 1 grid unit to the side | 0.56 | the income stops for good |
| Five Agents, patch 2 grid units facing the hatch | 0.19 | the income stops for good |

- A saturated hatch takes 12.5 per second. Three Agents saturate it.
- These two newer cases came to light once the first one no longer stopped the test early; only the six-Agent case was traced cell by cell.
- **The other 27 layouts keep the income going**. In 12 of them an extra Agent may wait over a minute for a turn while the hatch stays at 9.8 to 12.5 per second.
- **The player's way out works**: in the six-Agent case, ordering the Agent nearest the hatch away frees the others, which each deliver again within 36 s.

## Options
- **A. Accept the three** (as built). The player moves an Agent or the Tunnel. Nothing to build.
- **B. Try the larger hatch**: both middle squares of Side B, one Agent delivering at a time.
  - A small task after the line merges, then the jam test re-run over all 30 layouts.
  - Kept only if it clears these lock-ups without new ones.
