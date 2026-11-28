# 0500 — Docked carrier Enter only while docked; orders to falling passengers are held

- **Date**: 2026-11-28T18:15:00-05:00
- **Answers**: Q0206
- **Docs**: `systems/mechanics/carrying.md > Docked carrier`, `> Paradrop` (Falling)

## What changed and why
The user chose (1a), (2a) and (3b), the Director's assumptions.
1. **Enter only while docked.** Enter on a Docked carrier that isn't docked is refused with the unavailable-command feedback ("Not docked"). This covers in flight, landing and taking off.
2. **It leaves first.** If it takes off before walking units reach it, they stop where they are and idle.
3. **Falling passengers.** Orders given to a falling passenger are **held** and carried out the moment it lands.

The Pilgrim is tied to its Airstrip, so boarding happens only there.

## Implementation impact
None beyond the placeholders already built. Remove the placeholder marks.

## Verification
1. Right-click infantry onto a flying Pilgrim. You get the refusal, and they don't move.
2. Order a docked Pilgrim away while infantry walk to it. They idle where they are.
3. Drop paratroopers and give one a Move mid-fall. It walks off as soon as it lands.
