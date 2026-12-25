# Prospector
GDO expansion vehicle produced at the Factory once the player owns Advanced Mechanics. A tracked vehicle that deploys into an **Outpost** (see factions/gdo/structures/outpost.md), which extends the GDO build area so buildings can be placed far from the main base.

**Lore** (user, 2026-12-25; lore, not its gameplay use): **another military-grade vehicle**, not a contractor build (like the Artillery Rig). Under its **closed shell** it is **loaded to the brim with electronics** that run the Outpost once the Prospector deploys. It has **no weapons** and **no need to look fancy**. Its equipment is **extremely valuable**, so it is **well armoured**, but it still **expects to be escorted**.

**Look** (user, 2026-12-25, for the Art Director; **look only**):
- A **closed shell** on treads, the electronics hidden underneath; plain and functional.
- **Finish**: **relatively clean**, **metallic**, maybe **a little rusty**.
- **Crew**: a **small cockpit for the driver**.
- **Deploying**: the shell **opens up** as it deploys into the Outpost, a **relatively low-to-the-ground** structure (factions/gdo/structures/outpost.md > Look).

## Entity Type - Unit
## Faction - GlobalDefenseOrganization
## Produced at - Factory
## TechPrerequisite - player owns at least one Advanced Mechanics (see core/tech_and_research.md > Tech Prerequisites > Unit Prerequisites)
## UnitBase - TrackedVehicle

## Deploy into Outpost (ability)
- Can deploy on **any Buildable terrain** (not limited to the existing GDO build area). Placement follows the Worker-Built Structures rules (core/entities.md > Placement Validation > Worker-Built Structures): the order can target a location, the Prospector drives there, and placement is validated on arrival.
- Deploying is **permanent** — an Outpost cannot pack back up into a Prospector.

## Research upgrades
(user, 2026-12-13) Advanced Mechanics: **Vehicle Plating**. Lines: factions/gdo/structures/arsenal.md, advanced_mechanics.md, career_campus.md > Research. Per-level bonuses: Upgrades per level, in the stats (core/tech_and_research.md > Upgrade stats).

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- Silhouette **160 × 104 space units** (user, 2026-12-25; was the 64 × 48 placeholder; chunkier than the Laser Battery's 128 × 80, a little narrower than the Bastion's 160 × 108; too wide for one-tile gaps; fits inside the Outpost's 3 × 3 = 192 × 192 footprint it deploys into); **MaxHP 300** (user, 2026-12-25; kept from the placeholder; with PointArmor 2 it needs its escort: a direct Artillery Rig hit, the whole vehicle inside the 96 su blast, does about 431 − 58 ≈ 373 and kills it, designer arithmetic); **PointArmor 2** (user, 2026-12-25: "well armoured"; FullArmor by the area rule, systems/units.md > FullArmor: about **58.1**); **SightRange 6 grid units** (user, 2026-12-25; kept, as the Bastion and Shield Battery); Groupable true (a group's Deploy into Outpost follows the Drones' rule: systems/controls/selection.md > Groupable workers used up by a build; Q0215); **UnitControlCost 3** (user, 2026-12-25; was 2), **freed as soon as deploying starts** (user, 2026-12-25; as a Colonists Drone's Beacon Capacity, factions/colonists/economy.md > Beacon Capacity during deployment; deploying can't be cancelled, so it is never taken back; the Outpost costs none).
- **Upgrades per level** (designer placeholders, 2026-12-13): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Vehicle Plating).
- SpeedTurnRadiusMovement: MaxSpeed **160 su/s** (user, 2026-12-24, revised: top speeds **160 minimum**, the Subterranean Transport and Hand of Heaven **192**; their effective speeds are to be told apart by the turning law, not by top speed (systems/units.md > Treaded vehicle relationships); first set to 144; treaded vehicle numbers pass: systems/units.md > Treaded vehicle relationships; was 4 su/frame at 16 fps, 64 su/s); Acceleration **106.7 su/s²** (top speed in **1.5 s**, as the Bastion: same size, heavily loaded and armoured); Deceleration **320 su/s²** (stops in **0.5 s**) (designer's proposals, accepted by the user, 2026-12-25; were 0.4 and 1 su/frame² at 16 fps); **treads 16 su wide each**, flush with the sides, so **TrackWidth 88 su** (user, 2026-12-25; was 36): under law F (systems/units.md > SpeedTurnRadiusMovement; k 3) it **spins at about 135° per second** when stopped (Length ÷ TrackWidth about 1.82), about 68° per second at half speed, none at full speed; ReverseMaxSpeed **160 su/s**, equal to MaxSpeed, with the forward acceleration (the treaded default, systems/units.md > SpeedTurnRadiusMovement; user, 2026-12-25; was 2 su/frame at 16 fps, 32 su/s; Q0153).
- **No weapon** (as assumed). **Deploy 5 s** (user, 2026-12-25; was 64 frames at 16 fps, 4 s; longer than the Artillery Rig's 3 s and the Laser Battery's 1.5 s; the Outpost's build radius works only once it finishes); it uses **Unit Modes, Deploy archetype** (systems/mechanics/modes.md; user, 2026-11-27): **permanent** (no undeploy), **targeted** (drives to the location and deploys there), can't be cancelled once started.  **HP** (user, 2026-11-26; Q0161): the **damage taken carries over unchanged**: the Outpost starts at its MaxHP minus the Prospector's damage (200/300 → 500/600), as a Drone deploying into a Beacon and a Tunnel upgrade.
- Cost: Factory, **200 Space Crystals + 8 Supplies** (user, 2026-12-25; was 300 Space Crystals; the 8 Supplies from user, 2026-11-26, Q0169), **25 s** (user, 2026-12-25; was 480 frames, 30 s).
- Panel: Q Move, **W: Reverse** (user, 2026-12-25; reversing is the player's alone, so the order must be on the panel), X Stop, **R: Deploy into Outpost** (targeted: a location; it drives there and deploys).
