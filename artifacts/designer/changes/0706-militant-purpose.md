# 0706 — Militant: gameplay uses

- **Date**: 2026-12-16T03:45:58Z
- **Answers**: —
- **Docs**: `factions/cults/units/militant.md` (new Gameplay uses); `systems/units.md > Infantry relationships` (Militant bullet)

## What changed and why
The user set the Militant's purpose:
- **All-rounder**: a crystal-cheap, Recruit-expensive all-rounder.
- **Anti-air**: it provides the Cults' infantry anti-air attack.
- **Augmentation**: it grows **tankier with Enhanced Constitution** and **faster with Improved Metabolism**.

Together with 0701, 0702 and 0704, this completes its role: low damage at a high rate, opens fire readily, poor against armour, and kitable until augmented.

## Implementation impact
None in code. Guides the numbers pass: keep its Space Crystals cost low relative to the Gunner's (now 20 against 40). Its real price is the Recruit.

## Verification
None until values are set.
