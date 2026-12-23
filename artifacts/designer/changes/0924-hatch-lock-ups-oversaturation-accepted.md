# 0924 — Hatch lock-ups: oversaturating a close patch, accepted

- **Date**: 2026-12-23T20:10:00Z
- **Answers**: Q0333
- **Docs**: `factions/syndicate/units/agent.md > Gathering rules` (Hatch jams: new sub-point "Lock-ups come from oversaturating a close patch")

## What changed and why
Q0333, option **A**: accept the three locking layouts as built. All three put 4 to 6 Agents on a patch 1 or 2 grid units from the hatch. On paper, 3 Agents already saturate there (designer arithmetic at today's Agent speed of 192 su/s: trips of about 8.7 s and 9.3 s).

The user's reasoning:
- Nobody puts 6 Agents on one Tunnel except to mine at a distance, making up for the long walk, and then there's no logjam at the hatch.
- Logjams only matter when the Tunnel stands very close to its patches.
- As long as 3 Agents reach the full mining rate, the player can put the Tunnel further away. With today's faster Agents, 2 grid units away (maybe even 3) shouldn't be so bad.

The larger hatch stays an option only, not planned (0919).

## Implementation impact
- Nothing to build. The 32 fps line keeps the three layouts as accepted lock-ups.
- Side note for the record: the income table in `agent.md` still uses the old Agent speed (1.5 grid units/s). The designer has noted it as a loose end to bring to the user. Don't change anything for it yet.

## Verification
- In the three layouts, the lock-up is cleared by the player ordering an Agent away, as the Director reported for the six-Agent case.
- With 3 Agents on a patch 2 grid units or more from the hatch, income stays close to the ceiling with no lock-up. This is optional to check.
