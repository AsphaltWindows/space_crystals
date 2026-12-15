# 0688 — Heavy infantry are generally faster than light

- **Date**: 2026-12-15T17:10:00-05:00
- **Answers**: —
- **Docs**: `systems/units.md > Infantry by faction`

## What changed and why
(user, 2026-12-15; numbers-pass batch for basic, T1/T1.5 and worker infantry) **Heavy infantry are generally faster than light infantry.** The exception is heavily augmented Cults infantry, which may outpace them.

The reason is what the heavy infantry are. They are **enhanced** soldiers, not slow armoured ones:
- **Syndicate**: cybernetic, or supported by exoskeletons;
- **Colonists**: combat suits, and heavily bio-engineered or evolved bodies.

Light infantry (GDO, Cults) are ordinary humans with ordinary gear (designer reading).

## Implementation impact
- Nothing changes yet. The current placeholders already fit: Guard, Grenadier and Legionnaire 5 su/frame; Slinger 4.5; Agent 6; Peacekeeper, Militant, Gunner and Recruit 4; Rocketman 3.
- This guides the numbers pass. The speeds themselves are still placeholders.
- **Art Director**: a look direction for heavy infantry:
  - Syndicate: cybernetic parts or exoskeleton frames.
  - Colonists: combat suits over engineered or evolved bodies.
  - They should read as **agile and enhanced, not lumbering**.

## Verification
- In the numbers pass, every HeavyInfantry unit's MaxSpeed is at or above the LightInfantry MaxSpeeds, except where an augmentation raises a Cults unit.
