# Plasma Turret

Colonists anti-ground defensive structure. Fires an energy beam at ground targets.

## Entity Type - Structure Type
## Faction - Colonists
## TechPrerequisite - player owns at least one Fusion Core (defensive structures are the exception to the Colonists' no-prerequisites rule — see Tech Model)

## AttackAttributes (user, 2026-11-30):
- AttackType: **FullyConnected (Ranged)**: instant, can't miss. Drawn as a **short, beam-like streak of plasma** to the target; the damage lands at the end of Firing like any FullyConnected hit (systems/combat.md > FullyConnected).
- TargetDomain: **Ground** (the Skysling covers air).
- TargetType: **SingleTarget**.
- Damage rhythm: **in between** heavy-and-slow and light-and-rapid.
- Targeting as the Laser Turret's (BaseAutoTargeting; closest; keeps its target) (designer reading).

**Placeholder stats** (designer, 2026-11-30, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +2 Damage (Energy Weapons; factions/colonists/structures/fusion_core.md > Research); no armour line (Colonists buildings get none; their upgrade is Shield Generators).
- Size **2x2**; SymmetryType AAAA; MaxHP **250**; MaxShields **50**; PointArmor **2**, FullArmor **8** (Building armor rule, n = 2); SightRange **7 grid units**; Groupable true.
- Attack: Damage **20**; Range **6 grid units**; MinRange 0; **Aim 4, Firing 2, Cooldown 4, Reload 10**: a 20-frame (1.25 s) cycle, 16 damage per second before armor (against PointArmor 2: about 14).
- Warp In: **150 Space Crystals, 400 frames (25 s)** (Constructs List; **Space Crystals only**: user, 2026-12-25; the amount is a placeholder).
- ObjectInterfaceState: as the Skysling's (no commands beyond selection).
