# 0597 — Mechanical Expertise also speeds up mines and drones

- **Date**: 2026-12-13T13:15:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/career_campus.md > Mechanical Expertise`; `factions/gdo/units/twister.md > Research upgrades`; `factions/gdo/units/drone_operator.md > Research upgrades`

## What changed and why
(user) Extends 0596: Mechanical Expertise also shortens the **Twister's Buy Mine** time and the **Drone Operator's Build Drone** time.

## Implementation impact
- Buy Mine 80 → 53 frames; Build Drone 160 → 107 frames (×⅔, the same +50% placeholder as the rest of Mechanical Expertise). Prices unchanged (designer reading).
- Applies at once to purchases under way (designer reading).
- Mines and drones still get no weapon upgrades (0594).

## Verification
- After researching Mechanical Expertise, a Twister buying a mine fills its stock slot in about 3.3 s instead of 5 s, still paying 25 SC; a Drone Operator's Build Drone finishes in about 6.7 s instead of 10 s, still 50 SC.
