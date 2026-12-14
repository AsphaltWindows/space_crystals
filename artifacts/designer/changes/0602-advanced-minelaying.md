# 0602 — Advanced Mechanics: Advanced Minelaying

- **Date**: 2026-12-13T15:00:00Z
- **Answers**: —
- **Docs**: `factions/gdo/structures/advanced_mechanics.md > Advanced Minelaying`, `> Panel`; `factions/gdo/units/twister.md > Research upgrades`; READMEs

## What changed and why
(user) A second Advanced Mechanics one-off, **Advanced Minelaying** (user's name): Twister mines get **more armour** and the Twister **lays mines faster**.

## Implementation impact
- Placeholders: mine PointArmor/FullArmor 12/12 → 16/16, applied to mines already laid too; Lay Mine stop 16 → 8 frames.
- Panel R; 150 SC + 4 Supplies, 960 frames; no extra requirement (designer reading).

## Verification
- After research, an existing mine takes 4 less damage from a single-target hit (e.g. the Twister's own 4-damage gun now does the minimum 0.5); a Twister laying a mine stops for 0.5 s instead of 1 s.
