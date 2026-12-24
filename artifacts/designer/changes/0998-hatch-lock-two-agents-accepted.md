# 0998 — Freeing a hatch lock may take two Agents: accepted

- **Date**: 2026-12-24T09:35:00Z
- **Answers**: Q0335
- **Docs**: `factions/syndicate/units/agent.md > Gathering rules` (Hatch jams: new sub-point)

## What changed and why
Option **A**. In the 5-Agent layout (patch 2 grid units out, facing the hatch), ordering one Agent away frees nothing, and a second must go. The user accepts this: "we shouldn't be putting so many agents on nearby patches". It's consistent with 0919 and 0924: such lock-ups come from oversaturating close patches, and the player sorts them out.

## Implementation impact
Nothing to build. That layout's way-out test orders two Agents away.

## Verification
- In that layout, after ordering two Agents away, the other three deliver again within about 21 s.
