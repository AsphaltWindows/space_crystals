# 1007 — Reverse is forward driving mirrored; a blocked turn's push on Reverse never goes forwards

- **Date**: 2026-12-24T17:20:00Z
- **Answers**: Q0339
- **Docs**: `systems/units.md > UnitCollision > Collision Response (Un-sticking)` (Vehicles scrape, never back up: mirrored on Reverse), `systems/controls/commands.md > Reverse` (Reverse is forward driving mirrored)

## What changed and why
The user chose **B**: on a Reverse order the scrape rule is mirrored. The push that frees a blocked turn may go sideways or **backwards** (with the order's travel), **never forwards**.

The user's principle: **Reverse is basically the same as forward driving, just with different stats for acceleration and top speed.** Every forward-driving rule applies with the direction flipped:
- pathing and corners;
- the turning law;
- collisions and the scrape rule.

Only the reverse stats differ: ReverseMaxSpeed, and reverse acceleration where a unit's doc gives it. Tracked vehicles default to their forward values.

## Implementation impact
- On Reverse legs, limit the push to sideways and backwards (**not C as assumed**; the push isn't unlimited).
- The Reverse planner and driver should mirror the forward ones, using the reverse stats.

## Verification
- A vehicle reversing round a corner whose rear catches a wall slides along it backwards, and is never pushed forwards.
