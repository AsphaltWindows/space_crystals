# 0727 — Colonists Shields stay modest, for every Colonists object

- **Date**: 2026-12-16T05:31:22Z
- **Answers**: —
- **Docs**: `systems/combat.md > Shields` (MaxShields); `factions/colonists/overview.md > Shields are modest` (new); `systems/units.md > Infantry relationships > Toughness`

## What changed and why
The user widened 0726's principle to **all of the Colonists**: don't just hand out a lot of Shields. Shields regenerate continuously, so they're worth far more than their number. MaxShields stays small next to MaxHP; the Legionnaire and Slinger, for example, have 80 HP and 15 Shields. Designer reading, marked in the docs: this covers buildings as well as units.

## Implementation impact
None now. In the numbers pass, every Colonists unit's and building's MaxShields gets reviewed against this; several current placeholders give large Shields.

## Verification
—
