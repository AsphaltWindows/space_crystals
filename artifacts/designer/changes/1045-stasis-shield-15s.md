# 1045 — Stasis Shield lasts 15 s

- **Date**: 2026-12-24T23:38:00Z
- **Answers**: —
- **Docs**: `factions/colonists/units/shield_battery.md > Placeholder stats` (Stasis Shield)

## What changed and why
The user set **Stasis Shield to last 15 s** (was 8 s). Cost (100 energy) and range (6) are unchanged. Stasis still has no early release (`systems/mechanics/stasis.md`), so a frozen unit, own or enemy, is out of the fight for the full 15 s.

## Implementation impact
New duration.

## Verification
- A unit put in stasis stays frozen, and immune, for 15 s.
