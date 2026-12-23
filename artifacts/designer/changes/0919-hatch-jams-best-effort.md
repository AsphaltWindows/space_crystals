# 0919 — Hatch jams: the sidestep is the best effort; lock-ups accepted

- **Date**: 2026-12-23T17:30:00Z
- **Answers**: Q0332
- **Docs**: `factions/syndicate/units/agent.md > Gathering rules` (Hatch jams: replaced), `factions/syndicate/units/agent.md > Close patches and traffic` (lock-ups added)

## What changed and why
Q0332, option **C**, with a reframing. The user: with many Agents (e.g. 100) returning to one Tunnel, permanent lock-ups are practically guaranteed unless Agents pass through each other, and they must not. So the goal is no longer "never locks up" but **a reasonable best effort to get unstuck**, and that effort is **the existing 90° body-width sidestep** with its 1 s side switch (`systems/units.md > Ground Collision`): "the current attempt to sidestep should be enough". A lock-up it can't clear is accepted and left to the player (moving an Agent or the Tunnel), in line with Close patches and "predictable, not optimal".

The old plan (Q0111) is replaced:
- **Dropped**: the backstop "stuck gathering Agents make way like idle units". The user: "Special mining behavior no." No other unsticking rule for gathering is added.
- **Kept as an option only**: "slightly larger hatches can be considered" (e.g. both middle squares of Side B, one Agent delivering at a time) if jams prove too common. Not planned; the hatch stays 1 grid square.

## Implementation impact
- No behaviour change: the 32 fps line's Agents are as the design wants.
- The jam test **need not show zero lock-ups**. A layout that locks up after the sidestep has had its chance (such as the six-Agent, patch-at-1-GU layout) is not a failure. What the test checks instead (e.g. that the sidestep is attempted, that layouts with patches further out keep income flowing) is the Director's call.
- Don't build the 2-square hatch or a stuck-Agent yield rule.

## Verification
- Put many Agents on a patch 1 grid unit from a hatch: Agents sidestep each other at the hatch; if some lock up for good, ordering one away (or moving the Tunnel) frees the rest.
- Agents never pass through each other, and no gathering Agent is pushed aside like an idle unit.
