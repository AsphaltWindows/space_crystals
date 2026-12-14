# 0651 — Augmentation lines get Level 3 (needs a Shrine); Cults infantry MaxHP 45

- **Date**: 2026-12-14T00:00:00Z
- **Answers**: —
- **Docs**:
  - `factions/cults/augmentation.md > Augmentation Effects` (Level 3 column), Increments (Metabolism range), HP note
  - `factions/cults/structures/temple.md > Research (first set)` (Level 3 rows, requirement), Placeholder stats
  - `factions/cults/units/recruit.md`, `militant.md`, `gunner.md`, `disciple.md` (MaxHP)
  - `factions/cults/structures/README.md` (Cathedral row note)

## What changed and why
The user: Constitution's extra HP is the Cults infantry's answer to armour (no infantry armour line). To extend it, both augmentation lines get a **Level 3**: Enhanced Constitution **+8 Constitution / −4 Metabolism**, Improved Metabolism **+8 Metabolism / −4 Constitution** (continuing the pattern). **Level 3 requires a Shrine** (user). Since −4 Constitution is −40 MaxHP, **all four Cults infantry (Recruit, Militant, Gunner, Disciple) go from 40 to 45 MaxHP** (user) so none reaches 0.

## Implementation impact
- New Temple technologies: Enhanced Constitution 3, Improved Metabolism 3 (each after its Level 2; Shrine required; placeholder 200 SC, BaseResearchTime 1920 frames). Retroactive like the other levels.
- Metabolism range now −60% (−4) to +120% (+8).
- MaxHP 45 for the four infantry types (illusions copy the Disciple's).

## Verification
- With Improved Metabolism 3, a Recruit with that augment has MaxHP 5 and moves at 2.2× base speed; with Enhanced Constitution 3, MaxHP 125 and 40% of base speed.
- Level 3 is greyed "Requires a Shrine" until one is finished.
