# Rocketman
GDO missile infantry, trained at the Barracks once the player owns an Arsenal. Fires missiles at both ground and air targets. Normally its missiles fly to where the target was when it fired, so they can be dodged; its Target Lock ability lets it lock onto a single unit and fire homing missiles that cannot miss.

**Role intent** (user, 2026-12-15): a **moderate blast area** and **high overall damage**. Slow, long-ranged and frail (systems/units.md > Infantry relationships): it hits hard from afar but can't hold its own up close.
- **Against the Grenadier** (user, 2026-12-15): the Rocketman hits **harder per shot**; the Grenadier's blast is **larger**.
- **Air is a secondary use** (user): it can shoot into the air, and with **Target Lock** it can be effective there, but that isn't its main job.

**Gameplay uses** (user, 2026-12-15: "it serves a lot of purposes"):
- **Anti-air support for Peacekeepers**, which can't shoot air (factions/gdo/units/peacekeeper.md: TargetDomain Ground).
- **A high-damage glass cannon** that **benefits from micro** (aiming its dodgeable missiles) and **from being protected**; its blast **discourages enemies from clumping**.
- **GDO's answer to kiting**: an almost necessary unit to keep Peacekeepers from being **endlessly kited by faster, longer-ranged enemies**. It does this by out-ranging them (longest range: systems/units.md > Infantry relationships).

**Lore / theme** (user, 2026-12-15; **lore, not its gameplay use**): someone **equipped without necessarily expecting to be part of firefights**: armed to deal with things that **don't shoot back**, such as **Syndicate infrastructure** and **smuggling vehicles** that are just there or **trying to escape**; they expect to be **well protected**, and their weapon is meant even for **demolishing structures**. In practice it ends up on whatever the battlefield is.
- **Look** (designer reading, to confirm): a demolitions specialist rather than a soldier, with little personal protection and a heavy launcher, within the GDO look (corporate, branded, standardized gear: factions/gdo/units/peacekeeper.md).

## Entity Type - Unit
## Faction - GlobalDefenseOrganization
## Produced at - Barracks
## TechPrerequisite - player owns at least one Arsenal (see core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites)

## AttackAttributes (normal attack):
- AttackType: DoublyDisjointed (the missile travels to where the target was at the end of Aiming; targets can dodge; can also be fired at the ground)
- TargetDomain: Universal (ground and air)
- TargetType: **AoE** (user, 2026-11-26; Q0173): the missile bursts at the spot it flies to (systems/combat.md > AoEDamage; friendly fire applies). **Domain of the burst** (user, 2026-11-26): it keeps the domain of what it was fired at: fired at an **air** unit it hits only air units; fired at a **ground** unit or the ground, only ground (and underground) objects. If nothing is in the circle, it bursts harmlessly. There is no "attack air" command: it can't be aimed at empty sky.
- **Against Sparrows** (user, 2026-11-26; Q0173): accepted that normal missiles almost always miss a moving Sparrow (it has left the spot when the missile lands); against aircraft, Rocketmen rely on Target Lock (and a spotter against strafers), and the burst may catch some Sparrows in a crowd.
- MinRange: yes (user, 2026-11-25): enemies closer than MinRange can't be targeted; value: placeholder below (systems/controls/command_behaviors.md > AttackingObject > Target inside MinRange)
- Damage, Range, ProjectileSpeed, timings: placeholders below

## Target Lock (targeted ability)
The player orders Target Lock on one enemy unit.

**Locking:** the Rocketman aims at the target continuously for LockOnDuration. The target may move; the Rocketman turns to keep aiming at it. Locking succeeds only if the target stays within LockRange and visible for the whole duration.

**Locked:** once locked, the Rocketman fires at the locked target from then on, and every missile it fires at that target is **homing** (HeadDisjointed behavior: tracks the target, cannot miss). Locked missiles can be fired from anywhere within LockRange.

**LockRange** **equals the normal missile Range** (user, 2026-12-16: both 7 grid units; it was "a bit longer", so that a lock reached further and was harder to shake off than a normal attack).

**No minimum range when locked** (user, 2026-11-25): locked homing missiles can be fired at **any distance** up to LockRange, even inside the normal attack's MinRange.

**The lock (or the locking in progress) breaks when:**
- the target leaves LockRange,
- the Rocketman loses vision of the target,
- the Rocketman is given **any** order (move, stop, attack something else, etc.) **without Shift**; a Shift-queued order waits behind the lock and runs when it ends, as for every queued order (systems/controls/commands.md > Unit Command; Q0171),
- or the target dies.

**Target Lock can target structures** (user, 2026-11-26) as well as units.

## Research upgrades
(user, 2026-12-13) Arsenal: **Missile Weapons** (normal and Target Lock missiles alike), **Field Armor**. Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats).

**Placeholder stats** (designer, 2026-11-26, user's standing permission; tune in the numbers pass):
- UnitBase LightInfantry; Silhouette near-circle, **27 su across** (LightInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 24x24 square); MaxHP **55** (**settled**, user, 2026-12-16: from a range of 50–55, 60 at most; was 45); **PointArmor 0, FullArmor 0** (**settled**, user, 2026-12-16; was 1 / 1); SightRange **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 6; equal to its Range); Groupable true; UnitControlCost 1.
- **Upgrades per level**: **+20 total area Damage** (Missile Weapons; normal and locked missiles; user, 2026-12-16; 100 → 160 at level 3; was +4, designer placeholder set when its missile did 40); +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +1) (Field Armor; designer placeholder, 2026-12-13, confirmed by the user 2026-12-16).
- Movement as the Peacekeeper, but MaxSpeed **128 su/s** (2 grid units per second; tier 4; heavier kit) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers). **Orderings** (user, 2026-12-15; systems/units.md > Infantry relationships): the **slowest infantry, tied with the Gunner**; the **longest range** of the basic and tier 1 / 1.5 infantry; its missile **among the slowest projectiles** (grenades about as slow); **frailer than the Peacekeeper**.
- Normal attack: Damage **100** total over an AoERadius of **32 su** (user, 2026-12-16; first set as **20 to a light infantry unit** fully inside, about 112 total, then **scaled down to 100**: about **18** to a light infantry unit, about **41** to a heavy infantry unit, the **whole 100** to anything covering the blast, before armor; was 40 total, designer placeholder, Q0173; systems/units.md > Infantry relationships > Area damage per shot); Range **7 grid units** (user, 2026-12-16: systems/units.md > Infantry relationships > Base range and speed tiers > Ranges; first set at 8 the same day, lowered with the whole ladder; was 6); MinRange **2 grid units**; ProjectileSpeed **832 su/s** (13 grid units per second; user, 2026-12-16; was 16 su/frame at 16 fps, 256 su/s; reference points (designer, 2026-12-16): a watching player can react (about 0.3 s, designer assumption) and get a walking light infantry unit (144 su/s) clear of the blast at max range; StarCraft II's dodgeable Fungal Growth projectile scaled to our units gives about 600–770 su/s; a shot at its full **7 grid units** lands after about **0.54 s**, plus Firing 0.094 s; a light infantry unit must move 45.5 su, its radius + the 32 su blast radius, to escape it entirely; Target Lock missiles fly at the same speed but home); AimDuration **0.25 s** (8/32), FiringDuration **0.094 s** (3/32), CooldownDuration **0.25 s** (8/32), ReloadDuration **1.906 s** (61/32) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits; Aim first proposed at 0.5 s and halved by the user, more of the cycle pushed into Reload; **whole cycle 2.5 s**, user, 2026-12-16: one missile every 2.5 s, so 40 total area damage per second before armor, about 7.1 per second to a light infantry unit caught, 16.4 to a heavy one: **moderate Aim, short Firing, short Cooldown, longer Reload**, user, 2026-12-16; **Firing 0.094 s** (3/32 s), user, 2026-12-16; Target Lock missiles use the same cycle).
- Target Lock: **LockOnDuration 48 frames (3 s)**; **LockRange 7 grid units** (user, 2026-12-16: equal to Range; briefly 8 with the first ladder); locked missiles use the same Damage, radius and timings, homing; they are **area damage too** (user, 2026-11-26), bursting on the target.
- Cost: Barracks, **100 Space Crystals, 7 s** (user, 2026-12-16; was 10 s); hotkey **W** at the Barracks (as listed).
- Panel: BasicCombatUnitInterfaceState, plus **R: Target Lock** (targeted: left-click an enemy unit or structure).
