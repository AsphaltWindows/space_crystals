# 0749 — Gunner cycle 1.5 s (replaces 1.625 s from 0748)

- **Date**: 2026-12-16T19:40:00Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships > Attack feel` (Anchor); `factions/cults/units/gunner.md` (timing note)

## What changed and why
The user shortened the Gunner's whole cycle to **1.5 s**, replacing the 1.625 s from 0748. At 14 per shot, that is about **9.3 DPS** on paper, or 8.7 against armour 1.

## Implementation impact
- **Gunner cycle: 1.5 s** (24 frames at 16 fps). Its phase split is still to set, with a relatively long Aim.

## Verification
- An unupgraded Gunner on an unarmoured dummy deals 14 every 1.5 s.
