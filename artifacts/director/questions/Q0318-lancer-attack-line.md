# Q0318 — The Lancer's Attack line still gives damage by distance

- **Date**: 2026-12-22T14:28:00Z
- **Blocking**: no. Proceeding on: the Lancer's damage per hit is its hit count (1, 2, 3 …, no cap), with no
  falloff by distance; its energy weapon upgrade adds its +1 to each hit.
- **Docs**: `factions/colonists/units/lancer.md` (AttackAttributes; Placeholder stats: Attack, Upgrades per level)

## Question
Is the Lancer's damage only its hit count now, with no falloff by distance?

## Context
The AttackAttributes give damage by the uninterrupted hit count (1, then 1 more each hit, no cap). The placeholder
stats' Attack line still gives MaxDamage 9 point-blank and MinDamage 3 at Range, with damage per second figures from
them, and the upgrade line adds its bonus after the distance falloff.

## Options
- **The hit count only** (proceeding on this): the Attack line's MaxDamage, MinDamage and per-second figures are out
  of date, and the upgrade adds +1 to each hit.
- **The hit count times the falloff**: each hit's count is scaled by distance from MaxDamage to MinDamage.
