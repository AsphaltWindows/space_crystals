# Gunner

The Gunner is the Cults' heavier-hitting combat infantry, trained from a Recruit at the Armory (requires owning a Gunworks). Shares the Militant's physical profile but trades air targeting and attack speed for a longer-range, harder-hitting ground attack that **can miss** (user, 2026-11-26).

**Gameplay uses** (user, 2026-12-15; numbers pass: systems/units.md > Infantry relationships):
- **Against high armour**: the Militant's attack is **low damage, high frequency**, so it does poorly against heavily armoured targets. The Gunner makes up for it with a **slow, high-damage** attack.
- **Against kiting**: the Militant, at least until augmented, is in danger of being kited. The Gunner has **as high or higher range than any infantry that is faster than it**.

**Downsides against the Militant** (user): it **can't shoot air**; it **can miss** fast-moving targets; it is **slower**, **more expensive**, and has a **relatively long Aim**.

**Its real damage is lower than on paper** (user, 2026-12-15): even if a Gunner's paper DPS is higher than a Militant's, in engagements it is not as high, because of **overkill** (big shots wasted on nearly dead targets) and because, with its long Aim, its **targets regularly die before it can fire** (killed by others), and sometimes **move out of range**, so it has to **re-aim**. It fires less often than expected on average; the Militant **opens fire more readily**. Tune its numbers with this in mind.

**Lore / theme** (user, 2026-12-15): Gunners are given the **more expensive, harder-to-manufacture high-calibre rifles**: think **anti-tank / anti-materiel rifles**, high calibre and **slow to reload**. The Cults **don't like training them**, as it is more expensive, but they are **sometimes needed**. (The Militant, by contrast, is the generic grunt with the cheapest working equipment: factions/cults/units/militant.md.)
- **Look** (designer reading, to confirm): a Militant-sized follower carrying a **long, heavy rifle out of proportion to its body**, the one well-made object on an otherwise poorly equipped figure; the rifle is what tells it apart from a Militant at a glance.

## Entity Type - Unit
## Faction - TheCults
## UnitBase - LightInfantry

## Silhouette - near-circle, **27 su across** (LightInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 24x24 square)
## MaxHP - 45 (**settled**, user, 2026-12-16; set 2026-12-14, was 40: room for augmentation Level 3's −4 Constitution: factions/cults/augmentation.md)
## PointArmor - 0 (**settled**, user, 2026-12-16: "45 hp 0 armor is finalized")
## FullArmor - 0 (**settled**, same)
## SightRange - **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5)
## Destructible - true
## Groupable - true
## Upgrades per level - **+3 Damage** (Gun Tuning; user, 2026-12-16; 14 → 23 at level 3; was +2, designer placeholder, 2026-12-14; factions/cults/structures/gunworks.md > Research)

## UnitBaseAttributes[LightInfantry]:
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- MaxSpeed: **128 su/s** (2 grid units per second; tier 4, the slowest infantry, tied with the Rocketman; the only Cults infantry slower than the rest, weighed down by its heavy rifle) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers)
- RuggedTerrainDefenseBonus: 50%

## TurretAttributes - None

## AttackAttributes:
- AttackType: **TailDisjointed** (user, 2026-11-26; was FullyConnected): the target's position is locked at the end of Aiming and the shot lands there at the end of Firing, so a target that moves during the Firing phase is missed, and whatever unit stands at the spot then is hit instead (any owner). Visually still an instant gunshot.
- CanTargetGround: true (derived): the Gunner can **Attack Ground**, like every attack that can miss.
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: **14** (**settled**, user, 2026-12-16; damage-per-shot ordering: systems/units.md > Infantry relationships > Damage per shot) (was 16)
- Range: **5 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; first set at 6 the same day, lowered with the whole ladder; was 5, placeholder; **at least the range of every infantry faster than it**, i.e. all but the Rocketman: user, 2026-12-15; tier: with the Grenadier, above the Guard and Rifle Legionnaire, below the Slinger (Missile, air only) and the Rocketman: systems/units.md > Infantry relationships > Base range and speed tiers; **6** with Long Barrels, Gunworks one-off, user 2026-12-14: factions/cults/structures/gunworks.md > Research)
- MinRange: 2
- AimDuration: **0.5625 s** (18/32 s) (user, 2026-12-16; earlier notes: **relatively long**, longer than the Militant's: user, 2026-12-15; **whole cycle 1.5 s**, about **9.3 damage per second** on paper before armour: user, 2026-12-16, first 1.625 s)
- FiringDuration: **0.0625 s** (1/16 s, the minimum Firing: systems/combat.md > AttackSpeed) (user, 2026-12-16; replaces 4 frames (0.25 s), user, 2026-11-26, Q0126, chosen at the old, slower infantry speeds so a walking infantry unit could step off). With the new speeds, **walking Peacekeepers, Militants and Recruits without Metabolism must not dodge it** (user) **on average**; **it's fine if they sometimes dodge** (user, 2026-12-23; Q0330, option A): a walker whose Firing falls in the fast part of its stride (7.2 su a frame, 14.4 su over two frames, past the 13.5 su radius) can step out of the shot; in the Director's test about one shot in two at a walker crossing the line of fire: to be missed, a target must move off the locked point, i.e. its **radius**, during Firing; at 144 su/s a light unit needs 0.094 s, so 0.0625 s keeps them hit. Who can still walk out of it in batch 1: only light Cults infantry at **+4 net Metabolism or more** (216 su/s or faster); every other batch-1 unit is hit even while walking (designer arithmetic). The Gunner's other misses come from targets dying or leaving Range during its long Aim.
- CooldownDuration: **0.4375 s** (14/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- ReloadDuration: **0.4375 s** (14/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)

## ObjectInterfaceState: BasicCombatUnitInterfaceState
