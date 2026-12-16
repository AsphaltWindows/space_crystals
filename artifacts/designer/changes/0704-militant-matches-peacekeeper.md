# 0704 — Militant: same speed and range as the Peacekeeper

- **Date**: 2026-12-16T03:44:01Z
- **Answers**: —
- **Docs**: `factions/cults/units/militant.md` (MaxSpeed, Range notes); `systems/units.md > Infantry relationships` (new Militant bullet)

## What changed and why
The user set the Militant's **speed and range equal to the Peacekeeper's**. As a result, the Peacekeeper's kiters (Guard, Rifle Legionnaire, Slinger; 0699) out-speed and out-range the Militant too, until Metabolism augmentation speeds it up. The Gunner, whose range is at least that of any faster infantry (0701), is the Cults' answer.

## Implementation impact
The placeholders already match (both 4 su/frame, Range 4 grid units). Whenever the numbers pass changes one, the other must change with it. No code change.

## Verification
An unaugmented Militant and a Peacekeeper side by side keep pace on a long move, and each comes into range of the other at the same moment.
