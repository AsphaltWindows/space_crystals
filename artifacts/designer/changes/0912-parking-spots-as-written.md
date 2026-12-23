# 0912 — Parking round a taken rally point stays as written (loop-only spots allowed)

- **Date**: 2026-12-23T14:00:00Z
- **Answers**: Q0327
- **Docs**: `core/entities.md > Default rally point for vehicle buildings` (Parking around a taken rally point)

## What changed and why
The user chose **option A, as written**. A newly released vehicle parks at the **nearest free spot around its rally point where it fits**, **even one it can reach only by a forward loop** from the door.

Spots inside its turning circles are **not** left out. A later vehicle may stall in the doorway when an earlier one stands in its loop. The user accepts that.

## Implementation impact
- **Revert the working assumption (option B):** don't exclude loop-only spots.
- Doorway stalls in that case are expected behaviour. The stuck and re-route rules apply as usual (0910).

## Verification
In the Director's test (a Factory releasing five Raptors and five Twisters to its default rally point), vehicles take the nearest free spots, including ones beside the exit lane.
