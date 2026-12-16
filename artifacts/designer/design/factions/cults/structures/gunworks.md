# Gunworks

Tier 2 support building of the Tech/Weaponry branch. A makeshift arms workshop. Unlocks Gunner training at the Armory and researches weapon upgrades.

## Faction - TheCults
## Constructed by - Recruit
## TechPrerequisite - player owns at least one Armory

Size, armor and other stats: see Placeholder stats below. Space Crystals cost and construction time are listed under the Recruit's Constructs list (see Recruit > Building).

## Unlocks
- **Gunner** training at the Armory (Gunner's TechPrerequisite).

## Research
Research follows core/tech_and_research.md > Research, including the Cults exception: staffed by Recruits (right-click own Gunworks with Recruits selected → Enter Gunworks). Upgrades apply to existing units too.

### Gun Tuning
(user, 2026-12-14; named by the user) A **weapon level line of 3 levels**: raises the Damage of the Cults' guns: the **Militant**, **Gunner**, **Seeker** and **Sparrow**.
- **Garrison and Bastion** (user: "garrison, bastion"): they have no weapon of their own; their occupants fire. Militants and Gunners inside fire their own upgraded weapons, and **Recruits inside fire the Militant's attack, upgraded** (designer reading: the borrowed attack is the Militant's, upgrades included; factions/cults/structures/garrison.md, factions/cults/units/bastion.md).
- **Not upgraded** (user, 2026-12-14): the **Hand of Heaven**. The Recruit's own melee attack is not a gun (Constitution augments it: factions/cults/augmentation.md).
- Per-level bonus: in each unit's own stats (**Upgrades per level**; core/tech_and_research.md > Upgrade stats).

### Long Barrels
(user, 2026-12-14; name from the designer's suggestions, picked by the user) A **one-off**: **Gunner Range +1** (**5 → 6** grid units, the base Range set by the user, 2026-12-16; 8 inside a Garrison, whose bonus for Gunners is +2 since 2026-12-15 (factions/cults/structures/garrison.md; this note said +1 before); the +1 itself is a placeholder).
- The Gunner's SightRange is 5, so with Long Barrels its longest shots need other vision (designer note, as the GDO Twister's Reinforced Barrels).
- **Requires**: nothing beyond the Gunworks (designer reading, as the GDO one-offs; to confirm).
- **Placeholder** (designer, 2026-12-14): **150 Space Crystals**, BaseResearchTime **960 frames (60 s)**.

### Level requirements
(user, 2026-12-14) Each level needs the previous one completed (core/tech_and_research.md > Research Prerequisites), plus:

| Line | Level 1 | Level 2 | Level 3 |
|---|---|---|---|
| Gun Tuning | the Gunworks | a **Junkyard** | a **Grease Pit** |

A required building counts once Recruits have finished it (core/tech_and_research.md > Counting Rule); checked only when the level is queued; losing it later cancels nothing.

### Costs
**Placeholder values** (designer, 2026-12-14; Space Crystals only, the Cults' only resource; numbers later with unit stats, user). Times are **BaseResearchTimes** (with 1 Recruit inside; more Recruits divide it: core/tech_and_research.md > Faction Exceptions > Cults — research is staffed by Recruits):

| Level | Cost | BaseResearchTime |
|---|---|---|
| Gun Tuning 1 | 100 Space Crystals | 960 frames (60 s) |
| Gun Tuning 2 | 175 Space Crystals | 1200 frames (75 s) |
| Gun Tuning 3 | 250 Space Crystals | 1440 frames (90 s) |
| Long Barrels | 150 Space Crystals | 960 frames (60 s) |

### Panel
(designer reading, as factions/cults/structures/temple.md)
- **Q: Gun Tuning**: shows the next level and queues it; greyed with the reason while a requirement is missing or the previous level is queued or in progress; gone once level 3 is queued (core/tech_and_research.md > Research buttons).
- **W: Long Barrels**: queues it; gone while queued and once researched.
- **A/S/D/F** release one Recruit of a kind, **V: Eject All** (README > Choosing Recruits, Release and Eject All); **X: Cancel Upgrade**.

**Placeholder stats** (designer, 2026-11-26, at the user's request: provisional numbers so the Director can implement; tune in the numbers pass):
- Size 2x2; SymmetryType ABAC, **EntranceSide B, ExitSide C** (like the Armory; user rule 2026-11-26, Q0116: research buildings have an entrance and an exit, and staff leave one at a time); MaxHP 300; PointArmor 1, FullArmor 4; SightRange 4 grid units; Groupable true.
- Cost and time: Recruit > Constructs (150 SC, 480 frames).
- Recruit staffing capacity 4; research queue 5. **Recruits can enter it** now that its research is designed (2026-12-14; was not enterable, Q0093): panel under Research > Panel.
