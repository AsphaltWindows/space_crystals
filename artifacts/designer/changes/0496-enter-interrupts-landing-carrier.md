# 0496 — Enter interrupts a busy Landing carrier

- **Date**: 2026-11-28T17:30:00-05:00
- **Answers**: Q0203
- **Docs**: `systems/mechanics/carrying.md > Landing carrier` (Enter)

## What changed and why
The user chose option (b). Units right-clicked onto their own Landing carrier, such as the Supply Chopper, make it land **where it is** at once, even if it is busy with its own order: a move, a supply run, or an Unload All elsewhere. **Its orders are dropped**, and it lands at the nearest free spot as usual.

## Implementation impact
- **Replaces R2's placeholder** ("the units follow it; it lands once idle"): Enter now clears the carrier's queue and starts its landing.

## Verification
1. Send a Chopper on a long move.
2. Right-click infantry onto it mid-flight. It stops, lands at the nearest free spot, the infantry board, and it doesn't resume the move.
