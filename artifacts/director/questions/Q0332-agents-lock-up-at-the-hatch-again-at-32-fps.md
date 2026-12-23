# Q0332 — Agents lock up at the hatch again at 32 frames a second: take the plan's next try?

- **Date**: 2026-12-23T16:25:00Z
- **Blocking**: no. The jam test stays ignored on the 32 fps line, its reason naming the lock-up, and the line merges without it.
- **Docs**: `factions/syndicate/units/agent.md > Gathering rules` (Hatch jams: the plan; Waiting at the hatch), `systems/units.md > Ground Collision` (Who yields; the contact step)

## Question
In one layout, Agents again lock up at a Tunnel's hatch at 32 frames a second. The plan for hatch jams names two next steps:
1. A **2-square hatch** (both middle squares of Side B), still with one Agent delivering at a time.
2. The backstop: **stuck gathering Agents make way like idle units**.

**Should we take the next try now?**

## Context
- **The jam test** runs Agents round a hatch in about 30 layouts.
- **At 16 frames a second**, the contact step ended every lock-up:
  - the income never stopped;
  - an oversaturated hatch kept 10.7 to 12.5 crystals a second;
  - the longest wait for a turn was 96 s.
- **At 32 frames a second** (the line about to merge), one layout locks up: six Agents whose patch lies 1 grid unit to the side of the hatch.
  - From about 85 s in, four of them stand in a 2 × 2 block at the hatch, each wanting the cell across. None can take its contact step, since the others wall it in.
  - None counts as arrived either: an Agent short of reach keeps moving and never gives up (Waiting at the hatch).
  - The hatch then brings 2.13 crystals a second.
- This is the case the plan's next steps are for: the body-width contact step no longer clears every jam.

## Options
- **A. The plan's next try: a 2-square hatch** (both middle squares of Side B), one Agent delivering at a time.
  - Agents within reach of either square wait their turn there, and the points they head for spread over both squares.
  - A small task after the line merges, then the jam test re-run over every layout.
- **B. Straight to the backstop**: a gathering Agent that is stuck makes way like an idle unit.
  - This is more general but bends the rule that moving units never yield to each other.
  - It would also be the step after A if A isn't enough.
- **C. Accept it for now.** The test stays ignored. In this layout the Agents stay locked until the player moves one.
