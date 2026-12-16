# Gunner

The Gunner is the Cults' heavier-hitting combat infantry, trained from a Recruit at the Armory (requires owning a Gunworks). Shares the Militant's physical profile but trades air targeting and attack speed for a longer-range, harder-hitting ground attack that **can miss** (user, 2026-11-26).

**Gameplay uses** (user, 2026-12-15; numbers pass: systems/units.md > Infantry relationships):
- **Against high armour**: the Militant's attack is **low damage, high frequency**, so it does poorly against heavily armoured targets. The Gunner makes up for it with a **slow, high-damage** attack.
- **Against kiting**: the Militant, at least until augmented, is in danger of being kited. The Gunner has **as high or higher range than any infantry that is faster than it**.

**Downsides against the Militant** (user): it **can't shoot air**; it **can miss** fast-moving targets; it is **slower**, **more expensive**, and has a **relatively long Aim**.

## Entity Type - Unit
## Faction - TheCults
## UnitBase - LightInfantry

## Silhouette - near-circle, **27 su across** (LightInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 24x24 square)
## MaxHP - 45 (user, 2026-12-14; was 40: room for augmentation Level 3's −4 Constitution: factions/cults/augmentation.md)
## PointArmor - 0
## FullArmor - 0
## SightRange - 5 grid units
## Destructible - true
## Groupable - true
## Upgrades per level - +2 Damage (Gun Tuning) (designer placeholders, 2026-12-14; factions/cults/structures/gunworks.md > Research)

## UnitBaseAttributes[LightInfantry]:
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- MaxSpeed: **3 space units/frame** (designer placeholder, 2026-12-15; was 4: the user's ordering makes it the **slowest infantry, tied with the Rocketman**: systems/units.md > Infantry relationships)
- RuggedTerrainDefenseBonus: 50%

## TurretAttributes - None

## AttackAttributes:
- AttackType: **TailDisjointed** (user, 2026-11-26; was FullyConnected): the target's position is locked at the end of Aiming and the shot lands there at the end of Firing, so a target that moves during the Firing phase is missed, and whatever unit stands at the spot then is hit instead (any owner). Visually still an instant gunshot.
- CanTargetGround: true (derived): the Gunner can **Attack Ground**, like every attack that can miss.
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: 16
- Range: 5 grid units (placeholder; **at least the range of every infantry faster than it**, i.e. all but the Rocketman: user, 2026-12-15; **6** with Long Barrels, Gunworks one-off, user 2026-12-14: factions/cults/structures/gunworks.md > Research)
- MinRange: 2
- AimDuration: 4 frames (placeholder; **relatively long**, longer than the Militant's: user, 2026-12-15)
- FiringDuration: 4 frames (user, 2026-11-26; Q0126: was 2, too short for anything to leave the spot; at 4 a walking infantry unit can step off it)
- CooldownDuration: 6 frames (was 8, shortened by the same 2 frames so the rate of fire is unchanged; designer placeholder)
- ReloadDuration: 8 frames

## ObjectInterfaceState: BasicCombatUnitInterfaceState
