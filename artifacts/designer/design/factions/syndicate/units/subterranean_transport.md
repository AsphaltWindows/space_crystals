# Subterranean Transport
(user, 2026-11-25; **name confirmed** by the user, 2026-12-25: "Subterranean Transport is a fine name") Syndicate **infantry transport** that travels **underground**. It carries **infantry only**.

**Lore** (user, 2026-12-25; lore, not its gameplay use): **one of the most advanced technologies available to the Syndicate**. It serves as the **leadership's getaway vehicle** when a **retreat from the established tunnel system** is necessary, and as a way to **travel stealthily to new territories** to develop a **new tunnel network**.

**Look** (user, 2026-12-25, for the Art Director):
- **Large treads**, which it uses to travel both **above ground and underground**.
- A **leading drill bit** at the front, with which it **burrows**.
- **Infantry enter and exit from the back.** This is gameplay too (user, 2026-12-25): see Rear hatch below.
  - **The lowered rear ramp may overhang while it loads or unloads** (user, 2026-12-25; A0010 option a, the Art Director's recommendation; briefly option b, steep stairs within 8 su): "units have to go up the ramp anyways". The ramp, hinged at the bottom of the rear face, lies from the hinge to the ground behind it, about **23 su** past the Silhouette; it is drawn **under** the units walking over it and **collides with nothing** (core/art_direction.md > Drawn Size: an exemption like the raised barrels'). Closed, it is the rear face, within the Silhouette.

**No reversing underground** (user, 2026-12-25; gameplay): the Transport **can't reverse while burrowed**. Above ground it can, like any tracked vehicle (DrillUnit: CanReverse true; systems/controls/commands.md > Reverse); underground the Reverse order isn't available.

## Entity Type - Unit
## Faction - TheSyndicate
## UnitBase - DrillUnit (confirmed, Q0071; exits only through Tier 2+ Tunnels like other vehicles)
## Produced at - Vehicle Assembly
## TechPrerequisite - player owns at least one **Forge** (user, 2026-11-25)
## AttackAttributes - none (confirmed, Q0071)
## Uses - **Carrying, Ground carrier** (systems/mechanics/carrying.md): capacity 4 infantry; loading state **above ground only**; Enter to load; **F: Unload All** around it. Exceptions and additions below (Entering the Tunnel Network loaded).

## Rear hatch
(user, 2026-12-25; option C) Infantry **board and leave through the back** of the Transport, an exception to the Ground carrier's "around it" (systems/mechanics/carrying.md):
- **Boarding**: on an Enter, the infantry **walk round to its rear** and each boards on reaching the back (designer reading of "enter from the back": reaching its rear edge counts as reaching it). If the Transport moves meanwhile, they follow it to its rear, as they would follow it anyway.
- **Unloading**: on Unload All the passengers come out on the **nearest free spots behind it**, around its rear (designer reading, the carrying doc's "along the side the archetype names"). **Crowded** as for every carrier: those with no free spot behind it **stay aboard**; the player moves or turns the Transport and unloads again. So in a tight spot, which way it faces decides whether it can unload.

## Above-ground mode
- When built, it **drives out of the Tunnel in its above-ground mode**, behaving as a tracked vehicle. Above ground it **crushes** enemy Light Infantry like any tracked vehicle (user, 2026-11-26; Q0153; systems/units.md > UnitCollision > Crushing); underground it crushes nothing.
- In this mode, **infantry can be loaded** into it, and it can **unload** them.

## Burrow (ability)
Makes it **go underground**. Underground it can travel **under buildings and obstacles such as cliffs**: across **all drillable terrain**. **It can't go through tiles that aren't drillable** (user, 2026-12-25; e.g. Mountain and Water, core/map.md > DefaultTilePresets): underground they are impassable to it, so its underground path goes round them.

## Underground: hidden unless detected
(user, 2026-11-25; the rule for every DrillUnit, systems/units.md > DrillUnit) While underground it is **hidden** from other players (its owner sees it). It becomes visible, and **targetable**, only while **revealed by a detector**. Undetected, it can't be **targeted**, but **area (AoE) damage still affects it** (user, 2026-11-25; confirmed Q0071): a blast landing over it damages it like any unit in the area, e.g. a Grenadier's Attack Ground on a spot where it is suspected. Detection: systems/mechanics/stealth_and_detection.md (detectors of the GDO, Syndicate and Cults: to be designed).

## Underground movement
(user, 2026-11-25; Q0071) A burrowed transport **passes through every underground structure and hidden object** (expansions of any player, a retracted pop-up Laser Turret, GDO mines, which are deployed units rather than structures, Q0160), as underground units already pass through each other (systems/units.md > Underground Collision). Nothing hidden can block it, so moving never reveals anything.

## Surface (ability)
Brings it back to its above-ground mode. **It can't surface on top of a building, or on ground that tracked vehicles can't traverse** (user, 2026-11-25). **The spot checked (and reserved) is one length ahead** of where it is underground, where it ends up (user, 2026-12-25; Burrowing and surfacing drive it forward one length). The check is the tile itself (it must be passable for a tracked vehicle and free of buildings), **not** whether a tracked vehicle could drive there: so it **can** surface on a plateau or behind cliffs that ground vehicles can't reach. It **can surface above an expansion** (units stand over expansions anyway). The general surfacing rules also apply (systems/units.md > Underground Collision > Surfacing, > Reserved while surfacing): it can't surface where it would overlap an above-ground unit, and the spot is reserved once surfacing starts (user, 2026-11-25; Q0071). Once surfaced it can unload and load again.

## Burrowing and surfacing drive it forward one length
(user, 2026-12-25) It **digs in where it stands**: Burrow needs no run-up. **Once committed** to burrowing (or surfacing), it **moves forward exactly one of its own lengths** while it burrows (or surfaces), with its drill bit leading. So it ends burrowed one length ahead of where it started, and surfaces one length ahead of where it was underground. The move is straight ahead, spread over the burrow (surface) time (designer reading). The order can't be cancelled (below), so the move always happens.
- **What the length ahead must be clear of** (user, 2026-12-25; option A, the designer's proposal: follow the geometry). The nose goes in first and comes out first:
  - **Burrow**: the part still above ground never leaves the spot it started on; the length ahead is crossed **underground**. So Burrow needs only **drillable ground** for one length ahead (core/map.md > Drillable): buildings and units on the surface ahead don't matter, as it passes beneath them as when travelling underground. If the ground one length ahead isn't all drillable, Burrow isn't available there (the unavailable-command feedback).
  - **Surface**: it rises onto the spot **one length ahead**, which is exactly the ground it surfaces onto. So the Surface checks (below) and the reservation apply to **that end spot**, not to where it is underground.
- **Where it is meanwhile** (user, 2026-12-25; Q0348 option D, the designer's proposal): for **everything** (shots, area damage, sight, collision, the reservation, and its drawing) the Transport is on **one spot** while it burrows or surfaces: its **start spot** while **burrowing**, its **end spot** (one length ahead) while **surfacing**, with its **full Silhouette** there. The forward creep is **art only**: the drawing shows its nose sinking forward into the ground within the start spot, or rising forward onto the end spot. So it is never drawn over the buildings or units it passes beneath, and what players see is where it can be hit. When burrowing completes it is underground at the end position; when surfacing starts it is already on the end spot.

## Burrowing and surfacing work like vehicle deploy
(user, 2026-11-25) Burrow and Surface use **Unit Modes, Deploy archetype** (systems/mechanics/modes.md): each takes time, is a queueable order, can't be cancelled once started, and the unit changes mode only when the process completes; the last order given meanwhile is held, and orders it can't carry out in its new mode are dropped.
- **Surfacing counts as on the surface** (user, 2026-12-12; Q0251): from the moment it **starts surfacing**, it is **visible to every player and targetable** (Ground attacks, Disable), as a surfaced unit, though its mode only changes at completion (it can't unload until then). It physically occupies its reserved spot (systems/units.md > Underground Collision > Reserved while surfacing), so it can be seen and hit there. **Burrowing** mirrors this: it stays on the surface, visible and targetable, until burrowing completes. Surfacing is therefore a vulnerable moment.

## Looks
(user, 2026-11-29; Q0220; placeholders until the art pass)
- **Burrowing and surfacing**: a **progress bar** on it while it burrows or surfaces; while it surfaces, its **reserved spot is outlined**.
- **Burrowed, to its owner**: drawn as an **outline** (other players don't see it unless detected).

## Entering the Tunnel Network loaded
(user, 2026-11-25) It **can drive into a Tunnel with infantry inside**; they travel along inside it and stay aboard. Inside the network the passengers are **still locked inside the transport**: they only come out when the transport unloads (on the surface), and can't be ejected from a Tunnel on their own. **They always keep counting against the Tunnel Space cap** (user, 2026-11-25; Q0071: Tunnel Space is an army limit, factions/syndicate/tunnel_area_and_space.md > Tunnel Space > Production and Tunnel Space), aboard or not, inside the network or on the surface.
- **Passengers aren't in the network themselves** (user, 2026-11-26; Q0166; confirms the assumption): only the Transport regenerates and takes a Null Chamber turn; its passengers don't regenerate and come out **unbuffed** when it unloads.
- **An Enter order while burrowed surfaces it by itself** (user, 2026-11-26; Q0166): right-clicking an own Tunnel (or Enter) with a burrowed Transport makes it **surface** (2 s, from where it is, ending one length ahead, by the Surface rules) and then **drive in** through Side A like any vehicle. It never enters from below.
- **Where it can't surface** (user, 2026-11-29; Q0217): if it is burrowed somewhere it can't surface (under a building, below ground tracked vehicles can't cross), it **drives underground toward the Tunnel** (its route to Side A) and **surfaces at the first spot on the way** where the Surface rules allow (the spot one length ahead of it being clear, user, 2026-12-25), then drives in. Should no spot on the route allow it, the Enter is dropped with the unavailable-command feedback.

## Destroyed with passengers
As every carrier (systems/mechanics/carrying.md > Carrier destroyed): all infantry inside die, above ground or underground.

**Placeholder stats** (designer, 2026-11-27, user's standing permission; tune in the numbers pass):
- **Upgrades per level** (designer placeholders, 2026-12-14): +1 PointArmor (FullArmor recalculated by the area rule; was written +1 / +2) (Armored Chassis) (factions/syndicate/structures/forge.md > Research).
- Silhouette **128 × 88 space units** (user, 2026-12-25; briefly 112 × 88, which spun at about 246°/s; was 72 × 48; Tier 2 Tunnel paths are 96 su wide, 4 su to spare a side: factions/syndicate/tunnels.md > Look by tier); **MaxHP 275**; **PointArmor 2** (user, 2026-12-25; were 300 and 3; FullArmor by the area rule, systems/units.md > FullArmor: about **39.4**; designer arithmetic: a direct Artillery Rig shell, the whole vehicle inside the blast, does about 252 and leaves it at about 23 HP; a centred Rocketman missile about 89, so 4 kill it, 3 from behind); **SightRange 5 grid units**; **TunnelSpaceCost 3** (both kept, user, 2026-12-25).
- Above ground as a TrackedVehicle: MaxSpeed **192 su/s** (user, 2026-12-24, revised: top speeds **160 minimum**, the Subterranean Transport and Hand of Heaven **192**; their effective speeds are to be told apart by the turning law, not by top speed (systems/units.md > Treaded vehicle relationships); first set to 176; treaded vehicle numbers pass: systems/units.md > Treaded vehicle relationships; was 4.5 su/frame at 16 fps, 72 su/s); Acceleration **128 su/s²** (top speed in **1.5 s**: user, 2026-12-25); Deceleration **384 su/s²** (stops in **0.5 s**, as every treaded vehicle: user, 2026-12-25) (were 0.4 and 1 su/frame² at 16 fps); **treads 32 su wide each** ("large treads"), flush with the sides, so **TrackWidth 56 su** (user, 2026-12-25; briefly 24 su, then 28 su; was 36): under law F (systems/units.md > SpeedTurnRadiusMovement; k 3) it **spins at about 123° per second** when stopped (Length ÷ TrackWidth about 2.29), about 61° per second at half speed, none at full speed; ReverseMaxSpeed **192 su/s**, equal to MaxSpeed, with the forward acceleration (the treaded default, systems/units.md > SpeedTurnRadiusMovement, applied by the designer, 2026-12-25; **above ground only**: it can't reverse while burrowed; was 2.25 su/frame at 16 fps, 36 su/s, Q0153); underground MaxSpeed **160 su/s** (user, 2026-12-25; was 3.5 su/frame at 16 fps, 56 su/s; five-sixths of its surface speed). **Underground it drives the same way** (user, 2026-12-25; option A): the same treads, so the same turning law (law F) and the **same Acceleration and Deceleration rates** (128 and 384 su/s²), with only its top speed lower: it reaches 160 in about **1.25 s**, stops in about **0.42 s**, and **spins at about 102° per second** when stopped (law F at 160 su/s), none at full speed; no reversing (above).
- **Burrow and Surface: 2 s each** (user, 2026-12-25; was 48 frames at 16 fps, 3 s): moving one length (128 su) forward in that time, it creeps at **64 su/s** while digging in or coming up; visible and targetable throughout (Burrowing and surfacing work like vehicle deploy).
- **Capacity 4** infantry (user, 2026-11-27: **4 heavy infantry, e.g. 4 Guards**; Syndicate infantry are Heavy Infantry; kept, user, 2026-12-25).
- Loading and unloading: systems/mechanics/carrying.md (Enter; F: Unload All, above ground only, around it).
- Panel: Q Move, **W: Reverse** (**above ground only**; not shown while burrowed: user, 2026-12-25), X Stop, **R: Burrow / Surface**, **F: Unload All**.
- Cost: Vehicle Assembly, **200 Space Crystals** (user, 2026-12-25; kept), **20 s** (user, 2026-12-25; was 400 frames, 25 s).
