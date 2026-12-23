# Grenadier
(user, 2026-11-25) Syndicate explosives infantry. Fires an **explosive grenade**: a **slow projectile** that flies to where the target was when the Grenadier finished aiming and explodes there, dealing **low damage per unit** over a **moderate-high area**: good against **clumps** and **buildings** (user, 2026-12-16: the original "moderate-high area damage" meant the **size of the area**, moderate-high, larger than the Rocketman's moderate blast; the damage per unit is low). **Ground only.** Moving units can dodge it; it punishes units standing still or clumped together. Like every attack that can miss, it can also **Attack Ground** (systems/combat.md > AttackType > CanTargetGround).

**Gameplay uses** (user, 2026-12-15; numbers pass: systems/units.md > Infantry relationships): **a raider, the offensive version of the Guard**.
- With **longer range** and a **disjointed projectile** (prone to misses), it can **harass** and **do good damage to buildings**.
- **Against the Rocketman**: **less damage per shot**, **a larger blast**. So although it has the speed and range to kite a lot of infantry, it is **not very effective against infantry unless they are grouped up**.
- **The EMP Grenade is its escape tool**: thrown to get away during its raids when a **vehicle chases it down** (EMP Grenade, below).
- **The fastest infantry**, tied with the Agent (user: a little faster than the other heavy infantry, while the defensive Guard is a little slower; the Agent shares its exoskeleton chassis and speed).

**Lore / theme** (user, 2026-12-15): armed with a **one-armed grenade launcher strapped to the forearm** (was "hand-held"; factions/syndicate/overview.md > Look (infantry kit), user, 2026-12-16) (think of an under-barrel grenade launcher such as the M4A1's) firing a **slow projectile**. The **dark Syndicate theme** again, with more emphasis on a **longer-legged exoskeleton**, which explains its faster movement.

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - HeavyInfantry (assumed, like all Syndicate infantry)
## Produced at - Hideout
## TechPrerequisite - player owns at least one **Chemical Plant** (explosives)
## Groupable - true (assumed)

**Placeholder stats** (designer, 2026-11-25, Q0071; tune later):
## Silhouette - near-circle, **41 su across** (HeavyInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 36x36 square)
## MaxHP - 100 (**settled**, user, 2026-12-16; was 70: systems/units.md > Infantry relationships > Toughness)
## PointArmor - 0 (**settled**, user, 2026-12-16; was 1: Agents and Grenadiers are very similar in toughness, no armour, more HP than the Peacekeeper: systems/units.md > Infantry relationships > Toughness)
## FullArmor - 0 (**settled**, user, 2026-12-16; was 1)
## SightRange - **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5)
## Upgrades per level - **+15 total area Damage** (Explosive Weapons; user, 2026-12-16; 75 → 120 at level 3; was +10) and +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Combat Suits; user, 2026-12-16: confirmed) (designer placeholders, 2026-12-14; factions/syndicate/structures/chemical_plant.md > Research; +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Combat Suits) (factions/syndicate/structures/forge.md > Research))
## TunnelSpaceCost - 1

## UnitBaseAttributes[HeavyInfantry]:
- MaxSpeed: **192 su/s** (3 grid units per second; tier 1, the fastest infantry, tied with the Agent) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)

## AttackAttributes:
- AttackType: DoublyDisjointed (slow projectile to the target's position at the end of Aiming; can be dodged)
- TargetDomain: Ground
- TargetType: AoE (low damage per unit; moderate-high area size)
- CanTargetGround: true (derived)
- Damage: **75** (user, 2026-12-16; total over the circle, systems/combat.md > AoEDamage: about **6** to a light infantry unit fully inside, about **14** to a heavy infantry unit, the **whole 75** to anything covering the blast, before armor; was 100, placeholder; systems/units.md > Infantry relationships > Area damage per shot)
- AoE radius: **48 space units** (0.75 grid units; user, 2026-12-16; was 40, placeholder)
- Range: **5 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; first set at 6 the same day, lowered with the whole ladder; was 4, placeholder; **the Gunner's tier**: below the Slinger (Missile), above the Guard and Rifle Legionnaire: same tiers)
- MinRange: 0
- ProjectileSpeed: **512 su/s** (8 grid units per second; user, 2026-12-16; was 8 su/frame at 16 fps, 128 su/s; reference points (designer, 2026-12-16): a watching player can react (about 0.3 s, designer assumption) and get a walking light infantry unit (144 su/s) clear of the blast at max range; StarCraft II's dodgeable Fungal Growth projectile scaled to our units gives about 600–770 su/s). Travel time is distance ÷ speed (systems/combat.md > ProjectileSpeed): a throw at its full **5 grid units** lands after **0.625 s**, plus Firing 0.094 s; a light infantry unit must move 61.5 su (its radius + the 48 su blast radius) to escape it entirely (ordering, user 2026-12-15: about as slow as the Rocketman's missile, maybe slower; the Grenadier moves faster instead: systems/units.md > Infantry relationships)
- AimDuration **0.125 s** (4/32); FiringDuration **0.094 s** (3/32); CooldownDuration **0.531 s** (17/32); ReloadDuration **0.75 s** (24/32) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits; **whole cycle 1.5 s**, user, 2026-12-16: one grenade every 1.5 s, 50 total area damage per second before armour, about 4.0 per second to a light infantry unit caught, 9.1 to a heavy one: **half Reload** (0.75 s), the rest **mostly Cooldown**, with short Aim and Firing, user, 2026-12-16; **Firing 0.094 s** (3/32 s), user, 2026-12-16)

## EMP Grenade (ability)
(user, 2026-12-15: **the Guard's and Grenadier's grenades were swapped**: the Grenadier had the Sonic Grenade and the Guard the EMP Grenade). A **targeted ability**: the Grenadier throws an **EMP grenade** at a spot **within its normal grenade Range**; its burst **disables every ground vehicle** in its area for a time (systems/mechanics/disabled.md: fully shut down, held, can't be pushed, processes pause, auras stop, orders held). (Effect: user, 2026-12-14, as the Guard's then.)
- **Tech gate: Vault** (user, 2026-12-14: "both grenades should be available as long as the Vault is complete"; core/tech_and_research.md > Tech Gates): usable only **while the player owns a finished Vault** (anywhere in the network; checked **continuously**, from "as long as": with no finished Vault the button is greyed "Requires a Vault", even for a Grenadier carrying its grenade; designer reading). No research. A new Grenadier still starts with its grenade.
- **Carries one** (user, 2026-12-13). A new Grenadier **starts with it** (designer reading). Once thrown, it is **rearmed at a Vault** (user): inside the Tunnel Network while the player owns a Vault, network-wide, taking one of the Vault's places like any re-arming (factions/syndicate/structures/vault.md > Throughput), free (designer reading). Without its grenade, EMP Grenade is greyed ("No EMP grenade").
- **Throw** (designer reading, as its normal grenade): uses the **Targeted area cast** archetype (systems/mechanics/energy_and_effects.md) with a charge instead of energy: left-click a spot; out of range, the Grenadier walks into range, then throws (an order; Shift-queueable as every unit ability). It can be aimed anywhere on the ground in range, seen or not. The grenade is the same **slow projectile** as its normal grenade and bursts **where it was aimed**, so units can move out before it lands.
- **Who it affects**: every vehicle that can be disabled (disabled.md > Who can be disabled: ground vehicles, a surfaced DrillUnit) in the circle at the burst, **whoever owns it** (user, 2026-12-14: friendly fire); hidden vehicles too (as area damage). Not infantry, aircraft or buildings. **No tether, no leash** (user): a fixed duration from the burst. **No damage** (designer reading).
- A vehicle already disabled stays disabled until the later end (disabled.md > Duration and overlap).
- **Groupable** Grenadiers: EMP Grenade goes to every selected Grenadier that has one (systems/controls/selection.md > No smart-casting), each throwing its own at the spot.

## Cost - 150 Space Crystals; Build Time - 10 seconds (user, 2026-12-16: kept)

**EMP Grenade placeholders** (designer, 2026-12-14, user's standing permission; tune in the numbers pass): AoE radius **64 su (1 GU)** (**96 su** with Concussive Charges, Chemical Plant one-off, user 2026-12-14); disabled **4 s (64 frames)**; projectile as its normal grenade; Vault rearm **80 frames (5 s)**; hotkey **R**.

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **R: EMP Grenade** (then left-click a spot; right-click or Escape cancels the targeting)
