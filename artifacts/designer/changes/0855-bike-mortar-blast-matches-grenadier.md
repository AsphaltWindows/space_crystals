# 0855 — Assault Bike: mortar blast matches the Grenadier's

- **Date**: 2026-12-22T14:10:00Z
- **Answers**: —
- **Docs**: `factions/syndicate/units/assault_bike.md` (weapon history, AttackAttributes, placeholder stats)

## What changed and why
The user set the mortar's blast to **match the Grenadier's**: AoERadius **48 su**. It was 40 su, set as "smaller than the Grenadier's" for the rockets. This answers the designer reading left open in 0854.

## Implementation impact
AoERadius 40 → 48 su. Other numbers provisional.

## Verification
A Bike's shell and a Grenadier's grenade landing on the same spot catch the same units.
