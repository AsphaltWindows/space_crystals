# 0850 — The Warden fires unguided torpedoes at air and ground; missile salvo removed

- **Date**: 2026-12-22T12:40:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/warden.md` (intro, turret, Weapons, torpedoes, placeholder stats); `factions/colonists/structures/exophysics_engine.md > Antimatter Generators`

## What changed and why
The user made the Warden a **one-weapon** unit. It fires **unguided antimatter torpedoes at both air and ground units**: dodgeable, with an area blast, TargetDomain Universal (was Ground). The **homing anti-air missile salvo is removed**.

Why: with a reliable anti-air salvo and ground torpedoes at the same time, the Warden solved too many problems for the Colonists (user's concern 5, 2026-12-18). Reliable anti-air stays with the Slinger (Missile), the Skysling and the Talon.

**All numbers are provisional** (user).

**Designer readings:**
- The **burst keeps the domain of what it was fired at**, as for the Rocketman and the Assault Bike.
- Against air, the slow torpedo (current placeholder speed) mostly catches aircraft that hover, land or bunch up.

## Implementation impact
- Remove the Warden's missile weapon and its multiple-weapons handling.
- The torpedoes can now target and acquire air units.
- Antimatter Generators upgrades now apply to the torpedoes only (+10 total area damage per level, placeholder).
- Other values are unchanged and provisional.

## Verification
1. A Warden attacks an aircraft with torpedoes. A hovering aircraft is hit, and one that keeps flying usually dodges.
2. A torpedo fired at aircraft doesn't damage ground units under the burst.
