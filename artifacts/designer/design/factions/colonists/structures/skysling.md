# Skysling

(Named by the user, 2026-11-29; was "Skylance", renamed with the Lancer → Slinger. "Lancer" is now the hover beam vehicle.)

Colonists anti-air defensive structure. Fires salvos of antimatter missiles at air targets.

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - player owns at least one Exophysics Engine (defensive structures are the exception to the Colonists' no-prerequisites rule — see Tech Model)

## AttackAttributes (user, 2026-11-29):
- **Air only** (TargetDomain Air): the Colonists' anti-air tower; the Plasma Turret covers the ground.
- **Salvo = a multi-hit attack** (systems/mechanics/multi_hit_attacks.md): **HitCount 5** antimatter missiles per attack cycle, all at one target (the Slinger (Missile) fires 3).
- AttackType: **HeadDisjointed** (homing, can't miss), like the Slinger (Missile)'s missiles (designer reading: "the same kind, bigger"). SingleTarget.
- Targeting as the Laser Turret's (BaseAutoTargeting; closest; keeps its target).

## Detector
(user, 2026-12-13) The Skysling is a **detector** (systems/mechanics/stealth_and_detection.md > Detection): it reveals hidden enemy objects, **air and ground alike** (invisible units; underground objects), inside its **DetectionRadius**, though it can only shoot air targets itself. Placeholder (designer): **DetectionRadius 6 grid units** (under its SightRange of 7).

**Placeholder stats** (designer, 2026-11-29, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 Damage per missile (Antimatter Generators; 40 → 45 per salvo; factions/colonists/structures/exophysics_engine.md > Research); no armour line (Colonists buildings get none; their upgrade is Shield Generators).
- Size **2x2**; SymmetryType AAAA; MaxHP **200**; MaxShields **50**; PointArmor **2**, FullArmor **8** (Building armor rule, n = 2); SightRange **7 grid units**; Groupable true.
- Attack: Damage **8 per missile** (40 per salvo); **HitInterval 2 frames**; Range **7 grid units**; ProjectileSpeed **18 su/frame**; **Aim 2, Firing 10** (deliveries at end − 8, −6, −4, −2, end), **Cooldown 2, Reload 18**: a 32-frame (2 s) cycle, about 20 damage per second before armor.
- Warp In: **150 Space Crystals, 400 frames (25 s)** (Constructs List; **Space Crystals only**: user, 2026-12-25; the amount is a placeholder).
- ObjectInterfaceState: no commands beyond selection (as the Plasma Turret).
