# Q0340 — Does training a Bastion raise the Cults' Unit Control display?

- **Date**: 2026-12-24T21:30:56Z
- **Blocking**: no. Proceeding on the assumption that training a Bastion leaves the total unchanged: the Recruit it consumes stops counting, and the Bastion counts 1 in its place.
- **Docs**: `factions/cults/units/bastion.md > Produced at`; `factions/cults/overview.md > Unit Control` (one per Recruit consumed)

## Question
1032's Verification says "The Cults' Unit Control display rises by 1" when a Bastion is built. Is that meant literally, or does it mean that the Bastion itself counts 1?

## Context
The Bastion consumes 1 Recruit (its driver) and costs 1 Unit Control, one per Recruit consumed as the overview gives it. When the Junkyard trains one, the Recruit leaves the total and the Bastion joins it, so the display doesn't change. It would rise by 1 only if the consumed Recruit still counted, or if the Bastion counted on top of its driver.

## Options
- **A. The Bastion counts 1, in place of its Recruit** (as built). Training one leaves the total unchanged; a Bastion that appears without training (a map's starting unit) adds 1. The test checks that a Bastion counts 1.
- **B. The display rises by 1 when a Bastion is trained.** Then the driver keeps counting inside it, or the Bastion's cost is 1 on top of its Recruit's. Either needs a rule the docs don't give yet.
