# Star Portal

Third stage of the portal upgrade line (see Portals). A portal able to transport air units.

## Entity Type - Structure Type
## Faction - Colonists
## Obtained by - upgrading a Heavy Portal in place (cannot be Warped In from a Beacon)

## Produces:
- **Talon** (factions/colonists/units/talon.md): **100 Space Crystals + 50 Essence + 25 Alloys** (user, 2026-12-25; provisional; was 175 Space Crystals), 400 frames (25 seconds) (placeholder). No Unit Prerequisite. Hotkey **Q** (designer placeholder).
- **Carrier** (factions/colonists/units/carrier.md): **250 Alloys + 150 Flux** (user, 2026-12-25; no Space Crystals; provisional; was 400 Space Crystals), 960 frames (60 seconds) (placeholder). Unit Prerequisite: a **Navigation Spire**. Hotkey **W**.
- Further air units: not yet designed.

Does not produce infantry or vehicles. Large flying units additionally require a Navigation Spire (Unit Prerequisite) and are produced here (confirmed with the Carrier, 2026-12-12). A psionic air unit requiring a Psionic Amplifier may also be produced here (**pinned** for later, user, 2026-12-13). The Observer is the one air unit not produced here: as a machine it comes from the Robo Portal.

**Placeholder stats** (designer, 2026-12-07, Q0231, user's standing permission; tune in the numbers pass):
- Size **3x3** (the Bio Portal's footprint, kept: upgraded in place); SymmetryType **AABB**, the same open sides as the Bio Portal it was; MaxHP **450**; MaxShields **35**; PointArmor **1**, FullArmor **9** (Building armor rule); SightRange **3 grid units**; Groupable true.
- Exits: the portals' energy doorway, through its two open sides (README > Portals > Portal Exits).
- Heavy → Star upgrade: **100 Essence** (Essence only; user, 2026-12-25; was 200 Space Crystals), 640 frames (40 s) (README > Portal Upgrade Line > Upgrading a portal).
- Instance state: as the Bio Portal's (RallyPoint, BuildQueue max 20, CurrentBuild, CurrentBuildProgress).

## ObjectInterfaceState
Standard production panel (as the Bio Portal's):
```
[Q] Talon                [W] Carrier                [E] —                    [R] —
[A] —                    [S] —                   [D] —                    [F] —
[Z] —                    [X] Cancel Production   [C] Set Rally Point   [V] —
```
Last stage: no further upgrade.
