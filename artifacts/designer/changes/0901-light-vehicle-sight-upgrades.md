# 0901 — Light vehicle sight ranges and attack upgrades

- **Date**: 2026-12-23T02:05:00Z
- **Answers**: —
- **Docs**: placeholder stats in `factions/syndicate/units/assault_bike.md`, `factions/gdo/units/raptor.md`, `factions/cults/units/seeker.md`, `factions/colonists/units/lancer.md`; `systems/units.md > Light vehicle relationships` (Sight, Attack upgrades per level)

## What changed and why
Set by the user (2026-12-22):

| Vehicle | SightRange | Attack upgrade per level |
|---|---|---|
| Assault Bike | **8** (was 7) | **+12** area damage (kept) |
| Seeker | **8** (was 6) | **+1** (kept) |
| Raptor | **7** (kept) | **+4** (was +2) |
| Lancer | **6** (was 7) | **+1** per hit (kept; starts the ramp higher, 0876) |

The Raptor's research that raises its sight from 7 to 9 is unchanged.

## Implementation impact
- New SightRange values for the Bike, Seeker and Lancer.
- Raptor Missile Weapons bonus +2 → +4.

## Verification
1. A Seeker reveals 8 grid units around it.
2. A Raptor at Missile Weapons level 3 bursts for 42.
