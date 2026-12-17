# 0796 — Guard build time 10 s

- **Date**: 2026-12-17T03:50:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/structures/hideout.md` (Produces); `factions/syndicate/units/guard.md` (Not spammable)

## What changed and why
The user raised the Guard's build time from 7.5 s to **10 s**, so that Guards can't be massed early as easily (the user's "not spammable" note). A Hideout building Guards nonstop now spends 12.5 Space Crystals per second, one Tunnel's maximum intake. Guards also still share the Hideout's queue with Agents, which take 15 s each.

## Implementation impact
- The Guard's build time changes from 7.5 s to 10 s.
- Its price (125) is still a placeholder; the user has not reviewed it yet.

## Verification
A Guard comes out of a Hideout 10 s after it is queued.
