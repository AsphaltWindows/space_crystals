# 0826 — The Field Engineer and the Drone Operator move as the Peacekeeper (144 su/s)

- **Date**: 2026-12-17T18:40:00Z
- **Answers**: A0005
- **Docs**: `factions/gdo/units/field_engineer.md` (stats), `factions/gdo/units/drone_operator.md` (Operator stats), `systems/units.md > Infantry relationships > Base range and speed tiers > Speeds`

## What changed and why
The user set both to the same speed as the Peacekeeper: **MaxSpeed 144 su/s** (tier 3). Their docs had kept the old 4 su/frame (64 su/s), which was the Peacekeeper's speed before the tiers. The Field Engineer's doc also said "as the Peacekeeper", so it contradicted itself.

## Implementation impact
- MaxSpeed changes from 64 to 144 su/s for the Field Engineer and the Drone Operator. Other movement values stay as the Peacekeeper's.
- The Art Director's runs, drawn at 144 su/s, are correct as they are.

## Verification
- A Field Engineer, a Drone Operator and a Peacekeeper ordered to move together arrive together.
- Their feet don't slide in the run animation.
