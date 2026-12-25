# Outpost
GDO expansion structure created when a Prospector deploys. Its only function is to provide a **build radius**: it extends the GDO build area around it so the Deployment Center can place buildings there (including an Extraction Facility for a remote crystal field).

## Entity Type - Structure Type
## Faction - GlobalDefenseOrganization
## Created by - Prospector (Deploy into Outpost); not built by the Deployment Center
## Placement - any Buildable terrain (where the Prospector deploys)
## Power - −10 (placeholder)
## Permanent - cannot pack back up into a Prospector

Provides **only** the build radius — it does not construct anything, produce units, or act as a drop-off.

## Look
(user, 2026-12-25, for the Art Director; **look only**) A **relatively low-to-the-ground** structure. It is the Prospector **opened up**: deploying, the Prospector's closed shell opens to become the Outpost (factions/gdo/units/prospector.md > Look), exposing the electronics that run it.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 3x3 (the Prospector deploys in place); **SymmetryType ABAC** (user, 2026-12-25; A0008 option a; was AAAA): the opened Prospector is directional, so **Side B** is the **cab end**, **Side C** the **rear**, and the two **Sides A** the long sides where the shell halves lie (in the default orientation the cab faces right). **4 distinct orientations** (a flip gives nothing new); the player picks one by rotating the placement ghost (Prospector > Deploy into Outpost); MaxHP 600; **PointArmor 2** (user, 2026-12-25: as the Prospector; was 1), **FullArmor about 128.7** by the area rule (2 × 7.15 per grid square × 9 squares; systems/units.md > FullArmor; the old "FullArmor 9" was the superseded per-square rule); SightRange 6 grid units; **Groupable true** (designer placeholder, 2026-11-27; Q0182: it has no commands, so it makes no difference yet); **BuildRadiusExtension 6 grid units**; Power −10.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +9) (Reinforced Structures).
