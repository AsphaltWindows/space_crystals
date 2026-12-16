# 0701 — Gunner: its gameplay uses and orderings

- **Date**: 2026-12-16T02:56:05Z
- **Answers**: —
- **Docs**: `factions/cults/units/gunner.md` (new Gameplay uses and Downsides; Aim and Range notes); `systems/units.md > Infantry relationships` (new Gunner bullet)

## What changed and why
The user set the Gunner's purpose:
- **Against high armour**: it is the Militant's complement. The Militant's low-damage, high-frequency attack does poorly against armour; the Gunner's attack is slow and high-damage.
- **Against kiting**: the Militant can be kited, at least until augmented. The Gunner's range is **as high as or higher than that of any infantry faster than it**, which is every infantry but the Rocketman, its tie for slowest. So no faster infantry can kite it.
- **Its downsides against the Militant**: no anti-air, can miss fast targets, slower, more expensive, and a relatively long Aim.

## Implementation impact
These are orderings for the numbers pass, and the placeholders don't all follow them yet:
- **Range**: the Gunner's 5 must be **at least** that of the Guard, Rifle Legionnaire and Slinger, which must in turn be above the Peacekeeper's (0699). At present 5 ≥ their 3 and 4, so this holds; retuning must keep it.
- **Aim** (4 frames against the Militant's 2) already fits.
- **Damage**: 16 per shot against the Militant's 4 already fits.

No code change is needed now.

## Verification
Once numbers are set:
- A Guard, Rifle Legionnaire or Slinger can't out-range an unaugmented Gunner.
- Against a high-PointArmor target, Gunners deal far more damage per second than the same number of Militants.
