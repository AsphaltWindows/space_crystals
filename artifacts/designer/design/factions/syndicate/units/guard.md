# Guard

The Guard is the Syndicate's basic combat infantry. A heavy infantry unit armed with a **laser rifle** that hits **ground and air** and **cannot miss** (instant hit), firing at a measured pace rather than rapidly (user, 2026-11-24). Tougher than the GDO Peacekeeper, and **longer-ranged** than it at **the same speed** (user, 2026-12-15: range raised so that Syndicate anti-air isn't too weak, was "but with shorter range"; speed set a little below the other heavy infantry, to the Peacekeeper's, to emphasise its defensive role against the raiding Grenadier; systems/units.md > Infantry relationships > Kiters of the Peacekeeper). Still out-ranged by the Rocketman.

**Gameplay uses** (user, 2026-12-15; numbers pass: systems/units.md > Infantry relationships):
- **Tactical advantages over Peacekeepers and Militants**, but **quite expensive**.
- **The most well-rounded all-rounder** of the basic infantry (barring the Colonists, whose Sabre Legionnaires do high DPS and are very efficient in small engagements).
- **Attack profile**: **a little less microable than the Peacekeeper** (**less of its cycle in Reload, more in Cooldown**) and **a little less bursty**, but **nowhere near as rapid-fire as the Militant**. **Revised** (user, 2026-12-16): the Guard does the **same damage per shot as the Peacekeeper** and **fires faster** (replaces "a little less damage per shot").
- **What it costs the Syndicate to field**: an early-expanding Syndicate also needs more Agents, so a big infantry army means an Optics Lab (or a Chemical Plant, for Grenadiers) **and an additional Hideout**, which takes Tunnel space and money.
- **Not spammable** (user): its price or build time is to be adjusted later so that Guards (or Grenadiers) can't simply be massed to win the early game easily, e.g. from a forward Tunnel. **Build time raised to 10 s** (user, 2026-12-16; was 7.5 s: factions/syndicate/structures/hideout.md); Guards also share the Hideout's queue with Agents (15 s each).

**Lore / theme** (user, 2026-12-15): the Syndicates **value their manpower**. The Guard is a **"tunnel guard"**: a **relatively elite** infantry unit, but **intended for defense**. **Assisted by an exoskeleton** and **some cybernetic enhancements**, armed with a **laser weapon strapped to the forearm** (was "hand laser weapon"; factions/syndicate/overview.md > Look (infantry kit), user, 2026-12-16). **Somewhat darkly themed**, as Syndicate units tend to be.

## Produced at - Hideout
## TechPrerequisite - player owns at least one **Optics Lab** (user, 2026-11-24; core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites). So the Optics Lab is the Syndicate's gate to an army; before it, only Agents (pistol) can fight.

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - HeavyInfantry

## Silhouette - near-circle, **41 su across** (HeavyInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 36x36 square)
## MaxHP - 120 (**settled**, user, 2026-12-16; was 80: systems/units.md > Infantry relationships > Toughness)
## PointArmor - 1 (**settled**, user, 2026-12-16: Peacekeepers and Guards get 1 armour; systems/units.md > Infantry relationships > Toughness)
## FullArmor - 1 (**settled**, user, 2026-12-16)
## SightRange - **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5)
## TunnelSpaceCost - 1
## Groupable - true
## Upgrades per level - +2 Damage (Laser Weapons) (designer placeholders, 2026-12-14; **confirmed by the user, 2026-12-16**; Optics Lab research: factions/syndicate/structures/optics_lab.md > Research; +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Combat Suits) (factions/syndicate/structures/forge.md > Research))

## UnitBaseAttributes[HeavyInfantry]:
- MaxSpeed: **144 su/s** (2.25 grid units per second; tier 3, the Peacekeeper's, a little slower than the other heavy infantry) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)

## TurretAttributes - None

## AttackAttributes:
- AttackType: FullyConnected (laser; instant hit, cannot miss)
- TargetDomain: Universal (ground and air)
- TargetType: SingleTarget
- Damage: **8** (**settled**, user, 2026-12-16: **the same as the Peacekeeper's**, but the Guard fires faster; systems/units.md > Infantry relationships > Damage per shot) (was 18, an old placeholder; then 7 the same day)
- Range: **4 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; first set at 5 the same day, lowered with the whole ladder; was 3, placeholder; **longer than the Peacekeeper's**: tier with the Rifle Legionnaire and Slinger (Rifle), below the Gunner and Grenadier: systems/units.md > Infantry relationships > Base range and speed tiers, user, 2026-12-15)
- MinRange: 0
- AimDuration: **0.09375 s** (3/32 s) (user, 2026-12-16; earlier notes: timings: **less Reload, more Cooldown than the Peacekeeper**, far slower-firing than the Militant: user, 2026-12-15; **the same damage per shot as the Peacekeeper, but faster-firing**: user, 2026-12-16)
- FiringDuration: **0.0625 s** (1/16 s; the Firing of ranged weapons: user, 2026-12-16; systems/units.md > Infantry relationships > Phase splits)
- CooldownDuration: **0.21875 s** (7/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- ReloadDuration: **0.375 s** (12/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)

**Whole attack cycle: 0.75 s** (user, 2026-12-16; faster than the Peacekeeper's 1 s, slower than the Militant's 0.625 s): about **10.7 damage per second** before armour. Phases above (user, 2026-12-16): half the cycle Reload (the Peacekeeper's is about 69%), more Cooldown.

## Sonic Grenade (ability)
(user, 2026-12-15: **the Guard's and Grenadier's grenades were swapped**: the Grenadier had the Sonic Grenade and the Guard the EMP Grenade). A **targeted ability**: the Guard throws a **sonic grenade** at a spot; its burst **slows every infantry unit** in its area: their **movement speed and attack speed are lowered** for a time. (Effect: user, 2026-12-13, as the Grenadier's then.)
- **Delivered like the Grenadier's EMP Grenade** (factions/syndicate/units/grenadier.md > EMP Grenade): the Guard **carries one**, starts with it, and **rearms it at a Vault** (network-wide, taking one Vault place, free); thrown at a spot **within its Range** (it walks into range first; Shift-queueable); the same slow grenade projectile, bursting where it was aimed. Greyed "No sonic grenade" when empty.
- **Tech gate: Vault** (user, 2026-12-14: "both grenades should be available as long as the Vault is complete"; core/tech_and_research.md > Tech Gates): usable only **while the player owns a finished Vault** (anywhere in the network; checked **continuously**: with no finished Vault the button is greyed "Requires a Vault", even for a Guard carrying its grenade; designer reading). No research. A new Guard still starts with its grenade.
- **Who it affects** (user: "all infantry"): every **infantry** unit (LightInfantry or HeavyInfantry UnitBase) in the circle at the burst, **whoever owns it** (user, 2026-12-14: friendly fire; as area damage: systems/combat.md > AoEDamage > Friendly fire), the Guard's own side included. Not vehicles or aircraft; not units inside a building, carrier or the Tunnel Network. **No damage** (designer reading).
- **The slow** is a **timed debuff** (energy_and_effects.md > Timed effects): another sonic grenade restarts it; it doesn't stack with itself. It combines with other speed effects by the AttackSpeed rules (systems/combat.md > AttackSpeed: a buff or debuff multiplies). Units in stasis are unaffected (systems/mechanics/stasis.md).
- Groupable Guards: Sonic Grenade goes to every selected Guard that has one (systems/controls/selection.md > No smart-casting).

**Sonic Grenade placeholders** (designer, 2026-12-13, user's standing permission; tune in the numbers pass): AoE radius **64 su (1 GU)** (**96 su** with Concussive Charges, Chemical Plant one-off, user 2026-12-14); slow **5 s (80 frames)**: movement speed **×0.6** (−40%), attack speed **×0.67** (attack cycle ×1.5); projectile 8 su/frame; Vault rearm **80 frames (5 s)**; hotkey **R**.

## ObjectInterfaceState: BasicCombatUnitInterfaceState, plus **R: Sonic Grenade** (then left-click a spot; right-click or Escape cancels the targeting)
