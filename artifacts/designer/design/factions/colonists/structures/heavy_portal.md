# Heavy Portal

Second stage of the portal upgrade line (see Portals). A portal able to transport vehicles. Colonists vehicles use the HoverVehicle base; any heavy vehicle uses the TrackedVehicle base.

## Entity Type - Structure Type
## Faction - Colonists
## Obtained by - upgrading a Bio Portal in place (cannot be Warped In from a Beacon)

## Produces:
- **Lancer** (factions/colonists/units/lancer.md): **175 Space Crystals, 15 seconds** (user, 2026-12-22; this list said 125, stale). No Unit Prerequisite. Hotkey **Q** (designer placeholder).
- **Shield Battery** (factions/colonists/units/shield_battery.md): **100 Space Crystals + 100 Essence, 20 seconds** (user, 2026-12-24). Unit Prerequisite: player owns at least one Fusion Core and at least one Structural Analyzer. Hotkey **W** (designer placeholder).
- **Warden** (factions/colonists/units/warden.md): **175 Space Crystals + 50 Alloys, 20 seconds** (user, 2026-12-23; was 175 Space Crystals, 400 frames, 25 s). Unit Prerequisite: player owns at least one Exophysics Engine. Hotkey **E** (designer placeholder).
- **Demolisher** (factions/colonists/units/demolisher.md): **175 Space Crystals + 75 Alloys** (user, 2026-12-25; provisional; was 250 Space Crystals), 560 frames (35 seconds) (placeholder). Unit Prerequisite: player owns at least one Structural Analyzer. Hotkey **R** (designer placeholder).
- Further vehicles: not yet designed.

Does not produce infantry. Hover vehicles require no building beyond the Heavy Portal; treaded (TrackedVehicle) vehicles require a Structural Analyzer (Unit Prerequisite).

**Placeholder stats** (designer, 2026-12-07, Q0231, user's standing permission; tune in the numbers pass):
- Size **3x3** (the Bio Portal's footprint, kept: upgraded in place); SymmetryType **AABB**, the same open sides as the Bio Portal it was; MaxHP **350**; MaxShields **25**; PointArmor **1**, FullArmor **9** (Building armor rule); SightRange **3 grid units**; Groupable true.
- Exits: the portals' energy doorway, through its two open sides (README > Portals > Portal Exits).
- Bio → Heavy upgrade: **100 Alloys** (Alloys only; user, 2026-12-25; was 150 Space Crystals), 480 frames (30 s) (README > Portal Upgrade Line > Upgrading a portal).
- Instance state: as the Bio Portal's (RallyPoint, BuildQueue max 20, CurrentBuild, CurrentBuildProgress, UpgradeProgress).

## ObjectInterfaceState
Standard production panel (as the Bio Portal's):
```
[Q] Lancer               [W] Shield Battery      [E] Warden               [R] Demolisher
[A] —                    [S] —                   [D] —                    [F] —
[Z] —                    [X] Cancel Production / Cancel Upgrade   [C] Set Rally Point   [V] Upgrade to Star Portal
```
**V: Upgrade to Star Portal** (Q0231): only with an empty queue; production stops during the upgrade; X cancels it with a full refund (README > Portal Upgrade Line > Upgrading a portal).
