# Factory
GDO vehicle production structure. Allows the building of vehicles.

## Produces (so far):
- Raptor: **175 Space Crystals, 15 seconds** (user, 2026-12-22; was 100).
- Twister: **150 Space Crystals + 1 Supply, 15 seconds**, Unit Control **3** (user, 2026-12-23; was 125 Space Crystals, 320 frames, 20 s; this list had left out the Supply).
- Prospector: **200 Space Crystals + 8 Supplies** (user, 2026-12-25; was 300; this list had left out the Supplies), **25 seconds** (user, 2026-12-25; was 480 frames, 30 s), Unit Control **4** (user, 2026-12-26; was 3; freed when it starts deploying into an Outpost). Requires: player owns at least one Advanced Mechanics.
- Artillery Rig: **350 Space Crystals + 5 Supplies, 30 seconds** (user, 2026-12-24; this list had left out the Supplies). Requires: player owns at least one Advanced Mechanics.

## Faction - GlobalDefenseOrganization
## Constructed by - DeploymentCenter
## TechPrerequisite - player owns at least one Barracks

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 3x3; SymmetryType ABAC (exit side B, like the Barracks); MaxHP 500; PointArmor 1, FullArmor 9; SightRange 4 grid units; Groupable true; Power -30; BuildRadiusExtension 2 grid units.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +9) (Reinforced Structures).
- Production as the Barracks (queue 20, refunds, rally). Panel: **Q** Raptor, **W** Twister, **E** Prospector, **R** Artillery Rig (greyed without Advanced Mechanics), **X** Cancel Production, **C** Set Rally Point.
