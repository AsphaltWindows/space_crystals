# 0845 — Start jitter: any set-off uses the mark, game-given orders included

- **Date**: 2026-12-22T11:30:00Z
- **Answers**: Q0311
- **Docs**: `systems/units.md > StrideMovement > Rules` (Start jitter, queued orders)

## What changed and why
The user chose option A. A command can leave its mark on a unit without making it set off (Stop, Hold, an attack in range). The mark is then used at the unit's **next set-off of any kind**, including an order the game gives (an eject, a supply run, a landing). The unit waits its 0–2 frames there, and the mark clears.

This is what Brood War does: the flag is used at a walking unit's next path start, whoever gave the order.

## Implementation impact
None. This matches what the Director built.

## Verification
Stop a Peacekeeper inside a transport, then have the transport eject it. It may wait 0–2 frames before walking off, and after that it carries no mark.
