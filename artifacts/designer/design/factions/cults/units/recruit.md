# Recruit

The Recruit is the Cults' basic worker unit, automatically produced by Recruitment Halls from the surrounding Recruitable population. Recruits gather Space Crystals, construct buildings from outside the site, assist in-progress construction, can enter an Armory to be trained into Militants or Gunners, can enter an Altar to be augmented, can enter a Cathedral to be trained into Disciples, staff research buildings such as the Temple, Gunworks, and Grease Pit (only Recruits can staff research), and power the Shrine by joining its ritual. Recruits have a melee attack for basic self-defense.

**Gameplay uses** (user, 2026-12-15; numbers pass: systems/units.md > Infantry relationships): a worker that **grows into a fighter with augmentation**. As augmentation research advances they become **more ferocious and vigorous fighters** who **remain capable workers**. With both augmentations at Level 3 (+4 Constitution / +4 Metabolism net) a Recruit has **85 MaxHP**, and is **considerably faster** with a **stronger, faster melee attack** (+60% speed and attack speed, melee Damage 3 → 7; factions/cults/augmentation.md). In the late game, augmented Recruits serve as a **complement to the Militant**.

**Lore / theme** (user, 2026-12-15): Recruits **start off as frail-looking cult members**. As augmentations become more advanced they become more **ferocious and vigorous**.
- **Augmented looks** (user): differently augmented Recruits need **different models** (factions/cults/augmentation.md > Augmented looks).

## Entity Type - Unit
## Faction - TheCults
## UnitBase - LightInfantry

## Silhouette - near-circle, **27 su across** (LightInfantry standard: systems/units.md > Infantry by faction; user, 2026-12-15; was a 24x24 square)
## MaxHP - 45 (**settled**, user, 2026-12-15: "we have nailed down the starting 45 hp count for recruits"; set 2026-12-14, was 40: room for augmentation Level 3's −4 Constitution: factions/cults/augmentation.md)
## PointArmor - 0 (**settled**, user, 2026-12-16: "45 hp 0 armor is finalized")
## FullArmor - 0 (**settled**, same)
## SightRange - **7 grid units** (user, 2026-12-17: all basic infantry and the Rocketman see 7; was 5)
## Destructible - true
## Groupable - true (user, 2026-11-24: Recruits share a build, so Construct and Assist from the panel go to every selected Recruit; see systems/controls/selection.md > SelectionGroup > No smart-casting)

## UnitBaseAttributes[LightInfantry]:
- TurnRate: 90 degrees/frame (placeholder, 2026-12-15; was 180: systems/units.md > StrideMovement)
- Stride: the default placeholder stride (StrideMovement; no Acceleration/Deceleration)
- MaxSpeed: **144 su/s** (2.25 grid units per second; tier 3, the Militant's) (user, 2026-12-16; systems/units.md > Infantry relationships > Base range and speed tiers); Metabolism increments change it (factions/cults/augmentation.md)
- RuggedTerrainDefenseBonus: 50%

## TurretAttributes - None

## AttackAttributes:
- AttackType: FullyConnected (Melee)
- TargetDomain: Ground
- TargetType: SingleTarget
- Damage: **3** (**settled**, user, 2026-12-16; damage-per-shot ordering: systems/units.md > Infantry relationships > Damage per shot); unaugmented (augmentation raises it: factions/cults/augmentation.md)
- Range: melee (adjacent contact): reach **4 su** (the Recruit's radius + 4 su from its centre; user, 2026-12-16; Q0294: Recruits **have no weapon or implement**, so **every reach of theirs is 4 su**, half the shared 8 su, **except entering** (8 su): Reach, below)
- AimDuration: **0.125 s** (4/32 s) (user, 2026-12-16; earlier notes: **whole cycle 0.75 s** unaugmented, about **4 damage per second**; fully augmented, 7 per hit with +60% attack speed, about **14.9 per second**: user, 2026-12-16, "let's start with"; **half the cycle Cooldown** (0.375 s), the rest split evenly (designer reading: Aim, Firing, Reload 0.125 s each): user, 2026-12-16)
- FiringDuration: **0.125 s** (4/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- CooldownDuration: **0.375 s** (12/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)
- ReloadDuration: **0.125 s** (4/32 s) (user, 2026-12-16: systems/units.md > Infantry relationships > Phase splits)

## Gathering

Recruits gather Space Crystals and deliver them to Storage (**Gathering, Worker round trip**: systems/mechanics/gathering.md). **The job rules apply to Recruits** (user, 2026-11-28): Last load of a patch, Interrupted mining, Other orders keep the load, Who sees the load, Gather while carrying a load, Drop Off order, When a Gather ends.

- CarryCapacity: 2 Space Crystals per load
- MiningDuration: **1 s** (user, 2026-12-16; was 0.5 s, 8 frames at 16 fps; set, reverted, then set again the same day after comparing the factions' economy growth: with the new walking speed the Cults' income grew much faster than the others', while the Syndicate can only pass 12.5 per second by building more Tunnels; the Cults' start is otherwise unchanged: factions/cults/economy.md)
- DropOffDuration: 2 frames
- MiningReach: **4 space units** — a Recruit can mine once its Silhouette is within 4 su of the patch's edge.
- DropOffReach: **4 space units** — a Recruit can drop off once its Silhouette is within 4 su of the Storage's edge.
- **Reach** (user, 2026-12-16; Q0294; was 8 su, the placeholder shared by all workers): **every reach of the Recruit is 4 su**, because Recruits have **no weapon or implement**: mining, drop-off, its melee attack, and the proximity of every order that reaches an object (construct, repair, and the rest: systems/controls/command_behaviors.md > Proximity). **Except entering** (user, 2026-12-16; Q0296): **entering a building, garrison or anything else keeps the shared 8 su**, since **entering isn't affected by the lack of a tool** (at 4 su, two Recruits shoulder to shoulder at a doorway were both out of reach and jammed it). **The Recruit is the exception**; every other unit keeps 8 su for everything.
- Expected throughput: buildings snap to whole tiles, so a patch can't touch a Storage with room for Recruits to work; the best layout leaves a 1-tile (64 su) gap. With a 27 su Silhouette and 4 su reach on each side, a Recruit walks **29 su** (64 − 27 − 4 − 4) each way. At **144 su/s** (measured by the Director, Q0298, with 0.5 s mining) the walk, turn and drop-off take **0.625 s** of each trip. With **1 s of mining** (user, 2026-12-16) a trip is about **1.625 s** for 2 crystals, **≈ 1.23 SC/s** per Recruit (designer arithmetic from the measured 0.625 s of walking, turning and drop-off; about 0.8 at a 2-tile gap and 0.59 at 3). **A 64 su gap fits a miner and a Recruit dropping off opposite each other** (4 + 27 + 27 + 4 = 62 su; user, 2026-12-16; Q0294; with 8 su reach they needed 70 su and a lane held one Recruit at a time): a 2-tile face (128 su) takes **4 Recruits mining and 4 dropping off** at once. The Storage is 3x2 (2026-11-27), so its long faces are 3 tiles and its short faces 2.
- **Which Storage** (user, 2026-11-26; Q0102): at **every return** the Recruit takes its load to the own completed Storage **nearest to the Recruit itself** (edge to edge) **when it finishes mining**, so a new Storage is used at once (user, 2026-11-27; Q0136; replaces "nearest from its patch"). **Tie**: the Storage with the **earlier id** (built first). If the Storage is lost **during** a return, the replacement is again the one nearest **the Recruit** (the shared drop-off rule, 0170). With **no** completed Storage, the Recruit **idles holding its load**.
- **Crowding** (user, 2026-11-26; Q0110): Recruits keep normal collision while gathering, and nobody gives way. If more Recruits work one face than it has lanes, they can block each other head-on for a long time. **The player's answer is more Storages** (and spreading Recruits over patches): add Storages when you want more Recruits mining at once. A Recruitment Hall's rally on a patch sends every new Recruit there, so it is the player's job to redistribute them.
- Patch sharing: any number of Recruits may mine the same Space Crystals patch at the same time (unlike Drones, see Colonists > Drone > Patch Occupancy).

## Repair
(user, 2026-11-26) Recruits can **repair** own **buildings and vehicles** (and a **Pilgrim landed on an Airstrip**, user, 2026-11-27). Repair **costs Space Crystals**. Uses **Restoring HP, Repair** (systems/mechanics/hp_restoration.md): shared rules (linear with repairers, rate and cost, when it ends, no Gliders) are there. Panel letter: **D** (Q0095). A landed Pilgrim is the exception to "no Gliders".

## Building

Recruits construct Cults buildings from outside the site and can assist in-progress construction (see Cults Building Mechanics). Recruits are not consumed by construction.

## Constructs:
- RecruitmentHall: 300 Space Crystals, 1440 frames (90 seconds) BaseConstructionTime (with 1 Recruit)
- Storage: 100 Space Crystals, 320 frames (20 seconds) BaseConstructionTime (with 1 Recruit)
- Armory: 200 Space Crystals, 480 frames (30 seconds) BaseConstructionTime (with 1 Recruit). Requires: Storage.
- Altar: 150 Space Crystals, 480 frames (30 seconds) BaseConstructionTime (placeholder). Requires: Storage.
- Temple: 200 Space Crystals, 640 frames (40 seconds) BaseConstructionTime (placeholder). Requires: Altar.
- Cathedral: 250 Space Crystals, 640 frames (40 seconds) BaseConstructionTime (placeholder). Requires: Temple.
- Shrine: 200 Space Crystals, 480 frames (30 seconds) BaseConstructionTime (placeholder). Requires: Temple.
- Garrison: 150 Space Crystals, 400 frames (25 seconds) BaseConstructionTime (placeholder). Requires: Armory.
- Gunworks: 150 Space Crystals, 480 frames (30 seconds) BaseConstructionTime (placeholder). Requires: Armory.
- Junkyard: 200 Space Crystals, 640 frames (40 seconds) BaseConstructionTime (placeholder). Requires: Armory.
- Grease Pit: 150 Space Crystals, 480 frames (30 seconds) BaseConstructionTime (placeholder). Requires: Junkyard.
- Airstrip: 250 Space Crystals, 640 frames (40 seconds) BaseConstructionTime (placeholder). Requires: Junkyard.
- Scrap Hangar: 200 Space Crystals, 640 frames (40 seconds) BaseConstructionTime (placeholder). Requires: Airstrip.

## Armory Entry

Recruits can enter an Armory to join its internal StoredRecruits pool (up to InternalRecruitCapacity), making them available for training into Militants or Gunners.

## Recruit ObjectInterfaceState

### DefaultState commands:
(Letters: user, 2026-11-26; Q0095/Q0096; rearranged 2026-11-27 (user, 2026-11-27: A is Attack on every unit, systems/controls/interface.md > CommandPanel > Standard Slot Assignments): **Q** Move, **W** Basic Construct, **E** Advanced Construct, **A** Attack, **S** Assist, **D** Repair, **X** Stop. Building is on W on every worker.)
- **Q: Move** — as in BasicCombatUnitInterfaceState.
- **W: Basic Construct** — enters BuildMenu[Basic] (StateOnlyTransition). Multi-stage: select a building type, then place it on the ground (ghost preview, same placement flow as the Build Command).
- **E: Advanced Construct** — enters BuildMenu[Advanced] (StateOnlyTransition), same flow.

  Two build menus (user, 2026-11-26; Q0096, "basic and advanced", as the GDO's Deployment Center). Fixed slots: every building keeps its key and is greyed until its TechPrerequisite is met, so no hotkey ever moves. Rows follow the branches: top row shared base, **A S D F row Tech/Weaponry, X C V row Mystical**; **Z** returns to DefaultState. (Split and slots: designer placeholder, 2026-11-26.)
  - **BuildMenu[Basic]**: **Q** Recruitment Hall, **W** Storage; **A** Armory, **S** Gunworks, **D** Garrison; **X** Altar.
  - **BuildMenu[Advanced]**: **A** Junkyard, **S** Grease Pit, **D** Airstrip, **F** Scrap Hangar; **X** Temple, **C** Cathedral, **V** Shrine.
- **S: Assist Construction** — targeted command (StateOnlyTransition). Left-click an in-progress own building to join construction.
- **D: Repair** — targeted command (StateOnlyTransition). Left-click a damaged own building or vehicle to repair it (see Repair).
- **A: Attack** (user, 2026-11-27: "recruits should be able to attack (melee attack)"; on A like every unit) — as BasicCombatUnitInterfaceState's Attack: enters AwaitingTarget[Attack]; left-click an enemy to attack it in melee, or ground to Attack Move.
- **X: Stop** — as in BasicCombatUnitInterfaceState.

### Unit Commands:
- **Move** — right-click ground
- **Stop** — panel button X
- **Attack** — right-click enemy unit/building (melee), or panel button A (also Attack Move on ground)
- **Enter Armory** — right-click own Armory
- **Enter Altar** — right-click own Altar
- **Enter Cathedral** — right-click own Cathedral
- **Enter Temple** (staff research) — right-click own Temple
- **Enter Gunworks** (staff research; 2026-12-14) — right-click own Gunworks
- **Enter Grease Pit** (staff research; 2026-12-14) — right-click own Grease Pit
- **Enter Scrap Hangar** (staff research; 2026-12-14) — right-click own Scrap Hangar
- **Enter Shrine** (join the ritual) — right-click own Shrine
- **Enter Garrison** — right-click own Garrison
- **Gather** — right-click Space Crystal patch
- **Drop Off Resources** — right-click own Storage (when carrying Space Crystals)
- **Construct** — via panel buttons A (Basic) and W (Advanced)
- **Assist Construction** — via panel button S, or right-click
- **Repair** — via panel button D, or right-click

### Right-Click Resolution:
- Space Crystal patch → Gather
- Own Storage (carrying Space Crystals) → Drop off resources
- Own Armory → Enter Armory
- Own Altar → Enter Altar
- Own Cathedral → Enter Cathedral
- Own Temple → Enter Temple (staff research)
- Own Gunworks → Enter Gunworks (staff research; 2026-12-14)
- Own Grease Pit → Enter Grease Pit (staff research; 2026-12-14)
- Own Scrap Hangar → Enter Scrap Hangar (staff research; 2026-12-14)
- Own Shrine → Enter Shrine (join the ritual)
- Own Garrison → Enter Garrison
- In-progress own building → Assist Construction
- Damaged own building or vehicle (completed) → Repair, **unless the building can be entered** by the selection: then **Enter** wins (user, 2026-11-26). Repair those with **D: Repair**. **Except when it is full** (user, 2026-11-27; Q0140): a damaged enterable building that is **full at the moment of the click** resolves to **Repair** (the pointer shows Repair). This applies to every building that holds units.
- Enemy unit/building → Attack (melee)
- Ground → Move

Recruits are Groupable: all selected Recruits form one SelectionGroup, and both right-click and panel commands (Construct, Assist Construction, Repair) are issued to all of them. Construct sends every selected Recruit to build the **same** building together (factions/cults/economy.md > Build Command). To build with a single Recruit, select it alone first (e.g. click its portrait).
