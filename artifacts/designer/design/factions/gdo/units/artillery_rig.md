# Artillery Rig
GDO artillery vehicle produced at the Factory; requires Advanced Mechanics. Has two modes: it cannot attack while mobile and must deploy to fire long-range area artillery. (User reference: like the StarCraft 1 Siege Tank, but with no attack in its mobile mode.)

**Lore** (user, 2026-12-24; lore, not its gameplay use): the **first fully military-grade vehicle** covered. Not a contractor building an approved design: its **blueprints are classified**; it is a serious weapon. The vibe is **functional, not marketing**. A **beast of a machine on treads** that deploys into a **long-range cannon**: **unmatched as both a defensive and a siege weapon** thanks to its range, but **primarily the mainstay of GDO territorial defence**.

**Look** (user, 2026-12-24, for the Art Director; **look only**):
- A **long-barrelled gun**, usable only when deployed, on a **turret that rotates 360°**.
- **Body**: **metallic**, showing **some wear**, occasionally **a little rust**, with **some paint**. It looks like an **extremely sturdy** piece of equipment.
- **Deploying**: it **anchors itself with stabiliser legs** and **deploys the gun**. The legs **don't make its footprint bigger** (user, 2026-12-24): deployed, it keeps its 184 × 120 Silhouette.
- **Crew**: **enclosed**.

## Entity Type - Unit
## Faction - GlobalDefenseOrganization
## Produced at - Factory
## TechPrerequisite - player owns at least one Advanced Mechanics (see core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites)
## UnitBase - TrackedVehicle

## Modes
- **Mobile:** moves normally; **has no attack**.
- **Deployed:** cannot move; fires its artillery attack.
- **Deploy / Undeploy:** switching modes takes time (placeholder: 48 frames each, below); the unit can neither move nor attack while switching.
- **Two unit types**: **Artillery Rig** and **Artillery Rig (Deployed)**, with separate SelectionGroups.
- **Uses Unit Modes, Deploy archetype** (systems/mechanics/modes.md; user, 2026-11-25): an order, queueable, not cancellable, no reversing mid-way, the last order given while switching held. It becomes Artillery Rig (Deployed) when deploying finishes. Undeploy is available.

## AttackAttributes (Deployed only):
- TargetDomain: Ground
- TargetType: AoE — **friendly fire**: the blast damages friendly units too
- MinRange: yes (enemies closer than MinRange cannot be targeted; placeholder below)
- Range: long (placeholder below)
- Vision: like every attacker, it can fire at any enemy visible to its owner (systems/combat.md > ValidTarget) — it does not need its own vision of the target.
- AttackType: **TailDisjointed** — the target location is locked at the end of Aiming; the blast lands there at the end of Firing (no tracking projectile). Units that move out of the locked area in time dodge it. The Artillery Rig stays locked during Firing. Can also be fired at a ground location.
- Damage, AoE radius, timings: placeholders below

## TurretAttributes:
- TurnAngle (Deployed): 360° (full rotation)
- TurnRate: placeholder below

## Research upgrades
(user, 2026-12-13) Arsenal: **Barrel Weapons**. Advanced Mechanics: **Vehicle Plating**. Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats). Advanced Mechanics one-off: **Reinforced Barrels**: Range 12 → **14** grid units (factions/gdo/structures/advanced_mechanics.md > Reinforced Barrels).

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette **184x120 su** (length x width; user, 2026-12-24: "bigger" than the designer's 120 × 80; the biggest vehicle so far; a rectangle (designer reading); area ×38.6 a light infantry unit for the FullArmor rule; needs two-tile gaps with 4 su a side; was 64x48); MaxHP **500** (user, 2026-12-24: first 600, then "maybe 500"; was 180: a shell centred on a Rig does about 470 after armour, designer arithmetic); PointArmor **2** (user, 2026-12-24; was 3), FullArmor **about 77** (by the area rule: ×38.6); SightRange **8 grid units** (user, 2026-12-24; was 6); Groupable true; UnitControlCost **6** (user, 2026-12-24; was 3).
- **Upgrades per level** (user, 2026-12-24): **+50 total area Damage** (Barrel Weapons; 750 → 900 at level 3; was +30, designer placeholder, 2026-12-13, set when a shell did 300); **+1 PointArmor** (Vehicle Plating; FullArmor recalculated by the area rule, about +38.6 per level; was +2). **Reinforced Barrels** (Advanced Mechanics one-off): Range 12 → 14, kept by the user.
- SpeedTurnRadiusMovement (user, 2026-12-24, treaded vehicle numbers pass: systems/units.md > Treaded vehicle relationships; times from standstill to top speed and from top speed to a stop; was per-frame values at 16 fps: MaxSpeed 4, Acceleration 0.4, Deceleration 1, TrackWidth 36, ReverseMaxSpeed 2):
  - MaxSpeed **160 su/s**; ReverseMaxSpeed **160 su/s** (equal, the treaded default) (user, 2026-12-24, revised: top speeds **160 minimum**, the Subterranean Transport and Hand of Heaven **192**; their effective speeds are to be told apart by the turning law, not by top speed (systems/units.md > Treaded vehicle relationships); first set to 128).
  - Acceleration **about 106.7 su/s²** (top speed in **1.5 s**: a heavy beast slow to get going); Deceleration **320 su/s²** (stops in **0.5 s**) (designer's proposals, accepted; the times kept when the top speed rose to 160, designer reading).
  - TrackWidth **90 su** (centre line to centre line: treads about 30 su wide at the edges of its 120 su body; designer's proposal, accepted): under today's turning law it **spins at about 204° per second** when stopped (2 × 160 ÷ 90 rad/s; was 163 at 128), turns on a 45 su radius at half speed, and can't turn at full speed. **The turning law is under review** (systems/units.md > Treaded vehicle relationships).
- **Deploy 3 s, Undeploy 3 s** (user, 2026-12-24: kept; was written 48 frames each).
- Deployed attack: Damage **750** total over the circle (AoEDamage); AoERadius **96 su (1.5 GU)**, a blast 3 grid units across (user, 2026-12-24; was 300 over 64 su; density about 25.9 per 1,000 su², the second most concentrated blast after the Rocketman's 31.1: designer arithmetic, about 14.8 to a light infantry unit fully inside, 34.2 to a heavy one, about 162 to a 104 × 60 vehicle centred under it, before armour); Range **12 grid units**; MinRange **3 grid units** (user, 2026-12-24: both kept); **one shell every 4 s** (user, 2026-12-24: 6.5 s was "way too slow"; first set to 3 s, then 4 s after comparing a Brood War Siege Tank's siege-mode rate, about 3.15 s; it costs much more than the infantry and its total is spread over a much larger area: designer arithmetic, density per second about 6.5 per 1,000 su², 1.9 per 100 crystals, against the Rocketman's 12.4 and the Grenadier's 4.6); **phases** (user, 2026-12-24): **Aim 0.5 s, Firing 0.5 s** (the shell's flight: the gap in which targets can leave the locked area; user: 1 s was "too long"; about the Raptor missile's flight at full range, a little under the Rocketman's 0.63 s; designer arithmetic: from near the middle of the 96 su blast, infantry can't get out in 0.5 s, only units near the edge or fast vehicles), **Cooldown 1.5 s, Reload 1.5 s** (was AimDuration 16, FiringDuration 16, CooldownDuration 8, ReloadDuration 64 frames at 16 fps: 6.5 s).
- Turret TurnRate **135° per second** (user, 2026-12-24: "should be faster"; was 3°/frame at 16 fps, 48° per second).
- Cost: Factory, **350 Space Crystals + 5 Supplies** (user, 2026-12-24; was 250 Space Crystals; the Supplies since 2026-11-26, Q0169), **30 s** (user, 2026-12-24: kept; was written 480 frames).
- Panel: BasicCombatUnitInterfaceState plus **R: Deploy** (mobile) / **R: Undeploy** (deployed); the mobile Rig has no attack commands.
