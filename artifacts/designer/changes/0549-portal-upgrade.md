# 0549 — Portal upgrade: production stops; Heavy and Star Portal numbers

- **Date**: 2026-12-07T14:20:00-05:00
- **Answers**: Q0231
- **Docs**: `factions/colonists/structures/README.md > Portal Upgrade Line > Upgrading a portal` (new), `> Portals > Portal Exits`; `bio_portal.md` (panel V, UpgradeProgress); `heavy_portal.md`, `star_portal.md` (placeholder stats, exits, panels)

## What changed and why
**User decision (Q0231 option a): production stops.** Upgrading commits the portal from the moment it is ordered, so giving up the lower stage's production is a real trade-off.
1. **Command**: V: Upgrade to Heavy Portal (Bio Portal), V: Upgrade to Star Portal (Heavy Portal). Only with an **empty build queue** (greyed otherwise; the player finishes or cancels the queue first) (user).
2. **During**: nothing produced, nothing can be queued; the portal **stays the lower stage** (kind, stats, HP/Shields, exits, panel) until completion; progress bar; rally point can be set and is kept (user; rally: designer reading).
3. **X: Cancel Upgrade**: **full refund**, stays the lower stage (user).
4. **Completion**: becomes the next stage in place (same footprint and orientation); MaxHP/MaxShields change and current HP/Shields change by the same amount, so damage stays (designer reading, as Warp In and the Tunnel tier upgrade).
5. Paid when ordered; destroyed mid-upgrade = lost, no refund; several portals selected: V goes to every one that can upgrade, as many as resources allow, as group production (designer readings).

**Placeholders** (designer): Bio → Heavy **150 SC, 480 frames (30 s)**; Heavy → Star **200 SC, 640 frames (40 s)**.
- Heavy Portal: 3x3 (Bio Portal footprint kept), AABB with the Bio Portal's open sides, 350 HP + 25 shields, armor 1/9, sight 3, Groupable.
- Star Portal: same, 450 HP + 35 shields.
- Both use the portal energy-doorway exits through the two open sides; aircraft too.
- Panels: Heavy: Q Lancer, W Shield Battery, E Warden, R Demolisher, X Cancel Production / Cancel Upgrade, C Rally, V Upgrade to Star Portal. Star: Q Talon, X Cancel Production, C Rally, V —.

## Implementation impact
- New: upgrade order on the Bio and Heavy Portals (UpgradeProgress in instance state); the portal changes kind at completion only.
- Unlocks every Heavy Portal unit (Lancer, Shield Battery, Warden, Demolisher) and the Star Portal's Talon in a game.
- The footprint (3x3) being kept is a placeholder; if the stages later grow, upgrades will need clear ground.

## Verification
- Bio Portal with a unit queued: V is greyed. Empty queue: V pays 150 SC; the production buttons grey out; a progress bar runs 30 s; the portal is still a Bio Portal (its HP/Shields, open sides).
- X during the upgrade: 150 SC back, still a Bio Portal, can produce again.
- Damage a Bio Portal by 50 HP, upgrade: after 30 s it is a Heavy Portal at 300/350 HP, with the Heavy Portal panel (Lancer etc.), same rally point.
- Heavy Portal → V: 200 SC, 40 s → Star Portal producing Talons; its panel has no V.
