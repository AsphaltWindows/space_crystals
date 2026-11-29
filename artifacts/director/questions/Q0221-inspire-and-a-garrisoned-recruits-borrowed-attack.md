# Q0221 — Inspire and a garrisoned Recruit's borrowed attack

- **Date**: 2026-11-29T05:48:47-05:00
- **Blocking**: no — proceeding on assumption: Inspire's faster attacks apply only to the Recruit's own attack. Inside a Garrison, the Militant's attack it borrows fires at its normal speed.
- **Docs**: `factions/cults/units/prayer_mobile.md > Energy` (Inspire), `factions/cults/structures/garrison.md > Garrisoning` (Weapons inside), `systems/combat.md > AttackSpeed`

## Question
Say a Recruit is inspired outside a Garrison (×1.25 attack speed for 10 s) and walks into the Garrison while the buff lasts. Inside, it fires the Militant's attack. Does the ×1.25 apply to that borrowed attack?

## Context
Implementing 0455 (attack speed as a factor; Inspire as ×1.25):
- **The Garrison's Weapons inside:** a Recruit fires the Militant's attack, and "Augmentations don't change the borrowed attack" (Q0115). Nothing is said about buffs.
- **What the game does now:**
  - an Inspire cast doesn't reach units already inside a building (they aren't in its area);
  - a unit inspired outside keeps its buff when it enters, and the buff goes on working there.
- So the case only arises for a Recruit inspired outside that then enters a Garrison within the 10 s.

## Options
- **(a) No, the current behaviour.** Inspire speeds up only the Recruit's own punch. The borrowed Militant attack fires at its normal cycle, as it already ignores Augmentations. Nothing to change.
- **(b) Yes.** The buff belongs to the Recruit, so whatever it fires is faster: the borrowed attack's cycle is divided by 1.25 while the buff lasts. A small change in how the attack speed is worked out for an occupant.
