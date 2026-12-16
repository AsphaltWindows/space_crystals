# Grenadier
(user, 2026-11-25) Syndicate explosives infantry. Fires an **explosive grenade**: a **slow projectile** that flies to where the target was when the Grenadier finished aiming and explodes there, dealing **moderate-high area damage**. **Ground only.** Moving units can dodge it; it punishes units standing still or clumped together. Like every attack that can miss, it can also **Attack Ground** (systems/combat.md > AttackType > CanTargetGround).

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - HeavyInfantry (assumed, like all Syndicate infantry)
## Produced at - Hideout
## TechPrerequisite - player owns at least one **Chemical Plant** (explosives)
## Groupable - true (assumed)

**Placeholder stats** (designer, 2026-11-25, Q0071; tune later):
## Silhouette - near-circle, **41 su across** (HeavyInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 36x36 square)
## MaxHP - 70
## PointArmor - 1
## FullArmor - 1
## SightRange - 5
## Upgrades per level - +10 total area Damage (Explosive Weapons) (designer placeholders, 2026-12-14; factions/syndicate/structures/chemical_plant.md > Research; +1 / +1 armour (Combat Suits) (factions/syndicate/structures/forge.md > Research))
## TunnelSpaceCost - 1

## UnitBaseAttributes[HeavyInfantry]:
- MaxSpeed: 5 space units/frame (placeholder; **top speed tier**; tiers: systems/units.md > Infantry relationships > Base range and speed tiers, user, 2026-12-15)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)

## AttackAttributes:
- AttackType: DoublyDisjointed (slow projectile to the target's position at the end of Aiming; can be dodged)
- TargetDomain: Ground
- TargetType: AoE (moderate-high damage)
- CanTargetGround: true (derived)
- Damage: 100 (total over the circle; systems/combat.md > AoEDamage: a heavy infantry (41 su circle) fully inside takes about 26 before armor)
- AoE radius: 40 space units (0.625 grid units)
- Range: 4 grid units (placeholder; **the Gunner's tier**: below the Slinger (Missile), above the Guard and Rifle Legionnaire: same tiers)
- MinRange: 0
- ProjectileSpeed: 8 space units/frame (a 4 GU throw takes 2 s, so moving units can step out of the blast) (ordering, user 2026-12-15: about as slow as the Rocketman's missile, maybe slower; the Grenadier moves faster instead: systems/units.md > Infantry relationships)
- AimDuration: 6 frames; FiringDuration: 2 frames; CooldownDuration: 4 frames; ReloadDuration: 28 frames (one grenade per 40 frames, 2.5 s)

## Sonic Grenade (ability)
(user, 2026-12-13) A **targeted ability**: the Grenadier throws a **sonic grenade** at a spot **within its normal grenade Range** (4 GU). Its burst **slows every infantry unit** in its area: their **movement speed and attack speed are lowered** for a time.
- **Tech gate: Vault** (user, 2026-12-14: "both grenades should be available as long as the Vault is complete"; replaces "Tech gate: possible"; core/tech_and_research.md > Tech Gates): usable only **while the player owns a finished Vault** (anywhere in the network; checked **continuously**, from "as long as": with no finished Vault the button is greyed "Requires a Vault", even for a Grenadier carrying its grenade; designer reading). No research. A new Grenadier still starts with its grenade.
- **Carries one** (user). A new Grenadier **starts with it** (designer reading). Once thrown, it is **rearmed at a Vault** (user): inside the Tunnel Network while the player owns a Vault, network-wide, taking one of the Vault's places like any re-arming (factions/syndicate/structures/vault.md > Throughput), free (designer reading). Without its grenade, Sonic Grenade is greyed ("No sonic grenade").
- **Throw** (designer reading, as its normal grenade): uses the **Targeted area cast** archetype (systems/mechanics/energy_and_effects.md) with a charge instead of energy: left-click a spot; out of range, the Grenadier walks into range, then throws (an order; Shift-queueable as every unit ability). It can be aimed anywhere on the ground in range, seen or not. The grenade is the same **slow projectile** as its normal grenade (8 su/frame) and bursts **where it was aimed**, so units can walk out before it lands.
- **Who it affects** (user: "all infantry"): every **infantry** unit (LightInfantry or HeavyInfantry UnitBase) in the circle at the burst, **whoever owns it** (confirmed by the user, 2026-12-14: friendly fire; as area damage: systems/combat.md > AoEDamage > Friendly fire), the Grenadier's own side included. Not vehicles or aircraft; not units inside a building, carrier or the Tunnel Network. **No damage** (designer reading).
- **The slow** is a **timed debuff** (energy_and_effects.md > Timed effects): another sonic grenade restarts it; it doesn't stack with itself. It combines with other speed effects by the AttackSpeed rules (systems/combat.md > AttackSpeed: a buff or debuff multiplies). Units in stasis are unaffected (systems/mechanics/stasis.md).
- **Groupable** Grenadiers: Sonic Grenade goes to every selected Grenadier that has one (systems/controls/selection.md > No smart-casting), each throwing its own at the spot.

## Cost - 150 Space Crystals; Build Time - 160 frames (10 seconds)

**Sonic Grenade placeholders** (designer, 2026-12-13, user's standing permission; tune in the numbers pass): AoE radius **64 su (1 GU)** (**96 su** with Concussive Charges, Chemical Plant one-off, user 2026-12-14); slow **5 s (80 frames)**: movement speed **×0.6** (−40%), attack speed **×0.67** (attack cycle ×1.5); Vault rearm **80 frames (5 s)**; hotkey **R**.

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **R: Sonic Grenade** (then left-click a spot; right-click or Escape cancels the targeting)
