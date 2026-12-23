# Radar Station
GDO reconnaissance structure. Has an ability to scan and grant vision of an area on the map on a cooldown.

## Faction - GlobalDefenseOrganization
## Constructed by - DeploymentCenter
## TechPrerequisite - player owns at least one Generator

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Size 2x2; SymmetryType AAAA; MaxHP 300; PointArmor 1, FullArmor 4; SightRange 8 grid units; **Groupable false** (user, 2026-11-26; Q0156: each Scan press scans from one station, as the Shrine; Q, Tab, Q scans two places); Power -20; BuildRadiusExtension 2 grid units.
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +4) (Reinforced Structures).
- **Scan** (hotkey **Q**, targeted: left-click any point on the map): reveals a circle of radius **6 grid units** for **8 seconds** (128 frames); **cooldown 60 seconds** (960 frames); free. Each Radar Station has its own cooldown.
- **A Scan detects** (user, 2026-12-13; systems/mechanics/stealth_and_detection.md > Detection): for its 8 seconds, hidden enemy objects inside the scanned circle (designer reading: the same 6-grid-unit circle) are revealed, visible and targetable to the GDO player, as inside a detector's DetectionRadius.
