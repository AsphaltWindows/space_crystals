# 0898 — Light vehicle costs

- **Date**: 2026-12-23T01:20:00Z
- **Answers**: —
- **Docs**: placeholder stats Cost lines in `factions/syndicate/units/assault_bike.md`, `factions/gdo/units/raptor.md`, `factions/cults/units/seeker.md`, `factions/colonists/units/lancer.md`

## What changed and why
Costs set by the user (2026-12-22):

| Vehicle | Cost | Was | Army-size cost |
|---|---|---|---|
| Assault Bike | **150 Space Crystals** | 125 | TunnelSpaceCost 2 |
| Raptor | **175 Space Crystals** | 100 | UnitControlCost 2 |
| Seeker | **60 Space Crystals + 2 Recruits** | 75 + 2 | Unit Control cost 2, "because 2 recruits" |
| Lancer | **175 Space Crystals** | 125 | BeaconCapacityCost 2 |

Build times are being set next.

## Implementation impact
New Space Crystal prices. The army-size costs are unchanged (confirmed).

## Verification
Queuing each vehicle deducts the listed amounts: e.g. a Seeker takes 60 Space Crystals and 2 Recruits.
