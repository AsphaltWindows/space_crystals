# 0902 — Light vehicle turret turn rates

- **Date**: 2026-12-23T02:15:00Z
- **Answers**: —
- **Docs**: turret lines in `factions/syndicate/units/assault_bike.md`, `factions/gdo/units/raptor.md`, `factions/cults/units/seeker.md`, `factions/colonists/units/lancer.md`; `systems/units.md > Light vehicle relationships` (Turret TurnRate)

## What changed and why
The user wants turrets to turn much faster, especially narrow ones, so a turret keeps up with its own hull.

| Vehicle | Arc | TurnRate | Was |
|---|---|---|---|
| Assault Bike | 40° | **480°/s** | 128°/s |
| Raptor | 60° | **480°/s** | 160°/s |
| Lancer | 30° | **480°/s** | 192°/s |
| Seeker | 360° | **240°/s** | 192°/s |

The Seeker's turret takes half a turn in 0.75 s. The old values were per frame at 16 fps.

## Implementation impact
New turret TurnRates.

## Verification
- A Raptor's turret swings across its whole 60° arc in 0.125 s.
- A Seeker's gunner turns to a target directly behind in 0.75 s.
