# 0641 — Gunworks one-off: Long Barrels (Gunner range)

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/structures/gunworks.md > Research > Long Barrels`, Costs, Panel
  - `factions/cults/units/gunner.md > AttackAttributes` (Range)
  - Indexes: `README.md`, `factions/cults/structures/README.md`

## What changed and why
The user: a Gunworks one-off giving the **Gunner more range**, named **Long Barrels** (designer's suggestion, picked by the user).

## Implementation impact
- Placeholder: Gunner Range 5 → 6 (7 inside a Garrison/Bastion with their +1). MinRange unchanged (2). SightRange stays 5, so the extra range needs other vision.
- Gunworks panel: Q Gun Tuning, W Long Barrels, A/S/D/F, V, X. Placeholder 150 SC, BaseResearchTime 960 frames. Requirement: none beyond the Gunworks (designer reading, to confirm).

## Verification
- After Long Barrels, a Gunner fires at an enemy 6 grid units away (edge to edge) that is visible to the player (e.g. spotted by another unit); before, it had to close to 5.
