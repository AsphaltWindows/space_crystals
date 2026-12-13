# 0598 — Career Campus: Improved Communications

- **Date**: 2026-12-13T13:30:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/career_campus.md > Improved Communications`, `> Panel`; `> Research upgrades` in `factions/gdo/units/{raptor,twister,drone_operator}.md`; READMEs

## What changed and why
(user) A third Career Campus one-off, **Improved Communications** (user's name): longer **sight** for the Raptor, the Twister and the Drone Operator's drones, and a longer **leash range** (operational radius) for the drones.

## Implementation impact
- Placeholders (+2 GU each): Raptor SightRange 7 → 9, Twister 6 → 8, drone 5 → 7; drone leash 8 → 10 GU (still edge to edge).
- Applies at once to units on the map, including drones in flight (designer reading). The Drone Operator's own sight is unchanged.
- Career Campus panel: E Improved Communications. Cost placeholder 150 SC + 4 Supplies, 960 frames.

## Verification
- After research, a Raptor and a Twister reveal fog 2 grid units further; a drone sees 2 GU further and can fly 10 GU from its operator before falling and exploding (8 before).
