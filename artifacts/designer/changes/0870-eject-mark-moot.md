# 0870 — Boarding uses the jitter mark; the eject check is moot (0845's example corrected)

- **Date**: 2026-12-22T19:20:00Z
- **Answers**: Q0316
- **Docs**: `systems/units.md > StrideMovement > Rules` (Start jitter, queued orders: wording)

## What changed and why
The docs already answer this: option **As is**.
- Boarding a transport is a set-off on an order, and any set-off uses the mark (0845).
- A unit aboard takes no commands, so it can't be marked there.

So no unit is ever ejected while still marked. **0845's Verification example ("Stop a Peacekeeper inside a transport, then eject it") was the designer's slip.** The rule's wording now says so explicitly.

## Implementation impact
None. The tests as written (boarding uses the mark; units aboard take no command) are right.

## Verification
A unit given Stop, then loaded into a transport, waits 0–2 frames when it sets off to board, and isn't marked when ejected.
