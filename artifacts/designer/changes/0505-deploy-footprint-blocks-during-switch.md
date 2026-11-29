# 0505 — A targeted deploy into a structure blocks its footprint from the switch's start

- **Date**: 2026-11-29T10:55:00-05:00
- **Answers**: Q0211
- **Docs**: `systems/mechanics/modes.md > Archetype: Deploy (an order)`

## What changed and why
The user chose option (a), as built. Once the site passes the arrival check and the switch begins, the **whole footprint** is an obstacle to every ground unit, own or enemy. The 3x3 Outpost from a Prospector's 64-frame deploy is the first case. This works as a construction site does from its start, and as a rising Laser Turret's footprint does, so the structure never appears over a unit and an Outpost can't be denied by driving into it.

## Implementation impact
None. Remove `Placeholder (Q0211)`.

## Verification
While a Prospector deploys, drive an enemy vehicle at the footprint. It paths around it, and the Outpost appears on schedule.
