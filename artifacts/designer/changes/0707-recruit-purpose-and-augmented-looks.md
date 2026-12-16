# 0707 — Recruit: grows into a fighter; MaxHP 45 settled; augmented infantry need their own models

- **Date**: 2026-12-16T03:50:36Z
- **Answers**: —
- **Docs**: `factions/cults/units/recruit.md` (new Gameplay uses, Lore / theme; MaxHP marked settled); `factions/cults/augmentation.md > Augmented looks` (new); `systems/units.md > Infantry relationships` (new Recruit bullet)

## What changed and why
The user set the Recruit's role and theme:
- **Theme**: Recruits start as **frail-looking cult members**. As augmentations advance they become **more ferocious and vigorous fighters** who stay capable workers.
- **Fully augmented**: with both augmentations at Level 3 (net +4 Constitution / +4 Metabolism), a Recruit has **85 MaxHP**, and its speed and attack speed are +60%, with melee Damage 3 → 7. These follow from the existing augmentation rules; nothing new.
- **Late game**: augmented Recruits are a **complement to the Militant**.
- **MaxHP 45 is settled** for the Recruit ("we have nailed down the starting 45 hp"). This is the first number marked **settled** under design/README.md > Numbers are placeholders.
- **Art**: the user believes **differently augmented infantry will need different models**: Recruits, and therefore every other Cults infantry unit (Militant, Gunner, Disciple). Which augmentation states get their own model is **still open**.

## Implementation impact
- **Director**: no rule change. Later, the client will have to pick a Cults infantry unit's sprite by its augmentation state, and change it when a Temple level completes, since research is retroactive. The contract will follow once the user settles which states get models.
- **Art Director**: don't plan a single model per Cults infantry type. Variants by augmentation are expected; their number is to be decided.

## Verification
None for now. Recruit MaxHP is 45 and must stay so through the numbers pass.
