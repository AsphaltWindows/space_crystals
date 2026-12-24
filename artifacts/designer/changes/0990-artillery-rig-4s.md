# 0990 — Artillery Rig: one shell every 4 s

- **Date**: 2026-12-24T08:05:00Z
- **Answers**: —
- **Docs**: `factions/gdo/units/artillery_rig.md > Placeholder stats` (Deployed attack)

## What changed and why
The user set the Rig's cycle to **one shell every 4 s**, after comparing a Brood War Siege Tank in siege mode (about 3.15 s). **This replaces the 3 s in 0989.** The density per second is about 6.5 per 1,000 su², or 1.9 per 100 crystals.

## Implementation impact
The cycle is 4 s. The phase split is still to set; until then, scale the old split down to 4 s.

## Verification
- A deployed Rig fires one shell every 4 s.
