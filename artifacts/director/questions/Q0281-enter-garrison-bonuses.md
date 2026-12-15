# Q0281 — commands.md's Enter still gives the garrisons' earlier range bonuses

- **Date**: 2026-12-15T22:00:14Z
- **Blocking**: no — proceeding on the structure docs: the Cults Garrison +2 grid units for Militants and Gunners and +1 for Recruits, the Bunker +1 for every occupant, the Bastion +1.4375 and +0.4375.
- **Docs**: `systems/controls/commands.md > Enter`; `factions/cults/structures/garrison.md`; `factions/gdo/structures/bunker.md`; `factions/cults/units/bastion.md`

## Question
`systems/controls/commands.md > Enter` lists the Cults Garrison and the Bastion with Militants and Gunners at **+1 range**, and the GDO Bunker with **no range bonus**. The structure docs give the bonuses decided with Range from the centre (2026-12-15). Should commands.md's Enter list follow them, or point to them?

## Context
Implementing 0683 (M18-R1): the garrisons' range bonuses by occupant kind. The two places disagree on all three garrisons.

## Options
- **A (proceeding)**: the structure docs hold; commands.md's list is brought in line, or names no numbers and points to them.
- **B**: commands.md's numbers hold, and the structure docs change.
