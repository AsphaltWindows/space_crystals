# 0708 — Cults infantry share one speed (but the Gunner); four looks per augmentable infantry type

- **Date**: 2026-12-16T03:53:35Z
- **Answers**: —
- **Docs**: `factions/cults/augmentation.md > Augmented looks`; `factions/cults/units/recruit.md`, `disciple.md`, `gunner.md` (MaxSpeed notes); `systems/units.md > Infantry relationships` (new Cults infantry speed bullet; Recruit bullet)

## What changed and why
- **Speed**: the Recruit moves at the **same speed as the Militant and the other Cults infantry**, which is also the Peacekeeper's speed (0704). **Only the Gunner is slower**, weighed down by its heavy rifle (0701). The Disciple shares the common speed.
- **Augmented looks** (completes 0707): each Cults infantry type (Recruit, Militant, Gunner, Disciple) gets **one model per augmentation combination**: unaugmented, Enhanced Constitution, Improved Metabolism, or both. That's **4 looks per type, 16 in all**. **Research level doesn't change the look**, so a Temple level completing never changes a unit's model.

## Implementation impact
- **Speed placeholders**: they already fit (all 4 su/frame; the Gunner 3).
- **Client**: a Cults infantry unit's sprite is chosen by its two augmentation flags, Enhanced Constitution and Improved Metabolism. It changes only when the unit is augmented at the Altar, which is permanent.
- **Art Director**: 4 variants per Cults infantry type. Each variant should read at a glance: unaugmented, tanky (Constitution), fast (Metabolism), or both. The Recruit starts as a frail-looking cult member and becomes more ferocious and vigorous.

## Verification
- Augmenting a Recruit with Enhanced Constitution changes its model to the Constitution look. Adding Improved Metabolism then changes it to the "both" look.
- Completing a Temple research level changes no unit's look.
- Unaugmented Recruits, Militants and Disciples keep pace on a long move; Gunners fall behind.
