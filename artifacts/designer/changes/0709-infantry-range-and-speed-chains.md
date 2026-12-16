# 0709 — Infantry relationships: range and speed chains so far

- **Date**: 2026-12-16T03:58:17Z
- **Answers**: —
- **Docs**: `systems/units.md > Infantry relationships` (new Speed chain and Range chain bullets)

## What changed and why
The user summarised the orderings so far:
- **Range**: Rocketman > Gunner > Militant = Peacekeeper > Recruit (melee).
- **Speed**: Militant = Peacekeeper = Recruit > Gunner = Rocketman.

Combined with the earlier decisions (0699 kiters, 0701 Gunner, 0708 Cults speed), the docs now carry the full chains:
- **Range**: Rocketman > Gunner ≥ {Guard, Rifle Legionnaire, Slinger} > Militant = Peacekeeper > Recruit.
- **Speed**: {Guard, Rifle Legionnaire, Slinger} > Militant = Peacekeeper = Recruit (and the other Cults infantry) > Gunner = Rocketman. The Grenadier is faster than the Rocketman.

Still open: the order within the {Guard, Rifle Legionnaire, Slinger} group (the Slinger's range is about the Rifle Legionnaire's), and where the Agent, Grenadier, Sabre Legionnaire and Drone fit.

## Implementation impact
None in code. These are the constraints the numbers pass must satisfy. Where current placeholders break them (the Guard's range below the Peacekeeper's; the Rifle Legionnaire's and Slinger's ranges equal to it), the numbers pass fixes them (see 0699).

## Verification
None until values are set.
