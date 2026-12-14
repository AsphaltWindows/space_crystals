# 0609 — Improved Communications is vision only

- **Date**: 2026-12-13T16:30:00Z
- **Answers**: Q0259
- **Docs**: `factions/gdo/structures/career_campus.md > Improved Communications`; `systems/controls/behaviors.md > Acquisition reach`

## What changed and why
(user, option a) Researched SightRange (Improved Communications) only extends vision; the acquisition reach's sight part keeps using the unit type's unresearched SightRange, as for sight buffs. Rationale: the tech is scouting/information, not more aggressive auto-engagement. Range research still widens the reach through the weapon part.

## Implementation impact
- Matches the Director's assumption; the sim reads the research for vision only.

## Verification
- With Improved Communications, an idle Raptor reveals fog 9 GU out but still auto-acquires at its old reach (about 6 GU); an Attack-moving Raptor doesn't leave its route for targets 7–8 GU away.
