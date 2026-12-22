# 0859 — Light vehicle ranges: Bike 6, Raptor 5, Seeker 4, Lancer 2

- **Date**: 2026-12-22T15:45:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Light vehicle relationships > Range`; Range in `factions/syndicate/units/assault_bike.md`, `factions/gdo/units/raptor.md`, `factions/cults/units/seeker.md`, `factions/colonists/units/lancer.md` (and its outdated matchup note marked)

## What changed and why
The user placed the four light vehicles on the compressed infantry range ladder (7 down to 2, melee):

| Vehicle | Range | Infantry equivalent | Change |
|---|---|---|---|
| **Assault Bike** | **6** | Slinger (Missile); still longer than the Grenadier's 5 | unchanged |
| **Raptor** | **5** | Grenadier, Gunner | was 6 |
| **Seeker** | **4** | Guard, Rifle forms | unchanged |
| **Lancer** | **2** | Agent; it must close in for its ramping beam | was 4 |

## Implementation impact
- Raptor Range 6 → 5.
- Lancer Range 4 → 2.
- The Bike's MinRange (1.5) is unchanged.
- Acquisition reach follows (the larger of sight − 1 and Range).

## Verification
- A Raptor opens fire at 5 grid units.
- A Lancer opens fire at 2 grid units.
- The Bike and the Seeker still open fire at 6 and 4.
