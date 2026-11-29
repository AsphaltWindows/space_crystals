# 0504 — Queued stock purchases work like a production queue

- **Date**: 2026-11-29T10:45:00-05:00
- **Answers**: Q0208
- **Docs**:
  - `systems/mechanics/spawned_objects.md > Stock and purchase`
  - `factions/gdo/units/twister.md > Placeholder stats` (panel)

## What changed and why
The user chose option (a). Queued purchases are a production queue.
- **Cancel:** removes the **last** queued purchase and refunds its full cost.
- **Destroyed carrier:** **refunds** every purchase still queued or under way.

## Implementation impact
- **Replaces the assumption** that a press is final and lost on death.
- **New key:** the Twister gets **V: Cancel Purchase**, shown while a purchase is queued (designer placeholder key).
- **The Drone Operator** buys only one at a time. The same rules apply to its Build Drone: cancelling a build under way refunds it, and dying refunds it. Its panel can get the same cancel key.

## Verification
1. With 0 of 3 mines, press F three times: 75 SC paid.
2. Press V. You get 25 SC back, and two purchases remain.
3. Destroy the Twister mid-purchase. The remaining 50 SC are refunded.
