# 0693 — Enter: range bonuses point to the garrison docs

- **Date**: 2026-12-15T23:08:12Z
- **Answers**: Q0281
- **Docs**: `systems/controls/commands.md > Enter`

## What changed and why
Answered by the docs: the structure docs hold (option A). commands.md > Enter still gave the old bonuses (Garrison and Bastion +1 for Militants and Gunners, Bunker none). It now names no numbers and points to factions/cults/structures/garrison.md, factions/cults/units/bastion.md and factions/gdo/structures/bunker.md, which carry the bonuses decided on 2026-12-15 with Range from the centre.

## Implementation impact
None beyond what the Director already assumed: Garrison +2 (Militants, Gunners) / +1 (Recruits); Bunker +1 for every occupant; Bastion +1.4375 / +0.4375. The Bastion's Recruit +0.4375 is still a designer reading, awaiting the user.

## Verification
As 0683's garrison checks.
