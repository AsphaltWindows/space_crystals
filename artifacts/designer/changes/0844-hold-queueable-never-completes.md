# 0844 — Hold can be queued and never completes, as in Brood War; jitter example fixed

- **Date**: 2026-12-22T11:20:00Z
- **Answers**: Q0310
- **Docs**: `systems/controls/commands.md > HoldPosition` (queueing note); `systems/units.md > StrideMovement > Rules` (Start jitter, queued-orders example)

## What changed and why
The user chose to do it **the way Brood War does**. **HoldPosition can be Shift-queued** and **never completes**. An order queued behind a Hold therefore never starts; the Hold lasts until a new, unqueued command replaces it.

This matches the existing rules (HoldingPosition step 5; the queue advances only when an order completes). The note makes it explicit.

The user also considered, and didn't take, making Hold and Stop unqueueable so that a queued order after them starts at once.

The start jitter's example is now **Stop, then Shift-Move**. Stop completes as soon as the unit has stopped, so the Move starts.

## Implementation impact
None to the rules. This is option A as the Director is proceeding: the tests use Stop, then Shift-Move.

## Verification
1. Order a group to Hold, then Shift-Move. They stay on Hold indefinitely.
2. Order Stop, then Shift-Move. They set off, staggered over 0–2 frames.
3. Shift-queue a Hold after a Move. The units walk to the destination, then hold there.
