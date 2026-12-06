# 0539 — Stasis Shield: units only; can't target a unit already in stasis

- **Date**: 2026-12-06T12:20:00-05:00
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md > Stasis Shield`

## What changed and why
The user confirmed **Stasis Shield targets units only** (never buildings, own or enemy), and ruled that **a unit already in stasis can't be targeted by Stasis Shield**. This replaces my reading in 0538 that a recast restarts the duration, so stasis can't be chained on one unit by a single Battery or several.

## Implementation impact
- Clicking a unit in stasis with Stasis Shield is refused with the unavailable-command feedback; no energy is spent. A queued cast whose target is in stasis at its turn is dropped.
- Buildings are invalid targets for Stasis Shield.

## Verification
- Stasis an enemy unit, then try Stasis Shield on it again with a second Battery: refused, energy unchanged.
- Try Stasis Shield on any building: refused.
