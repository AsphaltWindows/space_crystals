# Slinger (Missile)

(Named by the user, 2026-12-06; the Slinger's missile form. The Slinger was named 2026-11-29; it was "Lancer" before: a lance suggests a beam or spear, not missiles. The name "Lancer" now belongs to the Colonists hover beam vehicle, factions/colonists/units/lancer.md.)

Colonists infantry (HeavyInfantry, as all Colonists infantry) produced at the Bio Portal. Fires a salvo of antimatter missiles at **air targets only**. One of the **two forms of the Slinger**: it may convert at will into the **Slinger (Rifle)** (a plasma rifle, ground only) and back (factions/colonists/units/weapon_conversion.md).

**Role** (user, 2026-12-06; replaces the all-rounder of 2026-11-29): the Slinger covers both air and ground, but **one at a time**: its missiles are now **anti-air only**, and it **switches to a plasma rifle** for ground targets, as the Legionnaire switches weapons. Since armor applies to each missile (systems/mechanics/multi_hit_attacks.md), the salvo is weaker against heavily armored aircraft and gains the most from attack upgrades.

**Look** (user, 2026-12-16): **armour similar to the Legionnaire's**, **closed helmet** included (user, 2026-12-16; A0004) (the Colonists species and combat suit: factions/colonists/overview.md > Look (species)), with an **over-the-shoulder missile launcher** added. It must look **sufficiently distinct** from a Legionnaire, above all from a **Legionnaire (Rifle)**, since both then hold a rifle: the launcher's **angle**, and its **protruding past the shoulder on the side opposite the rifle hand**, should be the main indicator. The launcher stays on the shoulder in both forms (designer reading).

## Entity Type - Unit
## Faction - Colonists
## UnitBase - HeavyInfantry (user, 2026-12-15: **all Colonists infantry are HeavyInfantry**; corrects "LightInfantry", which the Designer had recorded as the user's on 2026-11-29 without the user having said so)
## Produced at - Bio Portal (the Slinger comes out in this form; user, 2026-12-06)
## Unit Prerequisite - player owns at least one Exophysics Engine

## Physical profile (shared by both Slinger forms)
**Placeholder stats** (designer, 2026-11-29, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14; **confirmed by the user, 2026-12-16**): +1 Damage per missile (Antimatter Generators; 15 → 18 per salvo; factions/colonists/structures/exophysics_engine.md > Research); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Adaptive Suits, both forms; factions/colonists/structures/structural_analyzer.md > Research).
- Silhouette near-circle, **41 su across** (HeavyInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was 36x36, before that 28x28); MaxHP **80**; MaxShields **15** (**settled**, user, 2026-12-16: the same as the Legionnaire's, "we should not just be randomly giving units a bunch of shields"; was 40 + 20); PointArmor 0, FullArmor 0 (**settled**, user, 2026-12-16); SightRange **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5); Groupable true; **BeaconCapacityCost 2**.
- UnitBaseAttributes[HeavyInfantry]: TurnRate 90°/frame and the default stride (systems/units.md > StrideMovement; 2026-12-15); MaxSpeed **176 su/s** (2.75 grid units per second; tier 2, the same as the Legionnaire's; both forms) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers). Not crushable; no rugged-terrain defence bonus (HeavyInfantry; was 50% as LightInfantry).
- Cost: Bio Portal, **100 Space Crystals, 15 s** (user, 2026-12-17: the same as the Legionnaire; was 125, 12 s).

## AttackAttributes (user, 2026-11-29; air only from 2026-12-06):
- **Salvo = a multi-hit attack** (systems/mechanics/multi_hit_attacks.md): **HitCount 3** antimatter missiles per attack cycle, all at one target.
- AttackType: **HeadDisjointed**: the missiles **home in** (can't miss). (So no Attack Ground.)
- TargetDomain: **Air** (user, 2026-12-06; was Universal).
- TargetType: SingleTarget.
- Phase profile: **short Aim**, **short Cooldown**, **moderately long Reload**. Range: **longer than the Legionnaire (Rifle)'s and the Slinger (Rifle)'s**, second only to the Rocketman's (user, 2026-12-15: systems/units.md > Infantry relationships > Base range and speed tiers; replaces "similar to the Legionnaire (Rifle)'s", 2026-11-29). **Both forms are faster than the Peacekeeper; both out-range it**, and the Rocketman out-ranges both (user, 2026-12-15; systems/units.md > Infantry relationships > Kiters of the Peacekeeper).
- Upgrades: antimatter missiles, at the Exophysics Engine.
- **Salvo numbers** (user, 2026-12-16; replaces the same day's "numbers deferred"): **3 missiles per salvo**; a salvo **about as often as the Peacekeeper fires**; DPS **about 2.5 times the Militant's** (before armour). So the **damage per missile follows** from the attack rates: 3 × missile damage × the Peacekeeper's rate = 2.5 × 4 × the Militant's rate, i.e. missile damage = 10/3 × (Militant's rate ÷ Peacekeeper's rate) (designer arithmetic). With the **Peacekeeper's DPS 1.25 times the Militant's** (user, 2026-12-16), the Militant fires 1.6 times as often as the Peacekeeper, so a missile would do about 5.3; the user rounded it to **5 per missile** (user, 2026-12-16; **15 per salvo**, about **2.3 times the Militant's DPS**) (systems/units.md > Infantry relationships > Attack feel).
- **Firing 0.094 s** (3/32 s; user, 2026-12-16). With 3 deliveries and the 1-frame lead-in (systems/mechanics/multi_hit_attacks.md), at 32 fps that makes **HitInterval 1/32 s**: the three missiles leave in quick succession (designer arithmetic; at 16 fps 3/32 s can't hold three deliveries, so this assumes the switch to 32 fps).
- Damage **5 per missile** (15 per salvo; user, 2026-12-16; above). Placeholders (older; the Firing and HitInterval above replace theirs): **HitInterval 2 frames**; Range **6 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; first set at 7 the same day, lowered with the whole ladder; was 4); ProjectileSpeed **16 su/frame**; phases (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits): **Aim 0.094 s** (3/32), **Firing 0.094 s** (3/32), **Cooldown 0.125 s** (4/32), **Reload 0.6875 s** (22/32): a **1 s** cycle, the Peacekeeper's (15 damage per second before armour), so 10 damage per second before armor; against PointArmor 1, 12 per salvo.

## ObjectInterfaceState: BasicCombatUnitInterfaceState (no D: Attack Ground, since HeadDisjointed can't target ground), plus:
- **R: Convert to Slinger (Rifle)**: a mode switch (factions/colonists/units/weapon_conversion.md).
