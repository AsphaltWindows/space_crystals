# 0747 — Rifle (Legionnaire, Slinger) cycle 1.25 s

- **Date**: 2026-12-16T19:20:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Attack feel` (Anchor); `factions/colonists/units/legionnaire_rifle.md`, `factions/colonists/units/slinger_rifle.md` (timing notes)

## What changed and why
The user set the Rifle's whole attack cycle to **1.25 s**. It is the same gun for the Legionnaire (Rifle) and the Slinger (Rifle). At 10 per shot, that is **8 damage per second**: the same as the Peacekeeper's, and below the Guard's 10.7, as required.

## Implementation impact
- **Rifle cycle: 1.25 s** (20 frames at 16 fps) for both forms.
- The phase split is still to set, skewed to Aim and Cooldown (clunky).

## Verification
- A Rifle Legionnaire or Rifle Slinger on an unarmoured dummy deals 10 every 1.25 s.
