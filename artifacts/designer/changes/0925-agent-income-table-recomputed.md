# 0925 — Agent income table recomputed at today's Agent speed

- **Date**: 2026-12-23T20:30:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/agent.md > Economy` (saturation table, rationale, "The table is an ideal" example)

## What changed and why
The saturation table still used the old Agent speed of 1.5 grid units per second. Agents have walked 192 su/s (3 grid units per second) since the batch-1 numbers pass. At the user's request, the table is now recomputed at 3 grid units per second, with rows added at 9 and 12 grid units. A trip is now 8 s plus 2/3 s per grid unit of distance.
- 3 Agents saturate a Tunnel out to about **6 grid units**, and 4 out to about **12**. The old speed gave about 3 and 6.
- The ceiling of **12.5 per Tunnel is unchanged**: Syndicate players reach it with fewer Agents, not to a higher income. The user accepted this ("as long as we can achieve optimal mining speed with 3 agents").
- The measured example (3 Agents at 3 grid units about 10.7 per second, and so on) is now marked as measured at the old speed.

## Implementation impact
None in code. The table is a reference for playtests, since the economy check was closed in Q0146.

## Verification
- None needed. Optionally: 3 Agents on a patch 6 grid units from the hatch bring close to 12.5 per second.
